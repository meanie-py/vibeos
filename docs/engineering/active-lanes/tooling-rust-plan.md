# Tooling rewrites — `lint-rs`

> **Status 2026-12-20:** active. The 2026-12-13 order (admission, prune, edge tickets) has landed:
> nested slot lending (`a0df17c40fd`), prune's cargo liveness (`d58c634a1e6`), edge tickets
> (`cb05ea02706`) and learned edge peaks (`4d540a2b744`). spec2def is Rust (`ea7a6c4ebc6`).
>
> **Owner:** `lint-rs`.
>
> **Next:** pefixup to Rust, step 2 of "Next lane: C-era build tools". Not started on master.
>
> **Done when:** no C-era program is needed inside a module's build (steps 1-5 of that section).

This is the lane’s current
work queue; the linked component documents retain implementation details.
The execution order below is proposed next work, not an instruction to launch it.

> **Revived 2026-12-03 (user).** The lint-rs lane is running again, with its own session, and
> owns this queue: rewriting the Python and other tooling in Rust. (Control-plane also handed it the
> `scan_self_recursive.txt` arch column, but that was already done: ca224a9dee4, 2026-11-29.)

## RESUME HERE (2026-12-13)

Landed 12-12/13 (lint-rs): artifact-watch-identity (360), findings-cache + lint-facts-store +
diag-fingerprint-guard (362). Landed: `lint-facts-clang` 442aa036c34 (clang
probes in the fleet-shared facts store, zstd entries).

Control-plane's order (2026-12-13): **admission → prune → edge tickets.**

1. **Admission.** Two lints reserved 23.8 GiB with 5.3 GiB resident; 24 jobs (2 GiB
   links/compiles) waited at 6/18 slots. The blocking term is `fits`'s
   `available - headroom - unconsumed`.
   - Measured 2026-12-13 (whole-tree lint, clang caches warm, under the broker): RSS climbs
     steadily from 2 to 6 GiB and stays near the top until the end. There is no early peak,
     so RSS-plus-remaining-peak and phase-aware reservations would reserve about the same.
     Learned reservations are about peak + 25% (11.9 G vs 5.9-8.0 G tree peaks), not wildly
     over. The real cost is queue time: whole-tree lints queued 2,212-4,744 s for 227-2,587 s
     of work, so shortening lints (the clang caches, 364) shrinks the queue directly. Re-measure
     `queue_ms` after 364 lands.
   - Fixed: a cargo under a lint ticket (check-tooling's `cargo test`s, check's linter
     bootstrap; this was the "msvcrt-homebrew cargo build under a lint ticket") took the
     6 GiB lint floor. Now it takes 2 GiB plus its learned peak, unless a compiler wrapper is
     set.
   - Next lever if the queue stays long: the lint's own 6-8 GiB peak.
