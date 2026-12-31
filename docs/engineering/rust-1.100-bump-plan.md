# Rust 1.100 bump: plan

**Status: done 2026-12-27.** The switch landed with batch 536 (`7df5166886d`); the runs are in the roadmap, Phase 1. Owner: CRT. §2a has the
trial's results, §5 what the bump commit must meet. The i386 kernel is gone, and i386 user mode builds
the builtin `i686-pc-windows-gnu` with SSE2 (§3b item 7). Two old bugs showed only with 1.100 and are fixed
ahead of it: the arm64 callback frame and the moved 32-bit DLL (`known-bugs-closed.md`).

**Written 2026-12-12.** Research only: no build, cargo or rustc run was made to write it.
Evidence is the `rust-1.100` branch (`240188fe016`, worktree `vibeos-rust1100`) and its gate run
from 2026-12-10, which still exists under `/tmp/vibeos-cli/` (it is gone after a reboot, so the
parts that matter are copied out below).

**Summary.** The roadmap says the 1.100 gate failed with CARGO_CHECK_FAIL "on all arches" because
of `-sse,-sse2`. Half right. **Only i386** failed on the SSE ABI error. **amd64 and arm64 failed on
something else**: cargo 1.100's new build-dir layout, which `link_guard` rejects. Tooling failed on
version strings hardcoded as `1.92.0` and on targets that were never declared. All of those are
independent of the i386 kernel and can be fixed **now**, on 1.92. The SSE blocker is real, but
retiring the i386 kernel does not clear it by itself: **the i386 user-mode cells pass
`-sse,-sse2` too**, so dropping the flag has to be an explicit step of its own.

---

## 1. How the toolchain is pinned today (measured, `origin/master` `a8c07cc12c5`)

| Pin | Where | Value | Consumers |
|---|---|---|---|
| Stable, default | `rust-toolchain.toml` | `1.92.0`, profile `minimal`, targets x86_64/i686-pc-windows-gnu + aarch64-pc-windows-gnullvm | every cargo build without `RUSTUP_TOOLCHAIN`: all amd64/arm64 cells, i386 user-mode cells, all bodies, `tools/vibeos-*` |
| Nightly, i386 kernel kinds only | `.rust-nightly` | `nightly-2025-12-14` | `sdk/cmake/gcc.cmake:1102-1110` (`RUSTUP_TOOLCHAIN` for `-Z build-std` + the 22 `i686-kernel.json`), reactos-link, `cargo_orchestrate.rs`, `warning_census.rs`, `vibeos-lint` rules, 4 `build-and-test.sh` |
| **Hardcoded copies of the stable pin** | `tools/vibeos-build/src/artifact_executor.rs:28,364,513` (`PIN`, "executor requires pinned rustc 1.92.0"), `artifact_inputs.rs:693` ("requires audited pinned Cargo 1.92.0"), `artifact_api.rs:541`; `tools/test_artifact_{executor,inputs,native_inputs,ninja}.py` (8 sites) | `1.92.0` | artifact store executor + source discovery |

Installed on this host: `1.92.0`, `1.97.1`, `1.100.1`, `nightly-2025-12-14`. The 1.92 install
carries **extras that `rust-toolchain.toml` does not declare** and that were added by hand:
`rustfmt`, and the targets `x86_64-pc-windows-gnullvm` (`tools/bench-infra`),
`i686-unknown-linux-gnu` (`kbdimage32`/`msvcrt-seh`/`rpcrt4-ndr32` difftests) and
`x86_64-pc-windows-msvc` (`tests/usbxhci-host/run.py`). The 1.100.1 install has none of them.

## 2. What the 2026-12-10 gate actually measured

Branch `rust-1.100` = one commit (`240188fe016`, the `channel` line only) on `0198133706b`
(2026-12-10). That base is now **371 commits behind** `origin/master`. Gate run
`/tmp/vibeos-cli/20261210-205700-w0onR6-gate-i386+amd64+arm64` (summary.json + log tails preserved in `~/vibeos-rust-staging/evidence/rust-1.100-gate-20261210/`, since /tmp does not survive a reboot), verdict FAIL / CARGO_CHECK_FAIL:

