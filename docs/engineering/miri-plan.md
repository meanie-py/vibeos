# Miri plan (roadmap Phase 1, item 8)

**Status: SCOPING, 2026-12-12.** Nothing built or run. Miri is not installed on any local
toolchain. Every number is from reading the tree at `a8c07cc12c5` unless marked *inferred*.

**Summary.** Miri interprets Rust and stops at undefined behaviour as it happens:
out-of-bounds or misaligned access, use-after-free, aliasing violations, data races, and
invalid values. About 20 pure-Rust crates with 266 `#[test]`s, plus 3 C-free difftest
harnesses, are candidates for phase 0 with little or no change. The other 19 difftest
harnesses call a genuine-C oracle, which Miri cannot execute, so they need a Rust-only
`cfg(miri)` mode. Miri is nightly-only. That conflicts with the pinned-stable rule unless the
user accepts a dev-only nightly tool kept outside the build (open question 1).

---

## What runs on the host today

1. **22 difftest harnesses** (`sdk/lib/rust/*-difftest`), run by `vibeos-cli difftest` and the
   gate. 19 compile C through `cc` in build.rs. 3 are C-free: `bgrt-difftest`
   (`freeldr-rust/src/bgrt.rs` via `#[path]`), `serial-acpi-difftest`
   (`freeldr-rust/src/arm64_serial_acpi.rs`) and `rtl-sync-difftest` (`rtl-sync/src/{srw,atomics}.rs`
   against the `fake-nt` shim, five `std::thread` uses).
2. **Shipping crates with their own `#[test]`s.** 57 crates, 100 files contain `#[cfg(test)]`.
   Only 7 opt into the gate with `[package.metadata.difftest] host-tests = true`
   (`tools/vibeos-test/src/difftest.rs:51`): mmebuddy-macros, nlssort, winelist, unorm,
   strsafe, winerbtree, win32macros. The rest run only by hand. `slist`, `bitmap` and
   `largeint` carry Kani harnesses, but `cargo-kani` is not installed either.
3. **`rustconv difftest-contract`** grades the Rust through generated C wrappers in a
   subprocess. Its Rust side is always entered through FFI, so it is **not a Miri candidate**
   as built.

Pure-Rust crates with tests (grep counts; `unsafe` counts keyword occurrences):

| Crate | `#[test]` | `unsafe` | `asm!` | `extern` blocks | Note |
|---|---|---|---|---|---|
| slist | 23 | 79 | 9 | 0 | asm is `global_asm!` behind `cfg(not(any(test, kani)))` (`lib.rs:23-74`) |
| bitmap | 39 | 121 | 0 | 0 | Kani harness too |
| largeint | 27 | 18 | 0 | 0 | |
| splaytree / skiplist-rust | 16 / 7 | 45 / 24 | 0 | 0 | intrusive pointer structures, prime aliasing suspects |
| ntprintf / ntprintf_w | 38 / 28 | 16 / 17 | 0 | 0 | |
| utf8, network, mem, time, random, uniprefix, prefix, rtl-version | 21,17,10,10,6,2,1,3 | 10–36 each | 0 | 0–1 | |
| unorm, nlssort, winelist, winerbtree | 8,6,3,1 | 7–26 | 0 | 0 | already `host-tests = true` |

Those 19 crates sum to **266 `#[test]` attributes**. Next tier, which has real `extern`
blocks: `rtl-strings` (76 tests, 347 `unsafe`, 6 `asm!`, 17 extern blocks), `strsafe-rust`
(93 `unsafe`), `icuuc-rust` (94).

## Blockers, by kind

1. **Calls into C (the big one).** Miri cannot execute foreign code. 19 of 22 harnesses get
   their oracle answer from C in the same process. Miri's `-Zmiri-native-lib` is experimental
   and does not check what the C does to memory, so do not rely on it.
   *Fix:* add a `cfg(miri)` mode to each harness that runs **only the Rust candidate** over
   the harness's inputs, without comparing. Miri then checks for UB, not equivalence; the
   ordinary run keeps doing the equivalence check. `cfg(miri)` is a well-known cfg on stable
   and needs no feature gate.
