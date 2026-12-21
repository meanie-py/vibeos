# Tier 2 ucrt difftesting: grade in the guest, rename with objcopy

> **Status 2026-12-20:** built and in use. The harness runs in the arm64 guest; the last full
> table is [ucrt-tier2-table.tsv](ucrt-tier2-table.tsv) (`35077258e76`, 2026-12-09).
>
> **Owner:** none.
>
> **Next:** explain or fix the rows that are still DIFF or FAULT there. `strnlen` is owed and has
> no in-guest reference.
>
> **Done when:** every row is MATCH or a declared msvcrt-vs-UCRT divergence.

Status: **RUNNING IN THE GUEST, and it found real bugs.** First run 2026-09-22:
3013 cases, `dll_fail=0` (the positive control), **`rust_fail=14`** — seven
msvcrt Rust bodies that are NOT UCRT-correct. See "First results" below.

Earlier status (superseded): **reference set BUILT and linking; comparison harness not written.**
`tools/ucrt_tier2_refset.py` (now `tools/codegen ucrt-refset`) emits `build-<arch>/libucrt_ref.a` on all three
arches, and a probe exe linking it against the shipping ucrtbase import
resolves both sides correctly (2026-09-22). The comparison harness has existed since
2026-09-22.

## Where the three sides come from (since 2026-12-08)

The takeover deleted `sdk/lib/ucrt` (e71906ac629), so the build tree carries no
Microsoft C to rename, and the cargo-cell cutover (6c1d7cb13ff) left nothing
producing the two Rust archives. Every Tier 2 run between 12-04 and 12-08 that
reused a tree graded month-old Rust bodies. `tools/codegen ucrt-refset` now
builds all three sides itself:

* **ref_** — Microsoft's UCRT C at Tier 1's `REFERENCE_REV`, read from
  `sdk/lib/rust/ucrt-difftest/build.rs` so the two tiers cannot pin different
  C. `git archive` of that rev into `.cache/ucrt-ref/<rev>/`, with an empty
  `git init` and not a `git worktree`, so fleet tools don't list it as a lane.
  That rev's own CMake is configured there under its own canon-run, and ninja
  compiles only the objects on ucrtbase's link line (about 445 per arch,
  ~40 s). The flags and the `ucrt_reactos` replacements are therefore that
  rev's, not reconstructed. A family that does not compile fails the run by
  name. Local compile only: this source never goes to any model.
* **rust_ / ucrt-internals** — `cargo build --release -p <body>` of the crate
  the `msvcrt-cargo` / `ucrtbase-cargo` cell names in `.rust_staticlib(...)`,
  with the RUSTFLAGS from that cell's `body_rustflags`. Both values are read
  from the cell's build.rs, never restated. The target dir is
  `build-<arch>/ucrtdiff-rust/`, so cargo keeps it current.

The refset also writes `libucrt_ref.exports`, the graded exports with their
source files, which is ucrt-cases' input instead of the burn-down (whose
still-Microsoft set is empty by design now). It writes
`libucrt_ref.ungraded` too, the spec exports the reference does not define,
and prints that list so a shrinking case list is visible. ucrt-cases refuses
to emit fewer rows than `tools/payloads/ucrtdiff/graded-floor` allows for the
arch.

### First arm64 grade against these sources (2026-12-09)

8 shards, 711 exports: 685 MATCH / 20 DIFF / 2 FAULT / 4 NORUST, 0 NOCASES
(`ucrt-tier2-table.tsv`). Before 7534da34b18 fixed LdrShutdownThread's FLS walk,
every shard died at thread exit, and 55 rows read NOCASES. Three findings, none
of them charged to a shipping body:

