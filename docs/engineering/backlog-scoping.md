# Unranked backlog: what is still owed (scoping)

Status: SCOPING, 2026-12-12. Research only; nothing here is scheduled. Owner: none.
Corrected 2026-12-20: §5c is done (`bf534c90208` deleted both catalogs). §5a was wrong that no lockdep exists.
The other verdicts below still stand. **Done when** each row of the summary table is done or declined.

**Summary.** Most of the unranked backlog was overtaken by tools that the roadmap text never
learned about. §4c is done in another form: the kmtest conformance ratchet runs in every gate.
§7c is moot because the code it wanted to refresh has been deleted or rewritten in Rust. §5c was
worse than stale: its catalogs put **wrong** lines into failure triage, until they were deleted. What is still owed is
small:
- a runner for the ~700 host `#[test]`s and 24 Kani proofs that nothing runs (§4a/§4b);
- wider lock-order checking (§5a);
- 23 orphaned MSVC files that can be deleted (§11);
- in §12, only the GPU ladder (12c) lacks an owner.

Tree: `vibeos-guards` at `a8c07cc12c5` (origin/master). "Measured" means I ran the command or
read the file. "Inferred" means I reasoned from what I read and did not run it. No build, smoke
or paid tool was run.

---

## §4a Extract-and-Test Kernel Algorithms

**Roadmap says:** extract MM page tables, VAD AVL, pool free lists, handle table and PnP state
machine into `#[cfg(test)]` modules on the SList Kani/Loom template.

**What exists (measured):**
- **kmtest in-guest corpus, gated.** `tools/conformance-baseline/amd64/kmtest.txt` has 108 test
  rows with 128,861 passing assertions on amd64. It covers the roadmap's own targets against
  the real kernel: `ExPools`/`ExPool2` (pool), `ObHandle`/`ObReference`/`ObType` (handle table,
  refcounts), `RtlAvlTreeKM`/`RtlSplayTreeKM` (AVL), `ZwAllocateVirtualMemory`/`MmSection`/`MmMdl`
  (MM), `IoDeviceInterface`/`PoIrp` (PnP surface). Baselines exist for amd64, arm64 and i386,
  each also at `-smp2`.
- **Host differential harnesses.** There are 22 `*-difftest` crates under `sdk/lib/rust/`
  (rtl, rtl-sync, msvcrt, ucrt, rpcrt4-ndr, schannel-tls, dns-wire, …). `vibeos-cli difftest`
  discovers them from the workspace, and the gate runs them (`gate_bindings.py:54`). There are
  also 21 `rustconv difftest-contract` JSON contracts in `tools/rustconv/data/difftest/`, which
  grade shipping Rust against the genuine C.
- **Standalone algorithm crates already exist:** `avltable` (12 tests), `splaytree` (16),
  `handle` (2), `slist` (23 tests + 10 Kani proofs), `bitmap` (39 + 9), `largeint` (27 + 5).
- **The gap.** `grep '#\[test\]'` finds 840 tests in `sdk/lib/rust`. 131 are in difftest crates
  and run in the gate. **The other 709, in 51 crates, have no runner.**
  - `check-tooling` runs `cargo test` only for `tools/vibeos-{bench,test,build,codegen,lint}`
    (`tools/vibeos-test/src/tooling.rs:59`).
  - The only instructions are a manual `cargo test -p slist` in `agent-reference.md:460`.
  - This is the decay that `difftest.py`'s docstring describes: `rtl-difftest` sat 2/87 red
    because nothing ran it.

**Verdict: do, rescoped.** Hand-extracting MM/VAD/PnP algorithms is no longer worth it, because
kmtest exercises them in the real kernel against a Windows 11 reference column (`vibeos-cli
winref kmtest`). The cheap, real gap is the existing tests that nothing runs.

- **Deliverable:** a `unit` kind beside `difftest` in `tools/vibeos-test/src/difftest.rs`. It
  discovers every workspace member with a host-buildable `#[test]`, runs one cargo invocation
  per crate (the same feature-unification hazard difftest already handles), and is wired into
  `gate` next to `_difftest_once`. Crates that cannot build on the host are declared in
  `[package.metadata]` with a reason. A hardcoded skip list is not acceptable.
