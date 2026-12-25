> **ARCHIVED 2026-12-10** — lane rustconv-speedrun idle: branch last commit 2026-10-10, doc last edited 2026-09-26/10-05, not in the lane index. Items it still lists as owed are carried in the roadmap Owed-work section (2026-12-10 audit).

# Lane: rustconv-speedrun — make the next 100 translations cheap, fast and trustworthy

**2026-09-22 investigation:** see [measurement and scaling proposal](rustconv-speedrun-scale.md).
It re-derives the claims below; seal defaults and namespace refusal already exist in this
checkout, and historical retry/stage timing evidence is incomplete.

**Worktree** `/home/curi/Projects/os-playground/vibeos-rustconv-speedrun` · **branch**
`rustconv-speedrun` · written 2026-09-22 by the control plane · **owner: the user**

rustconv is 64,319 lines across ~30 modules with 112 test files. It works. This lane is about
the three things that decide how much the *remaining* port costs: **money per function, wall
clock per module, and how often the output is silently wrong.**

The timing is not arbitrary. The upstream merge just surfaced the two largest translation
opportunities in the tree — upstream's AHCI/SATA stack (a 16-file chipset quirks framework
plus a full software AHCI implementation, all on disk, none of it built) and job objects
(`ntoskrnl/ps/job.c` gained 2,198 lines upstream; ours are stubs). Both are on
`upstream-sync-merge-decisions.md`'s owed list. **Whatever this lane saves per function gets
multiplied by those.**

---

**2026-09-23 implementation:** [offline cohort and JScript cutover](rustconv-speedrun-cohort.md)
records the 12-source benchmark, compiler/ABI replay mechanism, scoped quality results,
and three-architecture integration evidence. No additional model spend.

**2026-09-23 grading automation:** `rustconv difftest-contract` adds generated,
compiler-checked stateless scalar/byte-buffer harnesses; see the
[contract guide](../../../tools/rustconv/data/difftest/README.md). Genuine C versus
existing Rust: `tolower` core 270 inputs, `_swab` 326 inputs, zero mismatches;
all five sensitivity mutants detected. Artifacts:
`~/vibeos-rust-staging/rustconv-speedrun/difftest-contract-verified-{tolower,swab}/report.json`.
These are sampled host results, not whole-crate/guest correctness claims. No model spend.

**2026-09-23 buffer grading expansion:** explicit shared-arena layouts, normalized pointer
results, and Linux protected-page placements now work through the same contract command.
Fresh four-pilot reports at
`~/vibeos-rust-staging/rustconv-speedrun/difftest-buffers-final-{tolower,swab,memmove,memchr}/report.json`
record 3,352 executions with zero mismatches and all ten mutation controls detected.
The new `memmove` pilot contributes 1,428 executions across six layouts; `memchr` contributes
1,328, including both allocation-edge placements. Guarded cases count left and right
placements separately. Baseline crashes invalidate grading; only explicit memory-fault
controls may count a reproducible SIGSEGV/SIGBUS during the native call. Scope remains
stateless host grading, not parser/stateful/guest coverage. No model spend.