* **11 locale rows were DIFF because the REFERENCE was wrong. They MATCH since
  the refset lays upstream's fix over the pin** (`setlocale`, `_wsetlocale`,
  `_create_locale`, `_wcreate_locale`, `_get_current_locale`, `localeconv`,
  `___lc_codepage_func`, `___lc_locale_name_func`, `___mb_cur_max_func`,
  `__pctype_func`, `__initialize_lconv_for_unsigned_char`). REFERENCE_REV
  compiles ReactOS's `ucrt_reactos/locale/MultiByteToWideChar.c` and
  `WideCharToMultiByte.c`. They passed `MB_PRECOMPOSED` through for CP_UTF8,
  which Windows rejects (ERROR_INVALID_FLAGS), so the reference's initctype
  failed LCMapStringA and GetStringTypeA, and LC_CTYPE never took a UTF-8 locale.
  It was pinned in the guest: those two returned 0 with error 1004, while
  `GetCPInfo(65001)`, plain `MultiByteToWideChar` and `LCMapStringEx` all
  succeeded. Upstream fixed both files in 6c5d21c83d0, after the pin. The refset's
  `REFERENCE_FIXES` overlays them, and refuses unless the pin's bytes equal the
  fix's parent. The full re-sweep changed exactly these 11 rows and no others.
  Earlier MATCH rows for them (1f8afe0f9aa4) compared our locale code with itself,
  because Microsoft's locale C had already left the tree at 5238eecf60c.
* **legacy:strtox, `rust=14` of 598, a declared msvcrt-vs-UCRT divergence.** The
  Rust side here is msvcrt-rust, which keeps msvcrt's contract on purpose. Four
  rows are strtoul negative overflow (msvcrt gives 1, UCRT gives ULONG_MAX:
  `-2147483648`/`-2147483649` at bases 16 and 36). Ten are atoi/atol overflow
  (msvcrt wraps, UCRT clamps: `2147483648`, `-2147483649`, `4294967295`,
  `4294967296`, `999999999999999`). All 14 were listed in a one-export boot;
  none falls outside those two classes.
* **`llabs` NORUST.** msvcrt-rust defines no `llabs`. The old MATCH n=48 came from
  the hand-written runner the generated cases replaced.

### `_ismbc*` over the whole domain, three code pages (2026-12-09)

The `_ismbc*` rows used to run the ctype int sweep (EOF, 0..255) in the C locale,
which has no lead bytes, so `_ismbclegal` answered 0 everywhere and every
DBCS path went untested. `GRADE_MBC` now grades each of the 32 exports over
c = 0..0xFFFF three times: as the C locale left it, under `_setmbcp(932)` and
under `_setmbcp(936)`. That is 196,612 cases per export. Each switch is graded
first; a code page that did not land on all three sides skips its cases, so a
failed switch reads DIFF, never MATCH. The full sweep is 711 exports: 677 MATCH /
30 DIFF / 0 FAULT / 4 NORUST. Only `_ismbc*` rows moved: the two `_ismbclegal`
rows went from FAULT to MATCH, and alnum/alpha/digit/lower/upper (and `_l`)
went from MATCH to DIFF.

* **Declared out of contract: c > 0xFFFF, -1 included.** Microsoft's
  `ismblgl.cpp:41` reads `(mbctype+1)[c>>8]` without truncating c, which is what
  faulted the old -1 case. The harness announces the exclusion on serial.
* **ucrtbase (the DLL side) has 0 failures** across all 6.29M cases.
* **Every msvcrt-rust DIFF is msvcrt's own contract, measured by printing the
  wide char msvcrt classifies** (`msvcrt_mbc_to_wc_l`, Wine `mbcs.c:90`:
  MultiByteToWideChar over c's bytes under the current mbcp; run
  20261209-221241-Zqr6lf):
  * **C locale:** msvcrt's mbcp is 20127 (`mbcs.c:257`), and
    MultiByteToWideChar(20127) strips the high bit, so 0xB0 classifies as '0' and
    0xA1 as '!'. UCRT's C locale says no. Every DIFF row has this part:
    alnum 62, alpha 52, digit 10, graph 94, lower 26, upper 26, print 97,
    punct 32, space 6, symbol 12.
  * **932/936 lone lead bytes:** they convert to the code page's default char,
    U+30FB on 932 and '?' on 936, both punct and graph. UCRT rejects a bare lead
    byte. graph and punct: 5756 (932) / 8316 (936); print 7825 / 10765.
  * **TAB is print in msvcrt:** `_iswprint_l` is `_ALPHA|_BLANK|_DIGIT|_PUNCT`
    (Wine `wcs.c:2348`), and `_BLANK` includes TAB.
  * **`_ismbcsymbol`** is `GetStringTypeW(CT_CTYPE3) & C3_SYMBOL`, and our kernel32
    reports C3_SYMBOL for 0x09..0x0D and 0x20 (85 on 932, 88 on 936). This is a
    declared divergence rooted in kernel32, not mbcs. ReactOS/Wine's CT_CTYPE3 is a
    semi-stub that derives type 3 from type 1 (`winnls/string/locale.c:3137`, and
    line 3145 is `if(type1 & C1_SPACE) type3 |= C3_SYMBOL;`). kernel32-rust copies it
    (`locale.rs:27318`). Windows answers from a real CT_CTYPE3 table; that gap is
    in the roadmap's known bugs.
  * Not yet graded: msvcrt-rust against Wine's C msvcrt under 932/936. The host
    msvcrt-difftest grades `_ismbc*` against Wine C, but only in the C locale.