| Stage | Result | Root cause, from the per-arch `full.log` |
|---|---|---|
| build:i386 (`…-ynoj9U-build-i386`) | FAIL in 9 s | cargo's target-info probe `rustc --print cfg -C target-feature=-sse,-sse2 --target i686-pc-windows-gnu` → *"target feature `sse2` must be enabled to ensure that the ABI of the current target can be implemented correctly"*. The first cell to hit it was `genincdata-cargo`. |
| build:amd64 (`…-Os4TTc`) and build:arm64 (`…-E6G8Z7`) | FAIL | **Not SSE.** `link-guard: --vibeos-shell-less link of …genincdata.exe has an .rlib that is not one of rustc's own (not in a deps/ dir …): …/release/build/panic-lean/<hash>/out/libpanic_lean-<hash>.rlib`. Cargo 1.100 writes intermediates to `build/<pkg>/<hash>/{out,fingerprint}/`: there is no `deps/` and no `.fingerprint/` in `vibeos-rust1100/sdk/lib/rust/target/cell-link-v1-amd64-25/…/release/` (inspected). |
| lint:source-early / -deferred | **ok** ("check --strict clean") | `vibeos-cli check` passes under 1.100 (as of the old base) |
| tooling | FAIL, 4 tests | (a) `artifact_worker::capture_rejects_membership_changes`: "resolution requires audited pinned Cargo 1.92.0". (b) `cli_inventory::…optional_source_discovery…`: `None` unwrap at `cli_inventory.rs:1492`, the same discovery path (inferred to be the same cause). (c) `bench_services_control::windows_launch_handoff…`: E0463, `x86_64-pc-windows-gnullvm` target not installed. (d) `vibeos-lint i386_abi::pinned_rustc_abi_tripwire`: TRIPPED_HARD_ERROR, which is the tripwire **working as designed**. |
| Warnings (not failures) | | `function_casts_as_integer` at `tools/vibeos-build/src/artifact_executor.rs:1245` (`interrupted as usize`). Every `tools/vibeos-*` crate otherwise compiled on 1.100. |

The earlier run `…-205635-aClcQr` failed in 0.3 s on a missing `.build-tools/llvm-mingw` in the
fresh worktree. That was provisioning, not the toolchain. Since fixed by `7da4b81639e`/`fc12246ed99`.

**Not measured, because the builds stopped first:** whether 1.100 introduces new warnings in the OS
crates (the `rust_ub_deny` ratchet is the one that can fail), any codegen change, and boot.

## 2a. The trial (2026-12-25)

Branch `rust-1.100-trial-2` (never merged): 1.100.1 on batch 531 plus cut step 7, in its own
worktree with its own caches. Runs are under `/tmp/vibeos-cli/`, logs and the list for the bump
commit in `~/vibeos-rust-staging/rust-1.100-trial/`.

- **i386 builds** (`20261225-195946-pv8GFt`, 2,212 images). **amd64 builds and boots to the
  desktop** (`20261225-211842-PzRbQu`, smoke `20261225-214849-Q8k68b`). **arm64 builds
  and boots** (`20261225-215937-uAxkcY`, resumed; smoke `20261225-235140-VTBhEd`).
- **Symbol names are v0 by default** (`_RNv…`). Lints that compared mangled names now compare
  readable ones, so one list serves both.
- **rustc puts a `ud2` behind every call that never returns.** `scan_ud2` therefore reported
  3,887 traps on amd64, and i386's jump tables hold distances instead of addresses. The lint now
  knows by exact name which functions never return, each with the definition that shows it, and
  finds the traps nothing can reach. Left: 28 on amd64, 23 on i386 and none on arm64, every one looked at. Of
  those, 7 and 13 are bugs that 1.92 has too, fixed on `rust-1100-prep-2`; the rest are table
  slots that cannot occur, for `KNOWN_SITES` in the bump commit.