2. **Prune** (`trim.rs` / `cli_prune.rs` are this lane's), delete-only, under the host lock.
   Landed (`d58c634a1e6`):
   - CARGO LIVENESS: whole cargo dirs (ad-hoc triple/`debug/` dirs, port staging `target-*`,
     and new: hand-run `tools/<tool>/target`) are idle once every `.cargo-lock` in them is
     free and nothing changed for 1h, instead of the 24h window an active lane never
     reaches. `apply` holds those locks while it empties the dir and keeps the lock files.
   - `prune --trim` (fleet-wide, no `--only`) also deletes `prune --runs`'s plan: same keep
     rules, same per-run delete. It had regrown to 38.5G (9,738 dirs).
   - Survey, iedlls `sdk/lib/rust/target` at 101G: 58G is three per-triple `debug/` check
     trees (~11G build-script `out/` + ~11G incremental each, one unit per crate, all live).
     The writers are debug `cargo check`s into the default target: `rustconv check`
     (checker.py), island_adopt, prelude_resolve, the fix_*.py scripts, hand-run cargo. NOT
     crate-repair, which checks `--release`. Superseded-unit pruning cannot reach live
     trees; liveness does.
   - **Ride the next fleet-wide invalidation:** `[profile.dev] incremental = false` in
     sdk/lib/rust/Cargo.toml would stop ~33G of incremental per such lane at the source.
     But the workspace manifest (artifact_inputs.rs:420) and the cargo config (:679) are
     artifact-key inputs, so the line rebuilds every cell fleet-wide. Land it with the Rust
     1.100 bump (rust-1.100-bump-plan.md), which invalidates everything anyway.
   - Surveyed 2026-12-13: the non-port stems of `~/vibeos-rust-staging` hold ~14G of cargo
     `target/`s (batch*-preview up to 2.9G, artifact-* harnesses), some inside evidence stores
     (`artifact-pilot/store/v1/quarantine/...`). Not planned: too mixed to reap by rule; ask
     their owners to delete them, or add per-stem rules if they grow.
3. **Edge tickets** (landed, `cb05ea02706`). `add_cargo_module` launches cargo through
   `host-jobs --kind edge` (host-jobs.cmake `VIBEOS_EDGE_LAUNCHER`). One slot, a 2 GiB floor
   raised by a learned peak; everything under it passes through on its grant
   (`VIBEOS_HOST_JOB_HELD`), since a cell's cargo runs one step at a time. Off switch:
   `VIBEOS_EDGE_TICKETS=0`.
   - Real amd64 build (stale tree, all 702 edges): 0 failures; brokered CPU 4,529 s of the
     build's 5,395 s (~84%); edge peaks p50 0.24, p99 1.35, max 2.10 GiB (one edge 5% over
     the floor, no OOM).
   - A/B, 20 touched build.rs, alternating (2026-12-13, load 20-31 on 24 cores): edges on,
     wall 303/233 s, ~40 tickets, brokered CPU 115-144 s, edge queue 34-53 s in all. Edges
     off: wall 226/483 s, ~740 inner tickets, brokered CPU 22-23 s, queue 6 s and 1,721 s
     (1,669 s of it on link slots). No regression within the noise.
   - Follow-up, DONE 2026-12-18 (`4d540a2b744`, edges reserve their learned peak): the 2 GiB floor sat far above the p50 edge peak (0.24 GiB). Collect a
     day of edge rows, then consider letting edges learn below the floor once workers are
     attributed (`cache_observation`).
   - **Latent bug, FIXED on master (a0df17c40fd):** a NESTED ticket (a child that strips `VIBEOS_HOST_JOB_HELD`
     and takes its own, as `test_artifact_dlltool` does) still needs a free CPU slot, while
     its parent holds one and waits on it. With every slot held by such parents, nothing
     runs. Proven by mutating the edge saturation test (children with HELD stripped:
     deadlock at its 60 s budget). Fix: a nested ticket borrows its parent's slot while the
     parent waits on it (make's jobserver token, `cpu_lent_by`); test
     a_nested_child_borrows_its_parents_slot_when_parents_hold_every_slot deadlocks without.
4. No-op fast path, if ever: hash the same inputs cargo does, never mtimes. Required tests:
   a build.rs edit, an env change, a feature flip and a toolchain bump each rebuild.

Owed: a per-lane refs index in the artifact store for `rust_ub_deny` (it reads all 92,565
fleet refs, ~26 s); the lane-side freshness false-stale.
- Make it per BUILD, not per lane (2026-12-18, after the integrator's ca30db16717). When
  the store serves a body, record (lane, build dir, arch, action_key), and have
  `store_served` read only this build's own served keys. Today it matches refs by linked
  OUT_DIR (from the .d files), and an OUT_DIR names the consumer cell, not the body it
  linked. ca30db16717 drops refs whose body crate is absent from the tree (a bounced
  framedyn/schannel batch false-redded 421 on all three arches). A body still in the tree
  but no longer linked by its cell still counts: the common cohab state, a revert-to-C
  branch or a swapped body. Per-build served keys are exact identity and remove the scan.

## Next lane: C-era build tools, toward a pure cargo workspace (inventory 2026-12-18)

Asked by the user (via control-plane): after the broker queue, retire the build tools that
still need a C-era program, so the build can become a pure cargo workspace. Inventory taken
on master b9fb31f0322. Module counts are CMakeLists that call the wrapper, from `git grep`.
"Cells" means the cargo cell path (`sdk/lib/rust/reactos-link`), which today repeats each
of these outside cmake.

| Tool (in-tree C lines) | Invoked by | Users | Rust today |
|---|---|---|---|
| spec2def (2,053) | `spec2def()` in cmake; reactos-link `.spec2def()` compiles `sdk/tools/spec2def/spec2def.c` with the host cc per cell | 487 CMakeLists, 687 `.spec` | **done 2026-12-19**, `tools/spec2def` (`ea7a6c4ebc6`) |
| pefixup (708) | gcc.cmake post-link (`--dll/--exe`, `--delayimport`) | every PE module | none |
| windmc (binutils) | `add_message_headers` (`COMMAND_MC`), plus `mc_rc_numeric_type.cmake` working around llvm-rc's lack of MESSAGETABLE | 11 CMakeLists, 25 `.mc` | `messages.rs`: bugcodes.mc to a Rust header only |
| windres (binutils / llvm-mingw), with wpp (3,083) and utf16le (315) | `CMAKE_RC_COMPILER`; reactos-link `rc.rs` replays cmake's command token for token | 157 CMakeLists, 5,159 `.rc` (most are per-language includes) | `resources.rs` drives windres for 4 kernel `-res` crates; no Rust RC compiler |
| widl (26,092) | `add_idl_headers` 30, `add_rpc_files` 28, `add_typelib` 22, `generate_idl_iids` 12, `add_iid_library` 2 | 73 CMakeLists, 414 `.idl` | `widl_rust`: an RPC SERVER stub `_s.c` to Rust over midl-rt; `guidlib`: IID libraries from the built archives. Headers, proxies (`_p.c`), client stubs and typelibs still come from C widl |
| Media/image: mkhive (2,908), cabman (801), mkisofs (248), isohybrid (1,357), fatten (6,544), mkshelllink (797), xml2sdb (6,025), txt2nls (548), hpp (688), hhpcomp (594), kbdtool (3,101) | registry hives, CAB/ISO/FAT media, shell links, the shim DB, NLS tables, header preprocessing, help, keyboard layouts | 1-7 call sites each; `add_cd_file` 118 | `gendib` (ported), `sortdefault`/`unorm` NLS tables |
| Codegen helpers: bin2c (180), geninc (229), obj2bin (179), asmpp (1,485), rsym (2,970, i386 only) | a few cmake rules (5 or fewer each) | small | none; rsym is still built for i386 (`CMakeLists.txt:122-123`) and strips i386 user-mode binaries (`gcc.cmake:388-389`), so it did not go with the i386 kernel |
| unicode (123,288, mostly tables) | wine-derived table generator | build-time tables | `unorm` covers normalization |

**Proposed order.** By leverage over effort, each step proven byte-identical on all three
arches before cmake switches:

1. **spec2def → Rust**, as a library both `vibeos-codegen` and reactos-link call. It has
   the largest reach (487 modules, and every cell compiles the C tool today), is small, and
   is pure text in, text out. The oracle is free: run C spec2def and the port over all 687
   specs × 3 arches and diff the `.def`/stub output.
   **Done 2026-12-19:** `tools/spec2def` (library plus binary) is what cmake and reactos-link
   run. Its output matched the C tool's byte for byte on all 1,140 commands of a real build
   and on 30,909 of 30,915 sweep cases. In the other six the C tool crashes (a buffer
   overflow on `vssapi.spec`, with flags no build uses on it) and the port does not.
   `spec2def.c` stays in the tree as the oracle (`spec2def-oracle`).
2. **pefixup → Rust**: every PE goes through it, and the code is small. It edits PE headers,
   so the oracle is byte compares of fixed-up images. It fits in `vibeos-build`, next to
   payload_pe.
3. **Message tables (.mc) → Rust**: generalize `messages.rs` to emit the `.h`, `.rc` and
   `.bin` windmc does. The set is small (25 files), and it also removes the llvm-rc
   MESSAGETABLE workaround.
4. **widl, in slices**: (a) IID/GUID data (`generate_idl_iids`, `add_iid_library`), next to
   guidlib; (b) client/proxy stubs, extending widl_rust past server stubs; (c) headers,
   where the large consumer is C. As modules turn Rust, a header is needed only while a C
   consumer remains, so it shrinks on its own. Typelibs last. This is the biggest port,
   so it goes slice by slice.
5. **Resources (.rc → .res)**: a Rust RC compiler means a preprocessor, the RC grammar,
   codepages and every resource type. windres is a toolchain program like the linker, not
   an in-tree C tool, so it can stay longest. Revisit once 1-4 are done, or replace it by
   committing `.res` outputs where a module's resources never change.
6. **Media/image tools**: these run after linking, in `vibeos-build`'s media stage, not in
   a module's build, so they do not block a cargo workspace. Port each one when it is next
   touched. mkhive and cabman come first, since every boot medium needs them.

## Earlier RESUME (2026-12-11 night)

Branches, and where each stood (confirm with `./vibeos-cli land-status --tip <sha>`, not this
list). All were sent to the integrator and accepted:
- 351 (gating): `integrator-mechs` d3f9b3d2ebe (`--fix-silent-unimplemented`; guid_libs_fresh
  refuses a stale `_c` archive and reads `.ninja_log` for restat edges, after bouncing 349)
  + `small-gaps` fc12246ed99 (all missing build dirs in one message; `build-infra
  ensure-toolchain`, called by bench-infra).
- Solo after 351: `disk-priority` 5676a711837 (an `integration`-class disk claim counts only
  integration leases; gate 350 was refused at 200.9 GiB free behind 175.7 GiB of lane
  reservations).
- Then `sccache-attrib` e148c7cdb7e (host-jobs matches a cache-miss rustc worker by cmdline
  when a sibling canon-run namespace denies its environ; A/B 5 MiB none_long -> 694 MiB worker).
- Parked, KEEP: `memory-scopes` / `memory-scopes-merge` (see the PARKED entry below).
- `combo-tooling-0808` can be retired: a no-resolution merge whose parents are all on master
  (told control-plane; not deleted).

**The rust-floor proposal is reset.** The 12-10/11 kept-log data was the sccache CLIENT
(714/736 compiled misses at 5-7 MiB), not rustc. After `sccache-attrib` lands, collect a day
of records whose `cache_observation` is "worker" and only then bring a floor change to
control-plane. Admission already takes max(floor, learned) for rust/cargo.

**Done 2026-12-19: the 12 GiB build disk budget follows the build.** Still charged whole at
admission; a running build then holds the smaller of its unwritten budget and what its
remaining ninja edges can write (`diskspace::held`, with the measurements beside it).

Still owed, no longer blocked: the MCFG-skip reason row in flipped-drift-queue.md. The file is on
master now and has no such row.

## Earlier RESUME (2026-12-08, overnight 4a run)

Quest order (user, via control-plane): **4a** = finish the homegrown Python (tests/qemu/cli +
tools/*.py, not rustconv; pi4/pi5 deferred). Then **4b** = sdk/tools one at a time, each
proven byte-identical against the C tool. Every port below was proven byte-identical
against the Python on a real corpus before the Python was deleted.

- **host-jobs-alone @ 87c53014f04** (vibeos-hjnest): a nested ticket runs inside its
  parent's grant and never waits behind the head (the 02:00 fleet stall). Goes in SOLO, and
  lint-binary-lease @ 31a25959bdc is released after it.
- **widl-to-rust-native @ 2f1496e8548** (vibeos-widlfix): widl-to-rust, layout-checks
  (verify_sizes.py + verify_offsets.py retired), fix-lld-forwarding native (1652 i386 PEs,
  0 diffs; touches gcc.cmake, so it means a FULL rebuild), and the widl-replay-depfile merge.
- **ucrt-cohab-native** (vibeos-ucrtcohab): ucrt-burndown + verify_ucrtbase_cohab
  (9f03375a380); strip-msvc-cmake (2ebfc4cbeae); cohab-census (9860864c544,
  cohab_census.py kept as a FACADE because upstream_triage/flipped_upstream_drift import its
  walker); (c) retirement of fix_type_mismatches + migrate_dbgprint (78514d4d9d7).
- **(c) is DONE.** A strict `git grep -w` census found only 2 truly unreferenced one-shots
  (approved and retired). Every other one-shot-looking file has a live reference, so it
  belongs to (a) or (b). `apply_rustc_suggestions.py` was re-filed as (a) and is now ported.
- **(a) done tonight:** port-audit (port_audit.py is a facade: upstream_triage imports
  `compiled_sources`, now answered by `--sources-json`), apply-rustc-suggestions (retired),
  both on shared codegen models (vendor_registry, cargo_units) the lint also uses.
  verify_offsets_win32k.py was RETIRED instead, with control-plane approval.
- **(a) done:** warning-census (rust_warning_census.py is a facade keeping only the LOG
  parser rank_unused_assignments imports; 15 modes byte-identical incl. the store read over
  1416 actions; its 20 Python tests ported). extern_to_use only reads `--json` output and
  lint_parity reads the historical script via `git show`: neither needs a port for this.
- **(a) done:** rank-unused-assignments (tree-sitter C/C++/Rust + the structural C
  liveness; grammar crates pinned to the Python wheels' versions). Byte-identical in snippet
  and receipt mode on 87 real sites; the Python's exact-mode crash on an absolute-path
  warning is fixed. rank_unused_assignments.py and rust_warning_census.py are pure exec
  facades.
- **(a) done:** extern-to-use (own definitions, `--to`, `--canonical`, `--census`,
  `--bridges`). Byte-identical on stdout, stderr, exit code and every rewritten file over
  all 595 crates under sdk/lib/rust in every mode (1,557 files rewritten). extern_to_use.py
  keeps `module_files`/`module_path`/`GENERATED` for rustconv's struct_to_island and
  drop_crate_globals.
- **(a) done:** apply-dead-assignments (DEAD_INIT / DEAD_STORE / LOST_CALL with the raw-borrow
  guards; macro token trees reparsed). No live sites remain to prove it on, so the corpus was
  every `let` initializer and assignment statement in 1,622 real sdk/lib/rust files as 27,212
  rows over all verdicts and shapes: byte-identical on stdout, stderr, exit code and the
  rewritten tree (13,931 edits, 10,300 SKIPs), plus `--skip`, OVERLAP and argument errors. Its
  15 Python tests are ported (+2). apply_dead_assignments.py is a pure exec facade.
- **(a) done:** vendored (`tools/codegen vendored`: `--emit`, `--notices`, `--write-stamps`
  with orphan removal, `--write-crates`, `--licences`, `--grants`, `--declared`,
  `--suspects`). The audit moved from vibeos-lint to vibeos_codegen::vendor_audit so the CLI
  and the rule share one implementation. Byte-identical against the last full vendored.py
  on the real repo (every mode; the two writers left the tree unchanged) and on fixtures.
  vendored.py keeps only the registry model its four Python importers read, plus an exec
  facade; test_vendored.py drives the native rule and CLI (61 tests; the 8 that tested
  helpers with no CLI moved to Rust). Codegen's dev profile now optimizes dependencies
  (`--notices` 35 s -> 9 s; a one-time dependency rebuild).
- **(a) done:** win10-surface (`tools/codegen win10-surface`: reference, stubs, forwards,
  forwards --check, verify, gap, gated). Byte-identical against the last full
  win10_surface.py on the real tree in every subcommand: both writers' `--apply` diffs (and
  the hand-edit refusal kernel32.spec currently trips), gated and `--check` against complete
  builds, the reference JSON regenerated from /mnt/c/Windows, and gap's JSON and report over
  two program corpora. Python's `forwards --check` names a missing DLL from a hash-ordered
  set, so which one it names varies by run; the port names the first in sorted order. PE
  reading is lazy (64 KiB pages), as the Python mmap was. win10_surface.py keeps
  `module_specs`/`spec_rows` for stub_hits.py plus an exec facade. All 27 Python controls
  moved to Rust (the monkeypatched gap test became a real end-to-end fixture), plus 3 new
  ones: the lazy reader, rglob order, json.dumps; 4 facade tests stay in Python.
- **(a) done:** export-census and msvcrt-export-coverage (`tools/codegen export-census`,
  `tools/codegen msvcrt-export-coverage`); both .py files are exec facades. Proven against
  the last full Python on 16 worktrees' real builds (scratch roots that symlink a sibling's
  builds with an empty `sdk/lib/rust`, so the freshness check passes; reads only), every
  mode: 209 cases SAME, stdout, stderr and rc, including STALE refusals, UNRESOLVED,
  argparse errors and -h. One deliberate divergence. When two spellings of a backing
  symbol are both defined, the Python named the member from a hash-ordered set:
  vibeos-batch's `asin` came out as cnt_rust (the `asin` the export binds) or as
  `MSVCRT_asin`'s object, depending on PYTHONHASHSEED. The port names the spelling the spec
  writes. A seed sweep (8 seeds x 16 trees x 6,969 rows) found 0 disagreements where the
  Python is stable; the 17 seed-dependent rows only ever differ in the member, never the
  label. Found while proving: tools/codegen intercepted `-h`/`--list` ANYWHERE in argv,
  so `win10-surface -h` and `vendored -h` printed the generator help and
  `msvcrt-export-coverage --list` printed the generator list and exited 0. These flags
  are global now only before a burndown command word.
- **(a) done:** rust_link_model.py retired (deleted). It was already ported as
  vibeos-lint's `link_model.rs` with the duplicate_symbols scanner (3f09e0df54c), and had no
  importer left. Its BUILD_CFGS table matched the Rust `build_cfgs` entry for entry, but the
  Rust error for an unknown build cfg still told people to edit the dead .py, where a
  change does nothing. It now names link_model.rs.
- **(a) done:** scan-sibling-drift (`tools/codegen scan-sibling-drift`;
  scan_sibling_drift.py is its exec facade). Byte-identical against the last full Python
  on 16 worktrees' sdk/lib/rust in the widest text mode (`--min-score 0 --min-lines 0
  --top 100000 -v`) and in full JSON. The port reproduces difflib.SequenceMatcher
  (autojunk off) exactly, its block-recursion order included. One fix: the Python's
  `if kw not in reasons` compared a bare keyword against `keyword:`-prefixed entries, so
  it never fired and a reason repeated once per opcode. On this tree that is 49 of 3,703
  lines, every one a reasons line, with scores and order unchanged; the proof ran against
  a copy patched the same way. Speed in the unoptimized `tools/codegen` build: 33 s vs
  the Python's 121 s. Getting there took two fixes: newline prefix sums instead of
  rescanning for every line number (155 s -> 40 s), and an allocation-free name-pair
  prefilter plus dense difflib rows.
- Surveyed 2026-12-08, not ports: lint_parity.py is the deliberate replay harness for
  retired scanners. fix_cc_mismatch.py is a live `--fix` rewriter (its scanner half is
  the cc_mismatch plugin), so it is a real port, owed.
- **Closed, no change (2026-12-08):** folding `widl-to-rust` and `layout-checks` into
  tools/codegen's `-h`/`--list` carve-out. Neither parser answers `-h` itself, so the
  carve-out would turn help into an argument error.
- **Sent 2026-12-08 (amd64 ninja-reaffirm "relinked 36", gate 20261208-101725):**
  `wow64-defer-no-reconfigure` @ 5daead41fe5 + `urlmon-proxy-clsid-stable` @ dcc7b02a836,
  paired in one slot. Causes: dll/win32/wow64cpu's nearest-existing-ancestor loops put
  build-i386/build-fex-hello exes in amd64's CMAKE_CONFIGURE_DEPENDS even under
  VIBEOS_WOW64_NO_STAGE, so a concurrent i386 relink re-ran amd64's cmake; urlmon's
  `file(WRITE)` re-stamped force-included proxy_clsid.h on every configure (23 of the 35
  reproduced edges); efisys was output-less, so it ran every time ("relinked 2" in 665 of
  1,180 builds). The reaffirm counter now counts outputs whose `.ninja_log` mtime falls in
  the stage. Appended bytes were wrong: a cmake re-run recompacts the log, and run B read
  4874. Proof: fixed reads no-op (20261208-164257-Inj9gx, -174945-Wd0395); reverted plus a
  mid-build touch reads "relinked 35" (-174553-g7FbxP). Done when the gate's amd64
  reaffirm line reads no-op. Still unexplained: cmlib, services/winlogon/lsasrv/samsrv and
  the kernels also relinked in the reverted run (follow-on edges of the re-configure?
  unproven).
- **Sent 2026-12-08:** `self-exe-deleted` @ 30e1786d649. Self-spawns used
  `current_exe()`, which reads "<path> (deleted)" once a lane rebuilds .cache/vibeos-test
  mid-build (exit 127 at ninja-reaffirm, run 20261208-141619-6wcsms). Now
  `vibeos_build::process::self_exe()`. `codegen-one-fingerprint` @ 29fd5b7171e: the
  build policy's CARGO_INCREMENTAL=0 split vibeos-codegen into two profile fingerprints,
  so gates recompiled 219 MB under provision.lock (297's tooling false-red).
  bdc9103e8f8 (ninja stages honour VIBEOS_BUILD_TIMEOUT) rides inside the wow64 branch.
- **Landed 2026-12-08 (batch 294, ea0689f38c5):** host-jobs reads build-policy.json for
  its slot cap (18, not nproc 24), and the build door measures disk growth under the
  outer reservation. Lesson: the cap lives in each worktree's own `.cache/host-jobs`, so a
  lane that has not merged master keeps over-committing the host. vibeos-reaffirm did,
  at 18:00, until merged.
- **(a) done, both items of the 12-08 NEXT:** fix_cc_mismatch.py's fixer is
  `vibeos-lint --fix-cc-mismatch` (13a3e0af168), and ucrt_tier2_refset.py is
  `tools/codegen ucrt-refset` (below). widl_to_rust.py is the widl-to-rust-native lane's.
- **Owed, low priority (control-plane, 2026-12-08):** `rustconv difftest-contract` needs
  an i386 host profile and a hook for mutants that edit the RUST side. rpcrt4's NDR
  difftest had to be hand-rolled as two crates for lack of both (rpcrt4-ndr-difftest +
  rpcrt4-ndr32-difftest are the reference), and an i386-only bug class shipped through
  the gap.
- **Pre-existing flake, unowned:** vibeos-build `trim::tests::apply_leaves_a_profile_a_cargo_build_holds`
  failed once under host load, 3/3 alone.
- **(a) done (2026-12-08):** ucrt_tier2_refset.py -> `tools/codegen ucrt-refset`, and
  RE-TARGETED at the same time (CRT's decision (b)): the Python could not run since
  sdk/lib/ucrt was deleted. The reference is now Microsoft's C at Tier 1's REFERENCE_REV,
  compiled in `.cache/ucrt-ref/<rev>/` with that rev's own CMake flags. The two Rust sides
  are cargo-built from the cells' crate and RUSTFLAGS, because nothing had produced them
  since the cargo-cell cutover, so every Tier 2 run since 12-04 graded 11-21 bodies.
  ucrt-cases reads the refset's `.exports` manifest, not the (now empty) burn-down, under
  a per-arch floor (`tools/payloads/ucrtdiff/graded-floor`). Proof: the Python run over the
  SAME reference objects, through a scratch root, gives sha256-identical libucrt_ref.a on
  all three arches, and libucrt_rust.a / libucrt_ours.a / .refalias / the rerouted ref on
  i386. export_census.py lost `parse_spec` (its last importer) and is a pure facade.
  Graded end to end on arm64 (2026-12-09, after 7534da34b18 fixed the LdrShutdownThread
  FLS walk that had crashed every shard at thread exit): 8 shards, 711 exports, 674 MATCH /
  31 DIFF / 2 FAULT (the same two _ismbclegal rows as before) / 4 NORUST, 0 NOCASES.
- **(a) DONE:** rust_storage_report.py is retired. The native `inventory` already had the
  CLI (`--arch` build scope, bounded summary, exit 2 on incomplete) and disk-optimization.md
  already pointed at it. The facade's 11 tests, test_rust_storage.py's inventory test and all
  9 of test_artifact_economics.py now run in Rust (cli_inventory.rs, with economics over a
  real inventory). The `inventory_measure` op went with its last caller, and the Python
  door's `inventory` refuses (native-only). scan_sibling_drift.py (an exec facade over
  `tools/codegen scan-sibling-drift`) is retired with it; its one control is a Rust test.
- **(a) DONE: ntoskrnl-rust/verify_offsets.py retired, its blocks gated again.** It had
  not worked for months: the manifest named pre-crate-split paths (every one missing) and it
  read `build-<arch>` from outside the worktree. `tools/codegen layout-checks` now renders
  the 15 generated `BEGIN OFFSET CHECKS` blocks from this tree's C too
  (vibeos_codegen::module_offsets, manifest tools/vibeos-codegen/src/module_offsets.toml).
  The drift check has a `layout module_offsets` row. Oracle: 14 of 15 committed blocks
  matched byte for byte. The 15th, fsrtl filelock.rs, had been hand-edited for
  LOCK_SHARED_RANGE's deliberate `FileObject` extension; that is now `rust_only` in the
  manifest, with its two asserts hand-written after the block. The Python's silent paths
  now fail loudly: a manifest struct the file lost, an arm64/amd64 disagreement, and a
  marker block nobody generates. mm/section.rs's block is `hand_written` (its C type is
  gone).
- **(a) NEXT:** widl_to_rust.py is the widl-to-rust-native lane's; nothing else is queued here.
- **Correction:** cc-mismatch-fix removed 8 Python tests from test_scanner_controls.py,
  not 4.
- **Owed: host-jobs cannot see the rustc that sccache runs (measured 2026-12-10).**
  Every rustc job in job-metrics had a cache worker the sampler only reached after it
  exited (EACCES on /proc/<pid>/environ for a zombie, not a permission problem), so the
  recorded peaks are the CLIENT: <=45 MiB compile, ~200 MiB link. Real wait4 maxrss for the
  same production compiles without sccache: shell32_rust 1439 MiB, ntkrnl_sys 1222 MiB,
  ntoskrnl_rust 408, wininet_rust 387. So admission.rs is right to keep the 4 GiB rust
  floor over a learned profile. Learned crate-class profiles (simulated: ~20x less rust
  reservation) need exact server-side accounting first: a compiler shim that waits on
  rustc and records RUSAGE_CHILDREN maxrss by request marker, proven not to perturb
  sccache's cache key. The profile store itself is fine (bounded, pruned at 7 days), and
  argv near-duplicates only cost ~0.3 points of hit rate.
- **PARKED 2026-12-10: per-job MemoryMax scopes** (conformance's idea; control-plane's
  call). Built on branch `memory-scopes` (e6c45913f24; KEEP it, do not delete), which
  uses `sudo -n systemd-run --scope` + `setpriv --init-groups`, with a fail-loud preflight.
  It works outside builds. It cannot reach the jobs it exists for: every build runs
  under `tools/canon-run.sh`'s `unshare --map-root-user` user namespace (uid_map
  `0 1000 1`; root files show as uid 65534), where sudo cannot run, so every build job
  was refused. Options: (a) a helper OUTSIDE the namespace, started by vibeos-cli before
  canon-run, that scopes a job's pid over a unix socket via `sudo busctl …
  StartTransientUnit PIDs=[pid]` (canon-run does not unshare PIDs, so the pid is the
  same). Per-job, no host change, but a privileged daemon on the hot path. (b) one scope
  around the whole canon-run per build: easy, but a runaway kills the build unattributed.
  Neither bounds the sccache server's rustc. **Reopen when** earlyoom's journal shows
  kills of innocent jobs; control-plane is putting (a) to the user.
- Still owed from the 12-06 park: noop-check
  @ 5afd3266e26 (redo its verification builds, then send); the MCFG-skip reason in
  flipped-drift-queue.md.

## Earlier RESUME (parked 2026-11-08, fleet wind-down)

Where it stopped: item 4. `build`'s Python helpers are down from 27 to 11 (see "Progress"
under item 4). No uncommitted work; nothing paid; nothing only in /tmp.

Owed: confirm these landed on `origin/master` (`git merge-base --is-ancestor <sha>
origin/master`, plus the gate's summary.json). Fix anything the integrator bounced.
- `b64894237be` and `4803b5c4892`: round-trips, in the 169+170 batch.
- `f84bab2a10f`: in-session mechanisms plus the environment carry, batch 171, on its
  own. Its unit tests never drive a real build through those paths, so the gate was
  their first real test. A red points at the arm64 refresh stages, verify_flags or the
  ccache/sccache stats stage.
- `be4321d50db`: canonize, payloads, inputs-moved and dedup, batch 172b, after 171. A
  red points at the instr-config/canon or payloads stage.
- This doc: `148b7798c74` and the RESUME HERE commit.

Next step (recommended, not started): stop `build`'s tail. What remains is about 25 facts.
They are thin native wrappers, so the per-call cost is negligible, but tests monkeypatch
the canon ones, so removing them is a test-seam rewrite. Survey `smoke` and `check` the
same way, looking for a command that can go fully native without that rewrite. The
native front door only pays once one command needs no Python. Alternative: item 5
(rustconv).

Hazards learned this session:
- Never edit tools/* while check-tooling or pytest is provisioning the native binary
  ("sources changed during provisioning").
- `cargo fmt` in tools/vibeos-build reformats files you didn't touch. Use
  `rustfmt --edition 2021 <file>`.
- A bare `cargo test` there leaves a 1.5G untracked `target/`. Set `CARGO_TARGET_DIR`.

## Completed checkpoint

`lint-rs` at `51b917c7f84` contains the RR command coordinator, shared CLI core,
and build/gate orchestration in Rust. Python entry points retain compatibility
DTOs and external resource handles. Native source linting, code generators,
build mechanisms, VM lifecycle, smoke/conformance, farm, bench and diagnostic
mechanisms already have their own Rust implementations; do not reopen them just
because a Python facade exists.

The checkpoint also fixes broker fixture registration readiness, gives storage
its existing owned 900-second deadline instead of a competing pytest timer, and
preserves primary boot exceptions when diagnostic snapshot retrieval fails.

Validation evidence:

- Source check: `/tmp/vibeos-cli/20261107-045813-c1ibtP-check-all/summary.json` — OK.
- Full gate: `/tmp/vibeos-cli/20261107-050135-CwL0aj-gate-i386+amd64+arm64/summary.json`
  — OK, all runtime lanes passed on their first attempts, including amd64 BIOS;
  its tooling child passed all 127 checks. This gate used warm builds.
- Earlier cold builds passed on all three architectures in
  `/tmp/vibeos-cli/20261107-035206-lPZuDY-gate-i386+amd64+arm64/`.
  That gate’s sole final failure was the broker fixture, fixed in this checkpoint.
- Raw desktop markers and screenshots were independently checked for all four
  final smoke variants. The gate stamp records tree
  `b9fc5dcb2baad142099235f1206cb2322471e548`.

Details: [QEMU/testing ownership and evidence](../qemu-execution-layer.md#native-test-infrastructure-mechanisms),
[build migration](../build-infra-native.md),
[native build library](../../../tools/vibeos-build/README.md).

## Outstanding work, in proposed order

### 1. RR correctness follow-ups

The coordinator port is complete. Two of the three comparability gaps are closed
(`lint-rs` `d8dbd0ebad2`, `5def0122cf1`):

- **Replay tail — fixed.** Smoke ended a replay on the live boot's marker +
  wall-clock settle, so a replay (slower per wall second) stopped at 84% of its
  trace. `smoke::drain_replay` now runs a replay until QEMU has read the whole
  trace, exits, or stalls. The overnight trace that verified PARTIAL
  (2,083/2,230) now verifies 2,230/2,230.
- **Pause-time I/O — fixed at the sampler.** `rr record --sample` compares
  `query-blockstats` completion counters across each `stop` and retries, with a
  growing backoff, until the pause drained nothing; samples carry
  `pause_retries` / `io_at_pause`. Comparison policy is unchanged.
  Fresh trace `~/vibeos-rr/drain-sample-20261107c-arm64`: verify VERIFIED
  (2,552 lines), diverge **12/12 exact** (was 3/10; the intermediate run without
  growing backoff was 7/11, with `io_at_pause` predicting every inconclusive).
- **Open: interrupt entry at the sampled icount.** Not seen in the 12/12 run,
  which proves nothing. Still `inconclusive` by policy. Also still tracked: the
  first-checkpoint arming race.

Acceptance unchanged: complete exact coverage for an equivalence claim; partial,
inconclusive and diagnostic-error results keep their nonzero outcomes.

### 2. Remaining CLI policy and maintenance

Audit functions and callers before moving ownership. File length is not a tool
count, and several of these modules already call native helpers.

- `tests/qemu/cli/{lints,rustlints}.py`: baseline comparison, source/artifact
  selection, provisioning and result demultiplexing. Scanner implementations
  stay Rust plugins in `vibeos-lint`; this is the remaining runner layer.
- `tests/qemu/cli/{diskspace,hostdisk,prune,trim,retention,hostlock,buildpolicy,warmth}.py`:
  remaining admission/maintenance decisions and facade cleanup. Reuse existing
  native policy/provenance mechanisms. Host-jobs remains the CPU/memory admission
  owner; preserve cross-worktree locks, maintenance interlocks and dry-run plans.
- `land.py` and `queue.py`: the user retired the merge train (2026-11-08). `queue.py`
  is deleted, `land` keeps only `--direct` (the integrator's merge+gate+push under the
  land lock), plain `land` prints the filled-in merge request, and `land-status` reports
  the lock, its waiters and the integrator's `integration` batch. The train's HOLD.json
  stays on disk to stop old-commit CLIs from conducting.

Acceptance: public contracts and refusal behavior remain covered, native code owns
newly migrated decisions, and deletion plans cannot touch live worktrees or paid
translation artifacts. Retain external handle adapters until callers move.

Progress (`lint-rs`):

- Done: the lint verdict layer (`vibeos-lint --verdicts`: classify, baseline
  capture, finding keys); `lints.py` is now an adapter. Every source lint was
  already native.
- Done: `trim` (`vibeos-build/src/trim.rs`). The post-build trim calls it
  directly; `trim.py` is an adapter. Parity: 75 plans, 9,907 paths, 0 mismatches.
- Done: `prune` decisions (`vibeos-build/src/prune.rs`): worktree discovery, live
  QEMU and in-flight build attribution (including canonical bind sources),
  protection gates, du-style sizing, idle window, retention and headroom budget.
  `prune.py` keeps the maintenance lock, the printout and the delete loop, which
  rechecks liveness natively before every directory. Its Python logic tests moved
  to Rust. Parity against the Python planner on frozen live/active facts, whole
  fleet: every keep/PRUNE decision and skip reason matched across plain,
  retention+headroom, idle-window and refused-budget runs. Idle trees were
  byte-identical; only trees with live writers drifted by <0.5 G between passes.
  Validating it found that a non-finite float flag (`--retain-gib inf`) parsed as
  *no* budget. The argument grammar now refuses it.
- Done: disk admission (`vibeos-build/src/diskspace.rs`): host policy, volume
  accounting (backing mounts included), live-lease scan and orphan reaping, the
  hopeless/contention verdicts, `disk-status`, and the `hostdisk` probe, ENOSPC and
  admission lines. `diskspace.py` keeps only the admission flock and the lease fd,
  which must outlive the command. Parity against HEAD on the live host covered
  every status key, probe verdict and admission line.
- Done: `warmth` build receipts (`vibeos-build/src/warmth.rs`). The native build
  records its receipt and snapshots its tree directly, with no Python callback.
  `land`'s close-enough check keeps its inert predicate in `tools/docs_only.py`,
  which it shares with the pre-push hook, and hands its verdicts to native.
  Parity: identical reachable-Python set (198 files, 4.5x faster) and `missing`
  verdicts, with and without a master merge.
- Done, as ONE cluster: `retention`, `maintenance` and the live `hostlock` surface.
  `vibeos-build/src/retention.rs` owns the owner/kill-switch decision, policy
  validation, the systemd units and the fleet compatibility verdict; the flock, the
  control-file transaction and systemctl stay in the facades.
  `vibeos-test/src/hostlock.rs` owns the `host-status` snapshot (lease probes, holder
  liveness, protocol skew, the read-only queue view, the admission shadow), its
  renderer, `looks_starved`, the landing boot reserve and `foreign_boot_holders`.
  Parity: 250 randomized lock directories with real held flocks and pinned clocks, plus
  the live host, were identical; policy, unit and owner checks matched HEAD (the only
  wording difference is a JSON `Infinity` token, refused either way). Two deliberate
  changes. First, a lease file holding valid non-object JSON no longer crashes
  `host-status`. Second, the fleet check no longer compares `maintenance.py` byte for
  byte: a lane is compatible when its copy declares the same `INTERLOCK_PROTOCOL` or is
  the exact pre-declaration file, which implements protocol 1. Under the byte rule, any
  edit to that file (this one included) blocked enabling retention until all 24 lanes
  merged it.
  Untouched: `land_lock` and everything it calls (`_acquire_one`, the FIFO tickets,
  `_self_meta`/`job_class`, `_is_held`, and Python `queue_status`, which `land_queue`
  reads). The native snapshot carries its own read-only queue view.
  Settled with the integrator (2026-11-07): port only the live hostlock surface.
  `land.py`, `queue.py` and the `land_lock` family stay in Python. The integrator's
  `land --direct --cold --skip-lint` is the only path that pushes master, and it uses
  just `land_lock`, `land_holder`/`land_queue` and the queue hold-file reader. The
  rest of the train (submit/conductor/INCONCLUSIVE) is dead while it is held.
  Retiring the train is the user's / control-plane's decision. If it is retired,
  `--direct` collapses to merge+gate+push, so porting it first would be wasted
  work. `land --direct` must keep working at every intermediate commit, and any
  change touching it lands in a batch of its own. Keep the lease file protocol
  unchanged.
- Done: the dead Python lease API is retired (`acquire_cpu_lease/share/exclusive`,
  `cpu_*`, `release_all`, `acquire_boot_lease`, `build_permits`, `_max_builds`,
  `buildpolicy.guard`; hostlock.py 897 -> 636 lines). Its tests were the only coverage
  of boot admission semantics, so they moved onto the code that admits boots now:
  11 Rust tests in `vibeos-test/src/admission.rs` cover the landing reserve and its
  overflow, boot-vs-boot throttling, the build/boot pool split, native-TCG boots in
  the CPU pool, FIFO tickets, orphan reaping, the fairness opt-out, broker-off rules,
  and a pause releasing a waiter without touching a holder. `_acquire_one`'s FIFO,
  orphan and announce-pair tests now run through `land_lock`, its live caller. The
  policy-cutover tests use a raw flock holder, which is exactly what native admission
  holds. `release`/`take_guard` stay as they are: `release` is the land lock's.
  Native `build_policy_admission` lost its only Python caller (the guard); it can go
  with item 4, as can the build-dir lock, when the build entry itself goes native.

### 3. Remaining diagnostic and measurement workflows

Confirmed Python implementations to split into reviewable batches:
`gdbengine.py` / `debugcmd.py`, `repro.py`, `difftest.py`, `stress.py`, and
`winref.py` under `tests/qemu/cli/`.
Reuse existing Rust PE, symbol, VM, farm and reporting mechanisms. Preserve
one-Cargo-invocation-per-difftest-crate isolation, genuine C oracles, reference-VM
identity and diagnostic ownership. Embedded GDB Python may remain an external
API adapter where GDB requires it.

Progress: `repro` done (`vibeos-build/src/repro.rs`: PE parse, compare, report,
diff-dirs). Its output matched the Python byte for byte on 15 real kernel/DLL
images across 3 arches, plus non-PE and missing-file cases. `verify`'s two streamed
cold builds and the optional diffoscope stay in the facade.
`difftest` done (`vibeos-test/src/difftest.rs`): discovery, manifest-declared
targets and feature sets, the one-invocation-per-crate plan, graded counts and
verdicts. The existing Python tests now act as the native contract. Identical argv
and stages for all 21 invocations, and a real run passed 26/26.
`stress` decisions done (`vibeos-test/src/stress.rs`: the profile matrix, the
per-profile summary and the diagnosis). No mismatches across 400 random matrices.
The boots and host-core pinning stay with the smoke facade until item 4.
`winref` decisions done (`vibeos-test/src/winref.rs`): the reference VM's QEMU line,
the reading of its COM1 protocol (payload, install and maintenance verdicts), the
reference column graded on the native conformance parsers (including the banked
baseline's text), and the 7-Zip/qemu-img disk arithmetic. Parity against HEAD's
Python: 102 `--regrade` pairs from 17 real kmtest/apitest sweep logs, with and without
a guest floor, `--write-baseline` and `--only`; the three real `winref run` consoles
plus edge cases through `run`/`maint`/`install`; 200 launch lines; 5000 helper inputs.
Zero mismatches. The VM itself (console socket, QMP, the power-off watch, qemu-img,
7-Zip, snapshots) stays in the facade until item 4. The live check found a bug in the
OLD code as well: Windows turned the runner's shutdown into a restart, and the runner ran
the payload again (every output line twice, 15 min). One-shot boots (`run`, `apitest`,
`maint`) now pass `-no-reboot`; install and kmtest keep their reboots.
`gdb start` done: it boots the smoke VM through native `vm.rs` (no second launcher)
and hands it to the calling session with `detach_for_debug`. The lock records the
session as owner and `gdb start` as source, so the guardian, `vibeos-cli kill` and the
reaper all apply. Serial goes to a staged file (`VmConfig.serial_file`), because the
TCP dial-back cannot outlive the launching CLI call. `gdb inspect` relocates from the
`[KRNLBASE]` the kernel printed, instead of an unhinted scan that took 60 s on a
booted guest. Verified live on all three arches (start, wait-for `shell ready`,
inspect regs/lm/bt, stop). `debugcmd` decisions done (`vibeos-test/src/debugcmd.rs`):
the verb table, the session-owner walk, `debug diff`'s normalization and `check`'s
option plan. Parity: the owner walk on 406 live processes, 29k serial lines and 3000
random `check` invocations (output, exit code, run identity and lint calls) were all
identical. One intended difference: the pid/tid rule now normalizes `pid=N` and
`pid: N`, which it used to leave numbered (2436 of 2548 pid lines in the corpus).
That closes item 3 apart from the qemu/*.sh debug toolkit the verbs wrap, which goes
with item 4.

Acceptance: compare actual outputs with the old implementation and exercise the
external debugger/VM boundary when relevant; native fixture tests alone do not
prove live transport behavior.

### 4. Native CLI entry point and compatibility retirement

Done so far: the merge train is retired (item 2 note above; about 3,000 lines of Python
and ~90 tests gone). Next: decide which commands go native whole (`build`, `smoke` and
`check` first), then a native front door for parse, the maintenance activity lock, disk
admission and the exit line. The native door declares its interlock with
`ACTIVITY_INTERLOCK` in `cli_front.rs`, which retention's fleet check reads alongside
`__main__.py` (`retention::doors_take_lock`, below).

Survey (2026-11-08). The big commands are already native-sequenced: `build` runs
`cli_build_entry_*` in vibeos-build and calls back into Python for 33 named callbacks
(`build_entry_bindings.py` 6 resource/fact hooks, `build_bindings.py` 27 helpers); `gate`,
`tooling`, `ladder` and `pi5` follow the same shape. So "native whole" means retiring
callbacks, not rewriting commands. They sort into three kinds:

- **Round-trips** (Python calls straight back into native): `cache_value`,
  `storage_options`, `ninja_work`, `isolation`, `ninja_timeout`, `ninja_jobs`. Inline
  them, but keep injecting the facts the tests monkeypatch (`hostlock.POLICY_DIR`, the
  environment) rather than having a long-lived native session read them itself.
- **Python-owned facts** with a native counterpart already written: build admission
  (`admission.rs`), disk reservation (`diskspace.rs`), staleness/stamp (provenance),
  dedup kick.
- **Python-only mechanisms**: the build-dir lock, `canon` (mount + wrap + toolchain),
  `hostjobs.ensure`, `artifact_runtime.supervise`, payload staging, wow64 refresh, and
  the lint runners. Each is its own port.

The front door (parse, maintenance lock, disk admission, exit line) moves last: it only
saves a Python start-up once some command no longer needs Python at all.

Progress (2026-11-08), `build`'s 27 helpers down to 11:

- All six round-trips are gone (`b64894237be`, `4803b5c4892`). The `-j` cap and ninja
  timeout are read once by Python and sent in the request.
- A third kind turned up that the survey missed: **mechanism hops**. Native asked
  Python, and Python opened a second native session to run a native mechanism (canonize,
  clean, payload staging, the build environment, cache stats, wow64/CPU refresh,
  verify_flags, inputs-moved, dedup). These now run in the build's own session
  (`ac01f4d4a6d`, `f84bab2a10f`, `be4321d50db`). The locked bindings are a
  `Mechanisms`, so their facts and external commands still cross to Python.
  - Trap, fixed in `f84bab2a10f`: each hop used to see `os.environ` as it stood at that
    moment, which includes the build environment's SOURCE_DATE_EPOCH overlay.
    `dispatch_env` hands the environment a mechanism leaves behind to the next one.
- Helpers and facts: DONE in the native door. Checked 2026-12-06: `cli_build_door.rs`
  answers every `build_fact` kind and every `build_helper` (failure_hook, wrap,
  retire_build_refs, classify, cohab_rels, payload_roots, prune, binary/source lints,
  stamp, staleness) in-session. The Python versions below are the fallback door's only.
- (History) the facts behind the mechanisms were about 25 `build_fact` kinds, mostly
  `canon`, `provenance` and the payload compiler.
  - 2026-12-04: seven pure facades are answered in-session (`cli_build::NativeFacts`):
    cache_value, source_epoch, canon_path, configure_cmd, rust_targets, rust_archives,
    workspace_targets. Kinds Python tests monkeypatch stay with the host.
  - Deferred, with the reason: the ladder facts need `ladder._config()`, which is the
    LADDER/STAGED_LADDER/GUEST_SOURCE tables. Moving them to a shared data file would
    drop their design-history comments and collide with the fex lane, which edits them
    weekly; the native gate already fetches them once per run. Revisit when `build` is
    otherwise free of Python, and keep the comments (a `why` per entry) when it moves.

Progress (2026-12-03): the front door exists, and its first command runs with no Python.
`vibeos-cli` sends the commands listed in `vibeos-test/src/cli_front.rs` `NATIVE` to
`tools/test-infra cli <argv>`. A unit test checks that the wrapper's `case` and `NATIVE`
list the same commands. The native door does what the Python one does: the same grammar,
seeding a missing build policy (`heal` plus the v1 `mirror`), usage/help exits, and the
reserved `vibeos-cli: exit=N` last line.

- `host-status` is the first native command. Its text output was byte-identical to
  Python's on the live host. In `--json`, the only difference was one live memory reading.
- `disk-status` is second. Its JSON matched Python's with and without `--sizes`; the
  only differences were live readings (free bytes, lease holders). A refusal still prints
  the `DISK_ADMISSION_FAIL:` line.
- `land-status` is third. Its plain output and all four `--tip` answers (LANDED, IN
  BATCH, NOT LANDED, UNKNOWN COMMIT) were byte-identical to Python's, exit codes
  included. Native `--json` prints keys sorted; the content was identical.
- How to pick the next command: it must be in `maintenance.UNLOCKED` (the native door
  takes no maintenance lock yet) and its body must be native already. That set is now
  exhausted: `prune` is the only UNLOCKED command left, and it is a cleanup.
- The door now takes the maintenance activity lock (shared `maintenance.lock` plus this
  worktree's lock, the same files and modes as `maintenance.activity`). On contention it
  refuses with the same `DISK_ADMISSION_FAIL: maintenance:` line and exit 2. A test pins
  its UNLOCKED set to `maintenance.py`'s. Retention now reads BOTH doors
  (`retention::doors_take_lock`, 2026-12-04): a lane takes the lock when every door it has
  declares it — `with maintenance.activity(REPO):` in `__main__.py`, and
  `pub const ACTIVITY_INTERLOCK: u32 = 1;` (or, before that line existed, the door's own
  `fn activity(hostlock, repo)`) in `cli_front.rs`. That closed a gap as well: a lane whose
  native door predated the lock passed on its Python door alone while running the routed
  commands unlocked. Surveyed on the live fleet that day: no lane refused. Retiring the
  Python door no longer needs a retention change.
- The door now takes disk admission, as `__main__._dispatch` does. `build` (DEFERRED)
  only gets the fail-fast `refuse_if_hopeless`. A `REQUESTS` kind holds a lease for the
  whole command (`diskspace.rs` `reserve`/`claim_lease`), and the file protocol is the
  same as Python's: `admission.lock`, then a flocked `lease-<hex>.json` (version, pid,
  kind, worktree, reservations), unlinked on drop. Contention waits
  VIBEOS_DISK_WAIT_SECONDS (default 1800), polling every 15s; any refusal prints
  `DISK_ADMISSION_FAIL:` and exits 2. Interop was checked both ways on a fixture
  hostlock dir. A Python-held lease made the native door refuse with contention, and a
  native-held lease made a Python `_claim` raise ContentionError.
- `check-tooling` is ninth (`cli_tooling.rs`). The planner and runner were already
  native. The two callbacks that describe the interpreter under test (runtime identity,
  vibeos-lint provisioning) run in that interpreter, and the interpreter is picked by the
  wrapper's full `pick_python` order. Its receipt cache keys are therefore Python's: a
  native run's 13 receipts were all reused by a Python run, and vice versa. Apart from
  executed/reused, the summary.json fields matched.
- `farm-report` is sixth, and the first locked command. `cli_controller.rs` is a native
  `run_controller` + `Bindings`: request options (config, arch cfgs, python), the
  print/stage/log/get_run/set_run/finalize/command/env/create_run_dir/ledger_append
  callbacks, and the failure-reasons finalize. payload_stamp, debug_owner and
  conformance_signatures are refused by name. Output, exit codes and summary.json
  matched Python for the full corpus, `--since`, and a filter that matched nothing.
- `health` is seventh. Its text matched Python's byte for byte over 7-, 1- and
  0.5-day windows, and its `--json` rows matched (keys sorted). Over 30 days the
  dominant-failure column differed on amd64-bios, where three classifications tie at 2.
  Python breaks that tie by set order, which changes with PYTHONHASHSEED (checked:
  seeds 1-4 gave two different answers). Native always picks the alphabetically first.
- The native door now restores SIGPIPE's default, so `| head` ends it quietly; it used
  to panic on the closed pipe.
- `farm` is eleventh. `host_quiet` and now `payload_stamp` are hosted natively, which
  covers every callback it makes (`payload_stamp` reads the build dir's
  payload-selection.json through `payload_build::read_stamp`, already native). It was
  routed only after a real soak through the native host: two amd64 boots on fresh media,
  run again through the Python door, with HOME on a scratch farm dir. The corpus records
  had the same keys and the same non-volatile values (everything but ts, run_dir,
  durations, timings, worker_log, screenshot). `farm --payload`'s refusal (PAYLOAD NOT IN
  MEDIA) printed the same text on both doors.
- `conformance_signatures` is native (`cli_report.rs`). The Python `flakes` function
  now calls it, so there is one copy, and the 18 flake tests pass against it.
- `conformance` is eighth. All its callbacks are now hosted. Its refusal paths
  (`--seed-asserts` with too few rounds, `--no-build` on non-kmtest media) matched Python
  on output, exit code and summary.json. One real native sweep was run before routing
  it; see the commit for the outcome. The comparison found a leak both doors shared: a
  refused round left an empty INCOMPLETE run dir. The sweep's dir is now made only after
  the refusals.
- `flake-report` is tenth (`flake_report.rs`). Sampling, grading and the report are one
  native copy, and `flakes.py`'s `collect`/`grade`/`flake_report` are now facades over it,
  so the 19 flake tests grade the native code. Eight argument sets (windows, --min, --arch,
  --source, --json) were checked against the old Python, run back to back on the live
  fleet corpus. The rows, tiers, headers and the dirty-only and below-min tails matched,
  and the `--json` bytes are exactly `json.dumps(rows, indent=2)`, ensure_ascii included.
  One deliberate difference: rows with equal grade and count now come in (source, arch,
  sig) order. Python's order there was set-iteration order, which varies with
  PYTHONHASHSEED. `days` prints as Python's `%g` (`py_g`), and health now uses it too.
- `land` is native, `land --direct` included (routed after batch 278, see below);
  `VIBEOS_LAND_DOOR=python` sends `--direct` back to the Python door.
- `gate` is hosted natively (`cli_gate.rs`) and reachable as `tools/test-infra cli gate`,
  but deliberately NOT routed: it is the integrator's critical path and the push-stamp
  minter, so the integrator cuts it over between batches and keeps Python as fallback.
  Parity (2026-12-04), both doors on one frozen tree, every child summary.json diffed
  stage by stage after normalizing run ids, durations and paths:
  - red tree: native `20261204-101936-9IGh9j` vs Python `20261204-101021-ZtRve8`,
    0 differences across 12 summaries and stdout.
  - green tree 2aaa030d3ec: native `20261204-113744-o1XMBh` vs Python
    `20261204-124439-FItImH`, both rc 0. Every verdict and classification identical; the
    push stamp byte-identical except its `time`. Explained differences: top-level stage
    ORDER is completion order; ladder:arm64 skipped for a different reason because the
    worktree had no `build-fex-arm64` until the first gate's fexmedia lane built it
    (state, not door); tooling receipts hit 38/128 native and 0/128 Python. The last is
    pre-existing (every Python gate, e.g. `oBiBNK`, executes all 128; standalone Python
    check-tooling reuses 39), a receipt-key miss on the Python gate's inherited
    environment (the key includes PYTHONPATH). Verdict-neutral.
  Routing it is the wrapper's case line plus `cli_front.rs` NATIVE, on the integrator's
  word.
- `smoke` is routed (2026-12-04), with `VIBEOS_SMOKE_DOOR=python` as the fallback; the
  gate's per-arch smokes go through it too. Unlike farm it boots VMs in-process and calls
  vm_/serial_/verdict_/smoke_ ops back through its host, so the server's routing table
  became the library's `router::Router` (server: stdio callbacks; door: `Bindings`), one
  table for both. `debug_owner` (smoke --attach) is hosted natively. Parity, both doors on
  one tree (21558071f54) and its fresh media, summary.json compared field by field with
  only timings, durations and run paths normalized (0 other differences in every case):
  - green amd64 `20261204-194558-x1QhZE` / `194747-Uewnxu` (net suite 16 passed);
    green arm64 `194926-QmXgHZ` / `195132-xGYxHX`;
  - red, a real mid-boot abort (`--fail-on 'SMSS\] _main entered'`): amd64
    `195744-jvujHr` / `195802-QdsYzu`, arm64 `195825-FCnM0N` / `200135-UGXyTb`, FAIL
    FAIL_MARKER, the same boots[] outcome and salient;
  - refusals: `--require-probe` PROBE_NOT_IN_MEDIA (`195558-mivC99` / `195707-tEaxUV`),
    `--payload nosuchpayload` PAYLOAD_NOT_IN_MEDIA (`195717-vOnMGO` / `195721-O2KLef`);
  - `--fail-on EXPLORER` passed on both: the success marker is itself an `[EXPLORER]` line
    and wins the race. Not a red; kept as one more green.
- `boot` is routed with it (2026-12-04, same `VIBEOS_SMOKE_DOOR` fallback). Its own parity,
  same tree and media, same comparison (summary.json minus timings/paths/run ids):
  - green to `--until '[SMSS] _main entered'` (a literal, not a regex): amd64
    `20261204-214626-i5DFvJ` / `214715-9RJZPg`, arm64 `214915-DDiQ8F` / `215013-ibOL4H`,
    IDENTICAL; `--json` arm64 `215107-5anQP4` / `215140-APlht1`, stdout byte-identical too;
  - red, `--fail-on 'SMSS\] _main entered'` before the explorer marker: amd64
    `213148-y9L7w9` / `213228-Bghlct`, arm64 `213245-V5LwKQ` / `213312-BmGLNJ`, FAIL
    FAIL_MARKER, IDENTICAL;
  - HANG_TIMEOUT (an `--until` that never matches, the regex-escaped needle by mistake):
    amd64 `211217-ZRYDzR` / `211842-lEcmRA` and `213337-N97i2N` / `213948-AMRocw`, arm64
    `212512-GS9p63` / `212839-IZmfT6`. Same rc, verdict, classification and stages; the
    salient differs only in what was live at the deadline (serial tail's hdc handles,
    the sampled hang PC, seconds silent), which no two runs of one door share either.
- `check` (in progress, next by usage after smoke). Step 1 (2026-12-04): every source rule
  was already native, so the 1,750-line Python spec table in `lints.py` only fixed stage
  ORDER and carried comments. `rules::registry()` now holds both (the 812 comment lines
  moved onto the registrations, the order verified equal), and `source_lint_specs` reads
  `--list-rules`: one list for both doors. Step 2 is the native door itself: the planner
  (`check_plan`) and verdicts are native already; still Python were the concurrent runner,
  `refresh_stale_configures`, the binary/drift guards and `write_baselines`.
  Step 2 (2026-12-05): all of that is `vibeos-test/src/cli_check.rs`, and `check` is routed
  with `VIBEOS_CHECK_DOOR=python` as the fallback (the gate's `check --strict --scope`
  partitions go through it too). The lint binary's provisioning key is byte-identical to
  `rustlints.ensure`'s: across 16 alternating runs neither door rebuilt the other's
  `.cache/vibeos-lint` binary. Parity, both doors on one tree (61edaf4ff73), summary.json
  compared field by field minus timings/run paths, stdout minus the duration: IDENTICAL
  in every case -
  - plain, `--strict --arch amd64`
    (172 stages), `--strict --scope source-early` (8), `source-deferred` (156),
    `--scope arch --arch amd64` (11), `--only` three rules;
  - red: a planted `#![feature]` (scan_nightly_surface 1 new), as `--only` and as a full
    check; the refusals `--only nosuchrule` and `--scope arch` without `--arch` (rc 2,
    same lines);
  - `--update-baseline scan_nightly_surface` on that red tree: same stdout, the written
    baseline byte-identical;
  - stale configures (root CMakeLists.txt touched before each door): both refreshed
    build-amd64/arm64/i386 under the build-dir lock, same stages
    (`20261205-004130-n4CpIl` / `004227-kMQdNh`).
- Next: `build`, which claims its budget inside the command (deferred admission).
  Survey (2026-12-05): going native WHOLE needs no test-seam rewrite. A door in
  vibeos-test drives the vibeos-build controller with its own Host (as smoke's `Bindings`
  does) and answers every fact natively; the Python door and the tests that monkeypatch
  its facts stay as the fallback. All 21 `build_fact` kinds in `build_mechanisms.py` are
  1-15 line wrappers over an existing native op (canon `is_canonical/available/toolchain/
  carried/configure/path/wrap`, ladder `guests_to_refresh/refresh_blocker/
  x64_refresh_deferred` with ladder.rs's default tables, which test_ladder now holds
  equal to Python's, `build_policy_*`, `cache_make/enabled`, provenance `discover_*`/
  `workspace_cargo_targets`), as are the helpers classify, cohab_rels, stamp, staleness
  and prune. source_lints/binary_lints are `cli_check`. Real work left: the payload facts
  (payload_build.rs), store_gc and retire_build_refs (tools/artifact_runtime), the
  failure hook, and the entry phase (`build_entry_bindings.py`).
  The door's whole Host interface (grep of `cli_build*.rs`): run ops (print/stage/log/
  get_run/set_run/finalize/command/env, as smoke's Bindings), `build_arguments`,
  `build_entry_fact` (canon_available, fex_prerequisites, toolchain, broker, store_gc),
  `build_resources_open/close` (hostlock.build_lock = buildpolicy.session + the BLOCKING
  build-dir lock, whose WAIT/ACQUIRED lines reach stdout + require_admission + host-jobs
  ensure), `build_source_acquire` (the i386 dir read lock for amd64 SysWOW64 staging),
  `build_reservation_open/close` (diskspace.reserve over the native disk_* ops),
  `build_locked` (in the Python door a SECOND native session; natively a direct call),
  `build_supervised` + `build_supervisor_open/close/record` (tools/artifact_runtime, itself
  a native session), `build_fact`, `build_helper`, `build_external`. Steps: (1) the door
  with the run ops + facts + helpers, Python-free; (2) the lock/admission/reservation
  trio; (3) the supervisor; (4) parity on warm, --clean, --headers-only, a red build
  (CARGO_CHECK_FAIL), arm64's restage and amd64's SysWOW64 hold, plus the gate's builds.
  Steps 1-3 are DONE, unrouted (76bc5cfd2db, `tools/test-infra cli build`): the door is
  `vibeos-test/src/cli_build_door.rs`, answering every callback in-process. Facts and
  helpers go through the SAME native op the Python facade calls (build-infra's router is now
  `vibeos_build::ops::api`), with the facade's argument defaults. A nested supervised build
  gets its own locks, reservation and supervisor, as Python's fresh `EntryBindings` does.
  The gate's builds run `./vibeos-cli build` (gate_child.rs:486), so routing `build` flips
  them too. Parity must therefore also cover their flags: --no-check, --artifact-store
  [-verify], --no-wow64-stage, --reconcile-sticky, --keep-going and --kmtests.
- The rest, ordered by USE. Usage inventory, from the fleet's outcome ledger
  (`<fleet root>/vibeos-ledger.jsonl`, one row per finalized run, 2026-12-05): of the
  commands still on the Python door, `difftest` dominates (2587 runs, 118 in the last 14
  days), then `pi5-boot` 135 / `pi4-boot` 47 (+ doctor), `install-smoke` 55, `stress` 50
  (0 in 14 days), the `winref-*` family ~85, `rr`/`checkpoint-*` ~40, `host-clock` and
  `windows-cleanup` 4 each. Re-run the count before choosing; don't trust this line.
  - `difftest`: door DONE, unrouted (e391b384ac2, `cli_difftest.rs`). Parity on a tree
    with no build-amd64 (32 stages, every drift check red), `--only rtl-difftest` and both
    refusals: IDENTICAL modulo durations and the panicking thread id rustc prints. Owed:
    a green tree (needs build-amd64).
  - `pi4`/`pi5`: door DONE, unrouted (e0559e96133). payload_stamp and debug_owner were
    already native (cli_controller.rs). Every subcommand was a native `bench_` op;
    `run_controller` grew a `bench` family through the Router. Parity on the read-only
    surface (status, `lease show`, doctor incl. summary stages, `stage --freeldr-ini`,
    `pi5 serial status`, usage refusals): IDENTICAL, bar a live Pico USB counter that
    ticked between runs. Owed: `boot` and `stage` (they write the medium: the Pi 4's USB
    stick is disposable, the Pi 5's SD card is NOT).
  - `install-smoke`: door DONE, unrouted (9d4a8fb6ac6). Refusal parity IDENTICAL; a real
    install's parity owed.
  - `stress`: door DONE, unrouted (872691f0db2), a real port: each boot is
    `smoke_one_boot` through the Router in-process, with the profile's knobs in the boot's
    request env (config.rs reads them from there, not the process env). Two Python-door bugs
    are NOT reproduced. (1) Its pinner matched QEMUs by Python's pid, but the VMs belonged
    to the native server (uid `vibeos-<server pid>-`, vm.rs:669), so `starved-smp` could
    never apply. (2) A bad `--profile`/`--sample-pcs` raised `SystemExit("<reason>")`, which
    `_cli_exit_code` turns into exit 1 with the reason swallowed. Parity: the stale-media
    refusal IDENTICAL; real boots owed. Its first draft read `stale` off the staleness
    record, but in Python that is a PROPERTY (`not fresh or media_missing`). So the stale
    tree booted 15 times and preserved 13 bogus LAUNCH_FAIL dirs into the flake farm
    (removed). Check a Python dataclass for @property before porting a field read.
  - `winref`: door DONE, unrouted (b566564a26f, `cli_winref.rs`), a real port: the console
    socket, QMP through the native `QmpClient`, the boot/power-off watch, install, overlay
    runs, kmtest/apitest staging and grading, logs, maint, snapshot/restore. The kmtest
    lists still come from `tools/payloads/kmtest/test_kmtest_lists.py`, so the testlist
    parser keeps one copy. Parity, all IDENTICAL: status, every refusal, `--regrade` of a
    kmtest and an apitest run (table and column files too), and kmtest staging against a
    real build-amd64 stopped at a missing base (`VIBEOS_WINREF_DIR` → an empty dir). Owed:
    a real boot (`winref run` with a tiny payload).
  - Small doors, all unrouted, in `cli_misc.rs` unless noted. Each was checked against the
    Python door for stdout, exit code and summary.json:
    - `lint`, `reap`, `windows-cleanup` (271fd297cac): IDENTICAL on `--list-rules`, a green
      and a red `--rules` run, `reap --dry-run` and `windows-cleanup --dry-run`.
    - `build-bench`: usage error IDENTICAL; a real benchmark owed.
    - `sym` (b9a677665a7): IDENTICAL on the failed-index path; resolution against a real
      index owed.
    - `repro` (6b9e5bc81aa): compare/report/diff-dirs IDENTICAL. `verify` now builds through
      `./vibeos-cli`, so it follows the routed build door; its two cold builds are owed.
    - `host-policy` (506b521dfc7, `cli_front.rs`): the preview is IDENTICAL; the mutating
      flags change live fleet policy and were not run. Bug fixed in BOTH doors: the blocker
      scan matched front-door processes by the argv element `tests.qemu.cli`, so a
      native-door smoke was invisible to the cutover refusal.
    - `host-clock` (480fc4e3138): IDENTICAL on the refusal and on a real 3s measurement;
      `--fix-wsl` (it disables a system service) was not run.
    - `cargo-swap` (d21026a8a50): IDENTICAL on an arch skip and a failing swap; a green
      boot-swap owed.
    - `rr` (278ce38e957): IDENTICAL on list, prune, info, breaks, wedge and the refusals;
      record/replay owed.
    - `debug` (0ca596b9e6f): IDENTICAL on `diff`, an unknown verb and `status`; `debug start`
      owed.
  - `checkpoint` (a65b592d3d3, `cli_checkpoint.rs`): one VM in an in-process `VmManager`,
    its request built around the native `vm_arch_config`; verify's proof uses a small GDB
    remote client. Parity, IDENTICAL: inspect of the four existing bundles (all refuse with
    "QEMU build changed"), a missing bundle, a bad name, an existing name, stale media, and
    `--gdb --repeat 2`. A bad `--fail-on` is checked with fancy_regex, the engine the watch
    uses, so its error text differs from Python's. Owed: a real capture, run and verify.
  - `gdb` (`cli_gdb.rs`): `start` detaches the smoke VM to the session owner exactly as
    Python did (`vm_detach`); a detached VM's stop is a no-op, so dropping our VmManager
    leaves it running. Parity on synthetic runs: `ps`, `status`, both `wait-for` outcomes
    and `stop` IDENTICAL, manifest bytes included. Python dies with a traceback on an
    unknown run or a bash-toolkit manifest; the native door prints that message and exits
    with the same code. Owed: `start`, `run-until`, `inspect` and `probe` on a live VM.
  - `prune` + `retention` (`cli_prune.rs`): only the glue moved (lock, printout, delete loop).
    Every decision was already native in prune.rs, trim.rs, run_retention.rs and retention.rs.
    `retention` skips the command's shared activity lease, as `__main__` exempts it, because
    `--run` takes the host lock exclusive. maintenance.py stays: it is the protocol reference
    scheduled retention compares every lane against. Parity ran against scratch
    VIBEOS_HOSTLOCK_DIR / VIBEOS_ARTIFACT_ROOT / HOME. 18 cases IDENTICAL in stdout, exit
    code and resulting file tree: every refusal, `--runs` dry and `--apply` (2 runs
    deleted, same survivors), `--pin-owner`, `--unpin-owner`, `--apply` with no owner,
    `retention` show and no-policy, `--disable` (failing systemctl), `--enable` (busy
    fleet) and `--run` (no owner). A full prune or trim `--apply` was never run against the
    real fleet.
  - `artifact-store` (`cli_artifact_store.rs` + `cli_inventory.rs`): the store, supervisor,
    discovery, history, economics and executor were already native. `inventory`'s
    `measure` (rust_storage_report.py) is ported in full: the openat walk with no
    symlink following, identity checks around each hash, alias revalidation, and the
    report in Python's key order. Parity: 16 cases. Stdout was identical on all of
    them except `gc --keep-dead-refs`, whose protected-action set moved while three
    lanes' supervisors wrote the store; back to back, the two doors' reports were
    byte-identical. The `plan` (bodies, `--worktree` x2, `--revision`) and `inventory`
    reports (hash, no-hash, missing root) were byte-identical with times masked; the
    `--revision` report also differs in its random history tempdir. Fixed in both doors:
    `inventory` read a top-level `errors` key the report never has, so an incomplete
    survey exited 0; its test mocked the same wrong shape. Owed: `prepare`, `experiment`,
    `build-body` and `repair` beyond their refusals.
    The standalone CLI is native too (2026-12-09): `inventory --arch A` surveys build-A as a
    build tree, and without `--output` it prints the old script's bounded summary (exit 2
    when incomplete). rust_storage_report.py is a facade: `measure()` is the native
    `inventory_measure` op, and its old command line prints the same bytes. Parity against
    its last full version: --arch i386 --no-hash, workspace --no-hash, a hashed root,
    --build-root, a missing root and the --detailed report, byte-identical apart from the
    five wall-clock lines; both doors agree. Its five monkeypatch tests (open/read races,
    path and root replacement after hashing, unreadable) and the classify cases are Rust
    tests on a cfg(test) hook; the rest of test_rust_storage_report.py now runs the native
    code through the facade.
  - Every `vibeos-cli` command now has a native body. Routing, in groups as their parity
    completes, each with its own fallback through ONE wrapper line:
    `VIBEOS_<CMD>_DOOR=python` (upper-cased, `-` as `_`; `gate`/`check` keep their names,
    `smoke|boot` share `VIBEOS_SMOKE_DOOR`).
    - Group A, routed: lint, reap, windows-cleanup, repro, host-clock, prune, retention,
      artifact-store, winref (a real `winref run` IDENTICAL: output, console, 36 shots).
    - Group B, routed after a live sweep on one amd64 build (vibeos-batch, both doors back
      to back, 2026-12-05): checkpoint (capture/inspect/verify/run), gdb (start, ps,
      run-until, inspect, probe, stop on live VMs), stress (a real baseline boot),
      install-smoke (a real install: same verdict and stage, 58 vs 60 min), difftest (32
      stages, same single red), sym (a real index), debug (start/status/stop, TCG),
      build-bench (the same child build refusal and summary schema). All IDENTICAL bar
      ports, staging paths, durations, and backtraces taken at different guest moments.
    - rr and build, routed (route-build). rr: an arm64 record (--payload none), info and
      replay through both doors, all rc=0 with trace guards passed; each replays its own
      trace. build: the door matrix on one tree (vibeos-lint, 2026-12-05). Headers, gate,
      gate --defer/--restage and plain builds on i386/amd64/arm64, plus
      --artifact-store-verify: IDENTICAL verdicts and stage lists. The one stage diff
      (`instr-config` on amd64 gates) is run order: Python ran first and set the cmake
      cache. verify-i386 first exposed the Path-arg bug (fixed in f21d7531e96) and then
      passed with the same 19 stages. Native was faster in every pair that finished:
      gate-arm64 1517s -> 329s.
    - Still unrouted:
      - pi4/pi5: native door done; they stay routed to Python until `stage`/`boot` parity
        runs on the Pi 4 bench. Everything up to the netboot wait is IDENTICAL. That run
        needs a DAYTIME slot with the user, with the serial console wired to the Pi 4 (it
        was on the Pi 5 at the last run, 2026-12-05): hardware runs are weekday
        work-with-the-user items and the bench stays off overnight fleet-wide
        (control-plane, 2026-12-07). Pi 4 only; never write the Pi 5's SD card.
    - host-policy, routed after a scratch run of every mutating flag through both doors
      (VIBEOS_BUILD_POLICY_DIR + VIBEOS_HOSTLOCK_DIR at fresh dirs: preview, --pause,
      --resume, --apply, --rollback). stdout and every written file were IDENTICAL, bar the
      live drain-process list. The run found one divergence, now fixed: native `heal` wrote the
      seeded policy in serde's sorted key order, Python in the example's. --apply/--rollback
      refused in both doors on the live fleet's drains. That interlock reads the real
      process table and was deliberately not bypassed. The success path writes the same
      native trial op's output through `json.dumps(indent=2)` in Python and its port
      `py_json_indent` in native, so the same bytes.
      - cargo-swap: RETIRED (control-plane's OK, 2026-12-05). Its boot-swap-smoke.sh swapped the
        cargo-built ntdll over the cmake one, but the build has linked ntdll through cargo
        (`Cargo-linking ntdll.dll [reactos-link]`) for a long time, so it swaps cargo for
        cargo. It is also broken in both doors (raw `ninja` outside canon-run.sh, so
        /tmp/vibeos is empty), and the fleet ledger has zero runs of it.
    - `build` last, after its door matrix.
    Then the Python front door retires (`python -m tests.qemu.cli` and the facades), keeping
    only leaves with a named external-API reason.
  - `land --direct` is NATIVE (batch 281, 2026-12-06, the first native landing; 280 went
    through VIBEOS_LAND_DOOR=python as agreed).
    Refusal parity, measured before routing, against a scratch bare origin (`bash
    tools/vibeos-test/parity/land_direct.sh <dir>`): identical through both doors in 16
    scenarios, modulo preflight stage order: dirty, detached, nothing to land, dry run,
    docs-only push, origin ahead (merge + push), merge conflict, premerge conflict, cold
    refusal, red gate, green gate, stale/partial/fresh stamp, push race against a lock
    bypasser (pre-push hook moves origin; both refuse, origin left as the bypasser set it),
    and the land lock held by a live foreign holder (identical LAND_LOCK_BUSY text).
  - SOAK CRITERION for retiring the Python front door (control-plane, 2026-12-06), all of:
    (1) 5 landed batches through the native land/gate doors, counted from 280;
    (2) 72 h of fleet ledger with zero deliberate `VIBEOS_*_DOOR=python` uses (A/B runs
    excluded); (3) no open bug naming a native-door-only failure. Build-time parity is
    already shown (A/B, `~/vibeos-rust-staging/build-door-ab-20261206-020851.tsv`), so
    performance is not a criterion. Retire by DELETING the fallback, not by hiding it
    behind a flag nobody tests: an untested fallback is a silent degradation.
  Routing: each gets its own `VIBEOS_<CMD>_DOOR=python` fallback once its owed parity runs.
  The gate's difftest lane runs `./vibeos-cli difftest`, so it flips with the wrapper.
- `kill` is fifth, on a new reusable native `Run` (`vibeos-test/src/cli_run.rs`: artifact
  dir, stages, verdict, summary.json, ledger, rendered summary, all through the same
  `cli_artifacts` operations Python's `Run` calls). A side-by-side harness ran 12
  scenarios against fixture lock dirs: no selector, untracked pid, --all, --arch,
  --overdue, the self-kill guard, SIGTERM, and a QEMU that ignores SIGTERM (SIGKILL
  escalation). Both implementations produced the same summary.json stages, outcomes and
  surviving processes.
- `ps` is fourth, and a real port: the `qemu/ps` script plus killvm's Windows-orphan
  listing. On a fixture lock dir (live VM, dead owner, overdue, malformed and dead-pid
  locks, a held slot) its table and JSON matched the script's, ages aside. Two
  deliberate differences:
  - A ZOMBIE QEMU is no longer listed as running. killvm's `_pid_alive` had this fix;
    `qemu/ps`, which the listing actually used, never did.
  - `VIBEOS_QEMU_LOCK_DIR` is honoured, as killvm already did; `qemu/ps` hardcoded the dir.
  `qemu/ps` itself stays for direct callers.
- The retention interlock is native on both sides: retention's fleet check
  (`retention::doors_take_lock`) and the native door's lock. Only the Python door's own
  `maintenance.activity` remains, and it goes when that door is retired.
- The Python `hostlock.cmd_status` stays for now, because `python -m tests.qemu.cli`
  still parses to it (likewise `diskspace.command`, `land.cmd_land_status`, `__main__._ps`, `killvm.cmd_kill`, `health.health`, `conformance.conformance`, `tooling.check_tooling` and `flakes.flake_report`). Delete them when that path is retired.

Once the remaining workflows have native owners, move process entry and dispatch
onto the shared native libraries. Argument grammar, execution, reports and
build/gate decisions already have native owners. Audit imports and users before
removing facades; update documentation and tests with each cutover.

Acceptance: maintained commands run through the native front door, source/media
freshness checks and broker ownership remain enforced, and retained Python leaves
have an explicit external-API reason.

### Owed lint fixes (lint-rs)

- **A flipped module whose C twin is missing must be a finding, not a silent pass (filed
  2026-12-18 by upstream-sync, a prerequisite for deleting flipped C).**
  - `vibeos-lint/src/lib.rs` collects C twins with git ls-files, and a missing file hits
    `NotFound => {}` and is skipped.
  - About 42 of about 210 rules read the twin, and would pass with nothing to check once the C
    is gone:
    - the 20 `needs_c_twins` rules;
    - about 17 that read .c source sets directly (res_id_vs_c, extern_decl_drift,
      verify_translation_literals, varargs_shim_parity, …).
  - Only const_vs_clang, struct_vs_clang and comment_named_literals already fail visibly.
  - Wanted:
    1. A missing twin for a flipped TU (cohab registry / flip comment) is a finding.
    2. The twin root comes from `VIBEOS_C_ORACLE_ROOT` when it is set, which is the
       `tools/codegen upstream oracle` temp root holding our baseline C.
  - This must land before the first deletion. Plan and inventory:
    `upstream-sync-plan.md`, "What blocks deleting the C".
- **Boot-verify the ex-rust lockdep forwarding (owed, 2026-12-14).** kernel-rust's
  `lockdep` now reaches ex-rust's pushlock park checks (escape-hatch audit). Proven at compile
  time (a `compile_error!` under the cfg), never booted. An amd64 `--lockdep` build in the
  vibeos-lint worktree twice hit its stage budget under fleet load (3h, ninja 390/430;
  /tmp/vibeos-cli/20261213-230253-AGDtZz-build-amd64). Resume with
  `VIBEOS_BUILD_TIMEOUT=7200 ./vibeos-cli build --arch amd64 --lockdep`, then
  `./vibeos-cli smoke --arch amd64`, and hand the run dir to the integrator. Pass = the
  desktop marker with no lockdep self-deadlock report. A report is a real finding the dead
  checks were hiding, not a regression in the forwarding.
- **Cargo features no build can enable (filed 2026-12-13, escape-hatch audit).** 41 features
  are declared, and 39 of them gate code, but no default list, Cargo.toml forward, cell
  build.rs, cmake file or vibeos-cli flag can turn them on. They are mostly translated C
  `#ifdef`s that the C also leaves off: ntoskrnl-rust/pae (15 sites), conutils USE_CRT (14),
  cdrom ENABLE_AACS_TESTING (13), framebuf experimental_mouse_cursor_support (10), fastfat
  FASTFATDBG (8), ntoskrnl MI_TRACE_PFNS/NEWCC/arm64_uart_trace, hal sarch_pc98/sarch_xbox,
  and so on. That code is never compiled, so it rots exactly like the escape hatches did, but
  it is not an escape hatch: no flag reaches it, so `ESCAPE_HATCH_FLAVORS` is the wrong home.
  Decide per module (check it, delete it, or record it as dead C), then make the class a
  lint: a declared feature with cfg uses and no enabler. Survey script (python3.12, run from the repo root):
  `~/vibeos-rust-staging/lint-rs/orphan_feats.py`. The survey is generous: any build script naming the bare string counts
  as an enabler, which is why it could not have caught ex-rust/lockdep. The lint needs real
  per-crate feature resolution.
- `scan_irql_balance` sleep edges are NAME-ONLY across crates: any same-named fn anywhere
  in the workspace (sdhc/vioblk/scsidisk's waiting `fn transfer`) makes a caller "may
  sleep". smp-bringup fixed the comment-token half (47d1b395272: edges now skip comments).
  Then irql-edges (dcb348a0153, batch 275) resolved an edge to the caller's own crate first,
  falling back to name-only only for a name the crate does not define. Findings: 9 before,
  9 after.

### 4a. Finish the homegrown Python (next after item 4; the user's order, 2026-12-08)

Tonight's broker, disk and freeldr fixes come first. Then, before anything in `sdk/tools`:

- `tests/qemu/cli` (~14.4K non-test lines) and `tools/*.py` outside rustconv (~30.5K
  non-test lines, measured 2026-12-08) go native.
- `pi4`/`pi5` wait for a daytime bench slot with the user (item 4's note).
- rustconv (~130K) is OUT: the user holds its redesign while translation lanes are active,
  so it does not block "homegrown done". Item 5 stays where it is.

### 4b. The ReactOS-inherited host tools in `sdk/tools` (after 4a)

0 `.rs` there today. One tool at a time: spec2def (2.0K), mkhive (2.9K), kbdtool (3.1K),
rsym (3.0K), log2lines (2.7K), cabman (0.8K), isohybrid (1.4K), hhpcomp (0.6K, its
`chmc`/`lzx_compress` are vendored), wpp (0.9K), then the small ones (asmpp, obj2bin,
geninc, gendib, txt2nls, create_nls, mkshelllink, xml2sdb, rgenstat, utf16le, ...).

- Exclude what `vendor.yaml` lists. Today that is `vendor/chmc`, `vendor/lzx_compress` and
  `vendor/schilytools` (mkisofs); `sdk/tools` itself has no entry. widl (22K, Wine-synced)
  and unicode (123K, mostly generated codepage tables) are NOT listed: decide each (vendor
  it, or count it) before it enters a total.
- Each tool is a BUILD INPUT, so a port is proven by BYTE-IDENTICAL output against the C
  tool over the whole tree (every `.spec`, every hive, every `.iso` layout), not by a green
  smoke.

### 5. Translation tooling, last

`tools/rustconv/` remains a separate final migration program, following the user’s
chosen ordering. Inventory its boundaries before defining batches. Preserve paid
responses, replay/recovery, seals, audits and spend controls. Offline fixtures and
existing artifacts are the initial oracles; paid retranslations are not tests.

**A re-architecture, not a port (user, 2026-12-04).** rustconv is in scope, but it comes
after every other item here, and it is NOT a line-for-line port: design the pipeline
fresh and cut most of it. It has grown since the Opus 4.5 era (~116K lines of Python in
`tools/rustconv/rustconv/`, 142 modules, plus ~45K lines of tests), and the user doubts
most of it is still live. Static import reachability does not settle that: `__main__`
imports almost everything for some subcommand (93% of lines are reachable, and only 22
modules, 7.4K lines, are not), and some "unreachable" modules are run as
`python -m rustconv.<x>` by docs and tools. So the first step is a USAGE inventory:
which subcommands and flags the lanes have actually run since the cutover to
deterministic-first stages (shell history in lane plans, `.responses/` manifests, the cost
ledger, docs and tools that invoke it). Then keep only the live paths plus what the
protocol requires: seals, the resume cache, audits, spend controls, `profile_derive`,
`crate-repair`, `port`. Paid artifacts in `.responses/` must stay replayable through
whatever replaces it.

**Usage inventory done (2026-12-05): `rustconv-usage-inventory.md`** has the method, the
table and the script. Of 81 entry points, 25 ran in the last 30 days, 29 ran only before
that, and 30 never ran. The `port` front end alone has 549 of the last 30 days' calls.
The re-architecture targets that live core; the 30 never-run entries are the first to cut.
Cut them only with the user's OK, since some (`seh-*`, `cost_ledger`) may encode protocol.

## Delivery discipline

Keep source rules in `vibeos-lint`, generators in `vibeos-codegen`, build mechanisms
in `vibeos-build`, and test/diagnostic mechanisms in `vibeos-test` or their existing
native owner. Do not create a second broker or evolving Python implementation.
Before each chunk, merge current mainline and reconcile behavior changes in Rust.
Run source checks and relevant native/adapter/tooling tests; use real boots and
raw evidence for changes to build or VM behavior. Keep source fixed during gates.
Checkpoint coherent chunks and give the user the branch and commit for integration.