## The problem

`ucrt-difftest` (landed) grades our Rust against the genuine Microsoft UCRT C on
the HOST. It reaches Tier 1 only — TUs that include nothing but public UCRT
headers. Everything interesting reaches `corecrt_internal.h`, which includes
`<windows.h>` outright, and that is most of the remaining ~999 exports.

## Why the obvious fix was abandoned

The plan was a types-only shim for the Windows header chain. Two findings killed
it, and the second is decisive:

1. **The chain is generated and cascades.** `winnt.h` is not in the source tree
   at all — it is generated per-arch into `build-<arch>/sdk/include/psdk/` — and
   `windef` → `minwindef`, with `ioapiset` and `threadpoolapiset` behind them.
   That is a grind, but only a grind.

2. **`long` is the wrong width, so the answers would be wrong.** Windows `long`
   is 32 bits; the host's is 64. `labs` and `ldiv` are already excluded from
   `ucrt-difftest` for exactly this reason. Measuring the blast radius: ~188
   public UCRT declarations mention bare `long`, concentrated in the families we
   most want — `atol`, `_atol_l`, `strtol`, `_byteswap_ulong`, `__timezone`,
   `__doserrno`, `__threadid`. A host harness must either exclude all of them or
   grade them at the wrong width, silently.

A harness that cannot grade `strtol` is not a harness for this quest.

## The design

Run the same trick in the GUEST, against binaries the normal build already
produces. No header hacks, because nothing is recompiled. No ABI mismatch,
because both sides are Windows.

```
test exe = [ ucrt objects, exports renamed to ref_* ]   <- genuine Microsoft C
         + [ ucrtbase import lib ]                      <- OUR shipping DLL
```

`ref_strtol(...)` is Microsoft's body. `strtol(...)` resolves through the import
to whatever ucrtbase.dll actually ships — Rust once a family is taken over, C
before. So it grades **the shipping artifact**, which is stronger than grading
an archive.

## Why objcopy and not a rename prelude

`ucrt-difftest` renames with a generated `-include` header, which is right for
its four small TUs. At UCRT scale it breaks: a global `#define abs ref_abs`
rewrites HEADER DECLARATIONS too, and collapses C++ overloads that differ only
in return type onto one name. Verified — all four Tier-2 TUs tried failed
identically at `corecrt_math.h:525`.

`llvm-objcopy --redefine-syms` renames the compiled objects instead:

* no preprocessor involved, so no header or overload breakage;
* it operates on the objects the real build already produced, with the real
  flags for the real target;
* **it renames undefined references as well as definitions**, which is the
  property the whole design rests on.

That last point, verified on `convert/strtox.cpp.obj`:

| symbol | kind | after rename |
|---|---|---|
| `_errno` | EXPORT | `_ref__errno` |
| `__acrt_locale_changed_data` | internal | unchanged |
| `__acrt_update_locale_info_explicit` | internal | unchanged |

Exactly the required semantics. The reference set calls its own renamed copies,
so it is self-consistent and isolated from ucrtbase.dll; internals keep their
names and resolve among the privately-linked objects; and nothing collides with
the import, because ucrtbase does not export its internals.

Renaming only EXPORTS (from `ucrtbase.spec`, 2,614 on i386) rather than every
symbol is what makes that work. Rename the internals too and the private copy
still links, but it stops sharing state with itself in the ways its own code
assumes.