- **Size:** S–M. How many of the 51 crates even compile on the host is **unmeasured**; that
  number sets the size.
- **Exit:** the gate runs every host-buildable test crate; a test fails the gate when it
  regresses.
- **First step:** run `cargo test --no-run -p <c>` over the 51 crates and record which compile.
  This is a host build, and this scoping pass deliberately did not run it.

## §4b Property-Based Testing with Kani

**Measured:** there are 24 `#[kani::proof]` harnesses, in `slist` (10), `bitmap` (9) and
`largeint` (5), and nothing runs them. `cargo-kani` is not on PATH on this host, and no tool
or gate invokes it; the only mention is `cfg(kani)` in `vibeos-lint/src/rules/undeclared_cfg.rs`.
Loom has one crate (`slist-loom`), also unrun. The roadmap's 2026-12-10 docs-audit ledger
already lists "Kani expansion (§4b)… none started".

**Verdict: merge into Phase 1 item 8 (Miri).** Both run host-built Rust under an
analysis tool, and both need the §4a runner first. Expanding to the pool allocator and handle
table means modelling kernel state, which costs a lot and duplicates kmtest's ExPools/ObHandle
coverage.

- **Scope inside item 8:** a non-default `vibeos-cli check --kind kani` stage over the existing
  24 proofs, plus `slist-loom`. Install `cargo-kani` through `host-setup.md`. The stage fails
  loudly when the tool is missing; it must never skip silently.
- **Size:** S on top of §4a.
- **First step:** install Kani and run `cargo kani -p slist` once to learn whether the 10
  proofs still pass (unmeasured; they were last touched 2026-07-05, `8095fe1dfbf`).

## §4c Structured Kernel Test Framework

**Roadmap says:** expand "the existing 28 QEMU kernel tests" (serial dispatch loop), generate
tests from C test suites, add a per-commit regression gate.

**Measured:**
- **The 28 tests are stubs.** `sdk/lib/rust/ntoskrnl-rust/src/tests/stubs.rs` says so itself:
  every `NtTestX` prints `[TEST STUB]` and returns TRUE.
  - The `/TESTKERNEL` hook survives only as a C comment in `ex-rust/src/init.rs:4336-4345`, so
    the dispatch loop is never entered.
  - `tests/qemu/test_kernel.py` is a dead harness that would report 28 PASS if it ever ran.
  - The media builder still injects `/TESTKERNEL` (`tools/vibeos-test/src/media.rs:257`).
- **"Automated test generation from C test suites" is DONE as the conformance ratchet**
  (`docs/engineering/active-lanes/conformance-ratchet-quest.md`):
  - upstream's kmtest corpus built on llvm-mingw and run in the guest
    (`tools/payloads/kmtest`, 284/330/291-entry sweep lists for amd64/arm64/i386);
  - parsed by `tools/conformance/parse_kmtest_serial.py` and ratcheted against per-arch
    baselines;
  - an apitest ratchet beside it (`tools/conformance-baseline/amd64/apitest.txt`);
  - 46 Wine winetest payloads plus 35 `*winetestc` C-oracle twins in `tools/payloads/`.
- **The per-commit gate is DONE.** `gate` submits a `conf:<arch>` lane per arch unless
  `--no-conformance` is passed (`tools/vibeos-test/src/gate_run.rs:183,357`), and conformance
  fails loudly on a regression (`1deb5f551f0`).

**Verdict: already done.** Two small items remain:
1. **Remove the false-green stub harness:** `test_kernel.py`, `ntoskrnl-rust/src/tests/`, the
   `REACTOS_TEST_KERNEL` cmake option, the `/TESTKERNEL` media path, and the
   `agent-reference.md:549-558` recipe. `dispatch.rs` is a translation of `dispatch.c`, so
   deleting it **needs user approval** (AGENTS.md). Size XS.