**2026-09-26 difftest on uncovered code, and what is owed next.** Ten contracts over code no
`*-difftest` crate grades (MD4/MD5/SHA1, CRC32, RtlRunEncode, LZNT1, version.dll's
`VerQueryValueW` from the whole Wine TU via the `reactos-amd64` host profile) found shipping
bugs in 4 of them, all fixed (`c70ae28f033`, `ba512e2f47a`): compress's unconditional
out-param store, sha1's misaligned cast-store, version.dll's `Is16` offset, byte-vs-WCHAR
pointer difference and truncated wide literal, plus kernel32 `vdm.rs`'s byte-vs-WCHAR length
found by grepping that class tree-wide. None was visible to smoke. The lesson for the MAIN
pass: difftest discovers bug CLASSES; the leverage is a $0 static check per class run on
every translated body. **Owed, in order:**
1. ~~Three pattern checkers~~ DONE 2026-09-26: `scan_ptr_byte_diff`, `scan_misaligned_cast`,
   `scan_dropped_null_guard`, all gated with EMPTY baselines (agent-reference, "Differential
   grading"). Each re-finds its seed bug in the pre-fix source.
   - First runs found 3 / 18 / 5 real sites in the tree: 3 byte-count bugs (vdm.rs:540,
     move.rs:315, shell32 `wildcard_to_file`), 18 byte-array casts, and 5 dropped guards
     (ole32 ×3, mlang, fastfat). One more finding, msvcrt `_wfopen_s`, was a scanner miss
     of a cast-then-compare test, now recognised.
   - Riding along: an umpnpmgr UUID formatter that printed bytes 0..8 twice, and mlang's
     dropped `if (!old_font) return E_FAIL`.
   - All fixed. The 6 reviewed-intentional sites carry `nolint` with their reason.
   - The "store only at the `out:` label" half of (c) is DONE too, as
     `scan_store_on_failure` (0 in the tree, re-fires on compress). Its false positives
     turned up two real bugs of other classes, both fixed: kernel32
     `GetConsoleInputExeNameW` returned 0 on success, so the A export never filled its
     buffer; ntoskrnl `MiMapViewOfDataSection` had dropped the view-size range checks and
     aligned the offset after sizing from it, and ARM3's `RtlLongLongSub` could not fail.
2. ~~`scan_bool_width` triage~~ DONE 2026-09-26, and now GATED (empty baseline). The 202
   findings were 25 Rust DEFINITIONS returning u8/BOOLEAN where C says BOOL (the decls were
   right). A new definition-vs-C-twin mode found 31 more that no Rust decl pointed at —
   exports only C calls. All 56 widened to BOOL (61 bodies: win32k's REGION_* and
   GreSetBrushOrg have per-arch cfg twins, which the scanner now also compares);
   userenv's local decls narrowed `OpenEventW`/`CreateMutexW`'s BOOL params to u8 too.
3. ~~`scan_sibling_drift` / `scan_arch_cfg` pass~~ DONE 2026-09-26.
   - sibling_drift: still the same 65 candidates hand-read on 09-20 (`WSPSelect` stays
     listed after its fix, by design). The 19 in files changed since were re-read: no bug.
   - arch_cfg: 2,825 sites vs 2,453 at the July audit; path-free diff against that tree
     (`git archive 2607142dce2`) left 507 new, of which the 133 in the risky shapes
     (single-64-bit-arch gates, `not(aarch64)`, smp-per-arch) and the 27 that exclude only
     arm64 were read. Three bugs:
     `ex/init.rs` SharedUserData Reserved1/3 (amd64 stored truncated 64-bit constants, 0
     for the WOW64 system range start; elsewhere Reserved1 got SystemRangeStart, not
     HighestUserAddress); user32 `GetClassLongA/W` `_WIN64` gated amd64-only (new gated
     class — now the general `scan_cfg_vs_c`, see below); and a fourth, stale copy of arm64 SMP `SYNCH_LEVEL` = 2 in
     `ke-inlines` that the July-25 fix missed (dead under smp today, now 12).
   - Then mechanized: `scan_cfg_vs_c` (gated, empty baseline) evaluates every in-body arch
     cfg and every C `#if` in the twin (arch macros, `_WIN64`, `_MI_PAGING_LEVELS`) to arch
     sets and flags a Rust set that splits arches the C keeps together. Of 1,648 in-body
     arch cfgs: 438 agree with the C mechanically, 548 are ABI/layout spellings or
     per-arch file twins, 77 mix in non-arch features, and ~650 have no C arch `#if` to
     compare against — the Rust-only cfgs, still a reading job. First run flagged 54; the
     rule refinements (arm64-unaware C, paging levels, file twins, bindgen layout) left 15,
     all Rust-only diagnostics / bring-up allowances, now `nolint`ed with reasons. Only
     real hit: GetClassLongA/W, already fixed. Supersedes the one-day `scan_win64_cfg`.
   - The ~650 Rust-only in-body cfgs the tool cannot decide (`--worklist`) went to three
     read-only Sonnet reviewers (664 sites after removing the 37 July had cleared); every
     claimed bug was re-verified against the C before any edit. 596 LEGIT. Fixed:
     win32k `TEXT_NextLineW` measured no text on ANY arch (four stacked cfgs AND to
     false) — which led to 8 more dead stacked-cfg items (orphans of deleted fastcall
     twins), now a second gated check in `scan_cfg_vs_c`; smlib `SmConnectToSm` (an
     `NTDDI_VERSION < VISTA` test mistranslated as pointer width); `PsLocateSystemDll`
     (arm64 skipped four bugchecks the C makes on every arch); `KeSetSystemAffinityThread`
     (`CONFIG_SMP` translated as `not(x86)`); two `MiResolveTransitionFault` diagnostics
     widened. Rejected after checking: `MmRequestPageMemoryConsumer`'s amd64 yield is the
     deliberate 97d678e72ef boot-stall fix (now commented at the site).
   - Owed from that audit: `KeSetTimeIncrement`'s amd64-only SharedUserData zeroing (does
     arm64 carry the same dormant boot hang? instrument before changing); arm64
     shortcuts `MiGetPfnEntry` (skips the PFN-bitmap NULL check), generictable's
     arm64-only splay-walk loop guard, `MiBalancerThreadInner` (arm64 `break`s where x86
     bugchecks NO_PAGES_AVAILABLE); 29 win32k x86/not(x86) arms with identical calls
     (cosmetic). Tool gap: map C `CONFIG_SMP` to `feature = "smp"` so the thrdobj class
     is mechanical too. Reports: scratchpad `cfgaudit/shard_{A,B,C}.report.tsv` (not kept).
   - Correction (conformance lane caught it): two of the "revived" dead items were dead ON
     PURPOSE. i386 `RtlPrefetchMemoryNonTemporal` is owned by rtlk's prefetch_asm.rs (a
     `ret` that kiinit patches to NOP); the revived empty stub won the link under
     `--allow-multiple-definition` and i386 kmtest RtlMemoryKM bugchecked 0x1E, EIP=0
     (e50515abfab rejected). arm64 `RtlUshortByteSwap` duplicated the byteswap crate. Both
     deleted instead; dead-cfg output now says to look for another provider first.
   - DONE, tooling: `scan_duplicate_symbols` rebuilt on `tools/rust_link_model.py`. It is
     per binary, per arch and feature-resolved, and it sees `global_asm!` labels, so the
     prefetch shape is a positive control. The first honest run had 230 pairs; model fixes
     (build.rs cfgs, per-binary features, `if arch` link blocks, i386 decoration classes,
     `#[cfg(any())] // comment`) brought that to 21. All 21 were confirmed with `llvm-nm` in
     the built archives. Fixed:
     classpnp's four Ke/Io shims duplicated ntoskrnl-vista-rust, and its
     `KeSetCoalescableTimer` was a `0` stub. The kernel exported a CAS spin stub over
     rtl-sync's real SRW locks on amd64/arm64 (callers: `RtlAddFunctionTable` & co.).
     i386's local-only asm `KeInvalidateTlbEntry` shadowed the SMP-shootdown one by archive
     order alone. rtl-heapuser (user-mode PEB heap list) is now a `heaplist` feature the
     kernels leave off. rtlk's `KeGetPcr` and ntoskrnl's `RtlFillMemoryUlong` duplicates are
     gone. Deliberate, `nolint`ed with reasons: arbiter's amd64 `KeGetCurrentIrql` (same
     `mov cr8` body) and freeldr's six CRT overrides (as freeldr.c overrides libcntpr).
     Baseline empty.
   - DONE, the remaining arch-cfg sites: 576 unread candidates (scan_arch_cfg minus July's
     set minus last round's 664) went to three read-only Sonnet reviewers; every non-LEGIT
     claim was re-checked against the C. 557 LEGIT. Fixed: kdbg amd64 `bt` walked the i386
     EBP chain and never called its own RtlVirtualUnwind `GetNextFrame` (kdb_cli.c has a
     separate amd64 body); ob symlink `CreationTime` read the INTERRUPT clock on 64-bit;
     `SystemExceptionInformation.FloatingEmulationCount` was 0 on arm64 (C gates only
     32-bit ARM); six empty `#[cfg(x86)] {}` blocks in ExpInitializeExecutive phase 1.
     Deliberate, left: kernel32 WoW64 CSR leniency (already nolint'd), SharedUserData
     ImageNumber WoW64 range, kdbg absent on arm64.
   - ~~Owed: iomgr `IopInitializeSystemDrivers` arm64 shortcut~~ gone upstream of us:
     `4b80ba728a8` gave arm64 the livecd file set, so it loads the registry's list.
   - DONE 2026-10-04, the four arm64 shortcuts owed above:
     - `MiGetPfnEntry` ignored the PFN bitmap on arm64 because the bitmap was WRONG
       there: arm64's MiInitMachineDependent never did `*MxFreeDescriptor =
       MxOldFreeDescriptor` (i386 and amd64 do), so every page MxGetNextPage carved
       (page tables, initial nonpaged pool: PFN 0x5E486-0x5E982 on QEMU virt) was
       absent from MmPhysicalMemoryBlock. A `#[track_caller]` probe counted 2922
       bitmap-clear lookups per boot across pool/procsup/mdlsup/iosup; with the
       restore only iosup's MMIO/firmware lookups (GIC 0x8000, virtio 0xA000,
       0x7C3FF/0x7C7A0) still miss, which is the C's "this is I/O" answer. So the
       shortcut was also mapping device MMIO with RAM cache attributes and leaving
       MmUnmapIoSpace's PTEs unzeroed. Bitmap honoured on every arch now; procsup's
       arm64-only NULL guard went with it.
     - `MiBalancerThreadInner`: NO_PAGES_AVAILABLE on every arch (C and Rust). The
       arm64 `break` ("no pagefile") never fired in 530 fleet arm64 boots, and no
       arch has a pagefile on the livecd.
     - generictable: arm64's 100k-iteration splay-walk guard returned INSERT_AS_LEFT
       (silently wrong on a deep tree) and its `dsb sy; isb` "TCG workaround" had no
       C counterpart. Both removed.
     - `KeSetTimeIncrement`: probed, NO change. arm64's InterruptTime / SharedUserData
       TickCount / KeTickCount are 0 at that point (3 boots), so it lacks amd64's
       stale-base hang. (Both loaders zero the page, so who dirties it on amd64 is
       still unexplained.)
   - DONE 2026-10-04: ex-rust `pool.rs` (and the dead pool.c) arm64 eager paged-pool
     commit and "clear residual allocation bits" blocks removed. Paged pool is
     demand-zero on every arch; a probe saw no residual Start/End/Verifier bits in
     3 arm64 boots once the free-descriptor restore landed (8f82e3e57ace).
   - DONE 2026-10-04: 35 identical `cfg(P)` / `cfg(not(P))` twins merged (28 win32k).
   - ~~Owed: `scan_duplicate_symbols` for C/asm objects~~ superseded by link-guard
     (5cabdbde74a, another session): `tools/link_guard.py` fronts ld.lld and FAILS a
     link on a non-runtime duplicate, CMake and cargo alike. It fixed every finding
     my parallel post-link scanner had (the unchecked Rust `Probe*` helpers,
     i386 `RtlFillMemoryUlong`, mlang, winsrv, crt-dllmain), so the scanner was
     dropped unlanded rather than kept as a second, weaker check.
   - DONE, tooling: scan_cfg_vs_c now has a UP/SMP axis (C `CONFIG_SMP` = Rust
     `feature = "smp"`). First find: KeBugCheckWithTf's CPU freeze was gated on x86/x86_64
     (C: `#ifdef CONFIG_SMP`) — ran in UP kernels, never on arm64 SMP. Now
     `feature = "smp"`; arm64's KxFreezeExecution is still an empty stub (owed).

**2026-10-05: defect 2 (permuted constants) has a placement check.** The fact seal
verifies a closed SET, so `a = 10; b = 20;` returned as `a = 20; b = 10;` passed.
`rustconv/placement_audit.py` gives every constant occurrence a slot (callee + argument
index, assignment target, comparison/bitwise operand, `return` keyed by its `if`, `case`
keyed by its arm) and reports only a CYCLE of constants each sitting in a slot where the
C never puts it. `translate` rejects such a body (last attempt: accepted and listed under
UNVERIFIED CONSTANTS), and `scan_constant_placement` gates the tree (empty baseline).
Measured, not assumed: 0 findings over 73,524 shipped functions with a C twin (the false-
positive rate a reject costs), and 38.8% of 1,500 seeded swaps of real constants caught
(it was 4.9% with statement-word contexts, which is why slots replaced them). Known
residue: two constants that share one slot in different branches, and slots a translation
renamed beyond case/underscore. Next, in the owner's order: measure per-module agent time
from git history, build `rustconv port`, then Setup and the driver fleet ($10 DeepSeek).

**2026-10-05 overnight: `rustconv port`, first module through it (setuplib).** `port
derive | island | scaffold | translate | integrate | resolve | check | status` drives one
plain-C module, recording each stage's time in `~/vibeos-rust-staging/port/<stem>/`.
setuplib (base/setup/lib, 23 TUs, 21K lines) is the test module, kept LOCAL (crate +
workspace member + gen_driver_types arm) until green -- 12 of 23 TUs translated, $2.42 of
the $10 spent. Every error-count drop came from a tool fix, not a hand edit: 60 -> 19 per
arch over the first 6 TUs. What the module exposed, each fixed where it lives:
- profile_derive: sibling static target's TUs reported DEAD ("do not pay"); relative
  include dirs resolved against the repo root; a static lib's mode/crate name not
  inherited from its one consumer; scaffold prelude lacked NT_SUCCESS!/CONTAINING_RECORD!
  and win32macros (by name -- a glob made HANDLE/WCHAR ambiguous).
- translate: `--target name:path` for modules outside dll/ and sdk/lib; `#define NDEBUG`
  preambles hard-failed after all paid functions; C integer suffixes (`8192ULL`) and C
  octal restored verbatim by the fact seal; `unsafe extern` blocks mis-handled by the
  stitcher and crate_integrate (bare/doubled `unsafe`); a data-only TU skipped; an
  `#ifndef NDEBUG` body demanded a c2rust anchor; parallel rejects never retried.
- crate-repair: `c_integer_suffix`, `null_fn_pointer` (`null_mut()` into `Option<fn>`).
- `port resolve`: unresolved names filled from TREE CONSENSUS (consts agree by value,
  extern fns by ABI class, never types) -- `_wcsicmp` has 16 hand declarations in the tree.
- Lexer/parse errors hide every name-resolution error in the crate; early counts were
  falsely low. Treat a parse error as "count unknown".

**Thinking OFF vs ON (DeepSeek v4-pro), indicative, not controlled (different TUs):**
~300 vs ~13,900 output tokens per call on small functions, i.e. ~1/40th the cost; the
cheap bodies carried C `goto`/labels over literally in 2 of 6 TUs. Now a deterministic
acceptance check (c_body_checks) rejects those, banked bodies are re-audited on replay,
and `port translate --escalate` takes the cheap pass then re-buys only rejects with
thinking on (mui/osdetect: 3 bodies, $0.35). Next measurement owed: errors per function
after the full deterministic pipeline, escalate vs always-on, on the remaining 11 TUs.

**Thinking OFF vs ON, MEASURED (2026-10-05 day, per-call `meta.json` in `.responses/`).** The
~1/40 above was output tokens on small functions; input dominates the bill. setuplib's last 11
TUs (221 calls) with thinking off: 5,524 in / 689 out per call, **$0.010/call**. Overnight
thinking-on calls (71): 4,696 in / 7,041 out, **$0.034/call**. The 6 bodies the escalation pass
re-bought with thinking: 26,407 out, $0.115/call. Cheap-then-escalate came to ~$0.013 per
function, ~2.7x cheaper than always-on. The cost is not the rejects but the TU each one voids:
4 of 11 TUs assembled NOTHING after the cheap pass because one function stayed rejected.
Quality (errors/function after the deterministic pipeline) is the comparison still owed.
**CORRECTION (same day): every dollar figure above is a CEILING, about 2x the bill.** rustconv
priced all input at DeepSeek's PEAK cache-MISS rate; the dashboard billed $3.73 for
2026-10-05 (EDT) where rustconv summed $7.81. Two discounts were invisible to it: the
re-sent file context is mostly a cache HIT ($0.044/M vs $1.32/M), and 16:00-21:00 UTC is
off-peak (half price; peak is 01-04 and 06-10 UTC on weekdays). The DeepSeek path now
records `prompt_cache_hit_tokens` and `config.cost_usd` prices hit/miss/output by UTC band;
the budget guard alone keeps the ceiling. The off-vs-on RATIO likely understates the
saving: once input is cheap, output dominates, and thinking-on is the output-heavy mode.
Re-measure it from new runs, which now carry the cache split.

**What the second setuplib round fixed (2026-10-05 day).** c2rust: attached `-isystem/path`
was dropped, so every arm64 c2rust run lost the CRT include dir under `-nostdinc` and silently
anchored from amd64; `--preserve-unused-functions` (liveness is per arch); a body only another
arch compiles is anchored from it, one no arch compiles is dropped from the bill; file-scope
`L"…"` temporaries hoisted to named statics (mui's 22 dangling-pointer errors). Scanner:
**tree-sitter ended 174 of the tree's 827 PSEH functions at the `_SEH2_TRY` block**, sending
the FINALLY/EXCEPT tail to the model as stray "preamble"; the scanner now parses a
same-length SEH-masked copy (174 -> 8). Shipped twins of those 174 were checked for the
lost tail's calls: most survived (c2rust anchor or recall), EXCEPT-only losses are inert
under dummy PSEH, and the residue is a review queue in
`~/vibeos-rust-staging/port/seh-truncation-suspects.json` (owed). Also owed: a `{` opened
inside `#if` and closed after `#endif` (virtual.c MiDeletePte, rxce RxRemoveNameNetFcb)
still defeats the scanner either way. `port`: enum aliases and the win32macros list in
`resolve`, a `macros` stage, `check` warns when a failed glob import hides resolution
errors, per-pass logs with token totals, one cap across both escalate passes (the cap stops
NEW TUs; one in flight can overshoot -- $3.18 on a $3 cap). crate-repair's width rule now
reads ntdll-sys signatures through the island's public glob (23 -> 3 `callee_not_local`).

**2026-10-05, owner's direction for the next round.** Order: correctness (done above),
measurement, `rustconv port`, then ReactOS-native Setup and the driver-fleet residue
before any Wine module. On those, TOOLING BEATS VELOCITY: each translation is a test of
the pipeline for the Wine climb, so a module is worth porting when it exercises or proves
a tool change. Budget: $10 of DeepSeek before the owner tops up.

**Where agent time goes (measured 2026-10-05, $0).** Tool calls in the three translation
lanes' session transcripts, each charged until the next event (gaps capped at 15 min),
~280 active hours: smoke/gate/land 18-28%, check/tests 16-20%, build 8-12%, reading 17-24%,
model text 12-18% -- and the paid translate calls 1-6%. Verification and integration, not
translation, is the cost; `rustconv port` aims there. A desk-sized module (19 TUs) went
translate -> lint fixes -> island allowlist -> hand-written prelude -> cargo grind on 3
arches -> CMake flip (~40 lines of per-module cargo plumbing) in ~6 hours.

**profile_derive fixes found by the first `port` probe (setuplib).** (1) With
`--target setuplib`, the 23 TUs its STATIC sibling `setuplib_static` compiles were reported
DEAD_SOURCE, "do not pay to translate them" -- live code. They are now SIBLING_TARGET,
naming the `--target` to pass. (2) A static library with no set_module_type() inherits its
consumers' mode when they agree (MODULE_TYPE_INHERITED) instead of demanding
`--usermode`.

## TASK 0, AND DO NOT SKIP IT: measure where the money and the time actually go

Every number below is an anecdote from a lane that happened to notice something. Nobody has
ever measured the pipeline as a whole, and that is now possible: **`meta.json` in each run
archive carries `cost_usd` per call** (found by the shell32 lane on 2026-09-19 while pricing
a re-buy question — it converted a three-round argument about counts into a one-line answer).

So the first deliverable is a ledger across the whole `.responses/` bank, fleet-wide, and it
should answer:

- Cost per function by module, by model, by seal-flag namespace.
- What fraction of calls are **retries**, and what fraction of retries ever change the verdict.
- What fraction of functions are lowered deterministically for $0, and how that varies by
  module shape. (AGENTS.md says ~9% repo-wide, 41% on stub-heavy modules, ~0% on real driver
  code — **verify that; it is the kind of remembered number that rots.**)
- Wall clock per stage: how much is API latency vs `profile_derive` vs `crate-repair` vs
  cargo check.

**Optimise nothing before this exists.** The whole reason this lane is worth running is that
the fleet has strong opinions about rustconv's costs and approximately no measurements, and
that is exactly the shape that produced `0 → 327 → 60 → 65` on a different question last week.

Recent landings to calibrate against (shell32 lane, all on master):
`75bd42035f4` recyclebin — 6 TUs at **$0** · `633d827cd39` CFolder+CFolderItems 62 fns **$0.35**
· `98559324e0f` CRegFolder **$0.73** · `1d73029720c` CExtractIcon **$0.12**. The pipeline is
already cheap on some shapes. Find out which, and why.

---

## The four known defects, with provenance

I did not find most of these; the lanes did. Provenance is marked because you should
re-derive before building on any of them — every one is a claim, not a measurement you made.

**1. The resume cache is keyed by SEAL-FLAG NAMESPACE, so turning a flag on later re-buys the
whole file.** *(msvcrt lane, 2026-09-19, and it is why AGENTS.md says "pass them from the
START".)* An earlier translation bought under different flags reports "0 banked, N to buy" and
is indistinguishable from virgin work — the old namespace survives untouched, it is just not
the one you are now asking for. **This is the highest-leverage item on the list**, because it
converts a policy rule that agents must remember into money they silently spend. If a body's C
text is unchanged, a flag that only tightens *auditing* should be able to replay it.

**2. Sealing is defeated by RECALL, and the guard only fires when NO token survived.**
*(msvcrt lane; AGENTS.md records both cases.)* `_tzset` came back with all 35 constants
PERMUTED into the wrong slots and the seal reported success, because its invariant is a closed
SET and a permutation satisfies it. Worse, `MSVCRT_exp` shipped `math_error(0, …)` where the C
says `math_error(_DOMAIN, …)` — kept some tokens, permuted the rest, **never flagged**. This is
the pipeline's largest correctness hole: it ships silently-wrong bodies that compile and link.
A positional check (token i lands in slot i) rather than a set check is the obvious direction.

**3. A wrong CHECKER bills on every retry and can never pass.** *(CDefView: six workers
rejected across three paid runs by an arity check that miscounted a C++ receiver; fixing the
checker recovered five at $0. va_arg: two rejects on an alias the macro scan could not see —
I fixed that one on 2026-09-19, `4c611bdf611`.)* Two instances in one family is a class. **The
systematic version of this task is a sweep: for each deterministic audit, can it be wrong in
the direction where the MODEL was right?** Each one that can should say so in its own reject
message, because the tell — an identical reject across independent samplings — is currently
something the agent has to notice rather than something the tool reports.

**4. `--retry-rejects` re-buys a verdict that cannot change.** A deterministic reject is
deterministic; retrying a body the checker will reject again pays full price for the same
answer. The harness already holds both attempts: **diff the signature, and an identical one
means deterministic, not flaky.** (Same shape as the `CONFORMANCE_FLAKE` misclassification
that blocked the merge queue for 75 minutes — the label is the expensive part, not the retry
count.)

---

## Where the speed probably is — hypotheses, not findings

Ordered by my guess at leverage. **Task 0 should reorder this list**, and if it does, say so.

- **Deterministic lowering is the only free win.** Every function `trivial_c.py` handles is a
  function nobody pays for. What is the actual ceiling, and what shapes are one rule away from
  qualifying?
- **Parallelism.** How much of a module's wall clock is serialized on the API, and does the
  worklist exploit independence between functions as well as it could?
- **Prompt/context size.** AGENTS.md: `translate` re-sends context per function, which is why
  the real bill is 2–5× the `estimate` floor. Cached system blocks exist; how much of the
  per-function payload is actually re-sent, and how much could be shared?
- **`crate-repair` before payment.** It already repairs the whole-crate `cargo check`
  deterministically. What does it still miss that a human then pays the model to fix?

---

## Rules with teeth here — you are working on the thing that spends money

- **Never re-translate a file that already has output** to test a change. Use `--dry-run`,
  `--prompt`, and the banked `.responses/` bodies. A benchmark that re-buys is a benchmark
  that costs more than it saves.
- **Never delete a `.responses/` dir**, and never delete a translated `.rs`. Removing paid
  artifact needs the owner directly — a relay is not approval.
- **When a deterministic audit rejects a body, suspect the AUDIT first.** That is the whole of
  defect 3 above, and it is in AGENTS.md because it has been paid for twice.
- **Never Ctrl-C a `translate`/`submit` mid-call** — killing at function 35/40 re-pays all 35.
- Changes here affect every lane's spend. `check-tooling` runs rustconv's 112 test files;
  keep them green and add to them.
- **`verify_signatures` will report `SCANNER_ERROR` in this fresh worktree.** Correct, not
  broken: it needs generated headers from *this* worktree and refuses to borrow a sibling's.
  Fix with `./vibeos-cli build --arch i386`. The `land` preflight warns rather than blocks.
- A docs-only batch now skips the gate entirely, so write-ups land in seconds.

## Open questions for the owner

1. **Is there a budget for measurement runs?** Task 0 should be answerable from banked
   artifacts at $0, but a controlled A/B of a prompt change is not.
2. **Which of the four defects first?** My order is 1, 2, 3, 4 — cache key first because it is
   pure money, recall second because it is the only one that ships wrong code. Defect 2 may
   well deserve to be first on correctness grounds alone.
3. **Does this lane get to change the default flags?** Several fixes here would make
   `--seal-facts --seal-calls --seal-wide` unnecessary to pass explicitly, which is a
   behaviour change every other lane inherits.