## What is verified, and what is not

Verified: the rename mechanism, its definition/reference semantics, and that
Tier-2 TUs (`convert/strtox`, `mbstring/mbctype`, `time/ctime`,
`misc/invalid_parameter`) rename cleanly — 32, 5, 8 and 8 definitions.

VERIFIED 2026-09-22, the risk this design rested on: **a full renamed set
links.** All 448 i386 ucrt objects rename and archive, and a probe exe linking
`libucrt_ref.a` + `libucrtbase.a` + kernel32/ntdll/vcstartup/vcruntime/
crtmath/chkstk/pseh/compiler-rt produces exactly the intended shape:

```
401021: calll 0x401080 <_ref_strtol>     ; a real body, stack frame and all
401044: calll 0x41045a <_strtol>         ; jmpl *0x49ead8 -- IAT into ucrtbase.dll
```

Two DLL imports only: `ucrtbase.dll` and `kernel32.dll`. amd64 links identically
(`ref_strtol` / `strtol` at distinct targets). No export was referenced through
asm or a table that objcopy could not reach -- the count of unresolved `ref_*`
symbols across the whole renamed set is **zero**.

Three things the build taught us that the paper design did not have:

* **Archive, not loose objects.** `llvm-ar` into one `.a` and let the link pull
  lazily: 629 KB instead of 5.4 MB, and it sidesteps `.CRT$XIC` entirely. The
  loose-object form drags in `sse2_initializer.cpp`, whose `__acrt_initialize_sse2`
  is behind `_M_HYBRID_X86_ARM64` on i386 and is really supplied by ucrtbase's
  own `stubs.c` -- which the reference side does not link.
* **The object list must come from the LINK LINE, never a glob.**
  `sdk/lib/ucrt_reactos/` replaces four `sdk/lib/ucrt/` files (matherr,
  GetStringTypeW, MultiByteToWideChar, WideCharToMultiByte) and ninja never
  deletes the objects of the copies it stopped using. Globbing `ucrt.dir` picks
  up both and the link dies on duplicate symbols. `ninja -t commands ucrtbase`
  is the authority; `compile_commands.json` independently agrees at 448.
* **Settle the decoration once per arch, never per symbol.** `tolower` and
  `_tolower` are BOTH exports, so on an undecorated arch the symbol `_tolower`
  is export `_tolower`'s body. Probing `_name` first and falling back hands it
  to export `tolower` instead -- stealing one body and leaving the other
  unrenamed, so it would resolve to the DLL and grade against itself. That cost
  9 amd64 and 9 arm64 exports before the map was fixed.

Reference surface: **1013 exports on i386 and amd64, 1010 on arm64** have a
genuine Microsoft body here to grade against. The rest of the 2,614 come from
vcruntime, crtmath, ucrtbase's stubs or our Rust.

## Three sides, not two

A two-sided harness cannot answer the reuse question, and the first guest run
showed exactly why: all 17 families it graded are still MICROSOFT, so `ref_foo`
and the DLL's `foo` were *the same Microsoft code*. 3013 cases passed and proved
nothing about us. It is a genuine positive control — the rename does not corrupt
bodies, across the full 0..255 ctype range and 23x6 strtol cases — but it is not
a verdict.

So the harness links a THIRD side: `tools/codegen ucrt-refset --side msvcrt-rust`
renames the msvcrt Rust archive's ucrtbase exports to `rust_*` (935 on i386).
Each row now grades twice:

* `dll` vs `ref` — what we ship today. The control while a family is vendored C.
* `rust` vs `ref` — **is our existing Rust body UCRT-correct?** Meaningful
  whether or not the family has been taken over, and it needs no flip.

llvm-objcopy renames a static archive in place, so this side costs one call.

**The two private sides must share NOTHING.** Both carry internals that are not
ucrtbase exports, so no export-driven rule covers them, and where the names
coincide the link silently keeps one under `--allow-multiple-definition` — the
reference side would then call a Rust helper and grade our code against itself.
Four collided on i386; two were real (`__invoke_matherr`, `__p___mb_cur_max`)
and are now renamed on the Rust side, leaving Microsoft's objects untouched.