- **`compiler_builtins` has its own arm64 `__chkstk`**, the same seven instructions as ours, and
  msvcrt and ucrtbase could not link with both. The bump commit removes
  `crt-shared-rust/src/chkstk_arm64.rs`. No export changed.
- **i386's bounds checks share calls**: several push their arguments and jump to one call.
  `scan_flex_array_panic` stopped at the jump and missed them; it follows it now. It is clean on
  all three arches.
- **A program's file name lost its hash**, so `freeldr_pe`'s export name no longer fitted; the
  binary is renamed.
- **The whole-cell cache records nothing under 1.100** with 1.92's readers, which look for the build script's output in `build/<pkg>-<hash>`.
- **Cargo holds `.cargo-lock` shared for a whole build**, beside two new locks it holds alone.
  Taking the first one exclusively still keeps every cargo out, which is what `trim` does.

Still open: two rebuilds on top of the fixes (the proof of the two trap lists), the 32-bit test
lanes against a 1.92 build of cut step 7, a warm build from the cell cache, and sizes.

## 3. Blockers

### 3a. Independent of the i386 kernel: fix now, on 1.92

**Progress (branch `rust-1100-prep`, drafted 2026-12-20 under the fleet build hold, NOT yet
compiled or tested):** item 2 done (`tools/vibeos-build/src/toolchain_pin.rs` reads
`rust-toolchain.toml`; the Python fixtures read it with `tomllib`); item 3 done (rustfmt + the
three extra targets declared); item 4 done (the sigaction cast). Item 1, both layouts with a
fixture each: `link_guard`, `collect_diagnostics`, `cargo_units` (so the `rust_warnings_deny`
gate and apply-rustc-suggestions) and `warning_census`. The 1.100 shape is MEASURED, from the
target dir the 2026-12-10 worktree left (`vibeos-rust1100/sdk/lib/rust/target/cell-link-v1-amd64-25/
x86_64-pc-windows-gnu/release/build/panic-lean/b8f37e597fd21e33/`): `fingerprint/{lib-*.json,
output-lib-*, dep-lib-*, invoked.timestamp}` and `out/{<stem>-<hash>.d, lib<stem>-<hash>.{rlib,rmeta}}`,
the dir hash equal to the file hash. Also `cli_inventory` (report labels),
`audit-captures.sh` (globs both) and `ntdll-gated-oracle/run.sh` (asks cargo for the test
exe, no layout at all). Not needed: `replay_sample.rs` ("fingerprint" there means guest RAM)
and `cli_build_checks.rs:322` (a test fixture; the isolation check is layout-agnostic).
`trim.rs` waited for a full real 1.100 tree and learned the layout from the trial's: 7,737 units,
every dependency reference resolved, no unit in use planned (2026-12-25). Item 6 done: the tripwire now lists every config site (CMakeLists,
61 builtin-triple `build.rs`, gcc.cmake, `.cargo/config.toml` and the listed tool sources).
Item 5 needs builds, so it waits for the hold to lift.

1. **Cargo build-dir layout (`deps/`, `.fingerprint/` → `build/<pkg>/<hash>/{out,fingerprint}`).**
   This breaks amd64 and arm64. Code that assumes the old layout (`git grep` counts):
   `link_guard.rs` `is_rustc_input` (the measured failure), `trim.rs` (15, `HASHED_SUBDIRS`),
   `vibeos-lint/src/binary/warnings.rs` (6), `vibeos-codegen/src/warning_census.rs` (4),
   `artifact_executor.rs` `collect_diagnostics` (walks for `.fingerprint`), `cli_inventory.rs` (9),
   `replay_sample.rs` (3), `cargo_units.rs`/`cargo_unit_dirs.json`, `cli_build_checks.rs:322`,
   `tools/audit-captures.sh:38`, `tools/ntdll-gated-oracle/run.sh:23`, and
   `gcc.cmake:1437` (spec-stubs, i386 kernel, which retires anyway).
   **Fail-open hazard (inferred, from reading the code):** `warnings.rs` fails loudly when it finds
   no units at all ("NO CARGO UNITS", rc 2). `collect_diagnostics` does not: with no `.fingerprint`
   dirs it would publish empty diagnostics for store-served bodies, and `rust_ub_deny` would pass
   without having seen them. Teach every reader both layouts, with fixtures for each, and make
   "zero units found" a hard error in `collect_diagnostics`. Cargo 1.92 cannot produce the new
   layout (on that version it was `-Z` only), so the fixtures are the test until the bump.
