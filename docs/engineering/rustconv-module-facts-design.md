# rustconv redesign step 1: one owner for a module's build facts

Status (2026-12-20): built and partly adopted. `tools/codegen module-facts` is on master (`53091f02a90`, `8b7da71fc10`,
`8d041f774cb`). Callers moved to it: `cpp_com` (`8c94859949b`), the synthesized compile command (`b87111bf96b`),
`hybrid_closure` (`8d041f774cb`). Owner: none. **Next:** the rest of "Migration order": step 1's `stage_flip`, which is held
until the translation lanes quiet, then steps 3 and 4. **Done when** no Python re-deriver is left.
Designed 2026-12-05. Evidence: `active-lanes/rustconv-fix-root-causes.md` (at least 66 of
176 rustconv defects since 2026-11-01 are one fact computed in two places that disagreed; the
largest group, 14 commits, is a module's sources, target and flip state).

## The problem, measured

About 30 functions in `tools/rustconv/rustconv/` each re-derive some of these facts about a C
module, from different inputs:

| fact | re-derivers | inputs that disagree |
|---|---|---|
| (a) source list | 7 | regex CMake parse (`profile_derive`), compile-db `-o` paths, a tree-wide link closure (`c_defs`), flip comments or git history (`c_oracle`), `rglob` |
| (b) target and directory | 4 | `TARGETS` table, a directory search, path substrings (`detect_target`), an ownership walk (`derive_source`) |
| (c) flipped or not | 8+ | `"# replaced by Rust ("` substring (`port.derive`), `_FLIPPED` (accepts the em-dash spelling `assembler` writes), "any uncommented line ends in the basename" (`hybrid_closure`), on-disk minus compiled (`body_audit`), has a db entry (`macro_authority`), the census file, `cohab-registry.json` |
| (d) output / -sys crate | 6 / 5 | `<stem>-rust`, the `TARGETS` table, CMake + `build.rs` (`export_audit`), "directory exists" (`resolve_sys_crate`), Cargo.toml deps (`_derive_sys_substrate`), hard-coded by mode in 4 places |
| (e) per-TU flags | 9 | three different CMake-text `-D` regexes, two compile-db fallback chains of different lengths, a hard-coded NTDDI table that disagrees with `version_macros` for 0x502 |
| unicode | 4 | `set_module_type`, nearest-ancestor `set_module_type` or `build.rs`, the amd64 db on every TU, per-TU argv |

Confirmed live disagreements:

- `port derive` picks the -sys crate by directory existence (`resolve_sys_crate`). The
  `translate` it then runs picks it from Cargo.toml (`_resolve_sys_name`), because
  `_target_args` passes `--output-crate` but no `--sys-crate`. **Replayed at $0 on all 339
  modules in `~/vibeos-rust-staging/port/*/state.json`:**
  - 336 agree.
  - jscript: translate refuses loudly (`jscript-rust` declares no -sys).
  - videoprt: port refuses loudly (a kernel module with no `TARGETS` entry).
  - **hid disagrees silently.** derive audits against `hid-sys`, the HID *parser* DDK island,
    which matches only by NAME, while `hid-rust` translates against `ntdll-sys`. hid recorded 0
    switch facts, so this time nothing was mis-audited. The rule is still wrong: "a crate named
    `<module>-sys` exists" is not "the translation imports it".
- `__main__._module_pinned_macros` filters on `name != args.target`. **Observed** on
  `dll/win32/msvcrt/console.c`, with the compile-db half stubbed out to isolate the CMake half:
  - `--target` unset: `{_WIN32_WINNT: 0x601, WINVER: 0x601, _MSVCR_VER: 0}`.
  - `msvcrt_static`: the same.
  - `msvcrt` (the cargo module) and `msvcrt:dll/win32/msvcrt` (port's form): `{}`.

  Any `--target` that is not the exact CMake target compiling the TU loses the CMake half. The
  failure is permissive: bodies the pins would prove dead stay billed, and nothing is dropped.
  It only bites when there is no configured compile db to fall back on.
- No Python reader refuses a stale configure. The native `cells/mod.rs::compile_db` does
  (`vibeos_build::ninja::require_configured`).

## The acceptance case: `stage_flip`, four lanes, one day

Each lane encoded its own definition of "flip state", and each was right about the case in
front of it:

1. `79b4694d2e2` (wined3d): the CMake links the target through `add_cargo_module`, so it is a
   converted cell; refuse the flip.
2. `34ceae78c45` (usp10): a cell whose `<t>_shims` still compiles a translated TU on a live line
   still has flip work; the refusal must not fire.
3. `26d04a04238` + `fd4cb6b1bc9` (quartz): the CMake half flipped but `build.rs` links no body
   crate, so it is an INTERRUPTED flip and must be resumable.
4. `87f34baec52` (wbemprox): a shims list ending in a generated source
   (`${CMAKE_CURRENT_BINARY_DIR}/…`) is not empty. This was a second shims parser, and it
   disagreed with (3)'s.

The merge (`21ca5f0db86`, batch 276) keeps all four beliefs, but there are still three facts
computed separately, and no single place says "this target's flip state is X". The hole the
integrator found comes from exactly that: a re-port under ANOTHER crate name reads as
interrupted, because (1) and (3) share no notion of "which crate is this cell's body".

## Design

One native command answers every question in the table above. Python only queries it.

```
tools/codegen module-facts --target <cmake target> [--arch a] [--json]
tools/codegen module-facts --tu <path.c>               # who owns this TU
```

It lives in `tools/vibeos-codegen`, next to what already owns the hard parts natively:

- the CMake statement parser with `if()` branches and arch gates (`cells/graph.rs`);
- the cell writer, which knows `c_shims`, generated sources and `BODY_CRATE` (`cells/rewrite.rs`);
- the cohab registry (`cohab_registry.rs`);
- the compile-db reader that refuses a stale configure (`cells/mod.rs::compile_db`).

The command is a read-only query, so this is a library function plus a CLI, and the
generator/lint split is unaffected.

### The answer

```json
{
  "target": "quartz", "dir": "dll/directx/wine/quartz", "kind": "user-dll",
  "unicode": false,
  "sources": {"live": [...], "translated_kept": [...], "generated": [...]},
  "flip": {"state": "cell", "body_crate": "quartz-rust",
           "cmake_cargo": true, "build_rs_body": "quartz-rust",
           "live_translated_tus": []},
  "crates": {"output": "quartz-rust", "sys": "ntdll-sys", "sys_from": "Cargo.toml"},
  "tus": {"dll/directx/wine/quartz/filter.c": {"argv_from": "compile_commands.json", "defines": {...}}},
  "configure": {"arch": "amd64", "fresh": true}
}
```

### Flip state is one enum, computed from all three inputs together

| `state` | CMake says cargo | `build.rs` links a body | live translated TU in shims | meaning |
|---|---|---|---|---|
| `c` | no | n/a | n/a | not started |
| `partial` | no | n/a | some TUs commented "replaced by Rust" | per-TU cohab |
| `cell` | yes | yes, the requested crate | none | done: refuse a re-flip (case 1) |
| `cell_live_tus` | yes | yes | yes | flip work remains (case 2) |
| `interrupted` | yes | none | any | resumable (case 3) |
| `reported_elsewhere` | yes | yes, a DIFFERENT crate | any | not interrupted: a re-port, so ask (the wined3d hole) |

There is one shims-list parser, the native cell writer's. That writer generates the shims list,
so it is the one that already handles generated sources (case 4). Both comment spellings
(`# x.c  # replaced by Rust (…)` and `# x.c — replaced by Rust (…)`) are recognised in one place.

### The rules that make it an owner, not a ninth opinion

- **Refuse, don't guess.** A fact the inputs cannot settle comes back as
  `{"unknown": "<why>"}`: a stale configure, two candidate targets, a sys crate Cargo.toml
  doesn't name. The caller fails loud. This follows `_derive_sys_substrate`, today's most
  rigorous re-deriver, which proves the answer or refuses.
- **Every fact names its input** (`sys_from`, `argv_from`), so a disagreement is checkable
  against the source.
- **Python callers are deleted, not wrapped.** Each migration step replaces a re-deriver with a
  query and removes the re-deriver in the same change. A lint (`scan_module_fact_rederive`) then
  bans the retired patterns: `"replaced by Rust ("` substring tests, `add_cargo_module(` regexes
  and `-D` regexes over CMake text outside the oracle.

## Migration order

Two constraints set the order:
- Control-plane's ruling: four translation lanes edit and use `port.py`'s `stage_flip` hourly,
  so its migration waits until the translation push quiets, coordinated with the integrator.
- Until then, only migrate leaf callers no lane is touching (`git log --since=3.days` on each
  file first). The native answer is also offered as an opt-in READ:
  `module-facts --check` reports where a Python re-deriver disagrees with it, without
  changing the lanes' code.

0. **-sys crate (d-sys), first.** It is the dangerous disagreement: an unresolved substrate
   makes the model invent a forward declaration that compiles, links and is silently wrong.
   There is one rule, Cargo.toml (`_derive_sys_substrate`). `resolve_sys_crate` and the
   hard-coded mode defaults query it. Acceptance: the 339-module replay above, re-run, with
   hid resolving to `ntdll-sys` and nothing else moving.
1. **Flip state (c) and body crate (d-output)**, held for `stage_flip`, as above. Port `stage_flip`'s decision, `port.derive`'s
   flipped test, `hybrid_closure.is_live_in_cmake`, `body_audit.module_inputs`' flip half and
   `c_oracle._FLIPPED`. Acceptance: fixture trees for cases 1-4 and the re-port-under-another-crate
   case, each giving the enum value in the table, plus the current tree's `cohab-registry.json`
   agreeing with it on every entry.
   - `hybrid_closure.is_live_in_cmake` is MIGRATED (a leaf: no commit to it in three days):
     it asks `module-facts --tu <file> --live`. The nearest CMakeLists naming the file decides,
     with literal `include(x.cmake)` spliced in, `${VAR}` lists resolved recursively, and an
     unconditional `list(REMOVE_ITEM VAR …)` subtracted. Measured on 2026-12-06 over the 2909
     source files under the 340 port dirs, against the union of the amd64, i386 and arm64
     compile dbs: the old basename reader disagreed on 639 (456 one-line `add_library` sources
     read as flipped, 132 crt sources in included .cmake, and 53 crt files a REMOVE_ITEM
     flipped read as live); the native answer disagrees on 7, none of them errors of the
     module's own list:
     - 4 are compiled by a target in ANOTHER directory (`kmtest_printf` builds crt's
       `strnlen.c`/`wcsnlen.c`/`streamout.c`, `vcstartup` builds `startup/gccmain.c`,
       `xinput1_4_shims` builds `../xinput1_3/main.c`). `--live` answers for the owning
       module; "does anything compile it" is a separate fact, not yet asked for.
     - `dbghelp/compat.c` is in the `if(NOT CMAKE_CROSSCOMPILING)` host build, which no
       target db contains: live is right.
     - `crt/except/amd64/ehandler.c` read live but is dead: appended under
       `elseif(ARCH STREQUAL "amd64")`, spliced into `LIBCNTPR_SOURCE`, removed under
       `if(ARCH STREQUAL "amd64")`. FIXED: each list part carries its branch conditions down
       the `${...}` chain, and a gated removal drops an item whose conditions include all of
       the removal's (conditions compare by normalized text; an else() is its own atom).
       Appends still count on every branch, so "live" stays "live on some configuration",
       and the rule can err only toward live.
     Widened on 2026-12-06 to all 10932 tracked C/C++ files, against shipping (non-oracle)
     compiles in the three dbs, two more findings, all fixed but one:
     - FIXED: 29 compiled files read dead because tokens were compared literally.
       `d3dx9.cmake` lists `${CMAKE_CURRENT_SOURCE_DIR}/../d3dx9_36/animation.c` (20 files,
       plus d3dcompiler_43/d3dx11_43's). Tokens now resolve against the directory with
       `.`/`..` collapsed lexically (`names_tu`, shared by `--live` and the flip facts).
     - OWED: the 10 `d3dx10_<v>/d3dx10_<v>_main.c` read dead. `d3dx10_forwarders.cmake`
       names them as `${REACTOS_SOURCE_DIR}/dll/directx/wine/${_target}/${_target}_main.c`,
       with `_target` set from the function's `VERSION` parameter, so resolving them means
       instantiating a function body per call site (`add_d3dx10_forwarder(33)`). This is
       the dangerous direction (dead but compiled), but the forwarders are one-file shims
       with nothing to translate.
     - Compiled by another directory's target, as above: also `advapi32/reg/reg.c`
       (`advapi32_vista_shims`), `sdk/lib/mbedtls_reactos/*.c` (`vendor/mbedtls`),
       `cnt-rust/src/cabi/scanf_trampoline.c` (`libcntpr`), and the vendored trees
       (`vendor/glu`, `vendor/acpica`, `vendor/dosfstools`).
     Recompiling regexes per `args()` call in `cells/graph.rs` made one crt lookup take 18 s
     in the debug build `tools/codegen` runs; `re()` now caches (0.34 s), and the 2917-file
     replay runs in 8 s.
3. **Per-TU flags (e) and unicode.** `macro_authority.compile_argv` becomes a thin query. The
   fallback chain is one chain (own, then includer, then sibling, then kernel, then cargo-user),
   and the stale-configure refusal applies everywhere. NTDDI is taken from the real compile
   command, not a table.

   **Unicode: the native answer exists, no caller moved yet (2026-12-05).** `module-facts`
   now carries `"unicode": {"value", "from"}`, voted from the amd64 compile db (the module's
   TUs or its `<t>_c` oracle), `c_oracle.cmake`, THIS target's `set_module_type` (never a
   sibling's), UNICODE definitions, and the CMakeLists just before the commit that made it a
   cell. Disagreeing votes are `unknown`, naming each. Replayed on the 340 port modules: 200
   UNICODE, 122 ANSI, 15 refused (sources disagree or none speak), 3 with no TUs. The four old
   readers were wrong against it: `profile_derive`'s CMake parse on 159, `port._module_is_unicode`
   on 127 (a flipped TU has no compile command), and `cpp_com.module_is_unicode` on 14
   (certutil, schtasks, sdbinst, setup16, testgui, wing32, extrac32, lodctr, mmdrv, mofcomp,
   ncpa, sndblst, spoolss, winspool). The 14 are UNICODE cells whose `build.rs` carries no
   UNICODE define, which cpp_com reads as ANSI, so a C++ re-port there would bind the A half
   of the SDK's type names. `module_facts_check` reports all three as comparison (4). `--tu
   <file>` answers the owning target (exactly one, or a refusal naming the candidates); it
   refuses ntoskrnl's TUs, whose lists live in `ntoskrnl.cmake`, not a CMakeLists.

   Was any of cpp_com's 14 wrong answers shipped? No (2026-12-05 sweep, $0). Its only consumer
   is `analyze_class`; 13 of the 14 are plain C, and certutil, the one C++ module, has no
   classes. In all 14 no Rust call spells an A form where the C calls the generic (W) name
   (15 generic calls, 13 spelled W, 0 A), and no narrow literal reaches a W call on its line.
   That is a NAME check: a narrow buffer reaching a W API through a variable is a dataflow
   question it cannot see. `cpp_com.module_is_unicode` is now a query of `module-facts --tu`
   (first caller migrated), which also fixed `--tu` missing shell32's CDefView.cpp: a
   `replaced by Rust (` comment whose `)` wrapped onto the next line swallowed that line.

   **Second caller: the synthesized compile command (2026-12-06).** For a fully cargo-linked
   Win32 module, `macro_authority._derived_cargo_user_entry` builds the argv the c2rust anchor
   and the macro seal use from `profile_derive`'s CMake parse, which cannot see UNICODE once
   `set_module_type` is gone: 90 UNICODE cells were synthesized ANSI. No paid run reached it:
   the 13 non-merge commits since the path landed (11374ae095b, 2026-11-28) that touch the 90 crates are
   hand fixes of 2-34 lines plus one mechanical islands normalization (81c0eca2526, msconfig,
   858 lines); none is a translation. Re-run it with the command below. The 90 are the port
   modules whose first TU reaches `_derived_cargo_user_entry` on amd64 (no own or sibling
   compile command) and whose native `unicode` is true. It now
   takes UNICODE from `rustconv/facts.py` (the one Python door to `module-facts`) and refuses
   when that is unsettled. Replay: 126 synthesized argvs, all matching the native answer.
   `--tu` gained a history fallback for this: a cell that names its TUs only in prose
   comments is owned by the target that last compiled the file (git, newest first, 60
   revisions), if that target is a cell of the same CMakeLists now. Still open, step 4: 41
   modules whose derived argv fails in `profile_derive` (unresolvable unconditional includes).

   ```sh
   # One crate per line: a wrap inside a name ("reactos-" / "rust") silently matches nothing.
   C="
   access-rust
   appwiz-rust
   audiosrv-rust
   avicap32-rust
   beepmidi-rust
   bootok-rust
   calc-rust
   cards-rust
   charmap-rust
   clb-rust
   clipbrd-rust
   conime-rust
   control-rust
   dcomlaunch-rust
   deskadp-rust
   deskmon-rust
   dllhost-rust
   doskey-rust
   eventvwr-rust
   extrac32-rust
   fmifs-rust
   fontview-rust
   gdi32_vista-rust
   hdwwiz-rust
   hotplug-rust
   iexplore-rust
   ifmon-rust
   imm32-rust
   indicdll-rust
   inetcpl-rust
   input-rust
   joy-rust
   kbswitch-rust
   lodctr-rust
   logon-rust
   logonui-rust
   main-rust
   mmc-rust
   mmdrv-rust
   mmsys-rust
   mofcomp-rust
   mplay32-rust
   msconfig-rust
   msports-rust
   mstsc-rust
   ncpa-rust
   netlogon-rust
   netplwiz-rust
   newdev-rust
   notepad-rust
   odbccp32i-rust
   openglcfg-rust
   osk-rust
   powercfg-rust
   progman-rust
   reactos-rust
   reg-rust
   regedit-rust
   regedt32-rust
   regsvr32-rust
   rpcss-rust
   rundll32-rust
   runonce-rust
   schedsvc-rust
   seclogon-rust
   serialui-rust
   servman-rust
   shsvcs-rust
   sndblst-rust
   sndvol32-rust
   srvsvc-rust
   storprop-rust
   taskmgr-rust
   telephon-rust
   text3d-rust
   umandlg-rust
   user32_vista-rust
   usrmgr-rust
   utilman-rust
   w32time-rust
   welcome-rust
   wined3dcfg-rust
   winmine-rust
   winver-rust
   wlnotify-rust
   wmic-rust
   wmisvc-rust
   write-rust
   wuauserv-rust
   wusa-rust
   "
   set -- $C; [ $# -eq 90 ] || echo "expected 90 crates, got $#"
   for c in $C; do [ -d sdk/lib/rust/$c/src ] || echo "missing: $c"; done
   git log --no-merges --since=2026-11-28 --stat origin/master -- \
       $(for c in $C; do echo sdk/lib/rust/$c/src; done)
   ```
4. **Source list and target (a)(b).** `profile_derive.parse_cmakelists` and `derive_source`
   become queries. `TARGETS` keeps only what CMake cannot say (kernel conventions), and
   `detect_target`'s path-substring chain goes.

Each step is its own tip, gated with the rustconv tests. Each also replays one already-paid
module end to end (`port` on a flipped module, `--dry-run`, $0) to show the query gives the same
answer the re-deriver gave everywhere they agreed, and a named, correct answer where they did not.

## Not in this step

- Type and constant ownership (12 commits) and body authority (10). These are the next two
  owners, in that order.
  Two invariants it must keep, from conformance's bb9357d5b2b (2026-12-06); a port of
  `prelude_resolve` or `port._clang_check_copied` that drops either reopens a shipped bug:
  - **Donors come only from committed text.** `git grep` reads the working tree, so a crate
    mid-port donated unreviewed edits (winhttp received jscript's in-flux `VT_UI1: i32`).
    `prelude_resolve.workspace_items` skips files that differ from HEAD.
  - **clang outranks consensus for a constant's value.** Each consensus-copied constant is
    re-resolved against the module's own TUs and dropped when the value disagrees (mod 2^64),
    or when the C names a type and the copy is a bare primitive of another width; enumerators
    keep the neighbour's spelling. First hit: uxtheme had comctl32's `TMT_LASTSTRING = 1404`
    (vssym32.h), but uxtheme compiles tmschema.h, where it is 1402.
- Liveness of `#if` arms (10 commits). That needs a preprocessor-backed evaluator, a separate
  design.