The Rust archive is also not self-contained: 15 symbols had no provider. Nine
were Win32 (kernel32_vista, user32, advapi32); six are msvcrt internals
ucrtbase does not export (`_scprintf`, `_cprintf`, `fwprintf`, `call_dtor`,
`call_copy_ctor`, `__wine_RtlUnwind`). Those six are stubbed in the harness and
abort loudly if reached, rather than linking `libmsvcrt_static.a` — that archive
defines `strtol` and friends too, and would have been allowed to answer a graded
name silently.

## First results (i386, 2026-09-22)

```
cases=3013  dll_pass=3013 dll_fail=0  rust_pass=2999 rust_fail=14
```

Two families, seven bodies, and both are the SEMANTIC gap this quest is about —
ucrtbase is `_MSVCR_VER` 140, msvcrt is 0:

* **`atoi`/`atol` do not saturate.** UCRT clamps overflow to INT_MAX/INT_MIN;
  our Rust wraps. `atoi("2147483648")` gives -2147483648 where UCRT gives
  2147483647; `atoi("999999999999999")` gives -1530494977.
* **`strtoul` at bases 16 and 36** returns 1 for `"-2147483648"` where UCRT
  returns 4294967295. Base 10 is correct, so this is base-specific overflow
  handling, not sign handling.

These bodies may well be right for msvcrt and wrong for ucrt, which is precisely
the question the harness exists to settle. Reusing them blind would have shipped
both bugs.

## Fault isolation, and why Tier 2 must run on arm64

Without it, ONE faulting body ends the run and hides every export after it, so
blockers cost one four-minute boot each and arrive strictly in order. Six boots
were spent that way learning six names. The guard turns a fault into a FAULT row
and carries on, so one run reports every fault, DIFF and MATCH together.

**VEH, not `__try`.** clang's `__try` does not catch a HARDWARE fault under mingw
at all -- it never emits async-exception handler liveness. `dll/ntdll/seh_poc_user.c`
records this having proved it, and reading that file first would have saved
building the `__try` path. Its 32-bit x86 SEH codegen is broken here besides
(undefined `L__ehtable$` / `$parent_frame_offset`).

**And VEH only fires on arm64.** `RtlDispatchException`'s
`RtlCallVectoredExceptionHandlers` block is `#ifndef _NTOSKRNL_`, and librtl always
builds with `-D_NTOSKRNL_`, so first-chance VEH dispatch is DEAD CODE on i386 and
amd64 -- `rtl-except/src/{i386,amd64}/except.rs` say so outright. arm64 has it wired
and proved: `[SEH-POC-U] VEH on hardware AV: fired=1 resumed=1 (PASS)`. arm64 also
boots in ~40s against i386's ~80s.

**No `setjmp`/`longjmp`.** On arm64 `setjmp` resolves to the SEH-based
`__intrinsic_setjmpex`, which collides with the renamed reference set and would need
valid unwind data to return into from a context we redirected -- the very machinery
being graded. The handler instead advances the PC past the faulting instruction
(arm64 is a fixed 4 bytes, so that is exact) and raises a flag every generated loop
tests, so a faulting body limps at most to the next case boundary.

The guard has a **positive control** that earned its place on the first run: a
synthetic body faults on purpose, was NOT caught on i386, and the harness refused to
grade rather than produce a table that silently stopped partway.

## The wall, and why the sweep is now sharded (2026-09-23)

A single boot used to grade all 220 exports in one process. It never finished, and
the interesting part is what the stopping point did NOT depend on.

| run | exports graded | cases graded |
|---|---|---|
| forward | 114 | ~5,263 |
| reversed (`UCRTDIFF_REVERSE=1`) | 53 | ~2,182 |

The case figures are computed statically, not measured: `generated.inc` records which
`GRADE_*` macro each export uses, each macro's loop nest is a product of known corpus
sizes, so the cumulative case count at any prefix is arithmetic. That killed the last
cheap theory. The wall is **not a fixed export count** (114 vs 53), **not one bad body**
(it would sit at reverse index ~106, not 53), and **not a fixed case budget** either.