2. **Hardcoded `1.92.0` pins** (§1 table, about 15 sites). Derive them from `rust-toolchain.toml`,
   the way `.rust-nightly` is already single-sourced. That way the bump commit stays one line, and
   no future bump has to search for copies. This clears tooling failures (a) and (b).
3. **Undeclared toolchain parts.** Add `components = ["rustfmt"]` (needed by `vibeos-cli fmt` and
   `rustconv/c_body_checks.py:300`) and the three extra targets from §1 to `rust-toolchain.toml`.
   This clears (c) and makes a fresh install complete.
4. **`function_casts_as_integer`** at `artifact_executor.rs:1245`: `as *const () as usize`. The
   kernel's 40 sites were already cleared on nightly (`e43339124f6`). The stable 1.92 does not know
   the lint, so the OS bodies may still have sites the warning census has never seen.
5. **Measure the warning delta before the bump, not during it.** Once item 1 lands, run
   `tools/codegen warning-census` / `lint --rules rust_ub_deny` in the `rust-1.100` worktree
   (merged up to master) for amd64 and arm64. Every new UB-class lint site is a translation bug
   to fix in its own commit, not baseline growth.
6. **Widen the `scan_i386_sse_abi` oracle.** `i386_abi.rs::doomed()` scans only CMakeLists that
   name the builtin triple, plus `gcc.cmake`: 14 files today. The flag actually lives in about 90
   places (16 cmake files, **65 `build.rs`**, `.cargo/config.toml:6`, reactos-link `lib.rs` ×5 and
   `artifact_store.rs`, `cargo_orchestrate.rs` ×2, `artifact_executor.rs:114`,
   `cargo-cell-args.sh:49`, `cells/i386.jsonl` 694 of 711 lines). This tells §3b how big it is.

### 3b. Cleared only by the i386 retirement (cut step 7; the kernel itself went on 2026-12-24)