2. **Libc and kernel shims.** Miri ships its own `malloc`/`calloc`/`realloc`/`free`/`abort`/
   `memcpy`/`memset`, so the `shim-ntk` style (pool = libc) works as written (*inferred* from
   Miri's documented shims; phase 0 verifies). **C-variadic calls do not**:
   `DbgPrint` in `cmlib-rust/src/hiveinit.rs`, `sprintf` in `freeldr-rust/src/fat.rs`, and
   one declaration in `inflib-rust/src/infcore.rs` stop Miri if they run. Defining a Rust
   variadic replacement needs nightly `c_variadic`. The real fix is the one AGENTS.md already
   requires: debug prints are `macro_rules!`, not extern calls.
3. **Inline assembly.** Miri cannot run `asm!`/`global_asm!`. In the candidates it is already
   behind `cfg(not(test))` (slist) or confined to the no_std panic handler (`cmlib-rust/src/lib.rs:48`),
   which the `#[path]` pattern never compiles. Phase 0 must check `rtl-strings`' 6 sites.
4. **Integer-to-pointer casts.** Translated C rebases pointers in integer arithmetic. A
   heuristic grep finds about 1 site each in `kbdimage.rs`, `section_pe.rs` and `hiveinit.rs`,
   8 in `cmcheck.rs`, 7 in `freeldr fat.rs`, 9 in `ndr_marshall.rs` and 13 in `ungif.rs`.
   Under Miri's default permissive provenance these are warnings, and under
   `-Zmiri-strict-provenance` they are errors. Run permissive and *count* the strict-mode
   failures per crate as a metric. Each one is a site for item 1 (reduce `unsafe`): use
   `with_addr`/`map_addr`.
5. **Aliasing model.** Translated code derives `&mut` from raw pointers that C freely
   aliases. Stacked Borrows will flag patterns that Tree Borrows accepts (*inferred*). Run
   `-Zmiri-tree-borrows` first and record Stacked Borrows separately. Either one finding UB
   matters even when today's binary works: it is a latent miscompile once LLVM uses `noalias`.
   The tree has paid for exactly this class before (the captures(none)/`write_volatile` saga,
   `lint_kernel`'s 1473 laundered stores).
6. **Windows widths.** The same trap as fuzzing (`parser-fuzzing-plan.md` Finding 1).
   `ntkrnl-sys`/`ntdll-sys` spell `ULONG` as `c_ulong`, which is 64 bits on x86_64-linux, and
   have no size assertions. Miri would happily interpret code with the wrong layouts, so
   harnesses keep the Windows-width shims.
   *Possible shortcut, not verified:* Miri can interpret for a foreign target, so
   `cargo miri test --target x86_64-pc-windows-gnu` (or `i686-pc-windows-gnu` for kbdimage32
   and rpcrt4-ndr32) would give real Windows layouts with the real `-sys` crates and no shim.
   Phase 3 tests whether Miri's Windows-target std shims cover a test harness.
7. **`extern "system"`.** Not a blocker. It is the C ABI on Linux targets, and Miri resolves
   calls through `extern` declarations to `#[no_mangle]` Rust definitions in the crate graph
   (*inferred*). That matters for cmlib, whose 13 modules call each other that way. Miri
   cannot check stdcall decoration; that remains `scan_cc_mismatch`/`verify_ffi`'s job.
8. **Speed.** Miri runs orders of magnitude slower than native (*inferred*; measure in
   phase 0). Loops like kbdimage's `MUTANTS=300`, msvcrt's random cases and rtl-difftest's
   NLS sweeps must shrink under `cfg(miri)`, for example to the edge cases plus a fixed
   seeded sample.

## What Miri adds over what we have

- **UB that does not crash.** Guard pages and UBSan (difftest-contract) cover only the C side
  and allocation edges. ASan in fuzzing catches out-of-bounds and use-after-free but not
  aliasing, invalid `bool`/enum values, or misaligned reads that x86 silently tolerates.
  The last is the class `scan_misaligned_cast` was written for after 18 sites
  (`ca362388f38`), and Miri finds it dynamically, including on arm64-relevant paths.
- **Data races and weak-memory bugs in `rtl-sync`.** The SRW lock and keyed-event code is
  exactly where Miri's race detector and `-Zmiri-many-seeds` scheduling pay off. It
  complements `slist-loom`, which explores interleavings but does not check UB.
- **A per-crate "Miri-clean" flag** for the item-1 unsafe-density dashboard. Unsafe density
  says where the risk is; Miri-clean says which of it has been exercised.

## Toolchain decision (user)

Miri is a rustup component that exists only on nightly. It is not installed on any of the six
local toolchains (measured). The only sanctioned nightly is `.rust-nightly` =
`nightly-2025-12-14` (which has `rust-src`), used by the i386 kernel `*-cargo` cell, and that
cell retires with the i386 kernel in Phase 0.

Proposal: a **dev-only pinned nightly used only by `vibeos-cli miri`**, never by any build.
- The harness code needs no `#![feature]`; `cfg(miri)` is stable. `scan_nightly_surface`
  (`#![feature` in `sdk/lib/rust/**/*.rs`, `RUSTC_BOOTSTRAP` in cmake) therefore stays green
  without an exemption.
- Pin the date in its own file, not `.rust-nightly`, so retiring the i386 nightly does not
  drag Miri along. Bump it deliberately, as with the stable pin.
- Miri findings are fixed in the Rust and pinned by an ordinary stable test (or a lint rule),
  so **nothing that gates a merge depends on nightly**.

If the user rejects any nightly, this item cannot proceed. Kani needs its own toolchain as
well, so the same decision covers both.

## Plan

**Mechanize first.** Add `vibeos-cli miri [--only crate,...]`, with its decisions native in
`tools/vibeos-test/src/` beside `difftest.rs`. It reuses the difftest discovery and the
per-crate cargo plan (feature-unification rule) and adds a `[package.metadata.miri]` opt-in
(`enabled`, `flags`, `target`). It writes `summary.json` with per-crate verdicts, the first UB
report plus backtrace, the strict-provenance count and the wall time.

- **Phase 0: install, and run the 19 pure crates plus the 3 C-free harnesses.**
  - *Exit:* every one is either green under Tree Borrows or has its findings filed.
  - Per-crate Miri wall time is measured, which replaces every *inferred* speed claim here.
  - The `extern`-resolution and libc-shim assumptions (blockers 2 and 7) are confirmed or
    refuted on `rtl-sync-difftest`.
- **Phase 1: give the shipping-code harnesses a Rust-only `cfg(miri)` mode.**
  - Order by attack surface and unsafe weight: `rpcrt4-ndr-difftest` (`ndr_marshall.rs`,
    180 `unsafe`), `kbdimage-difftest`, `rtl-difftest` (rtl-strings), `cnt-difftest`, the
    msvcrt trio, then the audio harnesses.
  - *Exit:* every harness with a Rust-only mode is Miri-green or has filed findings.
  - Each UB class gets a lint rule or a written "no class" (precedent `ca362388f38`).
- **Phase 2: replay fuzz corpora.**
  - The minimized parser-fuzz corpora (`parser-fuzzing-plan.md` phase 1) become Miri inputs:
    PE, hive, FAT/ISO, INF.
  - *Exit:* each corpus replays clean or yields filed findings.
- **Phase 3: whole-crate and foreign-target experiments.**
  - Try `--target x86_64-pc-windows-gnu` against the real `-sys` crates (blocker 6).
  - If that works, it is the cheapest way to cover large translated modules without a
    shim per file.
  - *Exit:* a yes/no with evidence, and a crate count.

## Placement and cost

- Not in smoke. **Not in `vibeos-cli gate`**: it needs nightly and is slow. Its findings reach
  the gate as stable tests and lint rules.
- Run weekly at first, nightly once phase 1 is stable, with CPU leased through the
  `host-jobs` broker at the lowest priority.
- The host was saturated when measured (2026-12-12 23:39: 24 CPUs, load average 32.3,
  21 GB of 47 GB available).
- *Inferred* budget: phase 0's 22 crates at a few CPU-minutes each, under 2 core-hours per
  run. Phase 1 depends on how far the case counts shrink, so set a cap per harness
  (e.g. 15 min) and record overruns in `summary.json` instead of letting them run.
- API spend: **$0**. Disk: the Miri sysroot, about 1 GB (*inferred*).

## Open questions for the user

1. **Nightly:** accept a dev-only pinned nightly for `vibeos-cli miri` (and fuzzing, and
   Kani), outside every build and gate? Without it, item 8 stops here.
2. Is Tree Borrows the gating model, with Stacked Borrows advisory? Or are both
   required to be clean?
3. Should strict provenance be a ratcheted metric (count per crate, may only fall) under
   item 1, or a hard target?
4. Can Miri findings in another lane's module be fixed by whoever finds them (the AGENTS.md
   default)? Or do they go to the owning lane's queue?