Two real defects were found in the harness while chasing it, both in the same place --
`run_guarded` abandons a hung body's thread rather than terminating it, which is the
right call (terminating mid-CRT leaks locks), but nothing stopped the abandoned thread
from continuing to act:

* **it kept writing the shared accounting.** `g_ex_cases`, `g_ex_dll_fail`,
  `g_ex_rust_fail`, `g_ex_first`, `g_cases` and the pass/fail totals are global and
  `export_begin` resets them for the *next* export. So every row after the first HANG
  was racing a zombie. The old comment claimed the worst case was "one spurious FAULT,
  never a silent wrong verdict"; that was wrong, and it is the instability that made
  successive tables disagree.
* **it shared the fault budget.** `g_fault_hits` is one global counter. A zombie
  faulting in a loop spent the allowance of the export actually being graded, and at
  4096 the handler returns `CONTINUE_SEARCH` -- unhandled exception, process dies, and
  the serial log simply STOPS. No FAULT row, no HANG row, no `done`. That is exactly
  the signature of the wall, though it has not been confirmed as its cause.

Fix: one thread OWNS the accounting at a time (`g_owner_tid`), and writes from any
other thread are dropped and counted (`dropped_writes`, `zombie_faults` on the `done`
line). The abandon design is untouched; a zombie simply loses the ability to corrupt a
verdict or end the run.

**Sharding makes the remaining question moot rather than answering it.**
`UCRTDIFF_SHARD=k/N` builds a harness that grades exports `k, k+N, k+2N...`, so a shard
finishes well inside any observed wall and N boots cover the set. The interleave is
deliberate: a contiguous block would put a whole family, and so a whole failure mode, in
one shard. `tools/ucrt_tier2_sweep.py` drives the shards and merges the tables.

The other half is **fail-loud**: the harness now owns a deadline (`UCRTDIFF_BUDGET_MS`)
and prints a `done` line carrying `partial=<n>` when it runs out. Previously a truncated
run and a wedged one were the same observation -- a log that stopped. A shard that did
not finish is now reported INCOMPLETE and its exports listed as ungraded, because the
failure this whole lane must never have is a short run reading as a clean one.

### What actually ended the runs (2026-09-23) -- two independent faults

**1. Stale payload staging.** The ramdisk is built INCREMENTALLY and nothing ever
removed a payload that a later build did not select. A `kmtest-sweep.exe` staged on
2026-09-22 was still sitting in `Profiles/All Users/Start Menu/Programs/StartUp/`
beside `ucrtdiff.exe`. Explorer autostarts everything in that folder, so every Tier 2
run shared its boot -- and the serial channel -- with a full kernel test corpus sweep.
Nothing could see it: the build log said `staging payloads (VIBEOS_PAYLOAD=ucrtdiff)`
and staged ucrtdiff correctly, and the stale file was invisible to every check.

That also fits the wall's shape better than anything else: contention with a concurrent
sweep is wall-clock dependent, which is why the stopping point tracked emission ORDER
while matching neither the export count nor the case count.

Fixed in `qemu/mkramdisk.sh` -- though not by this lane. Another lane hit the same
bug concurrently and landed a record-based fix first: `qemu/ramdisk.payloads` lists
what the last stage wrote, entries absent from the current selection are deleted, and
the record is written BEFORE the copies so an interrupted stage still self-describes.
A missing record under `--refresh` recreates the image outright. This lane's
spec-based purge (delete every dest any payload could own) was dropped in the merge:
it is marginally more robust against pre-existing contamination, but two mechanisms
doing one job is worse than either.

*Method note*: the first attempt to test this deleted the file from `qemu/ramdisk.img`
and re-booted -- kmtest still ran, because the boot media is `qemu/boot.img`. Editing
an artifact by hand means inheriting the real pipeline's checks; that test proved
nothing and nearly produced a wrong conclusion.

**2. The collation family wedges the ENTIRE GUEST.** With clean media, shard 0/8 ran 16
exports and died on entering `_mbsnicoll`. It is not a hung thread: ALL serial output
stops, kernel `[PS]` spam included. So `run_guarded`'s 8s `WaitForSingleObject` never
returns -- nothing in the guest runs again -- and the harness's own deadline cannot fire
either, being cooperative and checked only between exports. The two exports already
known to deadlock (`_mbsnbcoll`, `_mbsnbcoll_l`) are members of this same family.