7. **`-C target-feature=-sse,-sse2` on the builtin `i686-pc-windows-gnu`** is a hard error in
   1.100 (measured). The kernel-ish bodies need SSE off, because the i386 kernel does not save XMM
   across traps (`stable-toolchain-plan.md`: a plain integer loop emits 19 xmm instructions on the
   builtin triple). The only sanctioned no-SSE ABI is `x86-softfloat` via custom json, which means
   nightly `-Z build-std`, so there is no stable fix while the i386 kernel exists. **The user-mode
   catch:** `sdk/lib/rust/.cargo/config.toml:6` applies the flag to *every* i686 build, and
   `gcc.cmake:1135-1139` re-states it for i386 win32dll/win32exe cells ("no SSE in our own
   user-mode code"). The reason is that user and kernel bodies share crates and a target dir, so
   their flags must match. Retirement makes the flag droppable for the surviving user-mode build:
   WoW64 hosts (amd64 kernel, FEX on arm64) preserve SSE state. It does not drop it. So
   **retirement must include, or be followed by, deleting the flag at all ~90 sites**, and the bump
   cannot land before that.
   **Behaviour change to verify when the flag goes:** `cfg(target_feature = "sse2")` turns true on
   i386. `cnt-rust/Cargo.toml:93` then pulls `libm` + `musl-math` into the i386 ntdll/msvcrt
   builds, `cnt-rust/src/cabi/math.rs:383` gates in new bodies, and LLVM starts emitting SSE2 in
   i386 user code. The WoW64 ladder and the difftests must cover this. msvcrt's x87-return design
   (`msvcrt-crt-rust/src/lib.rs:4108-4120`) stays valid: `extern "C" -> f64` still returns in
   ST(0).
8. **The nightly kernel-kind cell** (`.rust-nightly`, 22 `i686-kernel.json`, `-Z build-std`,
   `-Zub-checks=no`). This is *not* a bump blocker: it is pinned separately, and stable bodies plus
   nightly cells already link together today. Retirement deletes it, which is the "last nightly
   user" payoff (`scan_nightly_surface` then has nothing to exempt).
9. **The tripwire itself.** `pinned_rustc_abi_tripwire` fails on any toolchain that has the hard
   error. After retirement, replace it with a source lint that forbids `target-feature=-sse` anywhere.

### 3c. Things the bump enables (follow-ups, not blockers)

- **C-variadic definitions are stable in 1.100** (`240188fe016`: proven for all three targets,
  E0658 on 1.92/1.97/1.98). That allows retiring `varargs-rust`: 68 `rust_varargs_shim.c`
  trampolines, 64 dependent crates, 172 `va_entry!` uses in 21 files. Those counts
  predate 2026-12-21, when 20 shim files moved onto `va_entry!` (`9c573aa7054`,
  `2402160b1b7`): 51 shim files are left, and the `va_entry!` uses grew. Do this as its own lane
  after the bump, one module per commit, each through the gate.
- **Re-probe the 1.92-specific workarounds** and delete the ones that no longer apply:
  `ke-macros/src/lib.rs:612,1169` (stdcall ABI bug), `cnt-difftest/tests/diff.rs:1`
  (`#![no_builtins]`), `crt-portable-rust/src/lib.rs:23` (loop-idiom), and the
  `unnecessary_transmutes` postprocessors in the `*-sys` crates.
- **Ride along: `[profile.dev] incremental = false`** in `sdk/lib/rust/Cargo.toml`. Lanes'
  debug `cargo check` runs (`rustconv check`, island/prelude tools, hand-run cargo) leave ~11G
  of `incremental/` per triple in each worktree; one lane reached 58G of `<triple>/debug`
  (2026-12-13). The manifest and cargo config are artifact-key inputs
  (`artifact_inputs.rs`), so the line invalidates every cell's cached artifact. On its own it
  costs hours of rebuild per lane, but in the bump commit, which invalidates everything anyway,
  it is free. Until then `prune --trim` reaps `incremental/` when cargo's lock is free.

## 4. Sequence

1. **Now, on 1.92, as ordinary lanes through the integrator:** §3a items 1–4 and 6. Each one
   passes the gate on 1.92 by construction and makes no codegen change. Then item 5, the warning
   delta, in `vibeos-rust1100` after merging master. Fix the sites it finds on 1.92 where they are
   real bugs. Lints that are new in 1.100 cannot fire on 1.92, so record them for the bump commit.
2. **i386 kernel retirement** (`x64-primary-plan.md`, roadmap §9; owner: `research`). The kernel was
   deleted on 2026-12-24 (`cf86ca76914`); what is left is cut step 7, which is §3b item 7: no `-sse` flag anywhere, `cells/i386.jsonl` regenerated, i386 user-mode
   green on the WoW64 ladder with SSE2 code generation.
3. **The bump commit:** the `channel` line, plus whatever lint fixes item 5 queued, plus baseline
   updates justified one by one in the message. Rebuild `vibeos-rust1100` from current master
   rather than reviving `240188fe016`'s base.
4. **Schedule the landing.** A toolchain change misses every Rust cache entry: sccache (62 G today)
   and the artifact store (45 G, keyed on rustc identity) are both cold for every unit. Measured
   proxy for the cost: the slow tail of December builds is p95 ≈ 100 / 115 / 121 min
   (amd64 / arm64 / i386, n = 1042 / 595 / 541, including admission waits). 38 worktrees exist,
   but builds run at the canonical path `/tmp/vibeos`, so cache keys match across worktrees and
   the fleet should pay roughly once per source state, not 38 times (inferred, not measured). So:
   land at a quiet point (the Sunday-night park, or before lanes resume), and have the integrator
   do the first warm build of all three arches right after pushing, so lanes merging master hit
   warm entries. Pre-install 1.100.1 with the full target/component list on the host first. Keep
   1.92.0 installed.
5. **Follow-ups:** the `varargs-rust` retirement, the workaround re-probes, and the `ntoskrnl`
   `.text` delta, recorded as `stable-toolchain-plan.md` did for its own migration.

## 5. Exit criteria for the bump commit

- `./vibeos-cli check` with 0 NEW findings, and `./vibeos-cli check-tooling` green: the tripwire
  test is replaced, not skipped.
- FULL `./vibeos-cli gate` on all three arches, **twice**, on a clean tree, including the WoW64
  ladder on amd64 and arm64: the first with cold builds (incremental output from 1.92 must not mask
  anything), the second with `--clean` builds from the cell cache. It was three until 2026-12-26
  (control-plane). In place of the third, every arch needs a clean comparison of two builds
  (`--artifact-store-verify`, and all linked images by SHA-256) before the bump lands. amd64
  (`20261226-102837-fUj0NN`), i386 (`20261226-151749-O02qSG`) and arm64 (`20261226-172906-J0uj7j`,
  against the fill `20261226-164740-8fN6ze`) each have one with 0 differences.
- Before the first gate, amd64 and arm64 boot with 1.100 on the final commit, arm64 with the WoW64
  lanes as well. A comparison of two builds shows that they are the same, not that they work: arm64's
  was clean, and its images stopped at winlogon's first user callback (`20261226-181244-rLhEMi`). The
  32-bit ladder then found a moved gdi32 (`20261226-203405-hZIgfa`).
- Between the two gates (lint-rs, 2026-12-24), one whole build from the
  cache per arch, with the cell cache on, at the gate's commit and with 200G free:
  `./vibeos-cli build --arch <a> --clean`, then `./vibeos-cli check --strict --scope arch --arch <a>`.
  Expected: nearly every cell a `cell-cache: hit`, and `scan_import_shadows` green without a
  "JUDGED ONLY N of M cells" line; that rule can judge a restored cell only if its last real link
  recorded what it needs, and a cold build with the final commit's toolchain linked every cell
  (`grep -c 'without link facts'` in its full.log is 0). Until this test has passed, the first gate
  starts from build dirs that didn't exist before, not from `--clean`. Needs lint-rs's
  `shadows-from-cache` on master; a run with that line goes to lint-rs.
- The miscompile battery (`rust-toolchain.toml`'s own condition): `scan_ud2`, `scan_captures`,
  `sacred_primitives`, `scan_self_recursive`, `rust_ub_deny` with no new sites, and
  `scan_flex_array_panic`.
- `./vibeos-cli difftest` green. In particular the cnt/msvcrt float harnesses, because i386 is now
  SSE2.
- The `layout-agnostic` readers from §3a item 1 show a non-zero unit count on a real 1.100 build
  (the fail-open check).

## 6. Rollback

Never rewind `master`. Roll back by sending the integrator a merge of the `git revert` of the bump
commit: the `channel` line plus the lint fixes, which are valid on 1.92 anyway. §3a work is
layout- and version-agnostic, so it stays in. The 1.92 entries are still in sccache and the
artifact store unless evicted, so a prompt rollback is warm. The retirement does not roll back
with the bump: it was landed and gated separately. Triggers: any gate classification that
reproduces on 1.100 but not on the parent commit, or a miscompile tripwire firing.

## 7. Open questions for the user

1. **Bump before retirement at all?** The only stable route is moving every kernel-ish i386 body
   (42+) onto `i686-kernel.json`, which grows the nightly surface for code that is about to be
   deleted. Recommendation: no, wait.
2. **An intermediate pin now?** 1.97.1 is installed. One `scan_i386_sse_abi` run under
   `RUSTUP_TOOLCHAIN=1.97.1` would show whether 1.93–1.99 still only *warn*. If so, a bump to
   1.97/1.98 can land before retirement and catch the layout and lint churn early. It does not
   bring C-variadic, though. Is that worth a second fleet relink?
3. Should dropping `-sse` from the i386 user-mode code be part of the retirement lane's definition
   of done (proposed), or its own lane?
4. Is the "last good 1.92" rollback window worth protecting from sccache eviction (for example by
   raising the cap for the bump week)?