2. **apitest baseline is amd64-only** (measured: there is no `apitest.txt` under `arm64/` or
   `i386/`). Ratchet apitest on arm64 too; skip i386, which §9 retires. Size S. First step:
   `vibeos-cli conformance --arch arm64` with the apitest suite and `--write-baseline` (check
   the exact flag in `tests/qemu/cli/conformance.py`).

## §5a Runtime Invariant Checking

**Roadmap asks for:** IRQL assertions, pool-tag validation on free, object type checks on
handle dereference, and lock-order (ABBA) validation.

**What exists (measured):**
- **Assertions are live kernel-wide.** `sdk/lib/rust/Cargo.toml:1546-1620` records the
  migration that turned on `debug-assertions` crate by crate, completed 2026-11-06 with
  freeldr.
  - Every translated `ASSERT`, the C's own IRQL asserts included, now reaches `RtlAssert` via
    `ntkrnl_sys::nt_assert!` (`ntkrnl-sys/src/dbgassert.rs:63`).
  - The same flag turned on rustc's UB checks, which found real alignment UB in hal-rust and
    in `ke/time.rs`.
- **Pool tag validation on free** is the C's own check, carried over:
  `KeBugCheckEx(BAD_POOL_CALLER, 0x0A, …)` on a tag mismatch (`ex-rust/src/pool/expool.rs:2002,2017`).