All 28 `*coll*` exports are therefore QUARANTINED (`is_quarantined` in
`gen_ucrt_tier2_cases.py`), leaving 194 graded. The generator announces the held-out
list on stderr every run -- a sweep that quietly grades less than the burn-down thinks
it does is the same false-completeness failure the `partial=` field exists to prevent.

**This is owed work, not a verdict that those 28 are fine.** Something in our locale
collation path takes the whole system down, which is a real bug worth more than the
difftest that found it.

Note this also corrects an earlier claim in the generator's own comments -- that the
guest "keeps logging, so the HARNESS is wedged, main thread included". That was read
from a log which had stopped for reason (1), and is false.

## Where this stands (2026-09-22, end of session, SUPERSEDED above)

**The arm64 payload does not launch, and the cause is not yet known.** Ruled out:
the exe is staged (`ucrtdiff-arm64.exe -> .../StartUp/ucrtdiff.exe`), the boot
reaches `shell ready`, the payload gate reports `boot ok / payload fail` with ZERO
`[UCRTDIFF]` output, the subsystem is GUI, and every imported symbol across all six
DLLs resolves (the 16 kernel32 names that first looked missing are forwarders to
ntdll, which the objdump parse could not see). kmtest's payload demonstrably runs
from the same Startup folder on arm64.

Next experiment, one boot: stage a MINIMAL arm64 payload that only DbgPrints its
marker, to separate "the exe never loads" from "the harness dies before its first
print". Note that concurrent arm64 builds from the merge queue repeatedly invalidated
the media between build and smoke (`staleness: fail`), so check the VERDICT before
reading any serial log -- three conclusions were drawn tonight from runs that had
never executed.

STILL not verified:

* state isolation in practice. Each side has its own locale and ptd, so a row
  that sets a locale must set it on BOTH — `ref_setlocale` and `setlocale`. This
  is how msvcrt-difftest already works, so the pattern exists;
* whether the gate can run it. `ucrtbase_winetest` only became linkable on
  2026-09-20 (84f063dd416: `-lgcc` was gated on `NOT MSVC`, and the pinned
  llvm-mingw ships no libgcc), and nothing in `tests/qemu/cli/` currently runs
  winetests.

## The first full table (2026-09-23)

**185 of 185 exports graded, 100%.**

| verdict | count |
|---|---|
| MATCH | 148 |
| DIFF | 30 |
| NORUST | 4 |
| FAULT | 2 |
| HANG | 1 |

148 exports now have EVIDENCE they are reusable, against 799 that were guesswork. That
is the number the whole reuse plan was blocked on.

The last six (`strcmp`, `strcspn`, `tolower`, `toupper`, `towupper`, `wcscspn`, all
MATCH) took a trick worth remembering: they sort alphabetically LAST, so every forward
run met the background instability before reaching them. `UCRTDIFF_REVERSE=1` -- built
as a diagnostic for the wall, to test whether the stall followed ORDER or a BODY -- puts
the tail first, and they graded in the opening seconds. Coverage is a union across runs,
keyed by export name, so order does not affect the merge.

### The DIFF cluster that was not real

The largest apparent cluster -- `strncmp`, `_mbsncmp(_l)`, `_mbsnbcmp(_l)`, all failing
**292 of 392** with identical counts -- was a HARNESS defect, not a code defect. C
contracts only the SIGN of a comparator's return; Microsoft's returns the byte
difference and ours returns -1/0/1, so grading the raw value marks perfect agreement as
failure. The hand-written runner in `ucrtdiff.c` had always wrapped comparators in
`sgn()`; the generator did not, and nothing cross-checked the two. Fixed with
`_COMPARATOR` -> `NORM(x) = sgn(x)`.

It is worth recording how convincing it looked: five exports, identical failure counts,
a tidy shared root cause, reported as the sweep's headline finding before anyone read
what the functions return. A cluster that neat is a reason to check the ORACLE first.

### The reference side needed CRT startup (2026-09-25; replaces a wrong section)

This section used to read "8 LIVE divergences in the shipping ucrtbase.dll", inferred
from `dll` and `rust` failing with equal counts on the `_ismbc*`/`_mbcto*` rows. That
was wrong twice over: none of those exports is ours in the DLL, and the DLL was not
diverging at all. The `ref_` side -- Microsoft's C linked privately with only the
exports renamed -- had never run CRT startup, so its lock table was zeroed (a zeroed
CRITICAL_SECTION reads as held, and `ref_setlocale` died STATUS_POSSIBLE_DEADLOCK) and
its multibyte state was never set. The harness now calls the reference copy's own
`__acrt_initialize` (internals keep their names), BEFORE the `.CRT$XI` initializers as
real startup does. Result: `dll_fail` 20 -> 0. The DLL and the reference agree on every
case, and every DIFF left is our Rust against Microsoft.

The remaining mbc DIFFs are a CONTRACT difference, not a bug: Wine's `_setmbcp` stores
ASCII 20127 for `_MB_CP_SBCS` where Microsoft stores 0 (`mbcp: dll=0 rust=20127 ref=0`).
They matter only if those bodies are reused for ucrtbase.

## The first reuse takeover: the string family (2026-09-25)

`strcat strcpy strcspn strlen strncat strncpy strpbrk strspn` -- msvcrt.dll's shipping
Rust, moved verbatim into `crt-portable-rust` and linked by both DLLs; see the `string`
family in `tools/ucrt-takeover.yaml`. Admission took both a Tier 2 MATCH AND
statelessness on both sides, because Tier 2 runs in the "C" locale, where `_strlwr` and
`atoi` also MATCH but Microsoft's consult the locale and ours do not.

The durable evidence is `ucrt-tier2-table.tsv`, and the check that matters is
`ucrt_tier2_sweep.py --takeover-check`: it builds the harness from the tree BEFORE the
takeover (so `ref_` still holds Microsoft's objects) and boots the DLL AFTER it. All
eight MATCH against the code they replaced, and `dll_fail=0` across all 12,866 cases --
no other export changed behaviour either.

`strnlen` is owed: Tier 2 runs on arm64, where Microsoft's `strnlen.cpp` defines
nothing, so there is no in-guest reference for it.

### Guest-killers: what reproduces, and what does not

Six exports end the whole guest -- all serial stops, kernel logging included, so neither
`run_guarded`'s 8s timeout nor the harness's cooperative deadline can fire.

REPRODUCIBLE, each witnessed in its own independent shard: `_strnicmp` (shard 1),
`_strnicmp_l` (2), `_mbsnicmp` (4), `_mbsnicmp_l` (5), plus `_mbsnbicmp` and
`_mbstrnlen`. The mechanism is visible in `mbcs.rs` `_mbsnbicmp_l`: a DELIBERATE
`wrapping_sub` (documented there as reproducing upstream ReactOS/Wine C) underflows when
`len == 1` meets a 2-byte character, so the loop walks past the buffer until a NUL or a
mismatch. Benign on the host, lethal in the guest where it reaches unmapped pages. Note
this is upstream behaviour being faithfully reproduced, NOT a translation bug -- the
finding is that a difference invisible to Tier 1 is fatal in Tier 2, which is the whole
argument for this harness.

NOT REPRODUCIBLE, and therefore NOT attributable to the export they stopped at: `rand`
(a clean HANG row in three runs, a guest kill in a fourth) and `ispunct` (MATCH in three
runs, a stop in a fourth). **A stopping point names a killer only when it repeats.**
These two are evidence of a background instability, which is the likeliest explanation
for the original 114/53 wall moving with emission order.

Do not read the quarantine list as a predicate. `_mbstrnlen` is not a comparator at all,
and `_mbsnbcmp` is bounded AND multibyte yet grades fine, so an earlier "length-bounded
narrow/mb case-insensitive compare" rule was over-fitted to the cases then in hand.

## Why this is worth the wiring

It answers the question the whole reuse plan rests on. 809 of the owed exports
already have a Rust body written and graded against MSVCRT at `_MSVCR_VER=0`,
where ucrtbase is 140. Whether each is reusable is guesswork today — and the
surveys that guessed have contradicted each other twice. This turns 809
judgement calls into one harness run and a table.