- **Object type checks on dereference** are NT semantics already
  (`ObReferenceObjectByHandle`'s `ObjectType` → `STATUS_OBJECT_TYPE_MISMATCH`, `ob-rust/src/obwait.rs:477`),
  and kmtest `ObType`/`ObTypes` grade them.
- **Opt-in hunting tripwires** (`ntoskrnl-rust/src/tripwire.rs`, 712 lines):
  - `SPECIALPOOL=<tag|*>`, which faults at the corrupting store;
  - `IRPTRACE` (IRP init/complete/free history on 0x44);
  - `MEMCENSUS`, `OBDENY`, `SVCFAIL`;
  - `BADCLOSE=1`, which names whoever closes a handle that isn't open;
  - the MM guard macros `mm_guard_trip!`/`mm_guard_trip_atomic!`, portable since 2026-10-04.
- **RAII lock/IRQL guards** (`ntkrnl-sys/src/guards.rs`: `IrqlGuard`, `SpinLockGuard`) are used
  at 109 call sites. `docs/engineering/irql-raii-conversion-queue.json` queues 134 more
  conversions.
- **Missing:**
  - **Lock-order validation beyond pushlocks and guarded mutexes.** Corrected 2026-12-20: lockdep does exist,
    `ntoskrnl-rust/src/ke/lockdep.rs` (since `0b90df06d64`, 2026-07-04), built with `vibeos-cli build --lockdep`. It catches
    self-deadlock and A→B / B→A order on pushlocks and guarded mutexes. Spin locks and ERESOURCE are not covered.
  - **A kernel Driver Verifier:** `vf-rust` is 164 lines of stubs (`VfIsVerificationEnabled`,
    `VfFail*`).

**Verdict: do, narrowed to lock-order validation.** IRQL checking at function entry and exit is
already Phase 1 item 3's job: `IrqlGuard<LEVEL>` typestate in `kernel-rust-idioms-design.md`
makes it a compile error rather than a runtime check, so merge it there. Driver Verifier is
not worth building for its own sake; its useful halves are `SPECIALPOOL` and `IRPTRACE`, which
already exist.

- **Deliverable:** a `LOCKDEP=1` tripwire. Extend the existing `ke/lockdep.rs`; don't write a second one.
  - Hook spin locks, guarded and fast mutexes, and ERESOURCE acquisition. The choke points are
    `guards.rs` and the exported `Ke*Acquire*`/`Ex*Resource*` bodies.
  - Key each lock class by its acquire-site PC, or by pool tag for pool-resident locks.
  - Keep a per-thread held stack and a global order graph.
  - On the first A→B / B→A inversion, print both stacks, symbolicated by the existing smoke
    triage. Do not bugcheck by default.
  - Include a `LOCKDEP_SELFTEST` that provokes an inversion at arm time, the way
    `SPECIALPOOL_SELFTEST` does.
- **Size:** M.
- **Dependencies:** none. Coordinate with the RAII queue, since every converted site goes
  through `guards.rs`.
- **Exit:** the self-test fires on all three arches. A smoke run with the tripwire armed boots to
  the desktop, either clean or with each reported inversion triaged into the bug registry.
- **First step:** list every acquire/release entry point. Count the `KeAcquireSpinLock*`,
  `KeAcquireInStackQueuedSpinLock*`, `ExAcquireResource*` and `KeAcquireGuardedMutex*` bodies in
  ntoskrnl-rust, and say which are `#[inline]` and so cannot be hooked centrally.

## §5c Boot Trace Catalog Expansion

**Roadmap says:** add debugcon trace points to IO/PnP/PS init, generate an amd64 catalog
("only i386 has 48"), and automate triage on boot failure.

**Measured:**
- **Both catalogs are dead.** `tools/rustconv/data/trace_catalog_amd64.json` (18 points) and
  `trace_catalog_i386.json` (44, not 48) were last touched 2026-03-11 (`15434cd8dea`). They cite
  `ke/amd64/krnlinit.rs:147-154` and `ke/i386/kiinit.rs`, and **neither file contains a
  debugcon write today**: `grep 0xe9|dbgcon|debugcon` finds nothing in either.
- **They now produce wrong triage.** `tools/vibeos-test/src/debugcon.rs` still decodes any
  debugcon bytes against the catalog on every failing smoke, and matches catalog characters
  against unrelated output.
  - Of 12,047 run dirs in `/tmp/vibeos-cli`, 9 `summary.json` files from 2026-12-04 to 12-10
    carry a `debugcon: CRASHED BEFORE: 'j' = KiSystemStartupBootStack() … krnlinit.rs:152`
    salient line. All 9 are HANG_TIMEOUTs.
  - In one of them (`20261204-213948-AMRocw-boot-amd64`), the serial tail shows the boot was
    deep in user-mode WOW64 GDI calls, far past kernel init.
  - The line was false in that run, and it lands in exactly the place agents read first.
- **Failure triage already exists** in other forms:
  - smoke auto-classification (`RUST_PANIC`/`BUGCHECK`/`HANG_TIMEOUT`/`KNOWN_FLAKE`);
  - hang CPU-state symbolication (`hang-cpustate.txt`);
  - `tools/boot_phase_report.py` for phase timing;
  - serial boot markers and the `ladder`;
  - `tools/coverage/` for executed-code maps.

**Verdict: drop the expansion, and fix the false triage now.** Both catalogs were deleted 2026-12-13 (`bf534c90208`).
- **Deliverable:** delete both catalogs and the catalog-matching half of `debugcon.rs`. Keep the
  raw debugcon bytes in the report (freeldr still writes debugcon, `freeldr-rust/src/frldr.rs:294`).
  If a catalog ever returns, it must carry a check that each `file:line` still emits its
  character, or the decoder must refuse it.
- **Size:** XS.
- **First step:** remove `trace_catalog_*.json` and make `load_catalog` return None, then
  confirm with `check-tooling`. It touches `tools/vibeos-test`, so it goes through the
  integrator.

## §7c Linux-Origin Subsystem Refresh

**Measured:** every target in the roadmap list is gone or rewritten, and most were never
Linux-derived.
- **NTFS, ext2, btrfs:** deleted from the tree in `14a0563b291` (2026-06-09, about 241K lines,
  "ntfs to be replaced by a Rust implementation later"). UDFS and NFS followed in `be5f5abf300`.
  Their provenance, from the deleted files' headers:
  - NTFS was ReactOS-original (Eric Kohl, "ReactOS Team 2002"), **not** a port of
    ntfs3/ntfs-3g as the roadmap claims;
  - btrfs was WinBtrfs (Mark Harmstone);
  - ext2 was Ext2Fsd.
- **Network stack:** `tcpip.sys`/lwIP were deleted in `3feaf6ca5f6` (2026-07-18, about 189K
  lines). They were replaced by `netstack-rust`, a smoltcp-based stack written in Rust
  (`smoltcp-netstack-design.md`).
- **USB:** every driver under `drivers/usb` has a Rust crate (`usbport`, `usbhub`, `usbhub3`,
  `usbxhci`, `usbehci`/`ohci`/`uhci`, `usbstor`, `usbccgp`, `usbaudio`). `usbxhci` was Rust from
  the start. None of it is a Linux port.

**Verdict: drop.** One residue is real: NTFS read support, if the daily-driver work (Phase 1
item 4) needs to read existing Windows disks. That belongs in Phase 1 item 2 (replace vendored C
with Rust crates) or item 4, judged against the existing pure-Rust read-only `ntfs` crate
(by a ReactOS developer; its suitability for no_std kernel use is **unverified**). It is not a
pipeline project.

## §11 Retire MSVC support (the tail)

**Measured:**
- **Orphaned MSVC-only sources:** all 26 files the roadmap lists are still present, and none is
  referenced by its CMakeLists. Checked per file against `CMakeLists.txt` in the file's
  directory and its parent. The list includes `cpprt`'s 4 `.cpp` and 2 `cpprt.s`; the
  `msvc.S`/`msvc.s` thunks of mshtml, oleaut32, rpcrt4, ks and vssapi, plus rpcrt4's
  `thunks-msvc.s`; and `msvc-thiscall.c` in ole32 and windowscodecs.
- **Upstream activity on them since the fork (`5213cf717cf`):** `git diff --name-only` against
  `upstream/master` (`9425bc51790`, 2026-12-05) shows that upstream touched only 3 of the 26:
  `drivers/ksfilter/ks/msvc.S`, `winetests/ntdll/msvc-x64.asm` and
  `sdk/lib/crt/except/amd64/cpp_alias.s`. The other **23 have not been touched in 10 months**,
  so deleting them carries little modify/delete risk.
- **The "CRT lane: delete when it finishes" gate is met.** msvcrt, ucrtbase, crtdll, msvcrt20
  and msvcrt40 have all been cargo cells since 2026-12-04 (`msvcrt-from-pieces-plan.md`).
- **`.github/workflows/build.yml` no longer exists:** it was deleted in `34d0ead5ce1`
  (2026-12-10) along with the other workflows. `CMakePresets.json` (23 `msvc` mentions) and
  `configure.cmd` remain.
- **`_MSC_VER`:** 720 tracked files outside `vendor/` and `*.md` (389 `.c`, 218 `.h`, 61 `.rs`,
  31 `.cpp`, …), 1,548 occurrences. I cannot reproduce the roadmap's "~589", because its method
  was not recorded.
  - 134 of the files are in `dll/keyboard`, which is uncompiled C kept as generator input for
    `rustconv.kbd_layouts` (`dll/keyboard/CMakeLists.txt:135-145`).
  - Many others are cohab-flipped dead C (inferred, not counted).
  - The 61 `.rs` hits are comments that quote C guards.
- **`strip_msvc_cmake` baseline:** empty (`tools/lint-baseline/strip_msvc_cmake.txt`, 0 lines),
  so no CMake regressions.

**Verdict: do the orphan deletion, then close §11.**
- **Deliverable:** one commit that deletes the 23 untouched orphans. Leave the 3 upstream-active
  ones until their module is translated or upstream stops editing them. Retire the `_MSC_VER`
  line item: it is not a goal, translating a file removes its guards anyway, and the keyboard
  C must not be edited by regex.
- **Size:** XS.
- **Exit:** `vibeos-cli check` is clean, and a gate shows no link change (`pe_equiv` on the
  affected DLLs is optional, because nothing references the files).
- **First step:** re-run the per-file reference check above against `git grep` across **all**
  `*.cmake`/`CMakeLists.txt` files, not just the local directory and its parent, then
  `git rm` the 23.

## §12 Final bosses: rest of

The status table in the roadmap is frozen at 2026-10-05 and shows every row as "proposed".
**Measured** current state:

- **12a Win10 export surface.** The census tool was built on 2026-10-10:
  `tools/win10_surface.py` (`22f22594238`, last touched `902c68ec086` 2026-12-08), with
  `reference`/`stubs`/`verify`/`gap`.
  - It lined out 16,874 dormant stubs plus 124 data exports across 226 specs, behind
    `-version=0xA00+`.
  - Its first `gap` run, over 38 apps and 2,385 images, found 474 missing functions
    (`modern-windows-compat-roadmap.md:60-90`).
  - The roadmap's docs-audit ledger (line 696) still calls the census "not done", which is
    stale.
  - **Remaining:** burning down the ranked gap. The api-set DLLs (`api-ms-win-crt-*`, imported
    by 15 of the 38 apps) are the biggest single item.
- **12b Modern drivers.** These are in progress:
  - NVMe since 2026-10-06;
  - an NDIS 6 miniport core running stock Intel and Realtek drivers (2026-10-14);
  - WDI Wi-Fi on Realtek's stock RTL8821CU driver with our own WPA2 supplicant (2026-10-15);
  - Storport re-ported in Rust (2026-10-16).

  **Remaining:** KMDF on real third-party drivers, the Vista audio stack (`mmdevapi` is
  unbuilt), HID-over-I²C/SpbCx, UMDF and a StorPort miniport path.
- **12c Real GPU.** **Not started.** There is no `dxgkrnl`, viogpu or KMDOD crate, and no
  commit mentions WDDM or XDDM since 2026-10-05. Phase 1 item 5 (virtio-gpu, Vulkan in VMs)
  comes before it in the plan.
- **12d Chrome.** Rungs 1–3 pass (rung 3, a painted window, on 2026-12-10,
  `20261210-050135-Fr7BJB-smoke-amd64`). Rung 4, the sandbox, is an active quest:
  `active-lanes/chrome-sandbox-quest.md` has 13 steps, the latest fixed 2026-12-04, and recent
  commits `d0003133856` and `abacd92cf40`. Rung 5 (GPU) waits on 12c.
- **"Blocked by: amd64 booting on real hardware at all (the 7010)" is stale** (fixed in the roadmap
  2026-12-13). The bench is an
  **OptiPlex 9020**, not a 7010 (`docs/engineering/optiplex-bench.md`; it took over the bench on
  2026-10-09). It boots amd64 to `shell ready` in about 2 minutes, measured 2026-10-10, with 32 GB
  in use, and also with `pcix.sys` since 2026-10-12.

**Verdict: split.**
- 12a, 12b and 12d are not "no slot" items: each has a live owner or a ranked queue. Merge 12a
  and 12d into the research-win11 lane and Phase 1 item 7 (Windows 11 retarget, which already
  owns the API surface). Merge 12b into Phase 1 item 4 (daily driver on the bench).
- **12c is the only true backlog item.** Size XXL. It depends on Phase 1 item 5. Its first rung
  is unchanged (XDDM, AMD's XP x64 driver), but that card needs a bench check first.
- **First step for 12c:** confirm that the 9020 has, or can take, the HD 5450 (it is a
  low-profile SFF; **unverified**). Then add a `vibeos-cli` hardware note to
  `optiplex-bench.md`. The QEMU-first oracle (KMDOD in QEMU, then viogpu) needs no hardware, so
  it can start the moment item 5 lands.

---

## Summary table

| Item | Verdict | Size | First step |
|---|---|---|---|
| §4a Extract-and-test | **do, rescoped**: run the 709 unrun host `#[test]`s (51 crates) in the gate; drop hand extraction (kmtest covers it) | S–M | `cargo test --no-run` per crate to measure host-buildability |
| §4b Kani | **merge into Phase 1 #8 (Miri)**: one analysis stage over the 24 existing proofs + slist-loom | S | install cargo-kani, run `cargo kani -p slist` |
| §4c Kernel test framework | **already done** (kmtest/apitest/winetest ratchet, gated by default); delete the stub `test_kernel.py` harness (user approval for `dispatch.rs`); arm64 apitest baseline | XS + S | ask approval to remove the `/TESTKERNEL` stubs; write the arm64 apitest baseline |
| §5a Runtime invariants | **do, narrowed** to extending lockdep to spin locks and ERESOURCE; IRQL → Phase 1 #3 typestate; asserts/pool tags/ob types already live | M | list the acquire/release choke points and which are `#[inline]` |
| §5b Differential testing | already done (roadmap says so) | — | — |
| §5c Boot trace catalog | **done** 2026-12-13 (`bf534c90208`): the stale catalogs are deleted; expansion dropped | — | — |
| §7c Linux-origin refresh | **drop** (targets deleted or Rust; NTFS was never Linux) | — | (NTFS read, if needed → Phase 1 #2/#4) |
| §11 MSVC tail | **do, then close**: delete 23 upstream-untouched orphans; retire the `_MSC_VER` line item | XS | repo-wide reference check, then `git rm` the 23 |
| §12a/b/d | **merge**: 12a+12d → Phase 1 #7/research-win11; 12b → Phase 1 #4 | — | — |
| §12c Real GPU | **keep as backlog**, after Phase 1 #5 | XXL | confirm the 9020 can host the HD 5450 |

## Stale roadmap statements (for the control plane to apply)

1. §4 intro (line ~200): "Current testing: QEMU smoke tests + Rust host tests (unit + Kani +
   Loom)". The host unit, Kani and Loom tests are not run by any tool. The real correctness
   signals are smoke, kmtest/apitest conformance, difftest and modrun, none of which the line
   mentions.
2. §4 header (line 198): the link text `asm-safety-design.md` points at
   `kernel-rust-idioms-design.md`. It also calls `test_kernel.py` "the existing QEMU ring-0
   harness", but that harness is 28 stubs behind a dead hook.
3. §4c (line 223): "The existing 28 QEMU kernel tests use a serial dispatch loop". They are
   stubs that never run (`ntoskrnl-rust/src/tests/mod.rs`). The kmtest ratchet replaced them.
   "Per-commit regression gate" is done (`gate` runs `conf:<arch>` by default).
4. §5 intro: "semantic plateau is approaching". It arrived, and §5b's tools plus kmtest are the
   response. The "154 wrong values" framing is from March.
5. §5a: IRQL assertions, pool-tag validation on free and object type checks already exist (armed
   `debug-assertions` 2026-11-06, `expool.rs:2017`, `obwait.rs:477`). Only lock-order validation
   is missing.
6. §5c: "only i386 has 48 trace points". An amd64 catalog exists (18 points); i386 has 44.
   Neither matches the source any more, and both emit false triage lines in smoke summaries.
7. §7c: "NTFS driver… is a port from Linux's ntfs3/ntfs-3g". It was ReactOS-original, and it
   was deleted 2026-06-09 (`14a0563b291`), as were ext2 and btrfs. The lwIP/tcpip stack was
   deleted 2026-07-18 (`3feaf6ca5f6`); netstack-rust (smoltcp) replaced it. The USB stack is
   all Rust.
8. §11: "`.github/workflows/build.yml` (its `build-msvc` jobs)… left as upstream ships them". It
   was deleted 2026-12-10 (`34d0ead5ce1`). "~589 `_MSC_VER` sources" does not reproduce:
   720 files and 1,548 occurrences, 134 of the files uncompiled keyboard generator input.
   "CRT lane: delete when it finishes": the CRT five are cargo cells (2026-12-04).
9. §12 status table "Status (2026-10-05): proposed" on every row: 12a's tool is built
   (2026-10-10); 12b has NVMe, NDIS 6 and WDI Wi-Fi working; 12d's rungs 1–3 pass (2026-12-10)
   and rung 4 is an active quest.
10. §12 and Phase 1 item 4: "OptiPlex 7010" (renamed 2026-12-13). The bench is an OptiPlex 9020
    (`optiplex-bench.md`). "Blocked by: amd64 booting on real hardware at all" is false: it
    boots to `shell ready` (2026-10-10).
11. Check-back ledger line 696: "Win10 import-gap census (12a…) … not done". It was done:
    `tools/win10_surface.py gap`.
12. Other docs carrying the dead harness: `docs/engineering/agent-reference.md:549-558`
    ("All 28 tests") and `docs/engineering/kernel-rust-idioms-design.md:255` ("The 28
    `test_kernel.py` tests boot a real kernel").
