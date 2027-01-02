# vibeos Roadmap — Future Enhancements

*"An operating system for nobody"* — built by AI, verified by compiler, stress-tested at kernel level.

Items below are drawn from ChatGPT planning sessions and ongoing work. Scoped with t-shirt sizes: **S** (days), **M** (1-2 weeks), **L** (weeks-months), **XL** (quarter+).

---

## Phase 0 — The near-term (recalibrated 2026-07-07)

The kernel + win32k + the core client-DLL/boot spine + the driver fleet are **~90–100% translated and boot to desktop on all three arches** (single source of truth: [`../engineering/rust-port-status.md`](../engineering/rust-port-status.md); completed history: [`vibeos-roadmap-complete.md`](vibeos-roadmap-complete.md)). So the near-term is **not** "finish the translation before this roadmap" — it's a deliberate interleave of *finishing the systemic unlocks* with *resuming translation*.

### Why priorities look "pulled forward" — the Fable window

**Claude Fable** (a higher-frontier model) was bundled in the subscription **through 2026-07-07**, so we used that window to have it tackle the hard systemic/enhancement work, **set the reusable patterns**, and prove concepts — pulling that work *ahead* of translation because a stronger model was briefly available and excelled. From today we are **Opus-only**: the job now is to **follow Fable's patterns** to land the burndowns/unlocks, then **resume translation as the through-line**. Priority *un*-shifts back to translation — *except* where a Fable-unlocked thread is high-value enough to see through.

**Fable-window ledger (HISTORICAL: state as of 2026-07-07, not updated; live status is in Tiers 1-4, the Check-back ledger and `rust-port-status.md`):**

| Thread | State | Disposition |
|---|---|---|
| ntoskrnl **crate-split** (build velocity) | ~63% (21 crates, monolith 456K→170K); ex parked on x86 hang; ke/mm remain | **continue** (Opus-doable) — [`../engineering/ntoskrnl-crate-split-plan.md`](../engineering/ntoskrnl-crate-split-plan.md) |
| **`--allow-multiple-definition`** elimination | spike + docs proven | **see through** (high value) — [`../engineering/build-system.md`](../engineering/build-system.md) |
| **DUMMY_PSEH** resolution | spike + docs, direction open | **see through** (high value) |
| **Doom on vibeos** / screen-painting / perf | showcase landed | done — winding down |
| **IRQL/spinlock RAII** audit | 0 leaks; 130 candidates catalogued | **park** — adopt incrementally ([`../engineering/archive/irql-raii-conversion-queue.md`](../engineering/archive/irql-raii-conversion-queue.md)) |
| **sync-instrumentation** (lockdep/waitdep/cswitchdep) | landed — cswitchdep all 4 phases done, lane closed 2026-07-11 (×3 arches, all 5 taps + decoder + farm) | keep as always-on tripwires; follow-ons in the ledger |
| the **linter suite** (ghost-tax Tier 1) | landed + 0-NEW gated | burn stock opportunistically |

### Tier 1 — Finish the high-value unlocks

- **DONE 2026-12-09: de-brand the desktop (user ask 2026-11-29, for the 12-05 weekend).** The taskbar Start
  button still shows the ReactOS logo, and the desktop background still says "ReactOS".
  Replace the logo with the 💫 emoji and the name with "VibeOS v0.0.1".
  - Starting points: explorer's Start bitmap `IDB_START` → `res/bmp/143.bmp` in
    `base/shell/explorer/explorer.rc`, the desktop version text painted by win32k's desktop
    code, and the version strings, which winver and shell32's About box also read.
  - Search for every user-visible "ReactOS" on the boot-to-desktop path first.
  - The smoke marker and screenshots must still pass on all 3 arches.
  - **Done 2026-12-04 (graviton-spike):** 💫 Start button (143.bmp) and Start menu banner
    (158.bmp, Twemoji CC-BY 4.0), desktop text "VibeOS v0.0.1", ProductName VibeOS (winver,
    About), About version 0.0.1, NtBuildLab `22631.vibeos.0.<arch>fre`, and VibeOS in the en-US
    strings of shell32, msgina, winlogon, userinit and explorer. Kept: ReactOS copyright and
    authorship lines, and the `X:\reactos` system root, which the desktop text shows (renaming SystemRoot is a much larger change, deliberately not done). The arm64 test window (testgui) is "VibeOS ARM64 Test". **2026-12-09:** every language's .rc
    in those five modules says VibeOS (312), the boot menu titles say VibeOS, and the boot screen
    is back with a 💫 VibeOS logo (317). It had been missing on every arch since the February EX
    translation dropped `DisplayBootBitmap`/`FinalizeBootLogo`; restoring it also fixed bootvid's
    row step for uncompressed bitmaps. The logo screen is verified on screen on the non-/SOS entry;
    the default `/SOS` entry takes `DisplayBootBitmap`'s text-mode branch, smoke-green but not
    inspected. Still ReactOS: copyright.bmp (authorship).

- **`--allow-multiple-definition` elimination** — kill the load-bearing link flag categorically (spike proven; see the ratchet doc + `tools/scan_duplicate_symbols.py`). **2026-10-04: off for the five CRT DLLs** (`link_strict`, build-system.md) -- one Rust graph each, no C, no clang_rt; the pattern for the next modules (a module qualifies once its C is gone and its Rust archives are one graph).
  **Update 2026-12-20:** the flag is still global in `sdk/cmake/gcc.cmake` unless a module sets
  `VIBEOS_STRICT_LINK`. The native link guard (`tools/vibeos-build/src/link_guard.rs`) checks every
  link for duplicates.
  **Owner:** none. **Plan:** [`one-rust-graph-plan.md`](../engineering/one-rust-graph-plan.md).
  **Next:** its Tier 1, the 42 cargo bin + body modules. **Done when:** no Tier 1-2 binary has a
  duplicate Rust panic runtime on any arch, and the flag is gone from `gcc.cmake`.
- **DUMMY_PSEH resolution** — decide + execute the path off the SEH-is-dead-code hack across
  all arches (spike + open-question doc landed). **It does NOT block the system-cursor bug.**
  **Update 2026-09-23:** the cursor/icon block this note defended skipping now runs where
  upstream runs it (`co_IntInitializeDesktopGraphics`), on all arches. The skip was ours
  (`5802b15ed60`, 2026-03), not a C `_USE_DUMMY_PSEH` guard, and its stated reason was wrong.
  The thread does have a user-callback table: all three arches log
  `cursors/icons loaded at desktop-graphics init`, and the gates passed 9/9. The i386 hang
  the skip avoided was the padded `KAPC_STATE` copy that made threads read as suspended.
  `co_IntDeferredCursorsAndIcons()` remains as the fallback for a thread without a callback
  table.
  **Update 2026-12-20:** the direction is decided. The verdict doc converts raise contracts to
  `Result`, with real SEH for the FS drivers. Its step 1 (`MmTryProbeAndLockPages`) is done apart
  from a few callers, and its step 3 is done for cdfs and fastfat.
  **Owner:** none. **Plan:** [`dummy-pseh-verdict.md`](../engineering/dummy-pseh-verdict.md).
  **Next:** step 2, the same split for the probe exports. **Done when:** steps 1-5 are done and the
  raise lint holds at zero.

### Tier 2 — Systemic Rust-native fixes (above Wine-DLL translation)

- **⭐ Exported-symbol trampoline refactor** *(new; Size: M, mechanical)* — split every exported symbol into a snake_case **native `nt_foo()`** (plain Rust ABI, holds the logic) + a generated **`NtFoo` trampoline** that is the *only* place `extern "system"/"fastcall"/stdcall` lives. Done mechanically in Python across all ~1,700+ monolith exports (thousands fleet-wide). **This is the capstone of the ghost-tax "two copies of the truth" program**: internal callers hit the native fn, so there is no hand-written `extern` decl left to drift — it kills the ABI-mismatch bug class the crate-split flushes cross-crate, `scan_cc_mismatch` catches same-crate (316 baseline), and `verify_ffi` guards (161). Also the natural substrate for idiomation (§3) and for **generating** crate-split's cross-crate decls instead of hand-writing them — so do it *aware of* the crate-split. **Re-scoped 2026-07-25 — Size is L-XL, not M: the real surface is 24,823 `#[no_mangle]` exports fleet-wide** (the ~1,700 figure was ntoskrnl-only, and is accurate for it; win32k alone is 3,788). It also cannot be an edit campaign over the decls that exist — it must GENERATE them from one authority and retype call sites in the same pass. Two shortcuts were probed and closed as dead ends (decl-follows-def bakes in wrong ABIs; `verify_ffi`'s 6 ABI findings are correctly baselined local shims, not bugs) — see the warnings-burndown lane plan, 2026-07-25, before restarting.
  **Update 2026-12-20:** the `scan_cc_mismatch` baseline is 14 and `verify_ffi` is 160. The
  generator and a one-function pilot (`EngMulDiv`) landed in `d6554669ee8` (2026-12-12). The broad
  refactor is Phase 1 item 3 and starts after the i386 retirement.
  **Owner:** none. **Plan:**
  [`export-trampoline-design.md`](../engineering/export-trampoline-design.md),
  [`kernel-rust-seams-design.md`](../engineering/kernel-rust-seams-design.md). **Next:** seams step
  2, generate `ntos-api` for one leaf pair (lpc). **Done when:** every kernel crate calls its
  neighbours through generated declarations and the PE export tables are unchanged.
- **msvcrt / ucrtbase from pieces** *(DONE: ucrtbase 2026-10-03 -- no Microsoft source or headers left; all five CRT DLLs are cargo cells that link no C since 2026-12-04, and `sdk/lib/ucrt` is gone)* — the CRT floor was ~581 `.c`. Rather than translate it from scratch, **assemble** the Rust CRT from what already exists — `cnt-rust` (libcntpr kernel CRT subset) + the 39-crate `rtl-rust` umbrella — and NT-ify the gaps. Displaced the last big userland C floor. **ucrtbase now links Rust**: its shared TUs live in `crt-shared-rust` and it links `crt-shared-cargo`, deliberately NOT msvcrt's archive — those two collide with ucrtbase.spec on 891 names of which only 35 are ours, so the obvious wiring would have silently shadowed 856 genuine Microsoft UCRT bodies under `--allow-multiple-definition`. the `verify_ucrtbase_cohab` lint gates it; see rust-port-status.md's CRT row.
- **ntoskrnl crate-split continuation** *(Size: M; moved to Phase 1 item 3, 2026-12-11: less pressing since the slow builds were fixed by other means)* — ~~debug + land **ex**~~ (landed: `kernel-rust` links `ex-rust`), then split **ke** and **mm/ARM3**; then **win32k** (flat 257K single crate, textbook USER/GDI seam, `freetype` a free leaf — one coordinated pass in a quiet window). Detail + recipe: the crate-split plan.
  **Owner:** none. **Plan:**
  [`ntoskrnl-crate-split-plan.md`](../engineering/ntoskrnl-crate-split-plan.md),
  [`kernel-rust-seams-design.md`](../engineering/kernel-rust-seams-design.md). **Next:** split mm
  (with ARM3), then ke, as seams step 3. **Done when:** ke, mm and win32k build as separate crates
  with the same exports and a green smoke on every arch.

### Tier 3 — Resume translation (the through-line)

**Update 2026-12-20: the translation queue below is finished.** `9ee51e0a736` (2026-12-19) measured
871 live C lines in 15 files for the core, and none for DirectX or the apps. Every module the table
and the two paragraphs under it name as a target has a Rust crate (netkvm builds through
`netkvm-cargo` over its vendored source). The text below is the July queue, kept for its history.
What is left is the last 15 files, grading, and keeping up with upstream (§7a, §7b).
**Owner:** none. **Plan:** [`rust-port-status.md`](../engineering/rust-port-status.md) and
[`core-residue-tail-plan.md`](../engineering/active-lanes/core-residue-tail-plan.md). **Next:** port or
classify the 15 files. **Done when:** `port-audit` shows no live C that is ours and unexplained.

Genuine remnants only — the boot path is already Rust. Measured 2026-07-07 from `media/doc/WINESYNC.txt` provenance + `wine/`-subdir + the live `*-rust` crate set.

**ROS-native userland — ~140 components, ~240K native LOC (the priority queue).** Batched by shape for rustconv (a name-collision caveat: a few like `smss`→`smss-csrss` are already done; the count is a mild over-estimate):

| Batch | Top targets (native LOC) |
|---|---|
| **Winsock / net client** | ws2_32 (14K) ✅, wshtcpip ✅, ws2help ✅, mswsock ✅, wshirda ✅ — all **cohab-flipped to Rust** (2026-07-17/18, recipe in the wshtcpip commit); **iphlpapi ✅** (FULL flip 2026-07-18 — all 11 TUs; only the generated `iphlpapi_stubs.c` is C), **dnsapi ✅** (FULL flip — all 8 TUs; `adns` staticlib + the one `dnsrslvr` MIDL interface stay C), **dhcpcsvc ✅** (FULL flip — all 12 TUs, the DhcpC* API + the ISC dhclient state machine; MIDL `*_c/_s/_stubs.c` + a varargs trampoline stay C), **netapi32 ✅** (FULL flip — the 7 RPC-stub tail landed 2026-07-18, completing 21/21 TUs; the long-standing "6 conflicting MIDL interfaces" blocker was a MISDIAGNOSIS — the real conflict was `<lm.h>` vs the WIDL stubs, field manual §9.108 — resolved with two bindgen islands via the new `TYPES_STEM` mechanism). **The winsock/net client batch is COMPLETE — every DLL in it is fully Rust apart from generated MIDL/spec stubs.** Remaining networking work is the services tier (dnsrslvr, wkssvc, browser, tcpsvcs, telnetd, wlansvc), the untouched client DLLs (wsock32, wlanapi, snmpapi, mprapi, ras*, netcfgx, netshell, wldap32), and the ~28K-line driver tier (ndis + the netkvm/e1000/rtl8139 miniports + ndisuio/netio/tdi) — the latter deliberately deferred as a real-NIC milestone, since netstack drives virtio-net directly and bypasses NDIS today. |
| **Setup / PnP / device** | devmgr (10K), netcfgx (9K), syssetup (9K), umpnpmgr (7K), newdev, msports |
| **Control panels (`dll/cpl`)** | desk (11.5K), sysdm (7.9K), intl (5.2K), mmsys (3.8K), timedate, access, main, usrmgr, powercfg, input — ~15 CPLs, uniform shape, very batchable |
| **Services (`base/services`)** | eventlog (3.5K), netshell (4.5K), svchost, wkssvc, dnsrslvr, audiosrv, wlansvc |
| **Security / auth** | msv1_0 (3.3K), samlib (2.4K), ntmarta (1.8K), aclui (5.7K), authz — completes the LSA/SAM chain already in flight |
| **Shell exts / apps / audio** | zipfldr, shimgvw, fontext, ntobjshex, stobject; console (3K), diskpart (9.3K); wdmaud.drv, mmdrv, the `*.acm` codecs |
| **misc system DLLs** | userenv (6.5K) ✅ (cohab-flipped 2026-07-18), psapi (1.7K), framedyn, hhctrl.ocx (5.2K), fmifs |

**Wine-derived userland — ~154 DLLs, ~1.05M LOC (lower priority than Tier 2).** kernelbase (41K, `kernelbase/wine/`), comctl32, comdlg32, ole32, oleaut32, gdiplus, riched20, urlmon, wininet, mshtml, jscript/vbscript, msxml*, windowscodecs, crypt32, wldap32, rpcrt4, the whole `dll/directx/wine/` stack. Re-implementing these from *current* Wine via an LLM pipeline (§7b) beats translating the frozen fork — that's why they sit below the native queue.

**Microsoft DDK storage class drivers — 3 drivers, ~90.5K LOC (added to the queue 2026-08-08).** `classpnp` (43.7K), `cdrom` (34.1K), `disk` (12.7K). Foreign-copyright but **ours**, and recorded as such in `vendor.yaml`'s `ours:` half. They are MS-PL, which the user ruled unwelcome on 2026-12-25 (Phase 1 item 10); MS-PL grants derivative works, ReactOS has already diverged them (13 of classpnp's 24 files carry local edits), and unlike WDF next door they expose no ABI that third-party binaries bind to, so there is no compatibility contract that would make owning them a liability. They were in no count before the classification sweep found them (task #62). Pointer-heavy IRP dispatch on the boot path for every disk, so they rank with the native queue rather than below it.

**Already translated (frontier boundary):** kernel/win32k, kernel32, ntdll, user32, gdi32, advapi32, secur32, shell32 (its C++ tail too: no `.c` or `.cpp` is left in its build), msafd, mlang, mscms, version, cabinet + the boot/server spine (winsrv, smss-csrss, lsasrv, samsrv, msgina, services, winlogon, userinit, explorer) + the driver fleet.

### Tier 4 — Debt burndown (gated at the door; burn opportunistically)

Every class below is already **0-NEW-gated** by `vibeos-cli check`; the *stock* is owed, none of it is urgent. Framework: [`../engineering/archive/ghost-tax-diagnosis-and-program.md`](../engineering/archive/ghost-tax-diagnosis-and-program.md).

- **`scan_silent_failures` (2006 on 2026-12-20: 1,975 unwraps, 30 loops, 1 swallowed `Err`)** — bare `loop{}` spins, `unwrap`/`expect`, swallowed `Err` in kernel/driver code.
  **Owner:** none. **Plan:** this entry. **Next:** take the 30 bare loops first. **Done when:** the
  baseline file is empty.
- **`scan_cc_mismatch` (14, was 316: `30510be01cf`, `025b3c25fe1`)** + **`verify_ffi` (160)** — ABI-decl drift; **largely retired for free by the Tier-2 trampoline refactor.**
  **Owner:** none. **Plan:**
  [`export-trampoline-design.md`](../engineering/export-trampoline-design.md). **Next:** clear the
  14, mostly in mscms-rust. **Done when:** both baselines are empty or hold only reviewed rows.
- **`lint_kernel` (a text baseline of about 600 sites on 2026-12-20; the old count of 1473 `write_volatile` no longer applies)** — **likely mostly obsolete**: the captures(none) miscompile it defends against is toolchain-fixed on LLVM ≥ 21 (rustc 1.92 / LLVM 21.1.3). Decision owed: retire-and-revert the defensive laundering vs keep as belt-and-suspenders (`tools/scan_captures.py` is the post-toolchain-bump tripwire).
  **Owner:** none. **Plan:** this entry. **Next:** the user decides, retire or keep. **Done when:**
  the decision is recorded here and the baseline is dropped or kept on purpose.
- **Duplicate-symbol cleanup after the link guard (2026-10-04)** — in this order:
  (1) ~~the ~160 kernel probe sites~~ DONE (bug registry, "Kernel user-pointer probes");
  (2) ~~delete the per-module `--allow-multiple-definition` copies~~ DONE (35 removed;
  browseui's upstream LTCG-only one stays); (3) **one Rust crate graph per binary**, so the Rust
  panic runtime stops being an allowed duplicate. Scope, inventory and tiers:
  [`../engineering/one-rust-graph-plan.md`](../engineering/one-rust-graph-plan.md).
  **Owner:** none. **Plan:** [`one-rust-graph-plan.md`](../engineering/one-rust-graph-plan.md).
  **Next:** (3), tracked with the Tier 1 flag entry above. **Done when:** the link guard allows no
  duplicate panic runtime.
- **IRQL/spinlock RAII (130 candidates)** — 0 leaks today; adopt hand-verified as files are touched (block-scope discipline — the "trivial" labels are ~50% wrong).
  **Owner:** Codex, with Phase 1 item 1. **Plan:**
  [`kernel-safety-adoption-plan.md`](../engineering/kernel-safety-adoption-plan.md). **Next:**
  convert sites as files are touched. **Done when:** no manual pair is left outside the types in
  `kernel-safety`.
- **Delay imports in cmake's C modules: move to lld `--delayload`** (filed 2026-12-20). Cargo cells link the ordinary import library plus
  `-Wl,--delayload=<dll>` (reactos-link `delay_import_lib`), so lld builds the delay tables and
  lists only the names a module uses: shlwapi→shell32 went 493→22, ole32→oleaut32 414→7.
  cmake's `add_delay_importlibs` still links `codegen delaylib`'s `lib<dll>_delayed.a`, ONE
  object holding every thunk, so a C module's delay table lists the whole DLL, and pulling one
  thunk defines all its names (the inetcpl StrChrW order hazard). Do the same in
  sdk/cmake/gcc.cmake, then retire `codegen delaylib` (tools/vibeos-codegen/src/delay.rs) and
  `pefixup --delayimport` once nothing links a `_delayed` library.
  **Owner:** rustconv-speedrun lane. **Plan:** this entry; the cell side is in
  [`rust-in-kernel.md`](../engineering/rust-in-kernel.md) ("Delay imports"). **Next:** gcc.cmake's
  `add_delay_importlibs` links `lib<dll>` plus `-Wl,--delayload=<dll>`. **Done when:** no module
  links a `_delayed` library and `codegen delaylib` is deleted.

---

## Phase 1 — after the remainder (decided 2026-12-11)

**Before Phase 1: the Rust 1.100 bump. Done 2026-12-27 (batch 536, `7df5166886d`).** `rust-toolchain.toml`
pins 1.100.1, and everything is built with it. Both gates were green (`20261227-022402-MHRmSV`,
`20261227-031739-VZQ3Jh`), and so were the installs (`20261227-033847-rI2JvV`, `20261227-034759-lUnHPe`).
32-bit user mode uses SSE2 (cut step 7, `162822783b0`). **Plan:** [`rust-1.100-bump-plan.md`](../engineering/rust-1.100-bump-plan.md).

**Order (user, 2026-12-11).** Everything above Phase 1 finishes first: the i386 kernel
retirement (§9; owner `research`, user 2026-12-20; done: the kernel was deleted on 2026-12-24,
and i386 user mode has SSE2 since cut step 7), then the Rust 1.100 bump (done 2026-12-27, above), and the Wine/DirectX
translation tail (Tier 3, §7b). Upstream tracking (§7a) runs alongside all of it. After
that, these items in this order (item 9 was added 2026-12-18):

1. **Make the kernel safe by construction (the Rustification quest).** Started early, on
   2026-12-14, in the weekday Codex lane; it runs in parallel with the Phase 0 tail.
   Design: [`kernel-safety-design.md`](../engineering/kernel-safety-design.md).
   - **Measure obligations removed, not the unsafe count.** A mechanical wave that moved
     stores behind unchecked closures was rejected (kept as `rejected/unsafe-pointer-stores`
     and as a census fixture): it cut dereference sites without making anything safer. The
     metric is now manual obligations per subsystem that a type has taken over: reference
     pairs, alloc/free pairs, lock pairs, raw string walks, `static mut`. Unsafe code is
     *meant* to concentrate in `kernel-safety` and `ntkrnl-sys`. The headline unsafe count
     only drops sharply at the ABI split (item 3), when migrated bodies become safe `fn`s.
     Absorbs SEH → `Result`/RAII (§3) and C-shaped → idiomatic Rust (§2c).
   - **Definition of done for each abstraction (four kinds of evidence):** compile-fail
     misuse tests asserting rustc error codes; Miri under Stacked *and* Tree Borrows;
     model proofs (Kani for arithmetic and resource balance; Loom for protocols we write
     ourselves, compiled against the production source via `#[path]`); and real adoption
     booted on all three arches.
   - **Phase A, the vocabulary: piloted for every kernel seam family (2026-12-14..16,
     batches 386–407):** counted strings (`UnicodeParts`, `CapturedUnicode`), `ObRef`,
     `PoolBox`, the six NT lock families (`SpinLock<T>`, `FastMutex<T>`, `PushLock<T>`, plus
     scoped guards for queued spin locks, ERESOURCE and guarded mutexes) with IRQL tokens,
     work items, timers/DPCs and APCs (`DpcRundown`: cancelled or finished before reclaim),
     interlocked accounting, a scoped PRCB view, dispatcher objects, typed PTE words with a
     paging-I/O MDL guard, typed UART MMIO, user-buffer capture over the fault-protected
     copy (with a `raw_user_access` lint), intrusive lists (insertion consumes a membership
     ticket), and IRPs (scoped dispatch, checked stack locations, a cancel-safe queue).
     About a dozen real bugs fell out, several inherited from the C (Ob name overreads, a
     terminator overrun, a use-after-free on relative reparse, lost references to nested
     link targets, a pageable read at DISPATCH_LEVEL, two accounting races).
   - **Phase A follow-up.** `scan_token_entries` restricts IRQL token creation to
     reviewed entry points. Native callers must still meet the actual IRQL contract.
     The keyboard and mouse class drivers use consuming pass-through. The I/O manager
     uses checked synchronous forwarding and completion unwinding. Extend these only
     where the lower stack obeys the same ownership contract. The i386 `ExInterlocked`
     export probe now measures register preservation around the call itself.
   - **MM core is open for individual pilots.** Start in `MiInsertVadEx`
     with checked address ranges. Then scope VAD search results to the locked
     process, distinguish working set lock modes and pilot read-only PFN access.
     See the [order and proof targets](../engineering/kernel-safety-design.md#mm-core-after-the-teardown-investigation).
     Keep these paths out of automated migration until each pilot has passed.
     Repeat amd64 `appstorm32` alongside the normal gates. Record crashes
     separately from launcher hangs. Keep the teardown investigation open.
     **Update 2026-12-20:** pilots for VAD ranges, VAD search scope, working set lock modes and PFN
     views landed on 2026-12-18 (`42d928e1dd3`, `6453d66520f`, `f75a5685bfa`, `cd84b6d61a7`).
     **Owner:** Codex. **Plan:**
     [`kernel-safety-design.md`](../engineering/kernel-safety-design.md#mm-core-after-the-teardown-investigation).
     **Next:** widen each pilot to its neighbours. **Done when:** the listed proof targets pass and
     the paths are open to migration.
   - **Implement `MmSecureVirtualMemory` / `MmUnsecureVirtualMemory` (size S to M).**
     Both are exported, but the first returns its argument and the second does nothing,
     as in the C. Start with one secured range in one private region; the first user is
     the attribute sections GDI shares with user mode. It changes VAD code, so it follows
     the MM pilot rules above. Still not started on 2026-12-20.
     **Owner:** none. **Plan:**
     [`mm-secure-virtual-memory-plan.md`](../engineering/mm-secure-virtual-memory-plan.md).
     **Next:** one secured range in one private region. **Done when:** GDI's attribute sections use
     it and its tests pass on every arch.
   - **Kernel-adjacent seams (Phase A, second ring).** The
     [first pilots and remaining obligations](../engineering/kernel-adjacent-safety-design.md)
     cover selected paths in each family. Broader adoption, KMDF parenting,
     ALPC-specific attributes and full adapter rundown remain open.
     - **win32k:** user-mode callbacks (`KeUserModeCallback`), where the classic Windows
       bug is a window or menu freed while a callback is out, so callback re-entry must
       re-validate typed handles; plus the USER lock and GDI handle, DC and surface
       ownership.
     - **The cache manager and file systems:** BCB pins and mappings (`CcPinRead`/
       `CcUnpinData`), FCB/CCB lifetimes, and FsRtl locks.
     - **Driver frameworks:** KMDF object parenting and lifetimes, NDIS
       `NET_BUFFER`/`NET_BUFFER_LIST` ownership, SCSI SRBs and USB URBs.
     - **Messaging.** LPC exercises the flat envelope. The ALPC send/receive
       exports (`NtAlpcSendWaitReceivePort` and `ZwAlpcSendWaitReceivePort`)
       are stubs. Track native transport, attribute and handle capture and a
       guest round trip before claiming ALPC coverage.
     - **User mode:** ntdll's loader lock, PEB/TEB and heap; WoW64 thunk marshalling
       (pointer width; `scan_wow64_handle_zext` covers handles).
       Track the [ARM64 WoW64 staging gap](#known-bugs--flakes-live-registry).
       Require a staged guest manifest and observed guest results to count
       the ordinary ARM64 ladder as covered. Report FEX separately.
     - **The HAL:** interrupt objects and DMA adapters.
     **Owner:** Codex. **Plan:**
     [`kernel-adjacent-safety-design.md`](../engineering/kernel-adjacent-safety-design.md),
     [`kernel-safety-adoption-plan.md`](../engineering/kernel-safety-adoption-plan.md). **Next:**
     the checked user buffers (adoption plan, family 1). **Done when:** each family has real
     adoption, not only a pilot. ALPC stays uncounted until its exports are implemented.
   - **Phase B, adoption: started.** The first codemods landed (`obref-codemod`: `156462d29f9`,
     `5b0305c91de`, 72 references; `pool-codemod`: `bca7aae8c52`, 34 temporaries). On 2026-12-19 the
     adoption plan counted 1,118 manual `ObDereferenceObject` sites in 48 crates and 2,610 pool
     sites in 92. On 2026-12-16, adoption was about 1%: 1,423 manual
     `ObDereferenceObject` against 6 `ObRef`, 2,970 `ExFreePool*` against 3 owned
     allocations, and 541 raw spin-lock acquires against 16 scoped uses. Frontier models
     design the idioms; then (1) a deterministic codemod in `tools/vibeos-codegen` rewrites
     the local pairs, (2) Luna/Haiku fanouts take the non-local tail, (3) a lint rejects new
     `unsafe` outside the library in migration batches, and (4) a frontier model reviews a
     5–10% sample of each fanout batch before it lands (that review is what caught the
     closure wave). Put the manual-versus-typed table on the progress dashboard.
     User, 2026-12-19: checked user buffers and checked sizes come first, after the work in flight.
     User-mode COM and heap ownership is a separate item, below.
     **Owner:** Codex. **Plan:**
     [`kernel-safety-adoption-plan.md`](../engineering/kernel-safety-adoption-plan.md). **Next:**
     land the `adopt-*` branches, then families 1 and 2. **Done when:** each family meets
     its "Done when" line in the adoption plan.
   - **User-mode COM and heap ownership (user, 2026-12-19: a separate roadmap item; unranked).** Types
     own COM references and heap blocks in the user-mode crates, as `ObRef` and `PoolBox` do in the
     kernel. Stages: one pilot type per family in one graded DLL; a codemod for the local pairs, on
     the pattern of `obref-codemod`; the other crates by count; a lint against new manual pairs. Two
     risks: a later drop point changes when an object is released, and Wine syncs get harder to port
     once bodies diverge.
     **Owner:** none. **Plan:** this entry. **Next:** a read-only count of manual `AddRef`/`Release`
     and `HeapAlloc`/`HeapFree` pairs per crate. **Done when:** what is left is a reviewed list and
     the lint is in `check`.
2. **Replace the vendored C with Rust crates.** Scoping: [`vendored-c-to-rust-crates-plan.md`](../engineering/vendored-c-to-rust-crates-plan.md). The 38 trees in `vendor.yaml` hold about
   1.5M lines of `.c`/`.cpp` on disk (2026-12-11; not all of it is built). The translation %
   does not count any of it. Use mature crates where they exist: zlib → zlib-rs, libpng →
   `png`, libjpeg → `zune-jpeg`/`jpeg-decoder`, FreeType → fontations (skrifa), mbedTLS →
   rustls, libxml2/libxslt → a Rust XML stack. Translate where none exists: ACPICA, WDF,
   vkd3d, symcrypt. FEX stays vendored: it is an emulator we drive, not OS code.
   The plan differs on two points: it translates libxml2/libxslt, because no crate fits, and it
   leaves ACPICA, vkd3d and symcrypt to user decisions (its open questions). Only zlib-rs is in so far.
   **Owner:** none. **Plan:**
   [`vendored-c-to-rust-crates-plan.md`](../engineering/vendored-c-to-rust-crates-plan.md).
   **What is left of zlib's C (2026-12-26):** the library itself ships nowhere. `vendor/zlib` goes when
   these are gone: minizip (4 files, 4,900 lines), still compiled into zipfldr and rapps, on top of
   zlib-rs; the host's cabman (`zlibhost`); `dbghelp_apitest`; vfdlib in rosapps, which the default
   build leaves out; and `zlib-difftest`, which wants the C as its oracle. Its headers are also
   on the include path of libpng, libtiff, windowscodecs and most cells. Separate copies of inflate, not
   from there: `dbghelp-rust` and `wininet-rust` (translated, could use the crate) and
   `vendor/freetype/src/gzip` (goes with FreeType). Not used yet: without std the crate skips its AVX2 and
   CRC instructions; with std adler32 is about 6 times as fast on the host.
   **Next:** P0, the groundwork (does each candidate crate build `no_std`). **Done when:** every
   tree in `vendor.yaml` is replaced, translated or kept by a recorded decision.
3. **Re-architect the kernel along Rust seams.** Scoping: [`kernel-rust-seams-design.md`](../engineering/kernel-rust-seams-design.md). The ntoskrnl crate split (Tier 2) belongs
   here. It still helps compile times, artifact reuse and seams, but the slow builds were
   fixed by other means, so it waits for this pass. Also here: the exported-symbol trampoline
   refactor (Tier 2, scoped; generator and pilot landed `d6554669ee8`), the core data-structure work (§6),
   and safe-Rust ownership of IRPs, MDLs and object references.
   **Owner:** none. **Plan:**
   [`kernel-rust-seams-design.md`](../engineering/kernel-rust-seams-design.md). **Next:** step 0
   (census baseline); its precondition, retiring the i386 kernel, was met on 2026-12-24. **Done when:** steps 0-5 of the design are
   done and proven as its table says.
4. **Real hardware as a daily driver, then self-hosting.** Scoping: [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). Install to disk on the OptiPlex
   9020, with NVMe, USB, networking and audio, and use it. Then build VibeOS on VibeOS.
   Absorbs §10 (kill the VM-only shortcuts).
   **Update 2026-12-20:** rung D0 is done (2026-12-13).
   **Owner:** none. **Plan:**
   [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md).
   **Next:** D1, the QEMU rehearsal of the real layout. **Done when:** D8 (a week of real use), then
   stage S4 (the tree builds on VibeOS and boots).
5. **GPU acceleration.** Scoping: [`gpu-acceleration-design.md`](../engineering/gpu-acceleration-design.md). In VMs first: virtio-gpu with a Vulkan path (Mesa venus, then DXVK
   for Direct3D). Real GPUs are §12c.
   **Owner:** none. **Plan:**
   [`gpu-acceleration-design.md`](../engineering/gpu-acceleration-design.md). **Next:** GPU phase 0,
   the one-day measurement. **Done when:** a Direct3D 11 app renders through DXVK on virtio-gpu in a
   VM.
6. **Untrusted-data parsing: audit, then divide and conquer (expanded 2026-12-16).** A
   project of its own, adjacent to item 1 and run in parallel with it. Its threat model is
   attacker-controlled bytes, and its main tool is fuzzing. Once the translation tail is
   done, this is where freed Claude lanes go: each format is an independent lane.
   - **Step 1: audit (one lane, read-only, a good weekend task).** Inventory every parser
     and rank it by where its bytes come from (network, disk image, user app, firmware), the
     privilege it runs at (kernel, service, app), and whether it is vendored C.
     Candidates: the PE loader, registry hives, FAT/CDFS/ext2 metadata, security
     descriptors and ACLs, LPC messages, the INF parser, win32k font loading, image codecs,
     tcpip/DHCP/DNS, ACPI tables, USB descriptors, SMBIOS. Scoping so far:
     [`parser-fuzzing-plan.md`](../engineering/parser-fuzzing-plan.md).
   - **Step 2: per-format lanes.** For translated parsers, build checked byte-view types over
     `&[u8]` plus a cargo-fuzz target, and use differential fuzzing against the genuine C
     where an oracle exists (PE, registry, FAT/CDFS, INF). Vendored C parsers (FreeType,
     libpng/libjpeg, zlib, lwIP) are handled by **replacement** under item 2, not
     hand-rolled views, so items 2 and 6 share the audit's inventory.
   - cargo-fuzz needs nightly. That's a checking-tools-only exception like Miri's; add
     cargo-fuzz to AGENTS.md's toolchain line when the first target lands. Each crash class
     becomes a static check (AGENTS.md step 5).
   **Update 2026-12-20:** the plan has the inventory; no fuzz target is in the tree yet.
   **Owner:** none. **Plan:** [`parser-fuzzing-plan.md`](../engineering/parser-fuzzing-plan.md).
   **Next:** phase 0 (toolchain and the cheap targets), after the user settles the nightly question.
   **Done when:** the plan's phase 2 runs unattended for a week.
7. **Finish the Windows 11 retarget.** The NT 10.0 build 22631 flip landed 2026-10-31
   (`558865d4c44`). What remains is the API surface in
   [`../engineering/modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md),
   measured against the Windows 11 reference VM ([`../engineering/winref.md`](../engineering/winref.md)).
   Owner: the research lane ([`research-win11.md`](../engineering/active-lanes/research-win11.md)).
   The import census is now `tools/codegen win10-surface` (`902c68ec086`).
   **Owner:** research. **Plan:**
   [`modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md). **Next:**
   the "Still owed" list in its hostapps bullet. **Done when:** the census has no ranked gap left
   that the target apps use.
8. **Miri: DONE for `kernel-safety` (2026-12-15).** Both aliasing models run in
   `check-tooling` on a pinned checking-only nightly (`.rust-miri`), alongside Kani and Loom
   for the same crate. Remaining: [the wider plan](../engineering/miri-plan.md), which covers
   host-built Rust (the difftest and unit-test targets).
   **Owner:** none. **Plan:** [`miri-plan.md`](../engineering/miri-plan.md). **Next:** phase 0 (19
   pure crates and 3 C-free harnesses). **Done when:** the plan's phases run in `check-tooling` or
   on a schedule.
9. **Retire the C from the tree: bindings, oracles, build tools (decided 2026-12-18).** Core
   reached 99% on 2026-12-18 (17,172 live C lines on master `4764afc837f`; 871 the next day,
   `9ee51e0a736`), so what keeps C in the tree is no longer translation work. Plan:
   [`retire-c-plan.md`](../engineering/retire-c-plan.md) (deletion conditions, order, pilot).
   Five things keep it, each with its own exit:
   - **Type bindings (bindgen).** Rust can't read C headers, so every struct, constant and
     signature shared with the rest of Windows needs a Rust definition with the exact C layout
     per arch. Today that is `ntkrnl-sys` (about 82K generated lines per arch, guarded by
     about 1,500 size and 9,500 offset assertions) plus about 1,600 per-module `types_*`
     islands, which duplicate the same types hundreds of times, drift from their generator
     (framedyn's SSE fix, 2026-12-17) and allow shadowing (the win32k `DIB_FUNCTIONS` stride
     bug, 2026-12-18; the grandfathered `scan_struct_vs_clang` rows, 172 on 2026-12-20). Exit: consolidate into a
     few shared, checked-in sys crates per header family (NT/NDK, Win32 user, kernel/DDK,
     COM/OLE) that are the source of truth, with the layout assertions kept. Generated files are
     never hand-edited: hand-written types live in sibling modules, and the generator takes a
     blocklist, not edit markers inside generated output. Regeneration is a deliberate act: a
     tool clones the upstream source (ReactOS `sdk/include`, Wine `include/`) at a pinned commit
     into a temp dir, runs bindgen, and shows the diff against the checked-in crate. Documented
     Win32 API types may come from Microsoft's `windows-sys`/win32metadata; ReactOS-internal and
     undocumented layouts (kernel internals, NDK) stay ours, and once we diverge from upstream
     the Rust definition is the only source of truth for them. A codemod moves module imports
     off their islands. The headers retire last, after this.
     **Owner:** none. **Plan:**
     [`bindgen-consolidation-plan.md`](../engineering/bindgen-consolidation-plan.md). **Next:** its
     stage 0 (hash check and census). **Done when:** no module keeps a private copy of a shared
     type.
   - **Retired C without a known Rust file.** `scan_retired_c_edit` fails a branch that fixes such C
     and not its Rust, but for 88 files of `tools/cohab-registry.json` (66 still on disk, among them
     `ntoskrnl/mm/section.c`, `ntoskrnl/ke/x86x64/cpuinfo.c` and four of consrv) no list names the
     Rust, so it prints a note only. The files:
     `~/vibeos-rust-staging/upstream-sync/retired-c-without-known-rust.txt`.
     **Owner:** none; whoever changes one adds its row. **Plan:** this entry. **Next:**
     `tools/codegen rust-notices --add <rs> <c>` for the kernel's. **Done when:** the rule has no
     file left to note.
   - **C oracles.** difftest, modrun and `c_oracle` grade Rust against the C it replaced. Exit:
     build oracles from a pinned "C baseline" commit instead of the live tree, then delete a
     module's translated C once its own tests stand alone. Deleting translated C changes the
     cohab convention and is the user's call, stage by stage.
     **Owner:** none. **Plan:** [`retire-c-plan.md`](../engineering/retire-c-plan.md). **Next:**
     stage 0, land `twin-oracle-root` and `port-audit-coverage`. **Done when:** oracles build from
     the C baseline and no translated C is left on disk.
   - **Upstream sync.** Tag a final C baseline (the ReactOS upstream commit it matches, plus the
     Wine version per Wine-derived DLL), then sync by porting diffs: the tool clones upstream into
     a temp dir for the full change, maps changed C files to Rust modules, and the port is graded.
     ReactOS and Wine are separate streams with separate cursors. **Owner:** upstream-sync. **Plan:**
     [`upstream-sync-plan.md`](../engineering/active-lanes/upstream-sync-plan.md). **Next:** the
     user reviews the plan and creates the C baseline tag. **Done when:** both streams sync from
     upstream history and nothing reads our copy of the C.
   - **C-era build tools.** ~~spec2def~~ (Rust since 2026-12-19, `ea7a6c4ebc6`), pefixup, `.mc`, widl, `.rc`, then the media tools.
     Together with the bindings, this is what lets the
     build become a cargo workspace that emits PE files (clippy, rust-analyzer and LTO across
     the OS; cargo-fuzz for the untrusted-data parsers of item 6; llvm-cov over the gates).
     **Owner:** lint-rs, after its broker work. **Plan:**
     [`tooling-rust-plan.md`](../engineering/active-lanes/tooling-rust-plan.md) ("Next lane: C-era
     build tools"). **Next:** pefixup, then `.mc`. **Done when:** no C or C++ host tool runs in a
     build.
   - **C-variadic trampolines.** They need not wait for Rust 1.100: `varargs-rust`'s `va_entry!`
     defines the same entry points in Rust on 1.92, and 20 shim files moved onto it on 2026-12-21
     (`9c573aa7054`, `2402160b1b7`); rustconv now writes `va_entry!` instead of a shim. The bump
     (C-variadic definitions are stable in 1.100; cut step 7, §9, cleared its i386 blocker) then
     retires the thunks.
     Vendored C is item 2.
     **Owner:** none. **Plan:** [`retire-c-plan.md`](../engineering/retire-c-plan.md)
     ("Trampolines") and [`rust-1.100-bump-plan.md`](../engineering/rust-1.100-bump-plan.md).
     **Next:** decide whether the other generated shims move onto `va_entry!` now
     (`tools/codegen va-entries` converts the forward shape) or after the bump, as retire-c-plan
     recommended. **Done when:** no `rust_varargs_shim.c` is left (51 on 2026-12-21; 71 the day
     before).

10. **Replace the MS-PL code (decided 2026-12-25).** The user: "the MS-PL is all
    targets for eventual replacement". The user gave no date; that nothing is deleted before a
    replacement lands, and that a check refuses new MS-PL code, were added by control-plane. Five trees are MS-PL: the filesystems CDFS
    (`drivers/filesystems/cdfs/LICENSE`) and FastFAT (`media/doc/3rd Party Files.txt:108-112`;
    upstream's licence at the imported commit, 16022c5, is MS-PL), and the storage class drivers
    cdrom, classpnp and disk (`license.txt` in each). Their translations ship: cdfs-rust,
    fastfat-rust, cdrom-rust, classpnp-rust and disk-rust. Nothing is deleted, and each Rust translation stays in use until its
    replacement has landed. A replacement must not derive from the MS-PL code: write it from the
    specifications (ISO 9660 and UDF for CDFS, FAT for FastFAT; SCSI/ATAPI and the Windows storage class
    interfaces for the class drivers) or take an existing driver under a licence we welcome.
    Since batch 529 (`be989c68988`), `vendor.yaml` marks all five as `license: MS-PL` with an
    `unwelcome:` reason and their Rust crates under `translations:`; FastFAT has its licence text
    in `drivers/filesystems/fastfat/LICENSE`; and the MS-PL check (`tools/vibeos-codegen/src/vendor_audit.rs`,
    `mspl_problems`) refuses MS-PL code that `vendor.yaml` does not list.
    **Owner:** none. **Plan:** this item. **Next:** a replacement for any one of the five.
    **Done when:** no MS-PL tree or translation of one is in the tree.

11. **Code with a licence that doesn't fit, or none (decided 2026-12-26).**
    - Code with no licence grant: Rust that is already translated stays where a compatible interface needs it
      (the user named ucrt, which has difftests), since another rewrite would only give Rust again; a vendored
      library without a grant is to be replaced. control-plane's reading, not the user's words: ucrt and the
      portcls file stay, UniATA goes on the replacement list, and the old code stays until its replacement works.
    - Five shared headers have no licence grant and are used beyond the storage drivers: `ddk/ata.h` (storage
      IDE and port drivers, freeldr), `ddk/acpiioct.h` (audio, USB xHCI and hub3, PCI, ACPI, an apitest),
      `ddk/wmilib.h` (wmilib, USB hub, storage IDE), `psdk/wmistr.h` (storage class drivers, WDF, the kernel's
      WMI and `ex/sysinfo.c`) and `ddk/wmidata.h` (storage class drivers, dmilib, the kernel's WMI and
      `ex/sysinfo.c`, i8042prt). **Owner:** none.
    **Owner:** none.
12. **Replace UniATA with the pciide/pciidex/atapi stack (control-plane, 2026-12-26).** The stack is in the tree
    and built as Rust, behind `build --ata-stack`. Its licences fit: the pciidex core and pciide are
    GPL-2.0, like vibeos; six chipset files are BSD-2-Clause and need their notices kept. It drives AHCI
    itself, with hotplug. Chips without code of their own use the generic driver, which is enough for
    the machines we target; legacy ISA IDE went with the native i386 kernel. In order:
    1. Copyright notices in the stack's Rust: `tools/rust-notices.tsv` lists every translated C file of it, the
       BSD ones included. **Done** (batch 550).
    2. Three boots with `--ata-stack`: amd64 on IDE and AHCI, arm64 on AHCI (the last recorded boot is from
       2026-10-09).
    3. Data: `ideprobe` and `idesum` on the new stack, with a disk over 2 TiB as well.
    4. DMA only on tested IDE chips, with UniATA's list (`dma_choice.rs`) and its boot options `/IDENODMA` and
       `/IDEDMA`. AHCI is not affected.
    5. Setup from CD on amd64: `txtsetup.sif` and the HighPoint rows of `hivesys.inf` follow the switch. *Done when*
       install-smoke passes on IDE and SATA, BIOS and UEFI, and the default build's still does.
    6. A gate lane on the new stack, so it doesn't go stale.
    7. Flush and write-through, counted at QEMU's disk as was done for UniATA.
    8. The OptiPlex: its DVD drive, then `idesum` on a spare SATA disk, which that machine doesn't have yet.
    9. The default for amd64 and arm64, with UniATA behind a switch. An installation made with UniATA must still
       start after the change.
    10. UniATA goes, after two weeks in which the new stack was the default without an open ATA bug.
    1 and 2 can go side by side, and 6 any time after 2.
    **Owner:** CRT. **Plan:** this item. **Next:** step 2. **Done when:** UniATA is out of the tree.
13. **Licence texts with the binaries (found 2026-12-31).** Many licences of the code we use (MIT, BSD, ISC, Apache,
    MS-PL, GPL, LGPL, most font licences) want their text passed on with the binaries. `THIRD-PARTY-NOTICES.md` is
    generated and checked, and since step 1 it is on both CDs and in an installed system. In order:
    1. The existing file and the texts of GPL 3, LGPL 2.1 and MS-PL on both CDs and in the installed system, a
       check of the finished CD that they are there, and a corrected `boot/bootdata/readme.txt`. **Done:** GPL 2 as
       well; `build-infra media-licences` refuses an image that lacks one (`boot/bootdata/CMakeLists.txt` has the list).
    2. The texts of the Rust crates we ship (the file has only their names) and of Rust's own library; `check` fails
       for a shipped crate without a text.
    3. The fonts, as entries in `vendor.yaml`; `check` fails for a font without one. Fixedsys Excelsior has no clear
       licence grant.
    4. A marker in `vendor.yaml` for what ships, the texts of its `ours:` entries, and the libraries FEX links.
    5. The copyright lines of our Rust that was translated from BSD and MIT files (376 files), out of
       `tools/rust-notices.tsv`, together with the notices run.
    6. The 163 C files and headers outside `vendor/` with a licence text of their own, as a list that may only shrink.
    **Owner:** none for steps 2 to 6. **Plan:** this item. **Next:** step 2. **Done when:** both CDs and
    an installed system carry the text for everything on them that needs one, and `check` finds a new
    dependency without one.

Unranked backlog (kept, no slot yet): testing infrastructure (§4a, §4c), runtime invariant
checks (§5a), MSVC tail (§11), and the rest of the final bosses (§12). Dropped 2026-12-12:
boot-trace catalog (§5c) and Linux-origin refresh (§7c).

---

## 1. SQLite-Backed Registry — DROPPED 2026-12-11

**Dropped (user, 2026-12-11):** an early idea to replace the hive format with SQLite.
Translating the registry (cmlib/configmgr) to Rust turned out not to be hard, so the hive
format stays. The design is in git history.

---

## 2. Rust Translation Pipeline Evolution — OVERTAKEN 2026-12-11

**Overtaken (user, 2026-12-11):** the translation will probably finish before this would pay
off. What it asked for mostly exists in another form: substrate closure and sealing (2a's
header reconstruction) and `rustconv crate-repair` (2b's auto-repair loop). 2c (idiomatic
Rust) moved to Phase 1 item 1. 2d (cross-model review) is dropped. The original text is in
git history.

---

## 3. SEH → Result/RAII Idiomation (Pipeline Stage 3)

**Part of Phase 1 item 1 (reduce `unsafe`) since 2026-12-11.**

Already designed, partially implemented. Transform `_SEH2_TRY`/`_SEH2_EXCEPT` patterns (which are dead code under DUMMY_PSEH) into proper Rust error handling.

**What exists:**
- `probe.rs` API: `probe_read_user`, `probe_write_user` → `Result<T, NTSTATUS>`
- SE (12 files, 62 sites) + OB (6 files, 35 sites) already migrated
- Pipeline: the `probe_migrate` library (its CLI entry was removed 2026-12-05)

**What's next:**
- Full SEH idiomation: function-level C+Rust paired transformation
- RAII guards for spinlocks, resources, object references
- `safe_copy_to/from_user` replacing bare `__try` blocks
- Dependency graph (SQLite cache) for function-level context
- Target PS subsystem next (13 files, heavy SEH usage)

**Size: L** — The infrastructure exists but applying it across all subsystems and handling the edge cases (nested SEH, cross-function exception flow) is significant work.

> **Note:** the `_rs()` output shape and the two-phase mechanical-breakout-then-idiomize structure are unified with §2c in [`../engineering/idiomatic-rust-idiomization-design.md`](../engineering/kernel-rust-idioms-design.md). Stage 3 (SEH/Result/RAII) and §2c (raw-ptr → idiomatic) are the same `_rs` de-transliteration seen from two angles.

**Update 2026-12-20:** "dead code under DUMMY_PSEH" no longer holds everywhere: Rust has real SEH
(`seh::try_except`) since 2026-09-26, and cdfs and fastfat use it.
**Owner:** Codex, as part of Phase 1 item 1. **Plan:**
[`dummy-pseh-verdict.md`](../engineering/dummy-pseh-verdict.md),
[`kernel-safety-adoption-plan.md`](../engineering/kernel-safety-adoption-plan.md). **Next:** the
checked user buffers, then the probe exports. **Done when:** no kernel path relies on a swallowed
exception and the raise lint holds at zero.

---

## 4. Testing Infrastructure Modernization

> **Re-scoped 2026-12-12 → [`backlog-scoping.md`](../engineering/backlog-scoping.md).** §4c is done in another form (the kmtest conformance ratchet runs in every gate; the apitest ratchet, `ntdll_apitest` on amd64, is not a gate stage yet); the "28 QEMU kernel tests" / `test_kernel.py` harness below is stubs behind a dead hook. §4a becomes "run the 709 host `#[test]`s (51 crates) in the gate"; §4b (Kani, 24 proofs, no runner) folds into Phase 1 item 8 ([`miri-plan.md`](../engineering/miri-plan.md)). The text below is the original 2026-07 framing.

> **Inline-asm safety — design → [`../engineering/asm-safety-design.md`](../engineering/kernel-rust-idioms-design.md#inline-asm-safety-companion-design)** (2026-07-16, Size: M). ~850 asm blocks split into two regimes: **pure** (barriers/atomics/portio — already Kani/loom-tested in `slist`) and **privileged** (CR/MSR/cli-sti/context-switch — `#GP` in ring 3, untestable in userspace). Three moves: (1) an **asm-constraint linter** (the `verify_ffi` of asm — cross-check instructions vs declared `options`/clobbers; catches the CMPXCHG16B-`rbx` under-declared-clobber class that cost a multi-hour 0x50); (2) **one-wrapper-per-instruction** consolidation (~850 sites → ~40 primitives) + prefer `core::arch` intrinsics; (3) test the privileged half by **shrinking the asm to its irreducible instruction** (test the pure logic, the trampoline lever) + the existing **QEMU ring-0 harness** (`test_kernel.py`) + extending the **`verify_sacred_primitives` "survived optimization"** gate.
> **Owner:** none. **Plan:**
> [`kernel-rust-idioms-design.md`](../engineering/kernel-rust-idioms-design.md#inline-asm-safety-companion-design).
> **Next:** move (1), the constraint linter. **Done when:** every asm block goes through a checked
> wrapper and the linter holds at zero.

Current testing: QEMU smoke tests (boot to desktop) + Rust host tests (unit + Kani + Loom). This is necessary but insufficient.

### 4a. Extract-and-Test Kernel Algorithms — Size: M

Many kernel subsystems are "just algorithms + data structures" wrapped in pointer manipulation. The logic can be extracted and tested in isolation:
- MM page table management (algorithmic core extractable)
- VAD tree operations (AVL tree, pure logic)
- Pool allocator free list management
- Object manager handle table (hash table + reference counting)
- PnP device node state machine

**Approach:** Create `#[cfg(test)]` modules that can run the algorithm layer without kernel context. Use the existing Kani/Loom pattern from SList as the template. AI can generate these tests in bulk — matching current behavior (including bugs) matters more than finding bugs at this stage.
**Re-scoped:** the host tests are still opt-in (`rustconv difftest`), not part of the gate.
**Owner:** none. **Plan:** [`backlog-scoping.md`](../engineering/backlog-scoping.md). **Next:**
`cargo test --no-run` per crate, to see which build on the host. **Done when:** the gate runs every
host `#[test]` that builds.

### 4b. Property-Based Testing with Kani — Size: M

Expand beyond SList. Good candidates for exhaustive verification:
- Pool allocator: allocation/free roundtrips, coalescing, alignment
- Object reference counting: no double-free, no use-after-free
- Handle table: insert/lookup/delete consistency
- Spinlock state machine: acquire/release pairing
**Owner:** none. **Plan:** [`miri-plan.md`](../engineering/miri-plan.md). **Next:** follows Phase 1
item 8. **Done when:** the existing Kani proofs run from one command.

### 4c. Structured Kernel Test Framework — Size: M

The existing 28 QEMU kernel tests use a serial dispatch loop. Expand:
- More subsystem coverage (MM, IO, PS tests)
- Automated test generation from C test suites
- Per-commit regression gate (CI-like, even if manual)
**Re-scoped:** done as the conformance ratchet. Left: the stub harness (`tests/qemu/test_kernel.py`,
`/TESTKERNEL`, `ntoskrnl-rust/src/tests/`) and an arm64 apitest baseline.
**Owner:** none. **Plan:** [`backlog-scoping.md`](../engineering/backlog-scoping.md). **Next:** ask
the user to approve deleting the stubs. **Done when:** the stubs are gone and
`tools/conformance-baseline/arm64/` has apitest.

---

## 5. Semantic Plateau Mitigation

> **Re-scoped 2026-12-12 → [`backlog-scoping.md`](../engineering/backlog-scoping.md).** §5a: IRQL asserts, pool-tag checks on free and object-type checks already exist; only lock-order (ABBA) checking is missing, as a `LOCKDEP=1` tripwire (**corrected 2026-12-20:** it exists for pushlocks and guarded mutexes since 2026-07-04, `03005aab455`, behind `vibeos-cli build --lockdep`). §5c is DROPPED: both boot-trace catalogs were stale since 2026-03 and put false `CRASHED BEFORE` lines into smoke triage, so they were deleted (2026-12-12).

The "semantic plateau" is approaching: compile success stops correlating with runtime correctness. The constant-fix work (154 wrong values!) is a preview — code compiled fine but used wrong values at runtime.

### 5a. Runtime Invariant Checking — Size: M

Add lightweight runtime checks that catch semantic bugs:
- IRQL assertions at function entry/exit
- Pool tag validation on free
- Object type checks on handle dereference
- Lock ordering validation (detect ABBA deadlocks)
**Left (2026-12-20):** `ke/lockdep.rs` records order for pushlocks and guarded mutexes only. Whether
ERESOURCE, fast mutexes and spin locks need it is not settled.
**Owner:** none. **Plan:** [`backlog-scoping.md`](../engineering/backlog-scoping.md) (§5a). **Next:**
list the lock types lockdep does not see. **Done when:** lockdep covers the chosen lock types and a self-test provokes an inversion.

### 5b. Differential Testing (C vs Rust) — Size: L

**Done in another form:** `rustconv difftest-contract` grades shipping Rust against the genuine
C on the host, and modrun runs a module against its own C in the guest (AGENTS.md, steps 5-6).
The shadow-C plan below is superseded.

For subsystems with both C and Rust versions available:
- Run both, compare outputs at function boundary
- Log divergences for investigation
- Use `--allow-multiple-definition` to keep C as shadow implementation

### 5c. Boot Trace Catalog Expansion — DROPPED 2026-12-12

Expand debugcon trace points beyond KE init:
- Add trace points to IO init, PnP enumeration, PS init
- Generate trace catalogs for amd64 (currently only i386 has 48 trace points)
- Automated triage reports on boot failure

---

## 6. Modernize Core Data Structures

> **Re-scoped 2026-12-12 → [`kernel-rust-seams-design.md`](../engineering/kernel-rust-seams-design.md)** (Phase 1 item 3). 6a is done (`Obf(De)ReferenceObject` and `HandleCount` are interlocked on every arch); 6b's pool lookasides are done and lock-free PFN lists are dropped unless profiling shows contention; 6c is dropped (NT wait objects and pushlocks already provide it).

**Part of Phase 1 item 3 (re-architect the kernel) since 2026-12-11.**

NT kernel internals use 1990s-era synchronization primitives. Some can be modernized without breaking the DDI contract.

### 6a. Atomic Reference Counting — Size: M

Object manager reference counting should use atomic reference counts everywhere instead of spinlock-protected increments. Already partially done (SList uses atomics). Extend to:
- `ObfReferenceObject` / `ObfDereferenceObject` — already atomic on amd64
- Handle table reference management
**Done** (re-scoped note above).

### 6b. Lock-Free / Wait-Free Structures — DROPPED 2026-12-12 (pool lookasides done)

Replace selected spinlock-protected structures with lock-free alternatives:
- MFN (page frame number) database: lock-free per-page state transitions
- Pool allocator lookaside lists: already interlocked SList (done!)
- PFN free lists: could use lock-free queues

**Caution:** NT spinlocks are deeply tied to IRQL semantics. Cannot casually introduce blocking primitives where IRQL raise was the synchronization model. Each replacement must preserve IRQL contracts.

### 6c. Futex-Style Primitives — DROPPED 2026-12-12

Replace kernel pushlock/fast mutex internals with futex-like wait primitives. This is a deep architectural change:
- Pushlocks already use a form of this (spin → wait transition)
- Real futexes need kernel wait queue infrastructure
- Benefits: better power efficiency (no spinning), cache-friendly
- Risk: high — changes fundamental synchronization model

---

## 7. Upstream Tracking + LLM Re-implementation Pipeline — Size: XL

Broader than just watching ReactOS commits — this is about keeping the entire dependency graph fresh without manual porting labor.

### 7a. ReactOS Upstream Patch Tracking

AI watches `reactos/reactos` commits, understands intent, ports patches to the Rust codebase.

- Monitor commits, parse message + diff for intent
- Map affected C functions to their Rust equivalents
- Generate Rust patch, run `cargo check` + smoke tests
- Human review gate before merge

**Risks:** Semantic drift — upstream commits may rely on subtle invariants the Rust rewrite no longer obeys. Pipeline must track subsystem contracts, not just syntax.

**The triage half of this is now a TOOL, not a reading habit: `tools/upstream_triage.py`**
(2026-09-26). It answers the one question that repeats per commit — *does this touch C that
no arch compiles any more?* — because that is what separates a bug we inherited from an
ordinary merge. It imports `port_audit.compiled_sources()` for the live set and
`vendored.load()` for third-party rather than re-deriving either, so it cannot drift from
the published coverage ledger.

Buckets, and a verdict is a READING ORDER not a work order: **ORACLE** (uncompiled C we
still have on disk → read against our Rust), **HEADER** (never a compile edge, but a struct
member added upstream moves every field after it and our Rust binds those), **MERGE**
(C we still compile), **VENDORED**, **TESTS** (`rostests`/`rosapps` — absent from the build
graph by CONFIGURATION, not because anyone translated them), **OTHER**.

That TESTS bucket is the whole reason to distrust a first number here: without it the tool
called **31 of 65** commits oracle hits, and 18 were driven entirely by
`modules/rostests/winetests/**`, so every Wine-sync commit looked like an inherited bug.
The real figure is **13 of 65**, and of those, three are comment/formatting-only
(`4ab7fb63af7` is literally "Initailize" → "Initialize"). Absence from the build graph is
evidence of translation only for code the build is SUPPOSED to compile.

**Queue in September** (65 unmerged, `merge-base..upstream/master`): 13 ORACLE, 26 HEADER, 8 MERGE,
5 TESTS, 13 OTHER. The ones named then have landed: `091855fc4f9` (i386 NPX ownership flush),
`396019984c9` (`CmpRemoveFromHiveFileList` and `CMHIVE::HiveRootPath`, ported in `4490bf2afb3`,
2026-09-26), the HIDCLASS fixes, and `[MSAFD][AFD] AcceptEx` (`e5742cb5cb3`, 2026-10-09). The HALX86
Legacy PC Arbiter merged 2026-09-30 (`92e60381ae4`); its Rust side is unverified.

**State 2026-12-20:** the merge base is `539b424a612` (upstream, 2026-12-02). The local upstream ref
is one commit ahead of it, and nothing was fetched for this check. The live queue is
[`flipped-drift-queue.md`](../engineering/active-lanes/flipped-drift-queue.md): 465 files whose C moved
after the Rust was written.
**Owner:** upstream-sync. **Plan:**
[`upstream-sync-plan.md`](../engineering/active-lanes/upstream-sync-plan.md). **Next:** land the
open Tier 5 batch and the manifest, so the user can tag the C baseline. **Done when:** the drift
queue is empty and new upstream commits arrive as ported diffs.

### 7b. Wine DLL Re-implementation in Rust — Size: XXL

**State 2026-12-20:** the framing below is from July. The Wine-derived DLLs in the tree are Rust
now (Tier 3), so what is left is keeping them at current Wine and taking in the absent DLLs.

ReactOS currently ships ported Wine code (user32, kernel32, gdi32, shell32, advapi32, msvcrt, comctl32, ole32, etc.) — hundreds of DLLs, millions of lines. This code is:
- C, ported from Wine's Linux/POSIX environment to NT
- Maintained as a frozen fork with manual backports
- Increasingly stale as Wine evolves rapidly

**The vision:** Delete the ported Wine C code entirely. Use an LLM pipeline (similar to rustconv but targeting user-mode DLLs) to re-implement from Wine's current source directly into Rust, with NT-ification done by the pipeline rather than by hand. The pipeline would:
- Read Wine's current C source for a DLL
- Understand the POSIX→NT translation patterns (Wine already has NT backend paths for many things)
- Generate Rust with proper NT API calls (NtCreateFile not open(), NtAllocateVirtualMemory not mmap())
- Apply NT-specific conventions (UNICODE_STRING, OBJECT_ATTRIBUTES, IRP-based I/O)
- Be quasi-repeatable: when Wine updates a DLL, re-run the pipeline against the new source

This turns Wine from a "port once, maintain forever" burden into a "regenerate on demand" dependency.

**Decided 2026-10-12: translate current upstream Wine, not ReactOS's copy, and bring the
DLLs ReactOS never pulled in as vendored C intake.** Plan, measured gap (377 absent DLLs,
260 of the useful ones import-closed at DLL level) and phases:
[wine-upstream-intake-plan.md](../engineering/wine-upstream-intake-plan.md). Gap tool:
`python3 tools/wine_gap.py --wine ~/src/wine`.
**Owner:** upstream-sync for the Wine stream; none for the intake. **Plan:**
[`wine-upstream-intake-plan.md`](../engineering/wine-upstream-intake-plan.md),
[`upstream-sync-plan.md`](../engineering/active-lanes/upstream-sync-plan.md). **Next:** phase 1, pin
upstream Wine, then the taskschd/webservices pilot. **Done when:** every Wine-derived module has a
recorded Wine version, and the useful absent DLLs are in.

### 7c. Linux-Origin Subsystem Refresh — Size: XL

> **DROPPED 2026-12-12 ([`backlog-scoping.md`](../engineering/backlog-scoping.md)).** NTFS, ext2 and btrfs were deleted (`14a0563b291`, 2026-06-09; NTFS was ReactOS-original, not a Linux port), lwIP/tcpip was replaced by the Rust netstack (`3feaf6ca5f6`), and USB is all Rust.

Same pattern for other code ReactOS imported from Linux and is now stuck maintaining:
- **NTFS driver** — ReactOS's NTFS implementation is a port from Linux's ntfs3/ntfs-3g. Rather than maintaining the C port, re-implement from current Linux source via LLM pipeline with IFS (Installable File System) NT-ification
- **ext2/btrfs drivers** — similar story
- **Network stack components** — lwIP or Linux TCP/IP pieces adapted to NT's TDI/WinSock kernel interface
- **USB stack** — portions derived from Linux USB core

The common theme: stop maintaining manual C ports of Linux code. Instead, build pipelines that can regenerate NT-native Rust implementations from current upstream source on demand.

**Size: XXL total** — Each subsystem is its own project. But the pipeline infrastructure is reusable — rustconv's architecture (tree-sitter parse → catalog resolve → LLM translate → postprocess → compile check) generalizes beyond ntoskrnl. The Wine DLL pipeline would be the largest single effort.

---

## 8. Homegrown Rosetta — WoW64 + FEX/TCG x86 Emulation — Size: XL

Run x86/x64 Windows binaries on ARM64 (and eventually RISC-V, LoongArch, etc.).

**Architecture — three layers:**

```
x86 app → wow64.dll (thunking) → X86Translator trait → host kernel
                                       │
                          ┌─────────────┼─────────────┐
                          │             │             │
                     FexTranslator  TcgTranslator   (future)
                     (ARM64 host)   (any host)
```

**Layer 1: WoW64 thunk auto-generation**
- Auto-generate thunk DLLs from ntkrnl-sys bindgen output (all types, all function signatures, all struct layouts per arch already available)
- For each Nt* syscall: classify params (scalar/pointer-to-struct/callback), generate layout converters, handle 32↔64-bit pointer translation
- Callbacks are the hard case but statically knowable from headers — generate trampoline table per function pointer type
- ReactOS already has partial wow64 infrastructure (wow64.dll, wow64win.dll, wow64cpu.dll skeleton)

**Layer 2: X86Translator trait — pluggable JIT backend**
```rust
trait X86Translator {
    fn init_process_context() -> TranslatorContext;
    fn run(ctx: &mut TranslatorContext, entry: GuestVA) -> ExitReason;
    fn handle_exception(ctx: &mut TranslatorContext, exc: &ExceptionRecord);
}

#[cfg(target_arch = "aarch64")]
struct FexTranslator;      // FEXCore JIT — fast, ARM64-only

#[cfg(not(target_arch = "aarch64"))]
struct TcgTranslator;      // QEMU TCG — portable to any host
```

**Layer 3a: FEX-Emu (primary, ARM64 hosts)**
- Custom IR JIT (x86 → FEX IR → optimization → ARM64 codegen), much faster than TCG
- **Already builds as PE DLLs** (`libwow64fex.dll`, `libarm64ecfex.dll`) with no Linux syscall layer
- Wine's WoW64 already uses FEX via a clean plugin interface (`BTCpuProcessInit`, `BTCpuSimulate`, etc.)
- Porting surface to VibeOS: ~500 lines of platform shim (mmap→NtAllocateVirtualMemory, pthread→CriticalSection, signal→SEH)
- Valve-sponsored, used in Steam Frame (Snapdragon 8 Gen 3). Production-trajectory.
- Handles both x86 (32-bit) and x86-64 guest
- Includes TSO memory model emulation (x86 strong ordering on ARM64 relaxed)

**Layer 3b: QEMU TCG (fallback, any host)**
- Vendor only: `tcg/` (core IR), `target/i386/` (x86 frontend), `accel/tcg/` (execution loop)
- Delete: all other `target/` dirs, `hw/`, `system/`, `linux-user/`
- Porting: replace `mmap(PROT_EXEC)` with `NtAllocateVirtualMemory`, replace `cpu_signal_handler` with SEH filter
- Larger porting surface than FEX (~2-4 months) but runs on RISC-V, LoongArch, MIPS hosts
- Not needed on day one — ship FEX on ARM64 first, TCG when exotic hardware exists

**Sequencing:**
1. Implement WoW64 plugin interface in VibeOS (BTCpu* entry points)
2. Vendor FEXCore, write platform shim (~500 lines)
3. Wire thunk auto-generator from ntkrnl-sys bindgen
4. Smoke test with simple x86 binary
5. Later: TCG backend for non-ARM64 hosts

**State 2026-12-20:** steps 1-4 are done. Stock 32-bit programs have run on both hosts since
2026-07-26: FEX on arm64, native on amd64. x86-64 guests on arm64 are in progress (decided
2026-10-05; ladder at parity 2026-10-06). TCG stays deferred.
**Owner:** the `fex-arm` / `wow64-amd64` lane. **Plan:**
[`wow64-plan.md`](../engineering/active-lanes/wow64-plan.md),
[`wow64-x64-guest-design.md`](../engineering/wow64-x64-guest-design.md),
[`wow64-guest-set-plan.md`](../engineering/wow64-guest-set-plan.md). **Next:** the owed list in the
x64 guest design. **Done when:** the ladders and `appstorm` pass as gate lanes for 32-bit guests on
both hosts and x64 guests on arm64.

**Size: XL** — Thunk generation is a few weeks (AI-automatable, mechanical). FEX integration is a few weeks more. TCG is months but deferred. Total for MVP: probably 1-2 months.

---

## 9. x86 (i386) Deprecation — Size: L

**Direction set 2026-09-13; reconfirmed and made NEXT 2026-12-10 (user), ahead of the
`unsafe` reduction work.** **The `research` lane
owns it and resumes once the build-speed results are in (user, 2026-12-20).** The plan of record is
`docs/engineering/active-lanes/x64-primary-plan.md` (what retires: the i386 kernel, HAL and
boot path; what stays: the i386 user-mode DLLs WoW64 runs). The blocker below is met: WoW64 has run stock i386 binaries on both
hosts since 2026-07-26 (`docs/engineering/active-lanes/wow64-plan.md`). Two things
made it urgent rather than tidy, both cleared by cut step 7:
- **It blocked every Rust bump.** Rust 1.100 hard-errors on `-C target-feature=-sse,-sse2`
  on the builtin `i686-pc-windows-gnu` triple ("target feature `sse2` must be enabled to
  ensure that the ABI of the current target can be implemented correctly"). Our i386
  kernel-ish bodies (win32k body, freeldr, cmlib, libcntpr, pci/hidparse/swenum/processr/
  classpnp/usbd) built exactly that way, because the i386 kernel did not save XMM across
  traps. Gate evidence: `rust-1.100` branch, 2026-12-10, CARGO_CHECK_FAIL on all arches (only i386 on `-sse,-sse2`; amd64/arm64 failed on cargo 1.100's new build-dir layout, fixable now; see [`rust-1.100-bump-plan.md`](../engineering/rust-1.100-bump-plan.md)).
  The bump retires `varargs-rust`'s `va_entry!` thunks (C-variadic definitions are stable
  in 1.100); the C trampolines themselves are already moving onto those thunks on 1.92
  (20 shim files moved on 2026-12-21).
- **It was most of the nightly use.** The i386 kernel cells built with `-Z build-std` on
  `.rust-nightly` until they were deleted on 2026-12-24. The i386 spec stubs (`sdk/cmake/gcc.cmake`,
  `tools/spec-stubs-core`), which user-mode DLLs need too, did so until cut step 7 moved them to the
  builtin triple. The toolchain is stable-only.

What we give up, accepted: native boot on 32-bit-only hardware (netbooks, P4-era retro
boxes), and 32-bit kernel drivers (as on x64 Windows). NTVDM goes too: the user
decided on 2026-12-12 not to carry it, and it is no longer in the tree. i386 *user-mode* DLLs stay: WoW64 needs them.

After WoW64/WoWARM64 thunking is working:
- Stop maintaining native i386 kernel builds
- x86 apps run via WoW64 on amd64 or WoWARM64 on ARM64
- Remove i386-specific assembly, calling convention hacks, 2-level paging code
- Simplify the entire codebase (no more `#[cfg(target_arch = "x86")]` special cases)

**Was blocked by:** WoW64/WoWARM64 (item 8) being functional enough to run existing x86 test suites. Met.

**Progress 2026-12-25.** Cut steps 1-6 are on master: the gate no longer boots i386 (`396c13aa210`,
2026-12-23; `tools/gate-arches.txt` is amd64 and arm64), the tools refuse to boot it (`24ef5b21314`,
2026-12-24), and the native i386 kernel, HAL, boot loader and drivers are deleted (`cf86ca76914`,
batch 527, landed 2026-12-25; commit dated 2026-12-24; 211 files; the commit before is tagged `i386-kernel-final`, `231ff199509`).
i386 is still built, as user mode for WoW64. Step 7 gives it SSE2: no build passes
`-sse,-sse2`, the spec stubs build the builtin triple, and `.rust-nightly` is gone. That unblocks Rust 1.100.
**Owner:** research. **Plan:**
[`x64-primary-plan.md`](../engineering/active-lanes/x64-primary-plan.md),
[`wow64-guest-set-plan.md`](../engineering/wow64-guest-set-plan.md). **Next:** the leftovers
listed at the end of the plan's step 6. About 100 build files still pass `+sse,+sse2` for i386, which the
triple now implies; drop it with the next change that rebuilds i386. **Done when:** neither is left.

**Size: L** — The removal itself is straightforward once thunking works. The risk is discovering implicit i386 dependencies scattered across win32ss, user-mode DLLs, etc.

---

## 10. Real-Hardware Device Path — kill the VM-only shortcuts — Size: L

**Part of Phase 1 item 4 (daily driver, then self-hosting) since 2026-12-11.**

Today the port leans on **paravirtual, VM-only devices** and dev shortcuts that won't
survive real hardware: virtio-input/blk/net, an arm64 **RAM disk** (the whole OS in
memory), and (until 10c landed 2026-07-05) **polling instead of interrupts** on arm64 (`HalGetInterruptVector` is now a real implementation, `hal-rust/src/arm64/halstubs.rs:560`). The unifying insight: **USB is the one bus that carries input, storage (and
more) on real machines across every arch**, and the entire USB+HID+mass-storage stack is
*already translated to Rust*, and it now runs on real boards (10a, 10b). So the work is a shared beachhead
(does the Rust USB host stack enumerate a QEMU device?) that unlocks input **and** storage
together, plus a foundational arm64-interrupts effort that ends the polling class.

| # | Quest | Doc | Size | Status (updated per row) |
|---|-------|-----|------|-----------|
| 10a | **USB HID input** — beachhead ✅ **COMPLETE** (USB kbd/mouse enumerate + deliver keystrokes on ALL arches; both walls closed); the **unification migration is owed**: USB HID as the default smoke input transport, retire `arm64input`+`i8042prt`, xHCI gap | [`../engineering/archive/input-architecture-and-unification.md`](../engineering/archive/input-architecture-and-unification.md) | M (migration) | migration in the Check-back ledger |
| 10b | **USB mass storage / real storage** (kill the arm64 RAM disk) — sticks read and write from the desktop on QEMU xHCI and the Pi 4; **x86 BOOTS from a USB stick** under SeaBIOS (xHCI and EHCI) and UEFI (2026-10-05), and the `smoke:amd64-bios` gate lane boots that way. Owed: the arm64 boot volume off the RAM disk, and Intel xHCI port routing (`XUSB2PR`) for real 8-series boards | [`../engineering/archive/usb-mass-storage-real-storage-quest.md`](../engineering/archive/usb-mass-storage-real-storage-quest.md), [`../engineering/bios-boot.md`](../engineering/bios-boot.md) | M | **x86 boots from USB.** **Pi 4 storage reads and writes** (USB stick 2026-09-27; SD card slot 2026-10-05, `sdhc.sys`, ~10.7 MB/s polled; writable 2026-10-06: stortest's write+flush+readback passes on the boot card and the UEFI firmware reads the file back). **Pi 5 SD reads** (2026-10-06: the same `sdhc.sys` on the BCM2712's SDC0, ~11 MB/s; writes enabled but untested, its card holds the bench stager). **Pi 5 USB mass storage reads and writes** (2026-10-07, over RP1's xHCI: the Pico's served FAT image reads as F:; a 1.4 MB copy to a Ventoy stick's FAT partition reads back byte-identical from Linux on the same board, SHA-256 checked). Next: boot from the card instead of the RAM disk. **Gate parity (2026-10-09)** is the same goal on the QEMU side: arm64 is the only arch whose gate boot never touches its storage stack (firmware reads `boot.img` over NVMe, freeldr copies a 361 MB `ramdisk.img` into RAM, `ramdisk.sys` + fastfat serve it), and the only one with a second media step (`qemu/mkramdisk.sh`) that can drift from what ninja built. Content and kernel flavor already match (same `livecd.<config>.lst`; all three default to the MP pair). Rungs, each checkable on its own: (1) `boot/boot_images.cmake:198` makes arm64's `livecd` emit `livecd.iso` like x86 (generic mkisofs + UEFI El Torito; `BOOTAA64.EFI` is already defined); (2) QEMU_EFI loads uefildr from that ISO on a virtio-scsi or xHCI `usb-storage` CD; (3) the kernel reaches the desktop with the CD as system volume (cdfs builds for arm64; the USB-storage boot path is already proven on x86 by `smoke:amd64-bios`); (4) the arm64 gate lane boots the ISO and `mkramdisk.sh` leaves the gate, kept only as the Pi delivery format until the card boot lands |
| 10c | **arm64 GIC interrupts** — ✅ **LANDED 2026-07-05** (real vectoring, GIC SPI routing, hardware IRQL via GICC_PMR, arm64input → ISR+DPC; shared vectors chain since 2026-10-07, for the Pi 5's two RP1 xHCIs on one SPI) | [`../engineering/archive/arm64-interrupts-quest.md`](../engineering/archive/arm64-interrupts-quest.md) | — | done |
| 10d | **Real NIC** (replace virtio-net; interrupt-driven miniport → netstack). First target: the Pi 4's GENET (BCM2711). Next: the Pi 5's Cadence GEM (behind RP1) and the OptiPlex's Intel I217-LM (e1000e class; `e1000` covers only 8254x) | [`../engineering/archive/real-nic-networking-quest.md`](../engineering/archive/real-nic-networking-quest.md) | M–L | **Pi 4 GENET works** (2026-10-05: DHCP, ping, TCP on the LAN; polled). **Pi 5 GEM works** (2026-10-08: the HAL synthesizes `VIBEOS\RP1GEM` because the firmware's ACPI omits it; netstack's `gem.rs`, polled; 1 Gb/s link, DHCP, ping, 1 MiB TCP echo intact at 60 KiB/s, the same as GENET). Its MAC is the board's own, from the VideoCore mailbox. **GEM interrupt-driven** (2026-10-08): RP1 signals legacy INTA under this UEFI, so enabling `MSIX_CFG(6)` puts the GEM on INTID 261 beside the xHCIs; ping RTT 0.29 ms (polled GENET: 4.7 ms), 300/300; TCP echo 3.7-6.2 MB/s, 8 MiB intact (polled: 60 KiB/s). **GENET interrupt-driven** (2026-10-09): RX-done on INTRL2_0, masked in the ISR and unmasked after the worker's pass (as Linux does around NAPI); ping RTT 0.56 ms, 300/300 (polled: 4.7-9.9 ms); 1 MiB TCP echo intact at 1.6 MB/s (polled: 60 KiB/s). An 8 MiB echo stalls on both, polled and interrupt (bug registry). **QEMU NICs interrupt-driven everywhere** (2026-10-09): virtio-net's INTx on arm64 too (GIC INTID from the board's GPEX routing; was x86-only), and e1000 (QEMU's default x86 NIC, so every x86 smoke) on its INTx. **I217 works** (2026-10-11, `7cbdc9b4e80`; interrupt-driven 2026-10-13, `66fcaafffcf`). Next: bulk throughput (daily-driver rung D4) |
| 10e | **Verified network boot in freeldr** — freeldr fetches the kernel/ramdisk itself over HTTP through UEFI's HTTP/TCP protocols, and **refuses to boot any payload whose SHA-256 does not match** a signed/pinned manifest (treat it as prod: a netboot that trusts whatever answers on the LAN is a remote-code-execution path). Motivation: on the Pi 4 the 140 MB ramdisk costs ~17 min per kernel iteration, and the network is not the limit (iPXE pulls it in 19 s): it is writing it to and reading it from the SD card through the firmware (`docs/engineering/pi4-bench.md`). Fetching into RAM skips the card entirely. Interim: iPXE `sanboot` of the boot image | — | M | proposed 2026-09-26 |
| 10f | **Maybe: bring legacy BIOS boot back (loader only)** for i386 and amd64. The BIOS prune (`85102c111a3`..`5ca4d482d32`, 2026-05-29) assumed BIOS no longer mattered. That holds for amd64 PCs from about 2012 on, but almost every real 32-bit PC is BIOS-only, so without it i386 boots on no physical hardware; SeaBIOS is also the default in plain QEMU and Proxmox, and on coreboot/Libreboot machines such as the owner's OptiPlex 9020 (a candidate x64 bench: COM1, NVMe boot through SeaBIOS). **Scope: the loader, not the emulator.** The PC-AT machine layer survives in `freeldr-rust` (`machpc`, `pcmem`, `pcdisk`, `pcvesa`, `pchw`, `pxe`); restore the real-mode entry (`arch/realmode/*`) and `pcat.cmake` from git, wire `freeldr.sys` into the cargo-driven loader link (`ab763550984`), and repair four months of drift in the BIOS-only paths. The loader hands the kernel a VESA framebuffer like UEFI's GOP one, so fast486, HAL x86bios and videoprt INT10 stay retired. **Add a SeaBIOS smoke cell for i386 and amd64**, or it rots again. Quick experiment first: OpenCore's OpenDuet (UEFI loaded from disk by a legacy BIOS) runs today's `uefildr.efi` with no OS change. | — | M | **amd64 half LANDED 2026-10-05** (`75286adca6a`: freeldr.sys back, all-Rust, gated as `smoke:amd64-bios`; `31eb1adf63d` really-SeaBIOS). The i386 half is not pursued and is moot once the native i386 kernel is removed. |
| 10g | **RDP server for headless boards** (Pi 4, Pi 5, Graviton): serve the desktop to `mstsc` with **IronRDP** as the protocol engine. Tier 0 is a memory-backed display for boards with no GOP; tier 1 a service that shadows the console (capture, bitmap encode, `SendInput`, a SAS path for Ctrl+Alt+Del). `ironrdp-server` is used as it is. Multi-session Terminal Services is a separate, later tier | [`../engineering/rdp-server-design.md`](../engineering/rdp-server-design.md) | L | proposed 2026-10-08; tier 0 done (sysfb's headless frame); std and tokio proven; a test server works on Linux (2026-12-31) |
| 10h | **sysfb as a PnP display driver**: bind the PCI display controller (BasicDisplay's lowest-rank class match), claim it only if the firmware framebuffer lies in its BARs, allocate `\Device\VideoN`, STOP/REMOVE hand-off so a vendor GPU driver can take over, refuse S3/S4 while active; a root-enumerated instance keeps ramfb/DT/headless working. Small fixes first: colour bits from the pixel masks, honour `FrameBufferOffset`. | [`../engineering/sysfb-pnp-design.md`](../engineering/sysfb-pnp-design.md) | M | steps 0-4 done 2026-11-08 (`0c70d79db74`); step 5 done on the Pi 5 and the OptiPlex 2026-12-13; the Pi 4 is owed |

**Owners and next steps (2026-12-20).** 10c and 10f are closed.

- **10a.** **Owner:** none. **Plan:**
  [`input-architecture-and-unification.md`](../engineering/archive/input-architecture-and-unification.md),
  [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). **Next:**
  make the xHCI keyboard and mouse the arm64 smoke default (it is still virtio-input). **Done
  when:** the gate types through USB HID on every arch.
- **10b.** **Owner:** none. **Plan:** [`bios-boot.md`](../engineering/bios-boot.md),
  [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). **Next:**
  rung 1 in the row, arm64 `livecd` emits an ISO (open). **Done when:** the arm64 gate lane boots
  without a RAM disk.
- **10d.** **Owner:** none. **Plan:**
  [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). **Next:**
  rung D4, I217 bulk transfer both ways. **Done when:** 1 GiB arrives intact at a recorded rate on
  each board.
- **10e.** **Owner:** none. **Plan:** this entry. **Next:** fetch one file over UEFI HTTP in freeldr and
  check its hash (no code yet). **Done when:** freeldr boots a board from the network and refuses a
  payload with a wrong hash.
- **10g.** **Owner:** rustconv-speedrun for the first step, none for the later ones. The first step doesn't wait for the work replacing
  outside C libraries (the user, 2026-12-31). **Plan:**
  [`rdp-server-design.md`](../engineering/rdp-server-design.md). Rust `std` and tokio work in the guest
  (payloads `ruststd` and `tokioecho`; tokioecho amd64 `20261228-054258-zvH7Sh`).
  A test server around `ironrdp-server` 0.15 works on Linux with TLS and NLA, and builds for the guest (2026-12-31).
  TLS uses RustCrypto, for the home network only; conditions in the plan (the user, 2026-12-31).
  **Next:** the payload `rdpsrv`, which only shows a picture; then input with `mstsc`, then the SAS work, then the service. Accepted connections
  need more than 2 KB of buffer before it is used over Wi-Fi or from outside (registry, "Connections that programs in vibeos accept").
  At first users log on at winlogon's own screen over TLS; NLA comes later (the user, 2026-12-31). Until then the service is off by default and for the
  home network only. Open in the plan: the cryptography for TLS.
  **Done when:** `mstsc` shows and drives the console of
  a headless board.
- **10h.** **Owner:** none. **Plan:** [`sysfb-pnp-design.md`](../engineering/sysfb-pnp-design.md). **Next:**
  step 5 on the Pi 4. **Done when:** sysfbprobe passes on all three boards.

**What a PC of the last ten years still needs (filed 2027-01-01, from reading the code and the command lines of our test runs).**

- **Setup can't install onto a GPT disk.** Nearly every PC since about 2012 has one. A user sees their disk in the list without any
  partition, and can install only after erasing the disk with another tool. Setup's partition code (`setuplib-rust` `partlist.rs`) knows only the old
  MBR tables; the kernel, the disk drivers and the loader do read GPT. Large. In steps: show such a disk, install into an existing partition, share
  the EFI system partition with Windows without changing its files, add an entry to the firmware's boot menu (the kernel can't
  write those yet), create partitions in free space. UEFI only at first.
  Text setup says that it can't install there yet and goes back to the list, with nothing written.
  **Owner:** CRT, after the storage work. **Plan:** this entry. **Next:** see what upstream has by now, then list GPT partitions without writing anything.
  **Done when:** in QEMU, VibeOS installs beside a prepared Windows layout on a GPT disk and starts from the firmware's menu, and
  every other partition and every file that was on the EFI system partition is unchanged.
- **No driver for the most common wired network cards:** Realtek's gigabit family (RTL8111/8168) and Intel's I219. A user has no
  network after the installation, and so can't download a driver either. Ours are the 8254x, I217 and I218 from Intel, virtio, and the old
  RTL8139. The I219 is near the I217 (netstack's `pch.rs`), but keeps its settings elsewhere and needs its rings emptied before a reset; Realtek's is a
  new driver. QEMU has neither card, so both need real hardware. Medium each.
  **Owner:** rpi-bringup, after the network settings. **State:** needs hardware, for both. **Plan:** this entry. **Next:** find out which PC or card we can test with; then the I219, since most of it exists.
  **Done when:** each card gets an address by DHCP and moves 1 GiB intact in both directions, also after a restart.
- **Programs are tested almost only on the live CD.** The apps, the Wine tests and the conformance suites all start from it. An installed system differs:
  its registry and files are written to a disk, it has a paging file, other services start, and files are replaced at the next start. A program
  that fails only there is found first by a user. The installs check the desktop, a 32-bit Command Prompt, an
  ordinary user's rights and the network. Small to medium: `test_install.py` can already start one program after the installation (`_arm_probe`);
  a payload with many files needs them copied onto the disk.
  **Owner:** conformance, after paged-pool-half. **Plan:** this entry. **Next:** run `appstorm32` in the last boot of one install, by hand.
  **Done when:** one of the installs for a batch runs it every time, without the gate getting longer.

Not trash, leave alone: the firmware-framebuffer display driver (`sysfb`, formerly
`arm64vid`, shared by all arches) and the PL011 UART (a real ARM peripheral).

---

## 11. Retire MSVC support — Size: M (CMake + stlport DONE 2026-10-03; tail owed)

> **Status 2026-12-12 ([`backlog-scoping.md`](../engineering/backlog-scoping.md)):** `build.yml` was deleted (`34d0ead5ce1`), and the CRT is done as cargo cells (2026-12-04). What remains is deleting the 23 orphaned MSVC-only files, then closing this item. The `_MSC_VER` count below does not reproduce (720 files / 1,548 occurrences measured).

**MSVC is not a supported toolchain** (owner, 2026-09-26): the project builds with
clang/llvm-mingw, and that was a settled early call. Upstream ReactOS still carries an
MSVC build, and everything that exists only for it is dead weight here. Owner said "kill
it" on 2026-10-03.

**Done 2026-10-03:**

- **`tools/codegen strip-msvc-cmake`** (was `tools/strip_msvc_cmake.py`) partially evaluates every CMake `if`/`elseif` with the
  MSVC facts fixed (`MSVC`/`MSVC_IDE` false, compiler id never "MSVC") and resolves what
  that decides: dead arms deleted with their attached comments, surviving arms dedented,
  compound conditions rewritten (`MSVC OR X` -> `X`). Its first run resolved 203
  conditions in 144 files. `vibeos-cli check` runs it as `strip_msvc_cmake` with an EMPTY
  baseline, so **after an upstream merge, run `tools/codegen strip-msvc-cmake --write`**
  when the check names new sites. Vendored trees are skipped (their CMake is the tree's).
- Deleted: `vendor/stlport` (116K lines; registry entry, patch and notices with it),
  `sdk/cmake/msvc.cmake`, `sdk/cmake/baseaddress_msvc.cmake`, `toolchain-msvc.cmake`,
  `overrides-msvc.cmake`. The MSVC-only rostests went with their `if(MSVC)` arms, and
  `vendor/ms-compiler-tests` is now built only by its clang i386 arm.

**Still owed:**

- **Orphaned MSVC-only sources**, now referenced by no CMake: `cpprt` (`ehvec.cpp`,
  `new_nothrow.cpp`, `terminate.cpp`, `typeinfo.cpp`, `{i386,amd64}/cpprt.s`), the Wine
  `msvc.S`/`msvc-thiscall.c` thunks (mshtml, oleaut32, rpcrt4 + `thunks-msvc.s`, vssapi,
  ole32, windowscodecs, ks), `crt/oldnames-{common,msvcrt}.S`, msvcrt's
  `{i386,amd64}/cpp_alias.s`, `cpp_vtables.s`, `except_*.s` (CRT lane: delete when it
  finishes), and the winetests `get_fpu_cw.asm` / `msvc-x64.asm`. Dead-but-present, like a
  cohab-flipped `.c`. Deleting a file upstream still edits makes a modify/delete conflict on
  every sync, so take them when their module is translated or upstream stops touching them.
- **Upstream's Windows/CI entry points** still name the MSVC toolchain and are left as
  upstream ships them: ~~`.github/workflows/build.yml`~~ (deleted, `34d0ead5ce1`),
  `CMakePresets.json` (`base-msvc`/`clang-cl` presets) and `configure.cmd`. We run none of
  them; editing them buys only merge conflicts.
- **`_MSC_VER` in ~589 non-vendored sources**: retire opportunistically in files we own or
  have translated. Many are portability guards that also select the clang path, so read
  each one; do not delete by regex.

Checked 2026-12-20: the orphans are all still on disk.
**Owner:** none. **Plan:** [`backlog-scoping.md`](../engineering/backlog-scoping.md) (§11).
**Next:** check the 23 orphans for references across the repo, then ask the user to approve deleting
them. **Done when:** the orphans are gone.

---

## 12. Final bosses: Windows 10 drivers, real GPUs, latest Chrome — Size: XXL

> **Status 2026-12-12 ([`backlog-scoping.md`](../engineering/backlog-scoping.md)):** the "proposed" column below is stale. 12a's census tool exists (`tools/win10_surface.py`); 12b has NVMe, NDIS 6 and Wi-Fi working; 12d's Chrome rungs 1–3 pass and rung 4 (the sandbox) is an active quest. amd64 boots on the bench to `shell ready` (2026-10-10), so "Blocked by" below is stale. 12c (real GPU) is the true backlog: see [`gpu-acceleration-design.md`](../engineering/gpu-acceleration-design.md).

The point where vibeos runs **today's Windows binaries unchanged** on real hardware.
Full plan, oracles and safety rules:
[`../engineering/modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md)
(owner discussion, 2026-10-05). Test bench: the homelab OptiPlex 9020 (NVMe, Libreboot; `optiplex-bench.md`).

| # | Boss | First rung | Size | Status (2026-10-05) |
|---|------|-----------|------|--------|
| 12a | **Windows 10 kernel export surface**, shared by everything below | An import-gap census tool: missing exports across real Windows 10 drivers and apps, ranked | L | tool built 2026-10-10 (now `tools/codegen win10-surface`); the gaps it ranks are in progress |
| 12b | **Modern hardware drivers**: KMDF (built, 1.17) on real drivers, NVMe (`nvme.sys` works on all three arches on MSI-X interrupts, 63 commands deep with direct DMA, 2026-10-07), NDIS 6 (miniport core in ndis.sys 2026-10-14: Intel's stock Win7 e1g6 driver carries netstack's DHCP/DNS in QEMU; and Realtek's stock Win10 RTL8153 driver, NDIS 6.40 on KMDF, runs the OptiPlex's traffic over USB), Vista audio stack, Wi-Fi (the OptiPlex's RTL8821CU stick has only a WDI driver on Windows 10/11: ndis.sys's own WDI upper edge runs Realtek's stock driver: scan, association, a WPA2-Personal supplicant of our own, and netstack's DHCP/DNS over a WPA2 network, 2026-10-15), HID-over-I²C | NVMe StorPort miniport on the 9020 | XL | in progress: NVMe, NDIS 6 and Wi-Fi work |
| 12c | **Real GPU**: XP x64 driver (XDDM), then WDDM 1.1, then WDDM 2.x (dxgkrnl + a CDD-style adapter so win32k keeps its interface) | Radeon HD 5450 on AMD's XP x64 driver | XXL | proposed |
| 12d | **Latest Google Chrome**: Windows 10 user-mode surface (mostly Wine), then the sandbox's four kernel primitives (syscall filter, integrity levels, job limits, namespace isolation) plus Windows-exact ntdll stubs | `chrome --headless --no-sandbox --dump-dom` as a smoke ladder rung | XL | rungs 1-3 pass (2026-12-10, `3c91edf92d9`); rung 4, the sandbox, rendered a local page once (2026-12-04) and is active |

**Blocked by:** §10, for 12c only. (amd64 on real hardware is done: the OptiPlex 9020 boots to the desktop on
firmware graphics, sysfbprobe PASS at 1920x1080 on 2026-12-13.) Chrome rungs 1–3 are not blocked by any of the kernel work.

- **12a.** **Owner:** research, with Phase 1 item 7. **Plan:**
  [`modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md). **Next:**
  take the top ranked gap. **Done when:** no target driver or app fails on a missing export.
- **12b.** **Owner:** none. **Plan:**
  [`modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md). **Next:**
  pick the next driver with the daily-driver path (audio is D6 there). **Done when:** each device
  class on the 9020 runs a stock Windows 10 driver or ours.
- **12c.** **Owner:** none. **Plan:**
  [`gpu-acceleration-design.md`](../engineering/gpu-acceleration-design.md),
  [`modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md). **Next:**
  after Phase 1 item 5, confirm the 9020 can host the HD 5450. **Done when:** a real GPU drives the
  desktop.
- **12d.** **Owner:** graviton-spike. **Plan:**
  [`chrome-sandbox-quest.md`](../engineering/active-lanes/chrome-sandbox-quest.md). **Next:** repeat
  Run S, where the sandboxed browser rendered a local page (2026-12-04), and fix its one-off start-up
  `CHECK`. **Done when:** Chrome renders a network page with its sandbox on, run after run.

---

## Check-back ledger — owed items from closed docs/lanes (opened 2026-07-10)

When a plan/quest/handoff doc closes, its *outstanding* items land here (one line + a
pointer) instead of rotting in an archived doc nobody re-reads. **Remove items as they
land; date every addition.** Source docs live in `docs/engineering/archive/`.

### Verify-if-fixed (cheap checks — later work likely already fixed these)
*(The four checked-off items were moved verbatim to the end of [`known-bugs-closed.md`](known-bugs-closed.md) on 2026-12-10.)*
- [ ] **arm64 reboot stub — CONFIRMED still stubbed** (2026-07-11): `HalReturnToFirmware`
  (`hal-rust/src/arm64/halstubs.rs:786-789`, re-verified 2026-12-10) just `wfi`-loops, no PSCI `SYSTEM_RESET`. Small owed
  task — matters for harnesses that reboot the guest (conformance crash-recovery). Not yet done.
  Still a `wfi` loop on 2026-12-20.
  **Owner:** none. **Plan:** this entry. **Next:** call PSCI `SYSTEM_RESET` from
  `HalReturnToFirmware`. **Done when:** a guest reboot restarts arm64.

### Oplocks: what is not tested (2026-12-24)

`tools/payloads/oplocks` runs on FAT, on amd64. Not tested: oplocks on NTFS, and `FILE_RESERVE_OPFILTER`.

### Rust bodies that do nothing where the C does work (audit 2026-12-21)

Every fn in hal-rust, win32k-rust and the crates kernel-rust links whose body is empty or only returns
a constant (820), paired with the C of the same name, live or from git history. 265 have no C of that
name and were not judged one by one. The other 555:

| Class | Count |
|---|---|
| The C is empty, `UNIMPLEMENTED` or a constant too | 404 |
| Not applicable: another build has the body (29), debug output or asserts (24), i386 kernel only (17), user-mode helper the kernel never calls (13), scanner artefact (12), deliberate on amd64 (4) | 99 |
| arm64 stub whose arm64 C is a stub too (listed below) | 35 |
| **Missing work** at the audit, all filled in since | **17** |

Not covered: a body that does only part of the work, and calls the Rust dropped.

All 17 functions are written; the last was `MiFindInitializationCode` (2026-12-22).

`scan_empty_export` now fails `check` on a new exported function that does nothing and gives no
`EMPTY-BY-DESIGN: <reason>`, and on any function that only logs or returns a constant while the C of that
name in the tree does work (2026-12-24). The ones already in the tree are its baseline, the empty exports
grouped by why each is empty. A script matched those 715
by name against the C: 550 are empty or `UNIMPLEMENTED` there too (a random 20 checked by hand, all right)
and 48 have no C function of that name. Of the rows whose C has a body, these are left:

- `classpnp` and `cdrom` never free a sense buffer the port driver allocated (`PORT_ALLOCATED_SENSE` and
  `FREE_PORT_ALLOCATED_SENSE_BUFFER`, with their `_EX` forms). No port driver in the tree allocates one.
  `classpnp`'s `SrbSetSenseInfoBuffer` and its length twin must first handle extended requests, which they ignore.
- `RtlCheckForOrphanedCriticalSections` (rtl-sync): off by default in the C, and no caller found.
- `NtPowerInformation` has no `PlatformInformation` (0x42), which `cdrom` asks for at every start. The C lacks it
  too; the kernel prints "PowerInformationLevel 0x42 is UNIMPLEMENTED" and the driver carries on.

Of the ones that only return a constant, these are left. Upstream wrote the first two after we had
translated the stubs, so the C to translate is in the tree:

- `pcix`: remove, stop, power and device state (#9637; `pdo.rs`, `fdo.rs`, `power.rs`).
- `acpi`: `AcpiOsInitialize` and `AcpiOsTerminate`, the root pointer the boot loader hands over (#8980).
- `classpnp`: three sense-data helpers of `scsi.h`, `ScsiValidateBlockCommandSenseDescriptor`,
  `ScsiValidateInformationSenseDescriptor` and `ScsiConvertToFixedSenseFormat`; and the names its debug
  output prints for commands, sense codes and SRB states.
- `NtAreMappedFilesTheSame`, `NtExtendSection` and `MmCommitSessionMappedView` (`ARM3/section.rs`).
- `cdrom`: `BootEnvironmentIsWinPE` always says no. `freeldr`: `MsgBoxPrint` shows nothing.

A wider one-off search, which also counts C that is deleted from the tree, found 259 such functions;
39 have been read, 220 have not.

### Where the Rust does less than the C: reading of 2026-12-31

Found by comparing the Rust with the C it replaced, and new drivers with what their neighbours expect.
Read in the code, not measured, unless a row says so. "Branch" means that the fix is written but not in master.
A row goes once its fix has landed. **Plan:** this section.

| What | Who or what notices | Owner, state |
|---|---|---|
| **Ping:** the TTL is ignored and routers' error replies are dropped (netstack) | `tracert` shows one hop, `ping` never says "unreachable" | rpi-bringup |
| **Network counters** are always 0, the speed always 100 Mbit/s (netstack) | 0 bytes in the connection's status window and in `netstat -e` | rpi-bringup |
| **ARP table** is always empty, and adding an entry reports success (netstack) | `arp -a` lists nothing, `arp -s` has no effect | rpi-bringup |
| **Raw sockets** can be opened, but send UDP packets (netstack) | should be refused until they work | rpi-bringup |
| **Display modes:** there is one, the size the firmware set (sysfb); a program that asks for another at its start gets an error, as on Windows with such a display; before batch 556 it was told "done" and nothing changed | a program that insists on 640x480, 800x600 or 1024x768, or on 8 or 16 bits per pixel, doesn't go full screen; known so far: dxdiag's full-screen DirectDraw test (640x480) | upstream-sync |
| **`Shell.Application`:** Suspend does nothing, because nothing here can suspend | scripts | upstream-sync |
| **`D3DXComputeTangent`** is a stub; it came from a Wine-Staging patch that the last import left out | an old Direct3D 9 game | upstream-sync |
| **`RtlFreeSid`** never frees | every SID from `AllocateAndInitializeSid` leaks | fex |
| **`CallbackMayRunLong`** always says no | thread pool users | fex |
| **`ImmEnumInputContext`** always fails | input methods, `imm32_apitest` | fex, branch win32k-imm-nls |
| **classpnp:** the wrong list of errors that a user can fix | "insert a disc" messages | CRT, branch userinduced-errors |
| **Page faults:** a check that turns a locking mistake in the kernel into a clear error is missing | only when the kernel already has a bug | research, check first |

**USB, owner smp-bringup:**

- **A USB transfer has no time limit.** The C never had one either: `USBPORT_TimeoutAllEndpoints` is UNIMPLEMENTED, `Transfer->Time`
  is computed and never read, and usbstor's timer is commented out. A device that stops answering keeps its reader waiting for ever. Read, not
  tested. The memory of a transfer may only be released once the controller has let go of it (stop the endpoint, then
  complete), and a late completion must not finish a request twice. Medium. **Next:** choose the limit once usbstorm's freeze fix
  is in. **Done when:** a read from a test device that stops answering fails within its limit, and the stick works again
  after the reset.
- **After a reset of its port, a device's data pipes stay on its old slot** (usbxhci). `USBPORT_RestoreDevice` moves them to the
  new address and calls ReopenEndpoint, which changes the slot of nothing but the default pipe. Read, not tested; usbstor's own reset
  is not a port reset, so sticks don't come this way today. Small, goes with the time limit. **Done when:** a stick is read
  again after a port reset.
- **The packet count of a reset pipe is not proven on hardware.** usbxhci now takes the way the specification gives, and a host
  test checks the order of the commands, but QEMU does not check the count. **Done when:** on a machine with xHCI a stick's
  transfer is made to fail, and the request succeeds after one timeout, not two.
- **A running USB controller can't be disabled** (usbport). It refuses when Windows asks whether it may go (`IRP_MN_QUERY_REMOVE_DEVICE`),
  because nothing shuts it down yet: `USBPORT_StopDevice` does nothing, as in the C, and `IRP_MN_REMOVE_DEVICE` deletes the object at
  once. Before it may agree, in this order: take no more requests and end the open ones, stop the controller, disconnect the
  interrupt, cancel the three timers, wait for the DPCs, end the worker thread, then delete. usbehci's `StopController` is
  empty and has to be written. Medium. **Done when:** in QEMU a controller of each kind is disabled and enabled again
  while a stick behind it is being read, twenty times, and the stick works afterwards.

**Changed USB sticks and memory cards, owner CRT.** A verify tells another medium by its label, serial number and the FAT sectors
that are in memory (fastfat `fat_compare.rs`). Payloads stickmix and stickcalm test it. What is left:

- **Unwritten FAT sectors and folder pages go over another computer's changes.** A stick is taken out with changes still in
  memory, another computer writes to it, and it comes back. Sectors that we have changed are left out of the comparison, and
  ours are written. Seen in runs: clusters that stay marked as used. Concluded from the mechanism, no test shows it:
  clusters that the other computer took could be marked as free, and a later file would get them. Medium: keep a checksum per sector of what was
  last read or written, and compare that. A false alarm loses good data, so it needs its own tests. **Done when:**
  stickmix changes such a sector elsewhere, and the stick counts as another medium.
- **An exact copy of a stick isn't told from the first,** nor is one that differs only in FAT sectors that aren't in memory, or that we have
  changed. **Next:** measure what Windows 11 does. **Done when:** ours is at least as careful.
- **A program isn't told when its data is lost that way.** Its next call fails, but data that was only in the cache goes with a line
  in the log. Small. **Done when:** the desktop shows which file it was.
- **A swap can go unnoticed when the stick gives no reason for an error** (usbstor `reason.rs`): if it fails to answer twice
  within a minute, and is changed exactly at the second time. If the new one has another size, that may stay unknown after the first time
  already. **Done when:** the drive is asked with TEST UNIT READY before the next command, or the reason why not is here.
- **A piece of a large write may still be sent after a change** if it was checked before the count went up, and reaches
  usbstor after that has emptied its queue. Microseconds; never seen. **Done when:** usbstor compares the count itself.
- **A sense buffer that a port driver allocates is never freed.** `PORT_ALLOCATED_SENSE` is always 0 and
  `FREE_PORT_ALLOCATED_SENSE_BUFFER` does nothing in classpnp and cdrom; the C reads SrbFlags. Small. **Done when:** both read the
  flags, and a test port driver gets its buffer back.
- **A changed SD card isn't noticed** (owner rpi-bringup; read in the code, not tried). sdhc's disk lives as long as the
  controller, nothing looks for a card that goes or comes, and the Pi's firmware always reports one. Requests that wait in its
  queue would reach the new card. It matters for a card that isn't the system's own disk. **Next:** after an error, read the card's
  ID (CID) again; if it's another one, answer everything that waits with "medium changed", as `answer_all` in usbstor does.
  **Done when:** a test with a swapped card shows that nothing meant for the first one is written to the second.
- **Only tested in QEMU.** Not tested: a real stick, one that loses its own cache in a reset, and a reset reported as such (29h).

**Without an owner:**

- **NVMe gets no shutdown notice.** The driver never sets the controller's shutdown bits. The last flush has gone out by then,
  so no data is lost, but the drive counts an unsafe shutdown at every power-off, and some start more slowly afterwards.
  Small to medium. **Done when:** the drive's count of unsafe shutdowns stays the same over a normal power-off.
- **An NVMe controller that won't stop leaves its requests open for ever.** Their threads hang, also at shutdown. Giving the
  memory back would be worse, since the drive may still write to it. A way out is to reset the PCI function first and complete the requests
  then. Medium. **Done when:** a test with a controller that ignores the stop ends with errors, not hangs.
- **A write-through doesn't reach every virtio disk.** vioblk tells Windows that the disk has no write cache, so nobody asks for
  the medium itself, and a program that writes through learns "done" while the data may still be in the host's cache. Flushes work.
  Real machines have no such disk; it matters for a VM whose host loses power. Small to medium: read the disk's
  cache setting, and flush after such a write. **Done when:** the host sees a flush after a write-through (payload diskerr, case 9).
- **A USB stick's count of bytes it did not take is only logged** (usbstor, once per device). The write still succeeds, since some
  sticks report the count wrongly. Small. **Done when:** real sticks have shown whether it can be trusted, and it is acted on or
  the reason why not stands in the code.
- **usbxhci sees only the first group of USB 2 ports and the first of USB 3 ports.** A controller may list more, for example
  5 and 10 Gbit/s ports apart; the other ports are dead. None of our machines is known to have one. Small to medium: a table of
  ports instead of a first port and a count. **Done when:** the start line in the log lists every group.
- **No battery drivers.** They went on 2026-05-29 (dc52225e248), because a VM has no battery. The kernel (`po`) and the power options still
  ask for battery devices, and nobody answers: a laptop shows no charge and gets no warning before it runs empty.
  The old C (battc, compbatt, cmbatt) is about 6,900 lines, and arm64 has no ACPI bus driver yet. Medium.
  **Done when:** a laptop shows its charge, and the change to mains power.
- **No UDF.** The driver went on 2026-06-09 (14a0563b291), because no test read a UDF disc. The most likely case is a Windows
  installation disc or image: most of its files are visible only through UDF. DVDs and Blu-rays are the other. The old driver was 57,000 lines
  of C++ and could write too. A new one that only reads is far smaller. Large all the same.
  **Done when:** `setup.exe` on a mounted Windows 11 image can be opened.
- **No modern file dialog (`IFileOpenDialog`, `IFileSaveDialog`).** comdlg32 answers "class not available". Programs written for Vista or
  later ask for it, and we say that we are Windows 11; without a fallback of its own, such a program can't open or save a file.
  - The C is in the tree: `itemdlg.c`, 4,863 lines, Wine 11.19. It is switched off, as the class and its registration are, because we build
    with `DLL_EXPORT_VERSION` 0x502. Take it with the next Wine update of comdlg32 instead of translating it by itself.
  - In shell32 the same switch hides four exports: `SHCreateItemInKnownFolder`, which is written, `SHEvaluateSystemCommandTemplate`,
    `SHCreateItemWithParent` (a stub) and `AssocCreateElement` (only an ordinal). The other shell item functions are there. It also
    keeps the XP form of file associations (`CQueryAssociations.cpp`).

  Large. **Done when:** a program opens and saves a file through each of the two interfaces.
- **A program gets one address of a name, even if it has several.** mswsock keeps only the first one, so no program can fall back to a
  server's second address. The old C did the same. ws2_32 is in the way too: it gives a lookup 512 bytes, its second try with
  more never happens, and on 64-bit a canonical name of more than 104 characters doesn't fit, so that lookup fails today.
  Medium: ws2_32's buffer first, then the list in mswsock.
  **Done when:** `getaddrinfo` returns every address of a name with several, and finds a name whose canonical name has 200 characters.
- **`DnsQuery` finds only IPv4 addresses, and there is no reverse lookup.** Asking for MX, TXT, SRV, PTR or NS records gives "out of
  memory", and names that begin with `_`, as every SRV name does, are refused. `gethostbyaddr` and `getnameinfo` can't turn an address
  into a name. The old C could do no more. AAAA has its own entry. Medium: dns-wire reads only A and CNAME records so far.
  The hosts file belongs to it: it is read only when the DNS Client service starts, and only the first name on a line counts. A PTR
  query for an address in it does work.
  **Done when:** `DnsQuery` answers for each of these types as Windows 11 does, `getnameinfo` finds a name, and payload `namelookup`
  no longer prints "SKIPPED" for its AAAA and ANY cases.
- **What Wi-Fi and NDIS 6 can't do yet.** NDIS 6 is new code without a C original. Each point can be done by itself:
  - Wi-Fi reads one network from `\SystemRoot\bin\wifi.txt`. There is no window to choose a network and nothing behind the WLAN service.
  - Only WPA2-Personal with AES: no open networks, no WPA3, no company networks (802.1X), and none that insist on
    protected management frames.
  - No change to a better access point while connected.
  - The speed shown for a WDI adapter is always 433 Mbit/s, a fixed number in `wdi.rs`.
  - A network card that can only address 4 GB can't send data that lies above that: ndis has no bounce buffers and refuses, the
    driver drops the frame, and a line in the log says so. This matters on machines with more memory than that.
  - Cards that offer only MSI interrupts are refused, and so is a ninth NDIS 6 adapter.
  - Frames over 1536 bytes are cut, which matters once jumbo frames are turned on. Drivers hear nothing about sleep.
  - An NDIS 5 driver that isn't deserialized expects ndis to call one of its handlers at a time. Ours calls the send handler and
    the interrupt's DPC together on two processors. Our own e1000 and rtl8139 have a lock for it; a vendor's driver may not.

  Together large. **Done when:** each point is fixed or has an entry of its own; the choice of a network and WPA3 matter most to users.

### Saving in our own programs: an error can cost the old file

Paint, Notepad, WordPad and regedit's exports keep the old file until the new one is complete, and say when a save fails. gdiplus
keeps writing straight over the file, as on Windows. What is left was read on 2026-12-31 in the Rust and the C, not measured.

**Plan:** this section. **Owner:** smp-bringup. **The way to do it:** the crate `sdk/lib/rust/safe-save`. It writes to a temporary file
in the same folder, carries over the old file's permissions and attributes, and puts the new file in its place. If a step fails, the
old file is still there and the temporary one is deleted. If the file can be written but not replaced, the program asks before it
writes over it. Tests: the payloads `safesave` (the crate, 20 cases, all passing on Windows 11; 3 of them need NTFS and are skipped here) `paintsave` (Paint's
window) and `editsave` (Notepad, WordPad and regedit).

The replacing is done with `MoveFileExW` and `MOVEFILE_REPLACE_EXISTING`. Windows refuses that with error 5 as soon as anybody has the
old file open, whatever they share. `ReplaceFileW` does replace a file opened with `FILE_SHARE_DELETE`, but ours empties the old file
before it opens the new one. **Next:** when that is fixed (CRT) and `safesave` passes with it, `replace()` in the crate switches to it.

| Program | What goes wrong | Size |
|---|---|---|
| **WordPad** | After a read error on opening, the partial text looks complete, and saving makes that permanent | ~8 lines |
| **WordPad** | Logging off discards unsaved changes without asking | ~5 lines |
| **WordPad, rich edit** | Saving RTF probably stops at a bitmap picture and reports success | ~10 lines |
| **Notepad (ANSI), WordPad (text files)** | Characters that the code page lacks become "?" without a warning | 15-20 lines |
| **regedit, .reg and text export** | Keys that can't be opened are left out without a word | a few lines |
| **regedit, import** | A file that was cut off between two lines, or within the digits of a `dword:`, can't be told from a complete one | - |
| **regedit, import** | For a file that was cut off it shows the message for a file that can't be opened, although it has imported what was there | one text in all languages |
| **rich edit, RTF in UTF-8** | A character of two units is broken when a line of the window ends inside it. WordPad doesn't write this format | ~10 lines |

A program's window gets a long text (`WM_SETTEXT` and the like from another program) on its stack. A text that is larger than the
stack that is left fails; Windows takes memory for it instead (`ke/userstack.rs`).

The UTF-8 decoder of ntdll (`RtlUTF8ToUnicodeN`, which `MultiByteToWideChar` uses) gives up the rest of its input at a first byte that
announces more bytes than are left, also if the next one doesn't fit: `E0 41` becomes one replacement character, and the `41` is gone.
The C and Wine do the same. riched20 decodes with three zero bytes behind the text, so it isn't affected (`riched20/blocks.rs`,
tested with every cut by `riched20-blocks-test`). **Next:** compare with Windows 11 on every broken ending, then do what it does.

**Done when:** on a small volume that is nearly full, saving over an existing file with each program ends with a message and the old
file unchanged (`editsave`); WordPad asks at log-off too; and a picture in an RTF file is saved or reported.

### What the shell can't do yet: reading of 2026-12-31

From the apitest rows of shell32, browseui and atl that are clean on Windows 11 and not here. Read in the code, not
reproduced on the desktop. The old C does the same in every point. Sorted by effect; numbers are failed checks on amd64.
**Plan:** this section. A point goes once its fix has landed.

- **A network connection can be disabled in the network settings, but not enabled again** (2027-01-01, owner rpi-bringup).
  `INetConnection::Connect` answers E_NOTIMPL (netshell `connectmanager_cpp_h.rs`), as in the C. **Done when:** a disabled
  connection stays in the list, and "Enable" brings it back.

**Without an owner:**

- **The suggestions in the address bar can be out of order, show duplicates and take long.** `CAutoComplete`'s quicksort
  compares with an element that it moves while sorting. A small copy of the algorithm left 300 names unsorted and needed
  504,495 comparisons for 1,000 names that were in order already. About 25 lines: a merge sort. Do it together with "browseui's
  auto-complete thread" under the open bugs, which ends the same test. **Done when:** `browseui_apitest IAutoComplete` is clean.
- **A file type whose handler draws its own icons shows the default icon.** `PidlToSicIndex` (`iconcache.rs`) ignores the
  handler's flags and never calls its `Extract`. About 40 lines. Only after that, `SHCreateFileExtractIconW` (172) can answer
  with an index into the image list as Windows does, about 120 lines; before it, some folders would lose their icons.
  **Done when:** a handler that draws its icon shows it.
- **An installer can't make a shortcut to a program that isn't there yet.** `SetPath("foo.exe")` fails, where Windows since
  Vista takes the desktop's folder (CShellLink, 10 of 30). About 8 lines. Leave the 7 checks about the icon's location:
  Windows' answer there would take the icons of their own from shortcuts here.
- **The shell's data object acts like Windows 2003's** (CIDLData 20, SHCreateDataObject 13, SHCreateFileDataObject 13): other error
  codes, one format instead of four for some callers, and a request that allows several kinds of storage is refused. About 40
  lines. Offer the file formats only for items that have a path.
- **A program that asks for both levels of change messages gets each change twice** (SHChangeNotify, 5 on arm64). The live CD hides it
  on amd64, where the test can't write files. About 50 lines.
- **Shell extensions can't add to a folder's menu bar** (IShellFolderViewCB, 18 of 22; the other 4 count references and don't
  matter), about 40 lines. **Nothing can be dropped on the background of This PC** (CMyComputer, 3), about 30 lines.
- **Answers of folder objects differ from Windows'** (CFSFolder 18, CShellDesktop 4), about 35 lines. Only programs that use these
  objects directly notice.
- **Menus are filled before the program is asked** (`SMC_INITMENU`), Windows does it after (menu, 18). Up to 100 lines.

**With an owner:**

- **arm64: open folders and the desktop don't ask to be told of changes**, so a new file shows only after a refresh. Left out on
  purpose, because asking froze the arm64 desktop at its start (`CDefView.rs`, `m_hNotify = 0`). **Owner:** rpi-bringup, after the other
  shell32 fixes. **Next:** ask again and see; if it still freezes, the fault is in win32k's messages between threads. **Done when:** a new
  file shows by itself on arm64.
- **"Window destroyed" is reported too often** to programs that watch the shell's windows (ShellHook, 204): for windows that were never
  shown, and at every hiding. About 15 lines in win32k's `window.rs` and `winpos.rs`. **Owner:** fex. **First check:** whether destroying
  a visible window always hides it first. **Done when:** the row is clean.

**No fix planned:** AssocCreateElement (17, the XP form of an undocumented interface), SHEnumClassesOfCategories (15, not on Windows 11),
PIDL 4, ILIsEqual 2, PathIsTemporary 2, SHDefExtractIcon 2, CShellItem 1. PathProcessCommand (12) is skipped on Windows 11.
SHGetNewLinkInfo (9) fails only because the live CD can't be written to. Add the reason to the row when its table is next changed.

### Kernel requests the Rust does not answer (2026-12-24)

- `NtSetInformationThread` and `NtQueryInformationThread` have no `ThreadNameInformation` (upstream #8484, C
  in `ntoskrnl/ps/query.c`), so `SetThreadDescription` and `GetThreadDescription` fail. The query for
  `ThreadHideFromDebugger` is missing too. Owner: rustconv-speedrun.
- `SystemParametersInfo` refuses the numbers that came with Vista and later, among them
  `SPI_GETCLIENTAREAANIMATION`, `SPI_GETCLEARTYPE` and `SPI_GETWHEELSCROLLCHARS`: the C has them behind
  `_WIN32_WINNT >= 0x0600`, and we build with 0x502. We present ourselves as Windows 11, so they belong in.
  Windows 11 answers (measured, no change made to the machine): client area animation 1, ClearType 1,
  wheel scroll characters 3, disable overlapped content 0, speech recognition 0, hung-application timeout
  5000, message duration 5, caret timeout 5000. The on/off ones are set through `pvParam`.
- Small differences from Windows 11, found by reading the version conditions in the C (2027-01-01), not measured:
  `SHPropertyBag_ReadGUID` returns success for a value of another type and doesn't set the GUID (owner upstream-sync);
  `ReadConsoleOutput` drops the flags for double-width characters, which Windows keeps from version 8 on, and
  `WTSQuerySessionInformation` gives another error for the newer information classes (both: owner proposed
  upstream-sync); opening an EMF or WMF picture as a gdiplus bitmap fails (owner smp-bringup).
- A console line read with echo off: on Enter, Windows 11 (build 26300) moves the cursor to the next line, ours
  stays (`LineInputKeyDown`, as in the C). Small; decide with the next change there. Owner: upstream-sync.
- `QueueUserWorkItem` with `WT_EXECUTEINPERSISTENTTHREAD` fails with ERROR_INVALID_FUNCTION and nothing
  runs: `RtlpInitializeTimerThread` (`rtl-threadpool`, and the C before it) only returns
  STATUS_NOT_IMPLEMENTED. It needs a thread that never ends and takes the items as APCs. Done when modrun's
  procpool suite expects `persistent: queued=200 finished=1 ran=200`. Owner: upstream-sync.

- **The built-in kernel debugger (`kdbg-rust`) is linked on amd64, but nothing starts it.** None of its commands has ever run
  from the Rust. The structure sizes in `!pool`, `idt`, `gdt` and the expression registers were compared only with the C and with the
  structures' definitions. Owner: lint-rs. To do, as a request of its own and only behind a boot option, off by default:
  - Connect it: the fourth provider in `kd-rust` (`KdMax`, `InitRoutines`), and the calls in `kd64-rust`'s `kdapi.rs` that the C's
    `ntoskrnl.h` sends to `KdbgSendPacket` and `KdbgReceivePacket`.
  - Input: the `KdIoReadLine` part of the C's `KdReceivePacket`. Without it the prompt never gets a line.
  - Output: in a trial boot, text printed through `KdbPuts` did not reach the serial log. The cause is not known.
  - First: in that trial an exception during device enumeration opened the prompt, before `KDBinit` was read. Find its code and address,
    which an ordinary boot can log without the debugger, and whether the C would have stopped there too.
  - Done when a test stops, runs `!pool`, backtrace, registers, memory and processes, and continues; when the commands survive bad
    addresses; and when a boot without the option behaves as before.

**arm64 features never written.** Not lost in translation: the arm64 C was a stub as well, and the x86 C
does the work. (`KiSaveProcessorControlState` and its Restore are written, tested in QEMU, and untested on a
real Pi.)

- WinDbg, once there is an arm64 setup to test it with: `KxSwitchKdProcessor`, `KdpAllowDisable`,
  `KdpGetStateChange`, `KdpSetContextState`.
- Built-in debugger: `KdbInitialize`, `KdbGetHistoryEntry`, `KdbpGetHexNumber`, `KdbSymPrintAddress`.
  This is a port, not a hookup: `kdbg-rust` (about 13,000 lines) is compiled for x86 only and has
  83 references to x86 registers.
- Profiling is written (`hal-rust` arm64 `profile.rs`, graded by `tools/payloads/profprobe`). amd64's is not:
  its start and stop are empty because the APIC timer is the clock there, so `NtStartProfile` counts nothing.
- Other: `HalDisplayString`, `HalReportResourceUsage`, `HalCalibratePerformanceCounter`,
  `HalAllocateCrashDumpRegisters`, `HalGetEnvironmentVariable`, `HalSetEnvironmentVariable`.
- Probably nothing to do (x86 hardware, or the constant is right; not checked further):
  `HalAdjustResourceList`, `HalAllProcessorsStarted`, `HalClearSoftwareInterrupt`, `HalFlushCommonBuffer`,
  `HalMakeBeep`, `HalReadDmaCounter`, `HalSystemVectorDispatchEntry`, `KeStartAllProcessors`,
  `KeSetDmaIoCoherency`, `KiInitMachineDependent`, `NtSetLdtEntries`.

Look suspicious, but the C is empty or a stub too: `MmpCloseSection`, `EngUnmapFontFileFD`,
`IntDestroyPrimarySurface`, `STROBJ_vEnumStart`; `HalSendNMI` is the uniprocessor arm.

### SMP blocks and page-table bits: reading of 2026-12-26

A reading of every `CONFIG_SMP` block in the ntoskrnl and hal C against the Rust (all 70 are there, apart
from those below), and of the 64-bit page-table helpers. Nothing was run.
- `KeSetSystemAffinityThread` picks the ideal processor with `KeFindNextRightSetAffinity`, where the C uses
  `KiFindIdealProcessor`, with no comment saying why. Today's callers pass one-bit masks, so nothing differs yet.
  **Owner (proposed):** smp-bringup.
- A boot driver marked for uniprocessor systems is not refused on the MP kernel: the C stops with
  `UP_DRIVER_ON_MP_SYSTEM`, the Rust (`ExpLoadBootSymbols`) has the check only as a comment and
  `MmVerifyImageIsOkForMpUse` is not defined. **Owner:** smp-bringup.
- `KeMaximumProcessors` is 32, the C's is 64, so an amd64 machine with more than 32 CPUs uses 32.
  **Owner:** smp-bringup, together with a test with more than 32 CPUs.
- The boot options `NUMPROC`, `BOOTPROC` and `MAXPROC` are not read, and the boot banner doesn't say
  "MultiProcessor Kernel" (both `Phase1InitializationDiscard`). **Owner:** smp-bringup.
- `KeQueryTotalCycleTimeThread` has no Rust function. The C one has a branch for a thread that is running on another
  CPU, whose cycles would need an IPI (a FIXME there as well). **Owner:** smp-bringup.
- Suspected, arm64: the HAL doesn't check that the kernel and the HAL are both UP or both MP, and thawing the
  other CPUs after a freeze doesn't wait for them to run again (amd64 waits). **Owner (proposed):** smp-bringup.
- `MiIsUserPde` on 64-bit takes an upper bound one level too high, and `MAXIMUM_PAGEFILE_SIZE` is one page
  smaller than the C's. **Owner (proposed):** research.
- Helper variants nobody calls (the x86/amd64 cache-attribute shims, arm64's second dirty test, `MMPTE::write`
  without an arm64 arm) are removed by whoever next works in their file.
- On purpose, stays: amd64 `PTE_WRITECOPY` carries NX, as on Windows; the C's has no NX.

### Owed work (moved from closed docs)
- [ ] **SetDIBitsToDevice: bands of a bottom-up image** *(filed 2026-12-31)*. Of 300 combinations of source row, height,
  first row and row count, 160 draw other rows than Windows 11 and 122 return another count; the 300 with a top-down
  image are all the same. Work out Windows' rule from the measurement, as `TopDownBand` in gdi32-rust's bitmap.rs has it
  for top-down images. **Measurement and program:** `~/vibeos-rust-staging/upstream-sync/vis5/` (`win.txt`, `vis5.c`).
  **Size:** a day.
- [ ] **SetWindowPos: an owner and its popups move as one group** *(filed 2026-12-31)*. `SWP_NOOWNERZORDER` leaves the
  popups in place now; without it, Windows moves owner and popups together, and DeferWindowPos applies its batch as a
  whole (user32_apitest DeferWindowPos, 14 checks). **First:** measure on Windows 11 the order of the windows and the
  WM_WINDOWPOSCHANGING/CHANGED messages for an owner with two popups, one of them topmost, moved up, down and behind
  another window, one at a time and in a batch. Windows 11 fails some of the test's checks itself. **Size:** days.
- [ ] **More holiday logos: Valentine's Day, New Year, local cultural holidays** *(filed 2026-12-31, wished for by the
  user)*. Each is one table entry and one picture (190x224, 16 colours, two of them its own). Fixed dates and the choice
  by region are in place; the region is the system locale's, since no user is loaded when the logo is drawn. Moving
  dates (Easter, Lunar New Year, Diwali, Eid) need their date rule first, and tables of dates a reminder in `check`
  before they run out. **Owner:** none. **Plan:** the same document. **Done when:** a second holiday shows on its days
  and, if it is a local one, only in its region.
- [ ] **acpica-sys bindings are older than the vendored ACPICA** *(filed 2026-12-26)*. The bindings in
  `acpica-sys/src/bindgen_*.rs` say `ACPI_CA_VERSION` 0x20221020; `vendor/acpica`, which is what gets
  compiled, is 0x20260408, and seven constants differ between the two. None of those constants is used
  in code, and the structures and prototypes acpi-rust uses that were checked (`ACPI_TABLE_FADT`,
  `ACPI_OBJECT`, the function signatures) have the same layout, so nothing is known to be affected
  today. Not every structure was compared.
  **Owner:** none. **Plan:** this entry. **Next:** after the Rust 1.100 bump, regenerate the bindings
  from `vendor/acpica` and diff. **Done when:** the bindings match the vendored source.
- [ ] **`repro verify`, run for real** *(filed 2026-12-24)*. Whether two builds of one commit give the
  same bytes is unproven: until this date `build --clean` left most cells' images in place, so the
  comparison could be of an image with itself. The command is fixed and unit-tested, not yet run on
  a whole arch. **Owed:** `./vibeos-cli repro verify --arch amd64`, then `arm64` (it knows no i386),
  each two builds without a cache, in a quiet stretch and agreed with the integrator, **before the
  Rust 1.100 bump**, or nobody can tell which differences the bump brought; one real image
  made different on purpose, which it must report; the time such a build takes.
  **Known before the run** (two amd64 builds of one commit, 2026-12-26): of 2,047 files common to both
  live CDs 4 differ, all containers the build writes itself: `boot/efisys.bin` (times in the FAT
  directory entries), `vgafonts.cab` (date and time of each file), `sysmain.sdb` and `drvmain.sdb` (a
  time, and 16-byte runs that look like fresh GUIDs).
  **Owner:** lint-rs. **Plan:** this entry.
- [ ] **Recursive deletes must not go through links** *(filed 2026-12-23)*. A condition for landing
  the first file system or network client that can report a reparse point (a disk driver, or a
  mounted share). Not reachable today: fastfat and cdfs are the only disk file systems, and neither
  has links (making a junction on the guest's FAT disk fails with error 1, run
  20261223-065433-SJJPRC). From reading the code, three deletes recurse into any directory entry
  without looking at `FILE_ATTRIBUTE_REPARSE_POINT`: cmd `rd /s` (`internal.rs` `DeleteFolder`),
  advpack (`files.rs` `DELNODE_recurse_dirtree`) and scrrun (`filesystem.rs` `delete_folder`). The
  shell (`shlfileop.rs`) and the recycle bin (`RecycleBin5.rs`) remove only the link since
  2026-12-31, for the folder itself as well; `modrun/probes/delfolder.c` has the cases, for the
  guest and Windows 11. **Left in the shell:** moving a link to another drive, which Windows does
  by making the link anew there, ends with an error here and leaves the link where it is. And
  trees with a path of 260 characters or more: Windows 11 deletes and moves them whole, here both
  end with an error, so Explorer can't get rid of such a folder. **Not tested:** no run of ours has
  deleted or moved a real link yet. What Windows does is measured (20261231-190343-dV3w8N), ours is
  read and the test for a link is checked by the build. It takes a file system in the guest that
  can hold one; then the `delfolder` suite's junction and symlink cases run as they are. userenv's `RecursiveRemoveDir` (behind `DeleteProfileW` and
  `DeleteGroupW`) has the check, untested; its path check compares text only, so a link between the
  root and the target still passes. Share one check ("a link: remove only the link") if the callers
  can. Windows 11 decides the behaviour (`vibeos-cli winref run`), for `rd /s`, the shell's delete
  and the recycle bin: a junction inside the tree, a junction as the target itself, a directory
  symlink, a file symlink, and a link that points nowhere; marker files in the linked folder must
  survive. The `delprofile` modrun suite has the two junction cases ready.
  **Owner:** whoever lands that file system. **Plan:** this entry.
- [ ] **Recycle Bin: what is left** *(filed 2026-12-31)*. Nothing is lost any more on a full disk,
  with a file in use or with four programs at once (`modrun/suites/binloss.yaml`). Left: a file over
  4 GB has never been tried, because the guest's FAT disk can't hold one; the record isn't flushed
  before the file moves, so a power cut can leave a file in the bin that its list doesn't show; and
  `parse_wildcard_files` (`shlfileop.rs`) takes an error from `FindNextFileW` for the end of the
  folder. Windows' own bin isn't measured: the test's drive letter there has none. Two error codes
  of copies and moves differ: a source name that is too long gives 206 (Windows: 124), and a target
  name that is needed and too long gives 206 (Windows 11: 5). Nothing is copied or moved in either.
  And a file of an unknown type: ShellExecuteEx with SEE_MASK_FLAG_NO_UI shows the window for choosing
  a program on Windows 11 and succeeds; here it fails with 1155, which Wine's shell32 test expects.
  **Owner:** lint-rs. **Plan:** this entry.
- [ ] **Functions with no C to compare messages against** *(counted 2026-12-23)*: the lost-message
  scan finds no matching C function for 61,104 Rust functions, so it says nothing about them. Many
  need none (new Rust code, generated code, C++ methods under another name); how many do is unknown.
  **Owner:** rustconv-speedrun. **Plan:** this entry. **Next:** sort them by reason once
  `scan_dropped_prints` counts lost messages.
- [ ] **SMP leftovers** *(archive/smp-bringup-quest, closed 2026-12-05)*: arm64
  boot-CD install has two parts missing (2026-12-22): `txtsetup.sif` has no
  `[SourceDisksNames.arm64]`, no `[Computer.NTarm64]` and no arm64 kernel/HAL file list (x86 and
  amd64 have all three; text setup is expected to stop there, not yet tried), and install-smoke
  needs a two-disk virtio/NVMe layout; ~~arm64 AP-local vtimer arming (the M5c
  tail)~~ (done 2026-07-14, `503ba99aa99`); `KiSwapProcess` flushes
  the whole TLB on all CPUs (`tlbi vmalle1is`), as there are no ASIDs: 22 to 31 µs each time, but only 6 to 8 µs of the 1,220 µs that writing a page to a
  USB disk takes (QEMU, 2 CPUs, busy host, 2026-12-30), so it matters for loads with many processes. None is a bug.
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** the txtsetup.sif sections, then
  install-smoke's arm64 disk layout.
  **Done when:** install-smoke runs on arm64 and the flush is per address space.
- [ ] **Input unification migration** *(input-architecture, roadmap §10a)*: USB HID as the
  default smoke input transport ×3 arches; retire `arm64input` + `i8042prt` (or demote to
  explicit fallback). The usbxhci gap is closed: USB HID is the Pi 4's keyboard and mouse
  (2026-09-26, `docs/engineering/usbxhci-design.md`), and arm64input now yields
  `KeyboardClass0`/`PointerClass0` to kbdclass/mouclass wherever it finds no virtio-input.
  Checked 2026-12-20: the arm64 smoke still uses virtio-input by default.
  **Owner:** none. **Plan:**
  [`input-architecture-and-unification.md`](../engineering/archive/input-architecture-and-unification.md).
  **Next:** see row 10a. **Done when:** see row 10a.
- [ ] **Warm-build driver-relink infra bug** *(input lane)*: warm `vibeos-cli build` doesn't
  relink driver `.sys` after an `ntkrnl-sys` edit — false-fresh family; cost 3 debug rounds.
  Unverified 2026-12-20: related false-fresh fixes landed (`c85f3c1dc60`, `b2f53cf6b2a`,
  `cfa8ebbf7ea`), but none names this case.
  **Owner:** none. **Plan:** this entry. **Next:** edit `ntkrnl-sys`, build warm, and see whether a
  driver relinks. **Done when:** it relinks, or the miss is fixed.
- [ ] **KD continuation** *(windbg handoff)*: amd64 same-CPL `int 2Dh` machine-frame
  reconstruction corrupts the resumed context. Low priority; repro recipe in the archived doc.
  **Owner:** none. **Plan:** this entry. **Next:** run the archived repro. **Done when:** a session
  resumes after a break with its registers intact.
- [ ] **Ghost-tax Tier-2 residue** *(ghost-tax §3T2)*: panic→serial on arm64 (PL011 silent
  today); cold-cadence policy (needs user decision); verify_abi internal-symbol coverage
  (the #1 ABI blind spot, R6/R7 class); boot-duration trending; STALE_MEDIA auto-heal
  (`smoke --rebuild-if-stale`); ~~net-stage cost fix (`--skip-clean-build` in folded net suite)~~ (done: `tests/qemu/test_network_media.py`).
  **Owner:** none. **Plan:**
  [`ghost-tax-diagnosis-and-program.md`](../engineering/archive/ghost-tax-diagnosis-and-program.md).
  **Next:** a PL011 sink in panic-common for arm64; the user decides the cold cadence. **Done
  when:** each item here is done or dropped.
- [ ] **Ghost-tax Tier-3 workstreams** *(ghost-tax §3T3)*: toolchain-UB kill program
  (split-debuginfo bootable kernel, arm64 trap-unreachable, xchg-width scanner); XLAT lint
  pack (`lint_xlat.py` from the field-manual §4 greps).
  Not started on 2026-12-20.
  **Owner:** none. **Plan:**
  [`ghost-tax-diagnosis-and-program.md`](../engineering/archive/ghost-tax-diagnosis-and-program.md).
  **Next:** turn the field-manual §4 greps into one lint rule. **Done when:** the rule runs at zero
  and the toolchain items are done or dropped.
- [ ] **Deferred lint stock** *(ghost-tax landing)*: 30 SILENT_LOOP rows (136 in July);
  the lint_kernel stock (Tier 4); 6 RtlFill/MoveMemory macro-decls;
  verify_signatures `#[cfg]` FP; ~150 benign dead-decl deletions.
  **Owner:** none. **Plan:** this entry. **Next:** the 30 loops, with Tier 4. **Done when:** Tier
  4's baselines are done.
- [ ] **Tooling-consolidation residue** *(tooling plan T0/T1/T2/LT)*: `.responses/` GC policy
  (paid-artifact-safe); gdb-helpers `list-threads.py` archive-and-rewire; verify_constants +
  scan_inline_flag_literals merge; 4 cache-reassemblers → one `rustconv reassemble`;
  one-arch-source-of-truth (archcfg feeds scanners + run.sh); committed_drift `.res` check
  must run inside the canon mount (currently SKIPs); long-term: unify the FFI cluster on
  verify_signatures.
  Checked 2026-12-20: `list-threads.py` is still in use, archcfg is still Python, and one cache
  reassembler is left, archived.
  **Owner:** lint-rs. **Plan:**
  [`tooling-rust-plan.md`](../engineering/active-lanes/tooling-rust-plan.md). **Next:** go through
  the list and strike what the native rewrite replaced. **Done when:** every item is done or struck.
- [ ] **Driver-local enum const verification** *(input lane, task #14)*: extend
  verify_constants to driver-local enums (enum-drift class).
  Partly covered 2026-12-20: `verify_constants_enums` scans all of `sdk/lib/rust` (4 baselined
  rows). It reads a fixed set of C headers, so enums private to one driver are probably not seen.
  **Owner:** none. **Plan:** this entry. **Next:** confirm that with one driver's private enum.
  **Done when:** a planted drift in a driver-local enum fails `check`.
- [ ] **cdfs FSCTL / classpnp bind-all nests** *(input lane, task #9)*: 185
  unreachable-pattern warnings, orthogonal cleanup.
  Not re-measured; `scan_bind_all_matches` reports this class now, but `check` does not run it.
  **Owner:** none. **Plan:** this entry. **Next:** run that scan on the two crates. **Done when:**
  both crates are at zero.
- [ ] **msctfime full `port cppapp` regen** *(cpp-cluster, 2026-12-04)*: the shipped crate
  is the 2026-10 generator's output with three classes (CicBridge, CFnDocFeed and msctf's
  CLangBarMgr) GRAFTED from today's render, because they carried an unset interface vptr. A
  full derive → island → resolve → cppapp regen drifts two months and leaves 225 rustc
  errors. It is parked in stash "cpp-cluster: msctfime full regen 2026-12-04 (225 errors;
  reference only)" and `~/vibeos-rust-staging/cpp-cluster/msctfime-regen-20261204/`
  (cpp_classes.rs and the post-regen port state). Start with `rustconv crate-repair
  msctfime-rust --arches i386 amd64 arm64` before any paid fix. Most of the 225 come from
  three roots: `CicIMCCLock`/`CicArray` re-laid by the island instead of re-exported from
  cicero-rust, the INITGUID GUIDs defined twice, and `FN_LanguageProfilesCallback`.
  **Owner:** cpp-cluster. **Plan:**
  [`cpp-cluster-plan.md`](../engineering/active-lanes/cpp-cluster-plan.md) and this entry. **Next:**
  the `crate-repair` run above. **Done when:** msctfime ships from one regeneration with no grafted
  class.
- [ ] **msctfime has no runtime check** *(cpp-cluster, 2026-12-04)*: no oracle or modrun
  probe reaches CicBridge or CFnDocFeed, the two classes whose vptr fix is grafted. msctf's
  CLangBarMgr is covered (modrun suite `msctf`, Rust = C on all three arches). msctfime
  needs a `msctfime_c` oracle and a probe through its exports (CtfImeCreateThreadMgr /
  ImeInquire), or a CUAS IME session in the guest.
  **Owner:** cpp-cluster. **Plan:** this entry. **Next:** build the `msctfime_c` oracle. **Done
  when:** a modrun suite covers both classes, Rust = C on every arch.
- [ ] **Reproducible builds — final gate wiring** *(deterministic-builds-plan)*: rungs 1–5 are
  essentially DONE (canonical path, PE-timestamp, SOURCE_DATE_EPOCH, build-id, gauge all ✅);
  only loose ends remain — rungs 2a/2b are *gate-pending* (implemented, not yet enforced), an
  optional cross-worktree `diff-dirs`/`diffoscope` proof, and the C `trim-paths` add. Hardlink-
  dedup is BANNED (fleet-isolation law). Gauge: `vibeos-cli repro`.
  **Owner:** none. **Plan:** [`build-system.md`](../engineering/build-system.md). **Next:** turn on
  rungs 2a/2b in the gate. **Done when:** the gate fails on a build that does not reproduce.
- [ ] **Payload-harness follow-ons** *(payload-harness-design)*: Workstream A (delete the
  winlogon spawn hack → fixed `ProcessStartupItems`); Workstream B (vibeagent guest-exec
  channel — highest-value); PuTTY payload (pure-YAML generalization exam).
  Checked 2026-12-20: the spawn code is still in `winlogon.rs`, and there is no vibeagent.
  **Owner:** none. **Plan:**
  [`payload-harness-design.md`](../engineering/archive/payload-harness-design.md). **Next:**
  Workstream A. **Done when:** no payload is started from winlogon and the host can run a command in
  the guest.
- [ ] **Payload build options stick, and `check` buries why** *(cpp-cluster, 2026-12-04)*:
  `--apitests`/`--rostests` (and `--winetests` values) persist in a build dir's CMake cache
  after a payload build. The next plain `check` then fails `generated_manifests_fresh`, but
  it reports all 170 scanners as "SCANNER_ERROR: did not complete" and leaves the one FATAL
  that names the cause in full.log. The reset is a hand-typed recipe (`cmake
  -DENABLE_ROSTESTS=OFF -DENABLE_ROSTESTS_APITESTS=OFF .` at the canon mount, then rebuild)
  with no CLI behind it. Owed: a `build` flag that turns the payload options back off, and
  `check` surfacing a scanner FATAL as the verdict line.
  **Mostly done 2026-12-20:** a plain build turns `--rostests` back off (`fc2181a06eb`); it names a
  carried `--kmtests`/`--apitests`, and gates reset them (`3d06d651f30`); a scanner error now prints
  its cause (`vibeos-lint/src/verdict.rs`).
  **Owner:** none. **Plan:** this entry. **Next:** confirm `--winetests` values reset too. **Done
  when:** a plain build after a payload build passes `check`.
- [ ] **arm64 harness waits sweep**: boot_timeout right-sized (540→180); net-suite/snapshot/
  per-milestone waits likely still oversized.
  **Owner:** none. **Plan:** this entry. **Next:** read the passing arm64 runs' times and set each
  wait from them. **Done when:** each wait is about three times the slowest pass.
- [ ] **cswitchdep follow-ons** *(cswitchdep lane closed 2026-07-11, `cswitchdep-design.md`)*:
  (a) per-check subset arming `CSWITCH=irql,parity` — deliberately not built (would add a
  runtime-mask branch to every hot-path tap for a single-digit-% overhead the cost model
  already accepts); cheap to add if a measured soak overhead ever justifies it. (b) The
  overnight cswitch/lockdep farm soak — run `vibeos-cli farm ... ` when the host is quiet and
  read the new `farm-report` "tripwire hits" section (clusters green-boot violations).
  **Owner:** none. **Plan:** [`cswitchdep-design.md`](../engineering/cswitchdep-design.md).
  **Next:** (b), the overnight soak. **Done when:** the soak's hits are fixed or registered; (a)
  needs no work.
- [x] **Stable-everything toolchain program** — **DONE 2026-07-12** (lane `stable-toolchain`;
  writeup `../engineering/stable-toolchain-plan.md`). All 4 nightly deps killed:
  (1) `link_llvm_intrinsics` → `code_addr!()`. (2) `-Z build-std` + the custom JSON targets →
  amd64/arm64 now build the **builtin triples on pinned stable**; 80 target JSONs deleted;
  `abi-return-struct-as-int` audit discharged (proven inert off 32-bit x86); ntoskrnl `.text`
  measured **+0.4% amd64 / −2.9% arm64** (the feared ~2.4× never materialised). (3) `c_variadic`
  → C `va_start` shims + a `varargs-rust` wrapper; zero of the 184 call sites changed.
  (4) `linkage` → the `hal-cargo` use was vestigial, just deleted. Toolchain now pinned
  (`rust-toolchain.toml`). The last nightly users, the i386 kernel cells and the i386 spec stubs, went
  with the i386 kernel (2026-12-24) and cut step 7.
- [ ] **One self-jump function left (30 in July)** *(found by the new
  `tools/scan_self_recursive.py`; baselined in `tools/lint-baseline/scan_self_recursive.txt`,
  gate fails on NEW ones)*: functions whose first instruction jumps to their own entry — the CPU
  spins forever with **no bugcheck and no serial output**. 23× a C `exp2()` that LLVM folded into
  a call to itself (same idiom-recursion trap as field manual §9.65, in C — needs
  `-fno-builtin-exp2` on those TUs); classpnp's local `KeRaiseIrql`/`KeLowerIrql` stubs (hang if
  ever called); `ftfd.dll`'s `rust_begin_unwind` written as `loop {}` (a panic that hangs
  silently — should adopt `panic-common`); `cdrom.sys: abort`. Tracked and owed, not accepted.
  **Update 2026-12-20:** the baseline holds only `cdrom.sys: abort` (amd64, arm64). The `exp2` twins
  are gone (`03f04e374ec`), classpnp's stubs are fixed (`e5bda6c1a03`), and ftfd uses
  `panic_common`.
  **Owner:** none. **Plan:** this entry. **Next:** route cdrom-rust's `abort` to `panic-common`.
  **Done when:** the baseline is empty.
- [ ] **Rust warnings tail, from the retired `warnings-burndown` lane** (added 2026-11-29):
  clashing_extern: the ntoskrnl-side crates were cleared to 0 on 2026-11-29 (`1e0ecf68de5`, `e7ff0d78974`, `50ed118f1e7`, plus classpnp/disk/mountmgr/freeldr earlier); only win32k remains (209 at 2026-11-29, not re-measured) -- mostly harmless spellings,
  unused_assignments/unreachable_code (C-faithful so far), NOISE ~2100. Re-measure with
  `tools/codegen warning-census build-* --recheck-store-hits` before starting (native since
  2026-12-08); its ranker is native too (`tools/codegen rank-unused-assignments`). *(archive/warnings-burndown-plan.md, HANDOFF)*
  **Owner:** none. **Plan:**
  [`warnings-burndown-plan.md`](../engineering/archive/warnings-burndown-plan.md). **Next:**
  re-measure win32k with the census. **Done when:** the census shows no class that can hide a bug.
- [ ] **Build scripts and proc-macros inside the artifact-store sandbox** *(LOW priority;
  user, 2026-12-04: "adjust the build sandboxing later in a broader caching pass")*: the four
  registry crates the store still cannot cache (libm 0.2.16 and smoltcp 0.13.1 have `build.rs`;
  libz-rs-sys pulls `libc`'s `build.rs`; virtio-drivers needs the `thiserror`/`enumn`
  proc-macros) are blocked on EXECUTING compile-time code in the sandbox, not on registry
  fetching. That is a trust-model change (a script can read whatever the sandbox exposes and
  emit cfgs that choose sources), so design it with the broader caching pass, not alone.
  Payoff today is small: four small crates. *(`immutable-build-artifacts`
  "Still owed", 686507a6c5a)*
  **Owner:** research. **Plan:**
  [`immutable-build-artifacts.md`](../engineering/immutable-build-artifacts.md). **Next:** wait for
  the broader caching pass. **Done when:** the four crates are cached, or the user drops this.
- [ ] **A store reference without its action should cost one rebuild, not stop everybody** *(LOW
  priority, 2026-12-25)*: today one such reference fails the preflight of every build of its lane
  (`Store::restore_refs`) and every collection (`gc`). Nothing is known to leave one behind:
  `artifact_store.rs` syncs an action before a reference to it. Better: drop just that reference
  with a clear line, and let the build make the action again.
  **Owner:** none. **Plan:** this entry. **Next:** decide in `restore_refs` and `gc` when a missing
  action is safe to drop. **Done when:** a test removes an action and the next build succeeds.
- [ ] **A lane that already runs wide jobs can still hold every CPU slot for a while** *(LOW
  priority, 2026-12-25)*: the broker's limit per lane (`tools/host-jobs/src/lanes.rs`) bounds what
  a lane starts while others wait. It takes nothing back, and it leaves no slot idle. In a replay
  of the 2026-12-25 blockage one lane held 16 slots and got the last two while nobody waited for
  a moment, and no other lane started a job for 67 s (337 s without the limit).
  **Owner:** none. **Plan:** this entry. **Next:** replay keeping one slot free for lanes that were
  busy a moment ago, and weigh the idle slots. **Done when:** that is in, or measured as not worth it.

- [ ] **sccache unpacks its entries into every tree instead of sharing them** *(LOW priority, 2026-12-26)*:
  a hit writes the unpacked object once more per worktree, though XFS could share the blocks.
  A `file_clone` mode that shares them was proposed upstream: mozilla/sccache PR 2640 was closed unmerged
  on 2026-10-11, PR 2739 is open (looked 2026-12-26). It keeps entries uncompressed, 523 MiB instead of
  184 in its author's benchmark. `prune --share` finds the copies afterwards.
  **Owner:** none. **Plan:** this entry. **Next:** nothing until a release has it; then weigh the
  larger cache against what the trees save. **Done when:** that is measured, and it is on or dropped.

- [ ] **scan_import_shadows can't judge a cell that an older cell-cache entry restored** *(research, 2026-12-21)*:
  a hit brings back neither the cell's link line nor the archives it read. Since 2026-12-24 a real
  link records an extract of them with the image (`link-facts.tsv`, build-system.md "Whole-cell
  cache") and the lint judges a restored cell by it; an entry recorded before that has none, and
  its cell counts as not judged. So **after `build --clean` with the cell cache on, the lint fails**
  until the cells have been linked once by a tool that records it: don't use `--clean` ahead of a
  gate before then. The Rust 1.100 bump links every cell. **Owner:** lint-rs. **Done when:** the
  first gate after the bump has recorded them, a `--clean` tree judges every cell, and a cell that
  isn't judged is an error (drop `too_few` in import_shadows.rs, the limit of one half).
- [ ] **`smoke --payload` boots twice** *(control-plane, 2026-12-20; research lane measured it)*:
  it first runs the plain desktop smoke boot, then `tests/qemu/test_payload.py` launches a
  second VM for the payload, so every payload lane pays a whole extra boot plus the gap to the
  second launch, about 4+ minutes. In gate `20261220-172256-jE3pw8` the appstorm32 lane spent
  245 s on the first boot and ~4 more minutes before the payload VM started, out of 1308 s.
  Fix in `smoke --payload` (`smoke_run.rs` `payload_stage`): grade the boot markers and the
  payload in one VM, keeping the same failure classification for a boot that never reaches the
  desktop. It would let a short WoW64 canary gate every run (x64-primary-plan.md, P1 status).
  **Owner:** none (filed by control-plane). **Plan:** this entry. **Next:** in `smoke_run.rs`
  `payload_stage`, grade boot markers and payload in one VM. **Done when:** `smoke --payload`
  boots once and a boot that never reaches the desktop still fails as a boot failure.
- [ ] **KeGetPcr x18 cohab dedup** *(cswitchdep arm64 first-light, task #2)*: the x18
  `ddk::KeGetPcr` copies are unsafe in switch context — dedup to the single TPIDR-backed path.
  Still open 2026-12-20: some kernel crates still import the linked x18 copy.
  **Owner:** none. **Plan:** this entry. **Next:** move those imports to `ntkrnl-sys`'s inline
  `KeGetPcr`. **Done when:** no arm64 kernel code reads the PCR through x18.

#### From the 2026-12-10 docs audit

Each bullet: idea, source, evidence it is still owed (checked against origin/master `f60e33f41c4` on 2026-12-10 unless noted).

- [ ] **Make cswitchdep per-CPU**: `cpu: CpuState` becomes `cpus: [CpuState; MAX_CPU]` indexed by `Prcb->Number` (~15 tap sites, ~1-2 h); one global `VIBEOS_CSWITCHDEP.cpu` shared by both CPUs gives SWAP_IRQL / held-count false positives at `-smp 2`. *Source:* `archive/smp-bringup-quest.md:678` ("OWED in-lane"). *Evidence:* `ntoskrnl-rust/src/ke/cswitchdep.rs:385,388,409` still use `VIBEOS_CSWITCHDEP.cpu`; no `cpus` array; the cswitchdep follow-ons ledger bullet omits it.
  Still so 2026-12-20.
  **Owner:** none. **Plan:** [`cswitchdep-design.md`](../engineering/cswitchdep-design.md).
  **Next:** the array change. **Done when:** a two-CPU cswitchdep boot has no false report.
- [ ] **Render-completeness smoke markers**: emit and assert `[EXPLORER] start button painted` / `clock painted` / `[NOTEPAD] painted` so a half-painted shell cannot go green (the smoke screenshot is taken before the taskbar renders). *Source:* `archive/ui-render-completeness-investigation.md:263`. *Evidence:* `git grep 'start button painted\|clock painted'` over tests/tools/sdk/base = 0 hits.
  Still 0 on 2026-12-20.
  **Owner:** none. **Plan:** this entry. **Next:** print the three markers after the first paint and
  assert them in smoke. **Done when:** a smoke with an unpainted taskbar fails.
- [ ] **Lock `unreachable_patterns` at deny** (swallowed-`match`-arm class; drove the LCMapString bug; residual 3 benign per `archive/warnings-burndown-plan.md:1667`). *Source:* `archive/ui-render-completeness-investigation.md:259`, `archive/performance-investigation.md:219`. *Evidence:* no `unreachable_patterns` in any `*.toml`; not confirmed whether individual crates set it via `#![deny]` (no build run). Add to the `rust_ub_deny` ratchet or a sibling.
  **2026-12-20:** `scan_bind_all_matches` now forces the warning on and treats it as a finding, but
  it is not wired into `check` (the note in `vibeos-lint/src/rules/mod.rs` says why).
  **Owner:** none. **Plan:** [`vibeos-lint-design.md`](../engineering/vibeos-lint-design.md).
  **Next:** make that scan work from a cold target dir and add it to `check`. **Done when:** `check`
  fails on a new unreachable arm.
- [ ] **Tag/enum constant finders as a 0-baseline gate**: `--enums` finder, TAG_ byte-order check, untagged-literal call-arg pass (207 real constant bugs found by this family; "both tools now report 0"). *Source:* `archive/sync-instrumentation-design.md:311-320`. *Evidence:* low-med confidence: vibeos-lint has `inline_flag_literals`, `info_class_literals`, `const_vs_*` but no tag/enum-finder rule (not verified exhaustively).
  **Partly done 2026-12-20:** `verify_constants_enums` is the enum finder (4 rows), and
  `verify_constants_shared` reads `tag.h` but skips `TAG_` names.
  **Owner:** none. **Plan:** this entry. **Next:** check `TAG_` byte order and untagged literals.
  **Done when:** both are lint rules at zero.
- [ ] **Shadow-struct redeclaration lint** (fantasy-offset copies of bindgen types, e.g. `_KUSER_SHARED_DATA` in 5 files, found only by a TCG hardware watchpoint). *Source:* `archive/smp-bringup-quest.md:524`. *Evidence:* no rule by that name in `tools/vibeos-lint/src/rules/`; `struct_vs_clang`, `export_shadows`, `shadowed_c_define` may partly cover it (coverage not checked).
  Coverage still not checked.
  **Owner:** none. **Plan:** this entry. **Next:** plant one wrong `_KUSER_SHARED_DATA` copy and see
  which rule fires. **Done when:** a wrong hand-written copy of a bound type fails `check`.
- [ ] **arm64 `MI_MAKE_ACCESSED_PAGE` sibling guard and the unanswered "why only the MP kernel"**: the transition-PTE resolve path (`pagfault.rs:1122`) ORs the same protection table and is "owed a guard"; the `[NOACCESSPTE]` guard (`ntkrnl-sys/src/mm.rs:936`) covers the primary path only, and the MP-only trigger is not in the registry. *Source:* `archive/smp-bringup-quest.md:2426-2440`.
  Unverified 2026-12-20.
  **Owner:** none. **Plan:** this entry. **Next:** read the resolve path against the guarded
  one. **Done when:** the sibling path has the guard or a note says why not.
- [ ] **arm64 ignores the `NOEXECUTE=` boot option**: `KiInitMachineDependent` (`ke/arm64/kiinit.rs`) always sets the NX policy to opt-in. amd64 reads `ALWAYSON`, `OPTOUT`, `OPTIN` and `ALWAYSOFF` from the load options (`ke/amd64/kiinit.rs`). Done when both read them through one function.
- [ ] **`FlushViewOfFile` writes nothing.** `MmFlushVirtualMemory` (`ARM3/virtual.rs`) is a stub that returns success, as in the C. A mapped file's changes reach the disk when the view is unmapped or the pages are written for another reason. Found by reading, 2026-12-27. **Owner:** none. **Next:** find the view's section and flush the range, taking the file's lock before `CcFlushCache` takes `FlushCacheLock`. **Done when:** a test changes a mapped page, flushes the view without unmapping it, and finds the change on the disk.
- [ ] **User pages on amd64 don't carry the execute protection yet.** **Owner:** fex. **Done when:** viewprot passes on amd64 and is in the gate's amd64 list.
- [ ] **Probe fix for a kernel return with a user-VA Pc, and the arm64 frame-based target-mode test** (deferred because editing .rs aborted a running soak; re-soak is the only way to tell cause from corruption). *Source:* `archive/smp-bringup-quest.md:2324,2359`. *Evidence:* low-med; `[KSTKW]` exists, the `PreviousMode`-vs-frame follow-up is in no live doc.
  Unverified 2026-12-20.
  **Owner:** none. **Plan:** this entry. **Next:** re-read the two archived notes against
  today's code. **Done when:** the fix lands after a soak, or the item is closed.
- [ ] **ata-stack-port leftovers**: busintrf/pmeintf/pdo half of upstream `81f04b39ba4` and ~~the upstream arbiter rewrite `023d8af5566`~~ (ported 2026-10-10, `935f586bdc4`; old `ArbInitializeArbiterInstance` name still exported); real-hardware PCIe/PME. *Source:* `active-lanes/upstream-sync-merge-decisions.md:893-894` (buried in a 69 KB doc). *Evidence:* branch `ata-stack-port` last commit 2026-10-10; atapi-rust/pciidex-rust landed.
  **2026-12-20:** `ArbInitializeArbiterInstance` is no longer in the code. The busintrf/pmeintf/pdo
  half was not checked.
  **Owner:** upstream-sync. **Plan:**
  [`upstream-sync-merge-decisions.md`](../engineering/active-lanes/upstream-sync-merge-decisions.md).
  **Next:** compare upstream `81f04b39ba4` with pciidex-rust. **Done when:** that half is ported or
  declined in the decisions doc.
- [ ] **Notepad (and other GUI apps) still arm64-only in winlogon** because of the amd64/i386 `pDeskInfo` desktop-heap AV. *Source:* `archive/ui-render-completeness-investigation.md:246`. *Evidence:* `winlogon-rust/src/winlogon.rs:495` still `#[cfg(target_arch = "aarch64")]` ("only the arm64 notepad gate"); x86 appstorm runs 52 apps including notepad, so probably stale: confirm with one x86 smoke screenshot, then delete the cfg.
  The cfg is still there on 2026-12-20.
  **Owner:** none. **Plan:** this entry. **Next:** that screenshot. **Done when:** notepad starts on
  every arch or the bug is registered.
- [ ] **Tray top-edge 3 px never painted (ghost doubled version string)**: WM_NCPAINT reaches explorer's static proc `0x00402E70` but never CTrayWindow's ATL map. *Source:* `archive/ui-render-completeness-investigation.md:274-310`. *Evidence:* low; may be moot after the 2026-12-04/09 de-brand and `DisplayBootBitmap` work. Re-screenshot first; if present, fold into the "Desktop and applet cosmetics" registry entry.
  Unverified 2026-12-20.
  **Owner:** none. **Plan:** this entry. **Next:** a new screenshot. **Done when:** the strip is
  painted, or the bug is in the registry.
- [ ] **Boot media strip follow-ups**: ~~bootcd/regtest `.lst`~~ (done: `boot/boot_images.cmake` strips both) and ~~`reactos.cab`~~ (done 2026-12-28: its files are stripped before they are packed); arm64 ramdisk staging could take the same pass. *Source:* `archive/performance-investigation.md:252`. *Evidence:* low; not re-checked on master.
  **Owner:** none. **Plan:** this entry. **Next:** strip in `qemu/mkramdisk.sh`, or note that row
  10b retires it. **Done when:** the arm64 image is stripped or gone.
- [x] **`--allow-multiple-definition` still in explorer/advapi32/kernel32 CMakeLists**: step 3 is owned by `one-rust-graph-plan.md`; confirm it is tracked there (branch `kill-allow-multiple-def`, 2026-07-10, parked). *Source:* `archive/allow-multiple-definition-ratchet.md` header.
  **Done 2026-12-20:** only comments mention it there now, and `one-rust-graph-plan.md` tracks the
  three modules' remaining work.
- [x] **Frozen "proposed" items that are not done**: network boot (10e), IronRDP server (10g; `rdp-server-design.md` exists, no code), Win10 import-gap census (12a, appears only in `modern-windows-compat-roadmap.md`); and the 2026-03 ideas SQLite registry (§1), Kani expansion (§4b), lock-free MFN/PFN (§6b), futex primitives (§6c), none started (`git grep -il sqlitereg` = 0). Schedule or drop the latter four. *Source:* this roadmap.
  **Settled 2026-12-20:** 10e and 10g have owner lines in §10, the 12a census tool exists, §4b went
  to Phase 1 item 8, and §1, §6b and §6c are dropped.
- [x] **shell32 C++ tail is STALLED, not dead**: header "ACTIVE (2026-07-18)", last commit 2026-08-04, no live branch; `rust-port-status.md` points at it; banked translations in `~/vibeos-rust-staging/shell32-cpp-tail/`. *Source:* `active-lanes/shell32-cpp-tail-plan.md`.
  **Done, checked 2026-12-20:** no `.c` or `.cpp` is left in the CMake of shell32, shellmenu,
  shelldesktop or shellrecyclebin, and shell32 links through `shell32-cargo`. The plan doc's header
  is stale.
- [ ] **rustconv-speedrun items its plan still lists as owed** (archived 2026-12-10): quality measurement (errors/function after the deterministic pipeline, escalate vs always-on, remaining 11 TUs), ~~arm64 `KxFreezeExecution` empty stub~~ (done 2026-10-04, `cd68875050b`), `KeSetTimeIncrement` amd64-only SharedUserData zeroing, `seh-truncation-suspects.json`. *Source:* `archive/rustconv-speedrun-plan.md` (search "Owed"). Review before treating the lane as closed.
  Checked 2026-12-20: `KeSetTimeIncrement` still zeroes on amd64 only, with the reason in a comment.
  **Owner:** none. **Plan:**
  [`rustconv-speedrun-plan.md`](../engineering/archive/rustconv-speedrun-plan.md). **Next:** decide
  whether the rest still matters now that translation is done. **Done when:** each item is done or
  struck.
- [ ] **Unresolved CONFIRMED findings in the archived upstream-sync sweeps**: the 14 sweep/verified-findings/flipped-tu-review/win32k-sweep/diff-shape docs were archived 2026-12-10 on the stated basis that merge-decisions and the phase4 queue harvested them; that harvest was not re-verified per finding. *Source:* `archive/upstream-sync-*.md`.
  Not re-verified 2026-12-20.
  **Owner:** upstream-sync. **Plan:**
  [`upstream-sync-phase4-review-queue.md`](../engineering/active-lanes/upstream-sync-phase4-review-queue.md).
  **Next:** check the CONFIRMED rows against that queue. **Done when:** every CONFIRMED row is in
  the queue, fixed or declined.
- *(merged from `lost-ideas-eng.md`, engineering-docs audit; evidence as stated by that audit, not re-verified here)*
- [ ] `vibeos-cli check-host` preflight that probes the host-dependency table and names what to install — source docs/engineering/host-setup.md:78 (was host-dependencies.md "This should be a command") — `git grep check-host` finds only the doc; no code, roadmap or lane
  Still so 2026-12-20.
  **Owner:** none. **Plan:** [`host-setup.md`](../engineering/host-setup.md). **Next:** a command
  that reads the table. **Done when:** it names every missing package on a bare host.
- [ ] qemu-launch remaining work: move `gdbengine.py` detached `debug start` media staging out of the launch lock; record/replay trace transformation still runs under the lock; prompt fatal-serial detection (120 s silent wait after BUGCHECK 0x1E before KNOWN_FLAKE) — source docs/engineering/qemu-execution-layer.md:113 ("Remaining work", was qemu-launch-concurrency.md:102) — not in docs/product or active-lanes (qemu-perf-plan covers WHPX only)
  Still listed there 2026-12-20.
  **Owner:** none. **Plan:** [`qemu-execution-layer.md`](../engineering/qemu-execution-layer.md).
  **Next:** move the detached `debug start` staging out of the lock. **Done when:** its "Remaining
  work" list is empty.
- [ ] RDP NLA/CredSSP "owed, not skipped" — source docs/engineering/rdp-server-design.md:82 — roadmap row 10g exists but no NLA tracking
  **Owner:** none. **Plan:** [`rdp-server-design.md`](../engineering/rdp-server-design.md).
  **Next:** after tier 1 works with TLS and NTLM works in secur32 (next entry). **Done when:** `mstsc` connects with NLA required.
- [ ] **NTLM doesn't work through SSPI** (filed 2026-12-31, read in the code, not run). secur32's NTLM and Negotiate
  (`secur32-rust/src/wine/ntlm.rs`) are Wine's: a helper program from Samba does the work, and the tree has none. So the NTLM package isn't
  offered at all, and Negotiate fails for a client as for a server. Programs can neither log on to another computer this way nor
  check who logs on: that concerns file sharing (SMB), RPC with authentication, web servers that ask for NTLM, and remote desktop with NLA (10g). lsass has
  one half: msv1_0 checks a network logon and returns the session key (modrun suite `logon`, case `netprofile`).
  **Owner:** none. **Plan:** this entry. **Next:** the server side in secur32: it makes the challenge, and lsass checks the answer
  (`MsV1_0NetworkLogon`); then the client side; run the winetest `secur32:ntlm` and compare with Windows 11. **Done when:** a client and a
  server program authenticate with a local account through NTLM and through Negotiate, a wrong password is refused, signed and
  encrypted messages arrive, and secur32 needs no helper program.
- [ ] **32-bit programs on arm64: services can't write into a page that the program has run code from** (filed 2026-12-31; seen with
  NtReadVirtualMemory, the rest read in the code). FEX write-protects a page once it has translated code from it. A write by the program
  itself is caught and allowed, a write by the kernel fails with STATUS_ACCESS_VIOLATION. Only NtReadFile tells FEX beforehand
  (`BTCpuNotifyReadFile`), and a read that returns pending may be finished after the page is protected again. NtWriteVirtualMemory tells
  FEX only after the write, and NtDeviceIoControlFile (a socket's recv) and the query services never do. Programs that unpack code into
  a page they have run are affected.
  **Owner:** CRT, fex reviews. **Plan:** this entry. **Next:** a 32-bit test that runs code from a page and then writes into it with a file read,
  a pending read, recv, NtReadVirtualMemory and NtWriteVirtualMemory; compare with Windows 11, then fix it in wow64. Two cases need a test of their
  own: a read that is finished after the page is protected again, and a pipe read that waits while NtReadFile holds FEX's locks. **Done when:** the
  test passes on arm64 and amd64, and the new code in the page is what runs.
- [ ] **Compatibility shims: what is still missing** (filed 2026-12-31). Since the table of shims is found again, the appshim tests run on
  amd64 and arm64. Missing: the shims IgnoreChromeSandbox, AddProcessParametersFlags and VerifyVersionInfoLite; IgnoreFreeLibrary has three
  failing checks that Windows 11 passes. `apphelp.dll` says version 6.0: with 10.0 two tests expect Windows 10's tag names and a version 3
  database, and 167 more checks fail.
  **Owner:** none. **Plan:** this entry. **Next:** IgnoreFreeLibrary, then Windows 10's tags and database version, then the version number.
  **Done when:** `ignorefreelib` passes, and `apphelp` and `db` fail no check with version 10.0 that Windows 11 passes.
- [ ] The `mstsc` client is built without CredSSP (`WITH_CREDSSP` is never defined, `vendor/rdesktop/iso.c`), so it
  can't connect to a server that requires NLA, and no test connects it to any server.
  **Owner:** none. **Next:** a test that connects `mstsc` to an RDP server. **Done when:** it connects to a
  server that requires NLA.
- [ ] Latent `KDDEBUG` compile break in kdcom-serial-rust / kdgdb-rust; sweep for C constants mistranslated as `extern static` (maybe a lint rule) — source docs/engineering/stable-toolchain-plan.md:112-131 — no KDDEBUG hit in roadmap/lanes
  Still latent 2026-12-20.
  **Owner:** none. **Plan:** [`stable-toolchain-plan.md`](../engineering/stable-toolchain-plan.md).
  **Next:** build both crates with the feature on. **Done when:** both compile with it, or the
  feature is deleted.
- [x] Shared-build binary scanning was deferred — source docs/engineering/disk-optimization.md:242 — no tracking found
  **Done:** it was deferred only to the full gate, which passed (`20261015-191430-26o27ggr`).
- [ ] dns-resolver-plan: guest lookup through netstack via slirp `dnsq` + smoke x3 after cutover — source docs/engineering/archive/dns-resolver-plan.md (was dns-resolver-plan.md:149) — cutover documented 2026-12-04, verification not confirmed
  **2026-12-20:** `dnsq` passed on amd64 (`20261204-135403-wCR7FG`) and matched Windows
  (`20261205-090127-DHlmtS`). The plan does not record the other arches.
  **Owner:** research. **Plan:**
  [`dns-resolver-plan.md`](../engineering/archive/dns-resolver-plan.md). **Next:** run `dnsq`
  on i386 and arm64, and add AAAA. **Done when:** it passes on every arch.
- [ ] usbxhci limits: SuperSpeed hubs / isochronous / suspend-resume (~~USB 2 hubs~~, ~~SuperSpeed devices on root ports~~ and ~~physical Pi validation~~ are done, 2026-09-26 on) — source docs/engineering/usbxhci-design.md "Review findings and limits" (was usbxhci-review.md) — roadmap only says "usbxhci gap closed" for HID
  **Owner:** none. **Plan:** [`usbxhci-design.md`](../engineering/usbxhci-design.md),
  [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). **Next:**
  rung D5; the user picks usbhub or a UCX client (Q5). **Done when:** a device behind a SuperSpeed
  hub works.
- [ ] Pi 4 step-5 sysfb-pnp and Pi 4 hardware validation owed until bench gear returns; OptiPlex step 5 done 2026-12-13 (sysfbprobe PASS at 1920x1080 on the 9020, daily-driver plan D0) — source docs/engineering/sysfb-pnp-design.md:4, pi4-bench.md
  **Owner:** none. **Plan:** [`sysfb-pnp-design.md`](../engineering/sysfb-pnp-design.md). **Next:**
  run step 5 when the Pi 4 is back on the bench. **Done when:** sysfbprobe passes on the Pi 4.
- [ ] fleet-verification "still owed before enforcement": mixed-fleet shadow observations, disk byte budgets/retention (merge train retired 2026-11-08 so admission items likely moot; disk-retention items survive) — source docs/engineering/build-system.md#fleet-verification-migration:159,237
  **2026-12-20:** disk admission landed (`a6befac1524`, `e6a0f3588d2`).
  **Owner:** bughunt. **Plan:** [`build-system.md`](../engineering/build-system.md). **Next:** the
  mixed-fleet shadow runs. **Done when:** the doc's "still owed before enforcement" list is empty.

#### From the 2026-12-20 docs audit

Open items moved out of docs archived that day. None has an owner.

- [ ] **Dropped trace lines**: about 208 in ieframe and 74 across advpack, mpr and mapi32.
  `rustconv.trace_restore` restores only a function's entry line, and leaves variadic arguments
  uncast. *Source:* `archive/iedlls-grading.md`, `archive/winedlls4-grading.md`,
  `archive/winedlls6-grading.md`.
  **Owner:** none. **Plan:** this entry. **Next:** a `trace_restore` pass for mid-body lines that
  promotes its own arguments. **Done when:** the trace comparison for those modules is empty.
- [ ] **ieframe and shdocvw have no difftest-contract or modrun suite**, and the webbrowser subtests need
  Gecko. *Source:* `archive/iedlls-grading.md`.
  **Owner:** none. **Plan:** this entry. **Next:** one modrun suite for shdocvw. **Done when:** both
  have a suite that passes against the C.
- [ ] **msxml3's xmlview tests need Gecko too.** `XMLView_create` creates a `CLSID_HTMLDocument`, and
  mshtml refuses it (0x80040111, "Could not load wine-gecko"), so both subtests skip and `xmlview`
  has an `empty` row. *Source:* run 20261222-163427-H31tNQ.
  **Owner:** none. **Plan:** this entry. **Next:** decide on an HTML engine for mshtml. **Done when:**
  `xmlview` runs tests.
- [ ] **mlang is not registered on the image**, so most of inetcomm's mimeintl test is ungraded. *Source:*
  `archive/winedlls6-grading.md`.
  **Owner:** none. **Plan:** this entry. **Next:** register mlang in the hive. **Done when:**
  mimeintl runs past its mlang setup and matches the C.
- [ ] **Two lints**: a 2-D array cast used with an unscaled index, and a dropped `sizeof +` term. No rule
  for either exists. *Source:* `archive/winedlls5-grading.md`.
  **Owner:** none. **Plan:** this entry. **Next:** write each rule against the bug that prompted
  it. **Done when:** both are in `check`.
- [ ] **freeldr's ARC boot-device tree is absent** from `freeldr-rust`. *Source:*
  `archive/upstream-sync-build-conflicts.md`; only the generic `winldr.c` row of
  `flipped-drift-queue.md` covers it.
  **Owner:** none. **Plan:** this entry. **Next:** read upstream's `winldr.c` change against
  `freeldr-rust`. **Done when:** it is ported or recorded as not needed.
- [ ] **`vendor/libm_sse2` is kept only as a test oracle.** *Source:* `archive/vendor-relocation-plan.md`.
  **Owner:** none. **Plan:** [`retire-c-plan.md`](../engineering/retire-c-plan.md). **Next:** point its
  tests at the C baseline. **Done when:** nothing reads it and it is deleted.
- [ ] **Interface metrics are not read from the registry** in the network stack. *Source:*
  `archive/upstream-sync-netstack-hazards.md`.
  **Owner:** none. **Plan:** [`smoltcp-netstack-design.md`](../engineering/smoltcp-netstack-design.md).
  **Next:** read the metric when an interface is added. **Done when:** a registry metric changes
  the route chosen.
- [ ] **`rustconv port resolve` accepts an export that one arch lacks**, and anonymous unions need a hand
  fix. *Source:* `archive/winedlls4-grading.md`, `archive/winedlls6-grading.md`.
  **Owner:** none. **Plan:** this entry. **Next:** make `resolve` require the export on every arch.
  **Done when:** both cases have a rustconv test.

#### Direct3D test coverage (filed 2026-12-21, upstream-sync)

- [ ] **Build Mesa's llvmpipe for the Direct3D test payloads.** Our test Mesa
  (`tools/mesa/build-mesa.sh`) is softpipe with `-Dllvm=disabled`, a reference rasterizer. d3d11's
  `test_occlusion_query` skips its 26.8 Gpixel draw there, and the skip names the renderer; the
  draw runs again under any other. It would take: LLVM's libraries cross-built with the script's
  msvcrt llvm-mingw toolchain for i386, amd64 and arm64 (X86 and AArch64 code generators only),
  pinned and cached like the rest; `-Dllvm=enabled` and the llvmpipe driver; the two softpipe
  patches re-checked against llvmpipe; and a check that its JIT runs in the guest, natively on
  arm64 (executable allocations, instruction-cache flush) and under WoW64, where FEX translates the
  jitted x86 again. Not measured: LLVM's build time and the size it adds to
  `libgallium_wgl.dll`. It is a large build dependency for a test-only gain, so weigh it
  against GPU acceleration in VMs.
  **Owner:** none. **Plan:** this entry. **Next:** cross-build LLVM for amd64 alone and record its
  time and size. **Done when:** the d3d11 suite runs that draw on llvmpipe on every arch.
- [ ] **sysfb offers one display mode.** `IOCTL_VIDEO_QUERY_NUM_AVAIL_MODES` always answers 1
  (`sysfb-rust/src/sysfb.rs`), the mode the firmware set, so dxgi's `test_cursor_clipping`
  has no second mode to switch to and fails; 28 of dxgi's 29 remaining failures under WoW64 are
  mode switches that cannot happen (`20261221-194519-VSCFkE`). A firmware framebuffer cannot change mode after boot,
  so this needs a driver for a display that can (virtio-gpu or QEMU's standard VGA).
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** choose the device; virtio-gpu is
  wanted for GPU acceleration anyway. **Done when:** `test_cursor_clipping` switches modes.
- [ ] **Three win32k display functions, and the monitor list, have never run in a guest.** They
  are translated (`win32k-rust/src/device.rs`, b909d70bd66) but no in-tree code reaches them:
  `VideoPortCallout` (registered with the port driver, which nothing makes call it),
  `EngpFileIoRequest` (behind `EngFileWrite`) and `EngFileIoControl` (both exported for display
  drivers). `EngpUpdateMonitorDevices` runs at boot but stops at sysfb's "not supported", so its
  monitor listing is untested too. **Done when:** a test display driver drives each of them. The same
  driver should cover two fixes that landed without a test: `EngDeleteDriverObj` with a locked object,
  and the size check of a new surface (upstream c3f5a94860e and 5e76d075f10).
- [ ] **No display has a monitor.** `EnumDisplayDevices("\\\\.\\DISPLAY1", 0)` fails: videoprt answered
  `IOCTL_VIDEO_ENUM_MONITOR_PDO`, it left the build (`946a0d1a7ba`), and sysfb sits on no PnP stack and
  registers none. Windows gives such a display a generic non-PnP monitor.
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** decide whether sysfb reports a child
  monitor PDO or win32k supplies the generic one. **Done when:** that call returns a monitor.

## Known bugs & flakes (live registry)

> **Closed entries (FIXED / RESOLVED / DONE / RETRACTED) live in [`known-bugs-closed.md`](known-bugs-closed.md)** (moved verbatim 2026-12-10). This section holds open, owed, partly-fixed and unproven entries only; when one closes, move it there.
>
> **Entry format.** An entry that is marked FIXED names the commit that fixed it (for example
> "FIXED 2026-12-25: `0123abcd456`"), so a later check can find the fix without searching by date. A flake that stopped without a proven cause
> closes when enough comparable runs have passed that at least 8 hits were expected at the old rate, and none
> was seen (chance by luck about 0.03 %). The entry names the old rate with its count, the commit since which it
> hasn't been seen, and the search that counts it. Runs count only on the same arch and with the same kind of
> load. If it comes back, it reopens with all its old evidence. A flake whose cause is proven and fixed closes
> with a test that fails without the fix; it needs no count.

- **Setup's warnings about lost data are unchecked in most languages (OPEN, 2027-01-01, owner none).** An agent
  translated `IDS_WARN_DISK_HOLDS_DATA` for all languages in `base/setup/reactos/lang`, and `IDS_WARN_FORMAT_PARTITION` for
  Finnish, Hebrew, Hindi, Japanese, Norwegian, Vietnamese and Chinese; the rest of the latter comes from text setup's own texts.
  No native speaker has read them. Text setup shows its new lines in English where a language lacks them.
  Two older gaps in the same tables: Hungarian has no page for another system partition (`CHANGE_SYSTEM_PARTITION`), so setup
  shows an error box there, and in Romanian one line of the file system page covers another.
  **Done when** somebody who speaks the language has read each of them, and text setup has the new lines in every language.
- **Setup can check a volume that the user backed out of after a failed format (OPEN, 2027-01-01, owner none).**
  `FsVolCommitOpsQueue` marks the system and install volumes for checking. When a format ends in `STATUS_NOT_SUPPORTED`,
  the file system page comes again, and Escape there returns to the list of partitions with both marks still set. The C does the same.
  **Done when** the marks are gone after that Escape.
- **On a BIOS PC whose first disk holds data without a partition table, setup can't install onto another disk (OPEN,
  2027-01-01, owner none).** The BIOS starts from the first disk, and setup leaves that one alone. Text setup says so and
  names the way out, another boot order; the graphical one only says that there is no system partition.
  **Done when** the graphical setup says it too.
- **Graphical setup: no test formats a partition that held files, to the end (OPEN, 2027-01-02, owner conformance).**
  The payload `setupgui` stops at Cancel. Found by reading: if the record of the chosen format can't be allocated,
  the dialog still counts as answered and setup goes on without formatting (the C does the same).
  **Done when** a payload case formats an NTFS partition on a scratch disk and the install onto it starts.
- **Setup can't install on arm64 (OPEN, 2027-01-01, from reading, no owner).** `txtsetup.sif` has no
  `[Computer.NTarm64]`, `[Map.Computer.NTarm64]` and `[SourceDisksNames.arm64]`, so
  `CreateComputerTypeList` (setuplib `settings.rs`) has nothing to offer. The C has no arm64 branch
  either, and `install-smoke` takes amd64 only. When it comes: the multiprocessor kernel and HAL for every computer, as on amd64.
- **A process can't change its working set limits (OPEN, 2027-01-01, owner conformance).** `MmMaximumWorkingSetSize` and
  `MmMinimumWorkingSetSize` (`ARM3/mmsup.rs`) are never set, so `MmAdjustWorkingSetSize` cuts every new maximum to 0 and refuses it:
  `SetProcessWorkingSetSize` fails with 87, in 32-bit and 64-bit programs alike. Emptying the working set (both values -1)
  isn't implemented and fails with 1. A new process has a minimum of 0 and a maximum of 1200 KB (`20270101-220511-AcBBzE`).
  **Done when** payload `setproc` sets limits, reads them back and empties the working set, with the answers of Windows 11.
- **A program starts although a DLL it imports can't be loaded (OPEN, 2027-01-01, owner to be named by control-plane).** ntdll's loader
  prints "LDR: Skipping missing import %s for %wZ (status %x)" and goes on, whatever the reason (ntdll-rust `ldr/ldrpe.rs`,
  `LdrpHandleOneOldFormatImportDescriptor`; since `0977613c9f3`). The program later jumps to an import entry that was never filled in. Seen
  with little memory: 32-bit `magnify.exe` ran without msvcrt, user32, shell32 and gdi32 (each c0000135) and ended with 0xC0000005 at its first call
  into msvcrt (`20270101-152757-Wq30E8`); `wow64.dll` once went without `win32u.dll` (`20261227-025329-hgfMjA`, 2 pages free). These DLLs
  exist, so "not found" is wrong as well: memory was short. Other logs have c0000017, c000009a and c0000006 in that line.
  Windows 11 creates the process, but the program never runs: exit code 0xC0000135, and `LoadLibrary` of a DLL with a missing import
  fails with error 126 (`20270101-195656-o8OPxF`).
  **Done when** both answers are those of Windows 11, and a search that fails for lack of memory says so.
- **msi waits for a custom action server that did not start (OPEN, 2027-01-01, owner none).** Found by reading.
  `custom.rs` ignores the result of `CreateProcessAsUserW` for the server and then waits in `ConnectNamedPipe`, which has
  no time limit. Wine has the same. **Done when** a start that fails ends the custom action with an error.
- **arm64 started with `/DEBUG`: when a critical process ends, the system stops at a breakpoint instead of with 0xF4 (OPEN, from reading
  the code, 2027-01-01, owner rpi-bringup).** The screen and the log then don't name the process. With no debugger attached, `KdReceivePacket` (`kd-rust`
  `kdio.rs`) reports an answer without a length, so the kernel's question "Break or Ignore?" gets its own first letters as the answer, and
  `PspCatchCriticalBreak` (`ps-rust` `kill.rs`) takes that for "Break". x86 and amd64 turn the debugger off in that case. **Next:** an empty answer
  has length 0, and `kill.rs` takes it as "nobody answered". **Done when:** arm64 with `/DEBUG` stops with 0xF4 and the process's
  name when a critical process is ended.
- **The system can stop with 0x50 in rare cases, with more than one processor (OPEN, 2026-12-31, owner research).**
  Seen once: `20261231-225735-RSrn3X`. **Done when** the cause is fixed and a test covers it.
- **Printers can't be changed, added or printed to through spoolsv (OPEN, 2026-12-27, owner
  upstream-sync).** `SetPrinter` answers ERROR_INVALID_FUNCTION without doing anything, and
  `AddPrinter` does the same (spoolsv-rust `printers.rs`, as in the C). `StartDocPrinter` fails
  with 3 (path not found) on the live CD. Its spool folder may simply not be writable there; an
  installed system is unchecked. From a 32-bit program these have no test yet:
  the job structures, PRINTER_INFO levels other than 2, SPLCLIENT_INFO_2, AddPort, ConfigurePort and
  PrinterMessageBox (modrun suite `rpcifaces32` covers the rest). **Done when** a program adds a printer, changes it and prints a
  document on an installed system.
- **netsh: what Windows 11 does and ours doesn't yet (OPEN, 2026-12-27, no owner).** Scripts, aliases
  and exit codes behave as on Windows (`20261227-050547-aflfFD`, `20261227-050858-3Jcslr`,
  `20261227-054457-ztMDPx`). Missing:
  - `interface show interface` prints "InterfaceShowInterface(): Not implemented yet!" and answers
    success, also with an argument that Windows refuses with the command's help.
  - The usage line has no `-u` and `-p` (log on to the remote computer as another user).
  - Some message texts differ, such as the one for a script that can't be opened.
  - **Done when** the three runs' scripts print the interfaces and refuse a wrong argument.
- **SetThreadStackGuarantee does nothing (OPEN, 2026-12-26, no owner).** It answers success, never
  sets the TEB's GuaranteedStackBytes, and returns 0 as the old size where Windows 11 returns the
  0x5000 set before (`20261226-220239-IISgzu`; kernel32-rust `client/thread.rs`). **Done when** the
  guarantee is kept on a stack overflow.
- **No WMI data from drivers (OPEN, 2026-12-26, no owner).** WMILIB is a stub (upstream has a
  library since 1a3f374a7af), and `IoWMIRegistrationControl` answers success without asking the
  driver what it offers. The library and the kernel side (registration, queries, events) are one
  piece of work. **Done when** a program reads a disk driver's WMI data as on Windows 11.
- **All programs share one volume (possible feature, 2026-12-26).** On Windows 11 each process has
  its own mixer volume and hears only of its own changes; here all share the card's mixer.
- **widl marks an unsigned pointer-sized integer in a structure as signed (OPEN, 2026-12-28, upstream-sync; from reading,
  no failure known).** It writes FC_INT3264 there, so a value from 0x80000000 up is sign-extended when a 64-bit process reads
  it; as a parameter it is FC_UINT3264. It concerns ULONG_PTR members with such values. **Done when:** the
  generated format string has FC_UINT3264 for them, and a test passes 0x80000000 through a structure.
- **Norwegian texts never get into the image (2026-12-27, lint-rs; found, not fixed; low priority).** 128 resource
  scripts carry Norwegian texts: 87 under `#ifdef LANGUAGE_NB_NO` and 41 under `LANGUAGE_NO_NO`.
  `sdk/cmake/localization.cmake` defines only `LANGUAGE_NN_NO` (lines 216 and 280), which no resource script asks
  for, so none of them is built. Setup offers Norwegian (Bokmål), but usetup shows English texts for it too.
  **Owner:** upstream-sync, after its code page work (control-plane). **Plan:** this entry.
  **Next:** (1) define both names, for "all languages" and for Norwegian alone; (2) get the 128 files to compile,
  since they may never have been compiled here; (3) look for a module with both an nb and a no file, whose
  resources would collide (no single script asks for both, but modules with several scripts are not checked);
  (4) the texts are tagged three ways (96 files `SUBLANG_NEUTRAL`, 28 `SUBLANG_NORWEGIAN_BOKMAL`, 4
  `SUBLANG_DEFAULT`), and all must be found for a Bokmål user: compare the fallback with Windows 11.
  **Done when:** a Norwegian installation shows Norwegian menus and dialogs. The request gives the image's growth in
  MB, because the install CD is nearly full. A lint rule from lint-rs reports languages the build does not define,
  with these 128 as its baseline.

- **`ver` and the shell32 version text show fixed old dates (2026-12-26, CRT; found, not fixed).** cmd's
  `KERNEL_VERSION_BUILD_STR` is a bindgen constant from October (`cmd-rust/src/types_<arch>.rs`), shell32's
  a literal from June (`shell32_main.rs`). Both should take the text from the build, as the
  System page does through `revision.h`, without making every build of the module depend on the commit.

- **Without a build tree, modules are built again every time (2026-12-26, CRT; found, not fixed).** Two builds in a
  row with `VIBEOS_FORCE_CMAKE_OFF` and no `.sdk-recipe` build msrle32, sysdm and ping twice: `native_deps` records
  the headers generated below OUT_DIR (`xdk-gen/ddk/{ntddk,wdm,ntifs}.h`, `xdk-gen/psdk/ntdef.h`; for ping also
  `objs/libconutils.a`), which are new in every run. The code is older than `rc-inputs`, but the version before it was
  not run for comparison. The remedy is the one `rc.rs` uses: leave generated headers to their templates, which are
  recorded. The normal build does not take this path.

- **On arm64, `scan_ud2` does not look for `brk` or `udf` (2026-12-26, CRT; a gap in the check, no failure known).** On
  i386 and amd64 it reports every unexpected `ud2`; on arm64 only a branch to itself. Its "0" there says
  nothing about a trap instruction in a place that should not have one. **Next:** count both instructions in the
  arm64 images, sort the intended ones (`__fastfail`, breakpoints, `abort`) by function as for `ud2`, and only then
  let the check fail on the rest.

- **The arm64 kernel has no stack probe (2026-12-25, CRT; no failure known).** Its `__chkstk`
  (`ntoskrnl-rust/src/ke/arm64/kiinit.rs`) is an empty function, so a frame over a page is not touched
  page by page and can step over a guard page; two or three functions of the linked kernel call it, under Rust 1.92
  as under 1.100, whose own probe the linker does not take there. The kernel also doesn't export the
  name on arm64 (`ntoskrnl.spec` says x86_64 only); whether Windows' arm64 kernel does is not
  measured. Look that up first, then use the real probe and boot it.

- **0x1A `MmDeleteRmap mapping-not-in-list` again, with 0x19, 0x0A, 0x1E and 0x26 (REOPENED 2026-12-23,
  one cause fixed, smp-bringup).** `PspDeleteProcess` tested CreateReported where the C tests
  HasAddressSpace, so a process that never ran a thread was freed with its pages, reverse-map
  entries and working-set links in place; later writes landed in freed pool. CRT's `inherit` payload
  makes one (a 32-bit program fails to start a 64-bit one): master `a934cf5345c` bugchecked in 2 of
  3 boots (`20261223-180107-5qp9OY`, `20261223-180442-NvhZiq`); with the fix, 0 of 12
  (`20261223-182748-gOVvBM` to `20261223-191048-sPmXbh`). The 0x26 in cdfs
  (`20261223-135130-keOC3w`) faulted 14 bytes from the 0x0A, in the queued-spinlock code: probably the
  same damage, not proven. The crash of 2026-11-01 (`20261101-180225-j0r39m3x`, closed 2026-12-21 in
  `known-bugs-closed.md`) was in `gui32`, which had run threads, so this may not explain it; it could
  also come from the missed TLB flush fixed in batch 521 (not proven). **Owner:** smp-bringup. **Plan:** this entry.
  Since batch 549 a 32-bit program can start a 64-bit one, so `inherit` probably no longer makes a process that never
  ran a thread; a soak with it may not exercise this fix any more.
  **Next:** have the `MmDeleteRmap` guard print the page's whole list before the bugcheck. **Done
  when:** a recurrence is explained, or a soak with this fix is clean.

- **C++ smart pointers translated with half their effect: the shell's other places (OPEN 2026-12-24,
  rpi-bringup).** Explorer's crash on a double-click, its missing context menus and its crash at the
  Run box are fixed (`known-bugs-closed.md`). About 50 crates and 230 files use the same C++ types
  (shell32 72 files, browseui 14, menuband 11, explorer 10). **Owner:** rpi-bringup, with research.
  **Plan:** Explorer under page heap with clicks through the Start menu, every context menu, Send To,
  New, Properties, drag and drop, Browse for Folder, the file dialogs and the Control Panel; then
  AddRef/Release/QueryInterface counts per function, C against Rust, reading only where they differ.
  **Next:** the clicks. **Done when:** both passes are clean and the clicks are a regular lane.

The committed home for open bugs (was: agent MEMORY.md, which other agents never see).
Field-manual § pointers hold the full writeups. **Update on state change.**
Each open entry ends with its owner, plan, next step and done-criterion.

- **Paged pool on 64-bit is 32 MB whatever the RAM, and a full apitest sweep fills it (cause known,
  fix on a branch, 2026-12-23).** In 20261223-093928-mHOWGr (amd64, about 315 subtests into the
  sweep) a new registry key found no room and the kernel crashed in the cleanup. With the WoW64
  stage and a pool dump, 20261223-142957-voTNs8 was refused at 8185 of 8192 paged pool pages, with
  34125 of 115769 pages committed. A full pool shows as error 1450
  (STATUS_INSUFFICIENT_RESOURCES), for example from NtCreateKey in NtDeleteKey, which is easy to
  take for a flaky test.
  - **The crash** is fixed (517 for a new key, 519 for the parent's index and a loaded hive's
    link), and a full pool now logs who holds it. The kernel test ExPools fills the pool on purpose:
    its `[POOL] no room` lines name tag `KmPa` and are no shortage.
  - **The size:** branch `paged-pool-from-ram`. The same sweep on it had no refused allocation and
    passed NtDeleteKey (20261223-162402-gDIrxG).
    The branch takes all of the RAM as the limit. Decided 2026-12-31: half of the RAM, at least 32 MB and at most
    32 GB, also for the registry's `PagedPoolSize`, because our paged pool is never paged out and a leak must leave
    room for programs. The branch waited for memory bugs seen at 1 GB; their fixes are on master.
  - **Owner:** conformance. **Next:** change the branch to that rule and land it, after four clean boots at 1 GB with
    two processors. **Done when** it is on master
    and a full apitest sweep with the WoW64 stage there has no `[POOL] no room` line.
- **ntdll RtlInitializeContext passes 73 of 166 checks; Windows 11 passes all (OPEN, 2026-12-31).** It ran to its end for
  the first time in 20261231-192105-QSC3CO, once a caller's bad pointer faulted in the caller instead of ending
  the program. The rest
  is what upstream's 652403caf28 corrects: which registers the function sets, and that it leaves the stack pointer alone.
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** take 652403caf28. **Done when** the row equals Windows 11's.
- **Eight apitests are clean on Windows 11 and not here (OPEN, traced 2026-12-31).** Until the
  apitests had working exception handlers they died at their first deliberate fault, so nobody saw
  these. Passed and failed checks here, amd64:
  - user32 CharFuncs 232/27: CharNextW and CharPrevW stop between a letter and its combining marks.
  - shlwapi IsQSForward 4720/47: the error code of Windows 2003 (OLECMDERR_E_NOTSUPPORTED instead of
    OLECMDERR_E_UNKNOWNGROUP).
  - shell32 AddCommas 9/2: 0 becomes an empty string; AddCommasW must ask for the leading zero.
  - ntdll NtAllocateVirtualMemory 211/1: one check, line 624.
  - No fix planned: spoolss ReallocSplStr 5/1, user32 wsprintfApi 73/5, ntdll
    RtlGetFullPathName_UstrEx 366/3 and UserModeException 360/5. The reasons stand in the head of
    `tools/conformance-baseline/amd64/apitest.txt`.
  - **Owner:** upstream-sync for CharFuncs, IsQSForward and AddCommas. **Next:** those three.
    **Done when** each row equals `tools/conformance-baseline/win11-amd64/apitest.txt` or has its
    reason there.
- **shell32 ExtractIconEx and SHParseDisplayName pass one check fewer than on 2026-12-26 (OPEN,
  2026-12-31).** 8 instead of 9, 113 instead of 114, in four sweeps on base 0e42d8ad47f. Their rows
  in the amd64 table keep the old count, so a sweep stays red. Neither is a fault in shell32:
  - ExtractIconEx: ROS.ico's 256x256 picture finds no room in the 32 MB paged pool. Its other two
    failures (explorer.exe has 18 icons, the test wants 28) are Windows 11's as well.
  - SHParseDisplayName: `shell:programfiles` is found now, most likely since 4571d6d9c4d. The test
    wants it refused, as Windows has done here since Vista.
  - **Owner:** conformance for the first (`paged-pool-from-ram`), upstream-sync for the second.
    **Done when** both rows are back.
- **arm64: no exception gets out of a delay-loaded import whose library or function is missing (OPEN,
  toolchain, 2026-12-31).** The helper raises 0xC06D007E or 0xC06D007F, which the caller may catch.
  On arm64 the program ends instead: lld writes the thunk that calls the helper
  (`TailMergeChunkARM64`, lld/COFF/DLL.cpp) without unwind data, so the unwinder can't get past it.
  amd64 is fine. Seen as `delayimp_globalhook_apitest` and `delayimp_runtimehook_apitest` ending with
  0xC06D007F (20261231-162201-8Namoe).
  - **A newer LLVM doesn't help:** ours is 19.1.7; 20.1.0, 21.1.0, 22.1.0, 23.1.0 and main (read on
    2026-12-31) still return no unwind data there for arm64, under a FIXME.
  - **Who uses it:** 81 of our arm64 programs and libraries in the live CD's list delay-load
    something, among them shell32 (14 libraries), shlwapi, msi, rpcrt4, ole32, user32, setupapi,
    explorer and cmd. It matters only when a load fails; a call that finds its function is
    unaffected.
  - **Owner:** none. **Plan:** give the thunk a .pdata entry, in lld (and upstream) or in a step of
    ours after the link. **Done when** both tests pass on arm64.
- **arm64: nonpaged pool is limited to 128 MB whatever the RAM (OPEN, 2026-12-31, from reading).** The limit is a
  constant in `ntoskrnl-rust`'s arm64 memory start-up; amd64 allows about 40 % of the RAM. **Owner:** conformance, after the paged pool.
  **Plan:** this entry. **Next:** use amd64's formula. **Done when:** an arm64 guest with 4 GB has more than 128 MB,
  and one with 1 GB still boots.
- **RPC: after a bad context handle, other threads of the program can hang (OPEN, 2026-12-31, from reading, not
  reproduced; the C does the same).** The lock over the context handles stays held when looking up an invalid handle
  fails, if the program catches the error and goes on. **Owner:** upstream-sync. **Plan:** this entry. **Next:** look
  the handle up in the list of known handles, with a host test. **Done when:** a payload closes an invalid WLAN
  handle, gets ERROR_INVALID_HANDLE, and a second thread's RPC calls still work.
- **Setup files still install two drivers that are gone: parport and fdc (OPEN, small, 2026-12-23).**
  `dc52225e248` removed `parport.sys` and `fdc.sys`, but `media/inf/ports.inf` and `media/inf/fdc.inf`
  still add their services, so PnP tries to load them for ACPI\PNP0400 and ACPI\PNP0700 and says
  `Failed to load driver "parport"` (or `"fdc"`) `(status c0000034)`, on the live CD and installed.
  Nothing else fails. Owner: rustconv-speedrun. Next: take both services out of the INFs, and check
  that the two devices then have no driver without an error. Done: neither message in a boot.
- **Three messages of the PnP and I/O managers that are normal (2026-12-23).** They are real
  failures, printed again since the lost messages came back, and need no fix:
  - `Driver 'buslogic.sys' load failed, status (c0000365)`, and the same for `vioblk.sys` on a
    machine without a virtio disk: a boot driver that found no adapter.
  - `Failed to open class key "{4D36E97B-...}"` (SCSI adapters) and `"{4D36E96A-...}"` (IDE)
    `(status c0000034)`: PnP starts these devices before the class installers have made the keys.
    An installed system has both keys afterwards.

- **Console programs hear "logoff" at a shutdown, never "shutdown" (OPEN, 2026-12-23).** csrss's
  `NotifyConsoleProcessForShutdown` always sends CTRL_LOGOFF_EVENT, whatever the user asked for, as
  the C does ("In reality this should be way more complex"). Windows sends CTRL_SHUTDOWN_EVENT when
  the system goes down. A service skips the default handler for both, but a program that saves its
  state only at a shutdown never does. It matters more now that kernel32 runs handlers for both.
  - **Owner:** research. **Plan:** this entry. **Next:** pick the event from the shutdown flags in
    `consrv/shutdown.c`'s Rust twin. **Done when** a handler sees 5 at a logoff and 6 at a shutdown.
- **A forced shutdown still asks the programs (OPEN, 2027-01-02).** `ExitWindowsEx(EWX_POWEROFF | EWX_FORCE)` reaches
  winlogon with EWX_FORCE (LN_LOGOFF flags 0xd), but `HandleLogoff` (winlogon's `sas.rs`, the same in the C) logs off
  without it (flags 0x200), so csrss asks every window. Where one doesn't answer, the logoff fails, and the computer
  stays on without a word; `ExitWindowsEx` had returned TRUE. Seen in 20270102-063306-wdxwYP: Explorer was waiting for
  a program in Startup and answered nothing.
  - **Owner:** CRT. **Plan:** this entry. **Next:** see what Windows 11 asks with EWX_FORCE and with EWX_FORCEIFHUNG,
    then pass the flag on. **Done when** a forced shutdown ends with a window open that never answers.
- **Writing a partition table always reports success (OPEN, 2026-12-24).** partmgr's
  IOCTL_DISK_SET_DRIVE_LAYOUT_EX drops the status of IoWritePartitionTableEx, as the C does, so a
  partitioning tool is told a refused or failed write worked.
  - **Owner:** research. **Plan:** this entry. **Next:** return the status, and check what the
    installer and mountmgr do with a failure. **Done when** a refused table gives the program an error.
- **`vibeos-cli ps` and `kill --stale` don't see Windows reference VMs (OPEN, 2026-12-26).** A VM that
  `winref run` started and whose starter is gone runs on unseen; one did for two days (`20261224-060812-wa9DA1`).
  - **Owner:** research. **Plan:** this entry. **Next:** give these VMs the owner record that QEMUs have. **Done
    when** `ps` lists one with its owner, and `kill --stale` stops it once the starter is gone.
- **Constants passed as call arguments are checked in a sixth of the files (OPEN, 2026-12-23).**
  `scan_call_literal_vs_c` compares with the C copy inside a Rust file, and 1,251 of 7,818 have one.
  Against the real C, about 100,000 functions have one match, and about 9,600 have several.
  - **Owner:** research. **Plan:** this entry. **Next:** make the lint read the real C, as
    `scan_assign_literal_vs_c` does; then choose the match for the 9,600. **Done when** both are in
    the lint.
- **A thread that ends in a running 32-bit program leaves about 3.5 pages behind (OPEN,
  2026-12-23).** In the `threadend` payload, 1,000 threads that return cost a 32-bit program 3,547
  pages and a 64-bit one none (`20261223-172534-e9VTVP`). The pages come back when the program ends,
  and no thread object or csrss handle is left, so it is memory of the process: perhaps the thread's
  64-bit stack or its emulator state, which is not checked. A 32-bit program that keeps starting
  threads keeps growing.
  - A 64-bit program loses pages too when its threads are killed or never started: for 1,000 of
    them 2,143 to 2,600 pages (killed) and 2,686 to 3,437 (never started), in four boots
    (`20261223-172534-e9VTVP`, `20261223-213520-78py6x`, `20261223-235629-AH6CCJ`,
    `20261225-053845-jt6aQA`). These come back when the program ends as well.
  - **Owner:** research. **Plan:** this entry. **Next:** list the program's memory with VirtualQuery
    before and after 100 threads, and name what is new; then the same for killed 64-bit threads,
    on Windows 11 too, which may also keep a killed thread's stack. **Done when** the 32-bit case
    loses as little as the 64-bit one, and the killed ones are fixed or known to match Windows 11.
- **A 64-bit program's CONTEXT has no x87 state on amd64 (OPEN, 2026-12-25).**
  `KeTrapFrameToContext` and `KeContextToTrapFrame` carry MXCSR and the SSE registers only. So a user
  APC that changes the x87 control word changes it for the code it interrupted, which it does not on
  Windows 11 (`ssekeep`, "left by a changing APC", `20261225-110106-e44v1x`). x64 code rarely uses x87.
  - MXCSR differs in one case: SetThreadContext on another thread with 1FBF or 1FC0 leaves 1F80 on Windows 11.
  - **Owner:** research. **Plan:** this entry. **Next:** save and load `FltSave`'s x87 part, after
    checking every place of ours that builds a CONTEXT by hand. **Done when** `ssekeep` grades it.
- **Three differences from Windows 11 in A and W window procedures (OPEN, 2026-12-24).** Measured
  with the `ctlansi` payload (`tools/payloads/ctlansi`, which lists the first two as known gaps and
  fails once one comes right) and Wine's user32 `dialog` test. Nothing reads past a text's end:
  - A scroll bar's window stays wide after its class procedure was set with SetClassLongPtrA, or a
    window of it was subclassed and put back with SetWindowLongPtrA. Windows says ANSI. The scroll
    bar's procedure is one of those that win32k runs itself, and setting one of them always marks
    the class or window wide (`IntSetClassWndProc` and `IntSetWindowProc`, win32k-rust).
  - 32-bit programs only: a class of the program's own that borrows the static control's ANSI
    procedure, where a wide caller reads the class's procedure (a handle) and puts it back. New
    windows are then wide with the ANSI procedure, as on Windows, but "abc" is cut to "a". 64-bit
    Windows cuts it too; 32-bit Windows doesn't.
  - A dialog control named by a resource number gets "#24832" as its name in WM_NCCREATE, where
    Windows passes 0xFFFF and the number (dialog.c:2422 and 2434). The template reader builds that
    text (`DIALOG_GetControl32`, user32-rust), and the conversion to ANSI has no case for the other form.
  - **Owner:** CRT. **Plan:** this entry. **Next:** the third, since it fails in a Wine test; the
    static control already reads both forms. **Done when** `ctlansi` lists no known gap and the two
    lines pass.
- **arm64 `CONTEXT` is 8-byte aligned; Windows' is 16 (OPEN, 2026-12-26).** Our `CONTEXT`
  (`sdk/include/xdk/arm64/ke.h`) and its Rust bindings are aligned to 8; Windows declares it
  `DECLSPEC_ALIGN(16)`, and programs may rely on that. Its size, 0x390 bytes, is already a multiple of
  16 and the same as Windows'. Today it costs speed only (unaligned `stp q`/`ldp q` don't fault on
  normal memory); no code that relies on 16 has been checked.
  **Owner:** smp-bringup, with the other CONTEXT requests; with a full rebuild after the 1.100 batch,
  since the header reaches almost everything. **Plan:** this entry. **Next:** list the structures that
  contain a `CONTEXT` and every place that puts one on the stack or in an allocation, since sizes and
  offsets around it may move; then add the alignment in `ke.h`, regenerate the bindings, and align the
  kernel's exception stack frames to 16 too. **Done when:** the C and the Rust give 16 on arm64, checked by
  a layout assert, with the size unchanged.
- **Some programs name an older commit than the image was built from (OPEN, 2026-12-23).**
  **Do not take the commit to debug from a program's version text**; take it from the build's
  `summary.json`. Only the text is wrong. Two causes:
  - Frozen in the translated source: `cmd.exe` (`ver`, `cmd-rust/src/types_*.rs`) says
    `0.4.17-dev-8097-g1dde7e8`, of 9 October, in every image; the About text of shell32
    (`shell32_main.rs`) says `20260628-b2549d2`. `types_*.rs` of other crates hold such constants
    too (drwtsn32, usetup, welcome, sysdm), but no built program showed them.
  - Built in, then not rebuilt: the resource of `sysdm.cpl` takes it from `buildno.h`, which each
    configure writes and the cell does not watch, so it keeps the commit of its last build.
    Watching the header would rebuild it for every commit, as it did `msvcrt`.
    `revision.h` and `buildno.h` are themselves only as new as the tree's last configure, so two
    trees at one commit can differ in this file alone (536's comparisons, 2026-12-27).
  - **Owner:** lint-rs. **Plan:** this entry. **Next:** read the revision at run time from one place
    instead of building it into each program; not urgent. **Done:** all three name the commit of the
    image they run in, and a new commit rebuilds none of them.
- **A 32-bit program's journal and debug hooks don't pass a call to the next hook (OPEN, 2026-12-22).**
  `CallNextHookEx` from a 32-bit WH_JOURNALRECORD, WH_JOURNALPLAYBACK or WH_DEBUG hook with a struct
  in lParam returns 0 and prints `[WOW64] NtUserCallNextHookEx`; the next hook isn't called
  (`next_hook.rs`, wow64-rust). Native i386 calls it: `co_UserCallNextHookEx` (hook.rs, win32k-rust)
  copies the EVENTMSG in, and back out after a journal hook, and `co_IntCallDebugHook` copies the
  DEBUGHOOKINFO and what its lParam points at. Every other hook type is passed on (hooks32).
  - **Owner:** research. **Plan:** this entry. **Next:** an EVENTMSG layout (its HWND widens) in both
    directions, then DEBUGHOOKINFO with the struct of the hook it describes. **Done when** hooks32
    has a journal and a debug check that pass on native i386 and under WoW64.
- **An exception caught outside a window procedure can leave the thread in that window's DPI
  context (OPEN, filed 2026-12-23).** user32 enters the window's context for each call and puts the
  thread's own back when `InWindowContext` (`user32-rust/src/misc/dpi.rs`) is dropped. If the window
  procedure raises an exception that a handler further out catches, that frame is abandoned and the
  drop never runs. Found by the integrator reading the code; no test reproduces it. Only a window
  whose context differs from its thread's is affected. **Owner:** the fex lane. **Plan:** this entry.
  **Next:** a test that catches an exception from such a window's procedure and then compares
  `GetThreadDpiAwarenessContext`; then `ntdll_sys::seh::try_finally` around the call, only when the
  context was really switched, so that ordinary messages cost nothing extra. **Done when:** that test
  passes as a 64-bit and a 32-bit program.
- **UTC default: the interactive time zone page not exercised (OPEN, filed 2026-12-22 by
  upstream-sync).** The default zone is UTC since `1022c49b704`. Unattended amd64 installs were
  read back from their disks on UEFI (`20261222-122447-tBPCMP`) and BIOS (the integrator's
  `20261222-160639-8ZNPgy`): `TimeZoneKeyName` "UTC", `Bias` 0. Nobody has clicked through the time
  zone page of the setup wizard, whose fallback zone changed in the same commit (syssetup
  `wizard.rs`). **Owner:** upstream-sync. **Plan:** this entry. **Next:** an install without
  `unattend.inf` as far as that page. **Done when:** the page opens on UTC.
- **No test for a 32-bit exe's default stack sizes (OPEN, filed 2026-12-22 by upstream-sync).**
  kernel32's BaseCreateStack and ntdll's thread pool now read them at the image's own width under
  WoW64, as does MmCreatePeb for the load config's affinity mask. All three landed in batch 510
  built and booted, not exercised. **Owner:** upstream-sync. **Plan:** this entry. **Next:** a
  32-bit exe with unusual stack sizes in its header that starts a thread with default sizes and
  checks what it got; the `exports32` payload is the place. **Done when:** that test passes under
  WoW64 on amd64.
- **WNF has no permanent and no well-known names (OPEN, filed 2026-12-23 by upstream-sync).** The
  notification facility works for names a program makes itself (ex-rust `wnf.rs`, ntdll
  `rtl/wnf.rs`, ntdll_apitest `Wnf`). Missing:
  - names that survive a restart (lifetime 1) or keep their data in the registry: refused with
    STATUS_NOT_SUPPORTED;
  - the `WNF_*` names Windows defines and its components publish (network state, quiet hours,
    power): STATUS_OBJECT_NAME_NOT_FOUND, so a program that subscribes to one gets an error;
  - `RtlUnsubscribeWnfNotificationWithCompletionCallback`, the kernel's `Ex*Wnf*` exports, and
    notice of subscribers coming and going (event masks 2, 4 and 8);
  - a test for the delivery that a buffer without room for its header does not lose: only ntdll
    may collect deliveries, so it needs a kernel-mode test;
  - a real limit on a process's paged pool. Its names are charged to its quota, as on Windows, but
    our default quota block has no limit, so `wnf.rs` also refuses more than 4 MB (`MAX_HELD`). That
    check (`held()`) adds up every name under the lock, which the limit keeps short: if the limit
    goes or grows, keep a running sum per process instead.
  **Owner:** upstream-sync. **Next:** find out which `WNF_*` names real programs subscribe to, and
  publish those we have the state for. **Done when:** such a program gets its notifications.
- **No x2APIC mode on amd64 (OPEN, filed 2026-12-24 by upstream-sync).** The HAL uses the
  memory-mapped local APIC. Processors that arrive in x2APIC mode go back to xAPIC mode
  (hal-rust `x86/x2apic.rs`); the loader stops with a message where the firmware locked the mode
  or the boot processor's ID is above 254, and other processors with such an ID are left out.
  - **What native support takes:** registers through MSRs, the ICR as one 64-bit write with no
    delivery bit to wait for, cluster logical IDs in place of the flat 8-bit mask, and
    interrupt remapping for devices, since the old IOAPIC and MSI formats carry an 8-bit
    destination.
  - **Unchecked:** nothing here reads the DMAR table. Firmware that uses x2APIC often turns
    interrupt remapping on; if it leaves that on, old-format device interrupts may be blocked
    even in xAPIC mode.
  - If the INIT for a processor that was given up hits it in the middle of a debug print, that
    print's lock stays held and the boot processor waits at its next print. Only a machine with a
    processor that doesn't start in time can get there.
  **Next:** find out what firmware leaves of interrupt remapping at handover (DMAR, GSTS.IRES),
  and turn it off or program it. **Done when:** amd64 boots with x2APIC left on, on all
  processors, with device interrupts.
- **HD audio makes no sound: the bus driver finds the codec, but can't stream (OPEN, filed
  2026-12-24 by upstream-sync).** `hdaudbus.sys` (1,800 lines of Rust) resets the controller and
  enumerates the codec's functions (payload `hdaprobe`), but most of the bus interface a codec
  driver needs returns STATUS_NOT_IMPLEMENTED: DMA streams, unsolicited responses, resources.
  There is no codec function driver (Windows' `hdaudio.sys`) either, here or in ReactOS. So AC'97
  is the only PCI sound that plays. Upstream replaced its bus driver with sklhdaudbus: 5,900
  lines of C++, about a quarter of it for Intel's audio DSP. Its README lists QEMU, VMware, Intel from
  Haswell on, NVIDIA and AMD boards, with sleep and wake.
  - **What porting it gives:** a complete bus interface, so a codec driver can run on it. No
    sound by itself.
  - **What sound needs besides:** a codec driver of our own on portcls (widget paths, volume,
    jack detection), or Windows' own running on ours.
  **Next:** the bus first, without the DSP files, and stream a tone from a test driver in QEMU;
  then the codec driver. **Done when:** a WAV file plays on QEMU's `intel-hda` and on one real PC.
- **NtSetDefaultLocale refuses locale ids that Windows 10 accepts (OPEN, filed 2026-12-23 by
  upstream-sync).** ntdll_apitest `NtSetDefaultLocale` expects STATUS_SUCCESS from Windows 10 on
  for invalid ids such as 0xffffffff as the user's default; we return STATUS_INVALID_PARAMETER.
  7 failures in the `nls` payload (20261223-112939-PMJmuQ). **Next:** ask Windows 11 what it
  stores and what GetUserDefaultLCID then returns, before accepting any. **Done when:** the
  test passes, or its expectation is shown to be wrong.
- **`ntdll_apitest RtlImageRvaToVa` crashes instead of running (OPEN, filed 2026-12-22 by
  upstream-sync).** It exits 0xC0000005 as a 64-bit program (run `20261222-010249-kG6225`) and as a
  32-bit one under WoW64 (`20261222-173419-Kxvwvr`), where the fault is a read of address 6 in
  32-bit ntdll. That is the NumberOfSections field of a NULL header, and the test's first call
  passes NULL on purpose and expects to catch the fault. **Cause (2026-12-31):** the test is built with
  `_USE_DUMMY_PSEH=1`, so it has no exception handler; see "Exception handlers in the apitests do
  nothing" below. **Owner:** lint-rs, with that entry. **Done when:** the subtest runs to its summary line in both.
- **Exception handlers in the apitests do nothing (OPEN, 2026-12-31, from the sources and test compiles).** `sdk/cmake/gcc.cmake` builds
  them with `_USE_DUMMY_PSEH=1`, which turns `_SEH2_EXCEPT` into a condition that is never true. A test that causes a fault on
  purpose ends there with 0xC0000005, on Windows 11 too, and the rest of it never runs. In the baselines 83 rows break off here or
  on Windows 11, and 53 of those have such a handler in their source (some also have a real fault). `pseh2.h` prefers
  `_USE_NATIVE_SEH`, which kmtest and 11 test sources already use: 80 of the 98 sources with a handler compile unchanged with it for
  amd64 and get handler tables. arm64 wasn't compiled; i386 needs the msvc target.
  **Owner:** lint-rs. **Plan:** this entry. **Next:** set `_USE_NATIVE_SEH` and `-fasync-exceptions` for all apitests in one CMake
  function, then run the suite here and on Windows 11. **Done when:** the `RtlImageRvaToVa` test reaches its summary on both, and both
  baselines are new.
- **Five test programs don't start on Windows 11 (OPEN, 2026-12-31, from their import tables).** So 93 rows have no comparison, and 41
  of them fail here. `shell32_apitest`, `browseui_apitest`, `atl_apitest` and `zipfldr_apitest` import `snprintf` from msvcrt.dll,
  which Windows' msvcrt doesn't have (the call comes from the toolchain's C++ library). `rtl_unittest` imports a function that only our ntdll has.
  **Owner:** lint-rs. **Plan:** this entry. **Next:** link a `snprintf` of our own into the four. **Done when:** they run on Windows 11
  and their rows are in its baseline; `rtl_unittest` may stay as it is.
- **A 32-bit installer can break the 64-bit version of a COM class (OPEN, 2026-12-22).**
  Both registry views share the whole of `Software\Classes` (`CmpWow64IsSharedKey`, cmwow64.rs), so a
  32-bit program that registers a class overwrites the 64-bit `InprocServer32`, and 64-bit programs
  are then pointed at a 32-bit DLL. The reverse happens too. Found by reading the code; no test
  reproduces it yet. Nothing we ship is affected: comclasses32 gives identical results for all 520
  classes on native i386 and under WoW64, because our own servers register the same system32 path
  in both views. Not a condition for retiring the i386 kernel.
  - **Windows 7 and later** (learn.microsoft.com, "Registry Keys Affected by WOW64"), under both
    `HKLM\SOFTWARE\Classes` and `HKCU\SOFTWARE\Classes`:
    - separate per view: `CLSID`, `DirectShow`, `Interface`, `Media Type`, `MediaFoundation`;
    - shared: `Classes` itself and every other subkey, `AppID` and (HKLM) `HCP` by name.
      `Wow6432Node\AppId`, `\PROTOCOLS` and `\TypeLib` are links to the shared keys.
  - **Owner:** unassigned. **Plan:** this entry. **Next:** a second redirect root at `Software\Classes` for those five names, and a build step
    that fills the 32-bit copy, or every 32-bit class lookup misses.
  - **Done when:** a test registers one class from a 32-bit and a 64-bit program with different DLLs, and each
    still loads its own.

- **Out of memory: four places can still wait forever or retry without end (OPEN, filed 2026-12-21
  by smp-bringup; from reading the code, none seen in a run).** Page-out now skips a page when a
  process's address space lock or the section segment lock is held (`mm/rmap.rs`), which removed the
  common deadlock: the holder waits for the balancer, and the balancer waits for the holder. What is left:
  (1) after writing a dirty private page to the pagefile, `MmPageOutPhysicalAddress` retakes the
  address space lock and blocks. No livecd has a pagefile; an installed system with one does.
  (2) After writing back a dirty mapped-file page, `MmCheckDirtySegment` (`mm/section.rs`) retakes
  the segment lock and blocks. This one needs no pagefile. Neither can just skip: the page is
  half-way through its state change.
  (3) `MiMakeSystemAddressValid` cannot fail. If the only pages left belong to the process whose lock
  the caller holds, it retries for good. It no longer stops anyone else, but that thread never gets
  an out-of-memory status.
  (4) With a pagefile, page-out unmaps the page and then writes a wait entry into the page table. If
  the unmap freed that table, the balancer needs a page itself. It no longer waits for its own pass:
  it reports `balancer-needs-a-page`, sleeps two ticks and retries, without end if nobody frees one.
  Also: with memory out and nothing to free, passes run back to back (about 100 ms each, all over
  the same private pages; i386 run `20261221-212750-71xtRi`). One CPU coped (kmtest MmMdl, 20 of 20). And
  the no-progress bugcheck in `MiBalancerThreadInner` can't fire: its target is 0 on every pass, in
  the C too.
  **Owner:** smp-bringup. **Plan:** allocate the page table pages before taking the lock, or give
  `MiMakeSystemAddressValid` a status its callers handle; either one removes the waiting holder, and
  so (1) and (2) with it. **Next:** list its callers and what each can undo.
  **Done when:** no thread waits for the balancer while holding a lock that page-out takes.

- **`NtAllocateVirtualMemory(MEM_PHYSICAL | MEM_RESERVE)` is refused: no AWE support (OPEN, filed
  2026-12-22 by smp-bringup).** The C refuses it too. kmtest `ZwAllocateVirtualMemory` line 145
  fails twice on every arch: the allocation returns 0xC000000D, and the free of the address it
  never got returns 0xC00000A0. The run still reads `ok`, so the sweep does not show it. Owner:
  none. Next: decide whether AWE (`NtAllocateUserPhysicalPages`, `NtMapUserPhysicalPages`) is
  wanted. Done when line 145 passes, or the test skips it and says why.

- **i386 `d3d8thk.dll` cannot bind: every export forwards to `_gdi32.DdEntryN` (OPEN, filed
  2026-12-22 by research).** spec2def writes the .def's forwarders undecorated
  (`OsThunkD3dContextCreate=gdi32.DdEntry1`) and i386 lld prefixes the whole target with `_`, so
  its exports name a DLL that does not exist (`llvm-objdump -p
  build-i386/dll/directx/d3d8thk/d3d8thk.dll`). `tools/fex/wow64-no-twin.txt` keeps it out of
  SysWOW64 meanwhile. **Owner:** upstream-sync (DirectX). **Plan:** this entry. **Next:** try
  `build-infra fix-lld-forwarding`, the post-link fix other i386 DLLs use. **Done when:** the
  forwards read `gdi32.DdEntryN` and the no-twin line is gone.
- **arm64: the loader's VA==PA map of the low 1 GB stays in the System process after boot (OPEN,
  filed 2026-12-22 by smp-bringup).** FreeLDR maps all of 0-1 GB there, the PL011, GIC and fw_cfg
  included; `MmFreeLoaderBlock` removes only VA 0-64K and the entries for RAM. Until something
  reserves such an address, a wild kernel pointer to it reaches a device or nothing instead of
  faulting. Reservations are safe: `MiPurgeStaleUserPtes` clears the range first (hang without it
  `20261222-054629-6YzQxt`, fixed `20261222-085545-0KCgf3`). The cleared entries keep their share of
  the page table, so about 540 table pages (2 MB) are never freed.
  **Owner:** unassigned. **Plan:** clear them all once, in `MmFreeLoaderBlock`, and free the tables.
  **Next:** settle who still uses one. By reading: the UART and GIC have kernel mappings by then and
  the second CPU uses its own map, but the UART stays low if its remap failed, and
  `VibeTripwireHasToken` reads fw_cfg on every call (late callers should use its copy). Not checked:
  framebuffer, PCIe config space, ACPI tables, RTC, crash and KD paths, the Pi and GICv3.
  **Done when:** no such entry is left after boot, and a forced bugcheck and a KD break-in still
  print.

- **Programs on the amd64 and i386 live CD can't save files: no writable `%TEMP%` or `%APPDATA%`
  (OPEN, filed 2026-12-23 by rpi-bringup).** The volume is a CD, so creating a file fails with error
  5, or 3 where the folder isn't on the CD. This is so with and without a logon (livehive payload,
  20261223-221154-58EKEu and 221707-PY7K22). Settings in the registry do work for the session. The
  apitest sweeps show it too: `msptcha_apitest`, `wscript_apitest`, `ntdll_apitest` `RtlUpcaseUnicodeChar`,
  `setupapi_apitest` `SetupDiGetActualModelsSection` and `SetupInstallServicesFromInfSectionEx`, and
  `shlwapi_apitest` `SHLoadIndirectString` pass only because the sweep now gives each suite a writable folder
  with its own `%TEMP%`, and fail on the live CD without it. `cmd_apitest` `attrib` and
  `ws2_32_apitest` `gethostname` needed the writable start folder itself. arm64
  is not affected: it runs from a RAM disk that can be written, and all three folders work there
  (224957-rbfizG). The URL cache fails for the same reason: its folders (INetCache, History,
  INetCookies) are in the profile, and creating a file or folder in them gives error 5 (probe on the
  live desktop, 2026-12-26, image of `20261226-014010-4TPSqt`). So `wininet_winetest urlcache` fails from
  `CreateUrlCacheEntry` on, later checks read the buffer that call didn't fill, and urlmon logs "Could not
  get cache file". Windows PE runs from a writable RAM disk too, so its TEMP works. An option, not a
  decision: a small RAM disk only for TEMP and the user's profile. It would take its whole size from
  memory on every live boot (32 MB, say; what programs need has not been measured). The user's own
  profile folder needs the same place: until then the logged-on user works in `X:\Users\Default`.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** measure what Explorer, a browser and two
  installers write, then send control-plane a short design for the RAM disk and its size. **Done when:**
  livehive creates a file in `%TEMP%` and `%APPDATA%` on the amd64 live CD, and `CreateUrlCacheEntry`
  succeeds there.
- **A deleted desktop's heap is never freed (OPEN, filed 2026-12-22 by rpi-bringup).** Desktops are
  deleted since `win32k-desktop-delete`, but `IntFreeDesktopHeap` (win32k `desktop.rs`) is a stub, as
  in the C ("Disable until unmapping works in mm"), so each one leaks its session view and section.
  Creating and closing desktops in a loop therefore still runs out of session view space in the end;
  that is why fgswitch's "churn" case does only 12 rounds. Each deleted desktop takes 20 MB of that
  space on 64-bit, of 512 MB on amd64, and 3 MB of 48 MB on i386 (128 KB on a noninteractive station
  or for Winlogon); how much memory stays in use behind it wasn't measured. A desktop's own window
  that outlives it, because a thread still waits on it (`IntDesktopObjectDelete`), lies in that heap,
  so the heap must not go before the window. **Owner:** rpi-bringup. **Plan:** this entry.
  **Next:** find out whether `MmUnmapViewInSessionSpace` works now, then enable the C's disabled
  body. **Done when:** "churn" runs more rounds than session view space has room for.

- **Explorer starts Startup folder programs one after another (OPEN, filed 2026-12-22 by
  rpi-bringup).** `AutoStartupApplications` (explorer-rust `startup.rs`) calls `runCmd` with
  `wait` = 1, as the C does, so the second program starts only when the first has exited: one that
  keeps running holds up all the others. Explorer handles messages meanwhile. Test payloads start
  from that folder, so a fix also moves `taskbar: entering message loop` to before the payload runs.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** pass `wait` = 0 for that folder and rerun the
  payload smokes. **Done when:** two programs in the folder run at the same time.

- **`user32 winstation` line 999: nothing is foreground where the partner's window should be (OPEN,
  filed 2026-12-22 by rpi-bringup).** What is left of "a window that is not on the input desktop can
  become foreground", which is fixed (fgswitch's "hidden" case). In the 0,0,1 case the test expects
  the partner thread's window and gets NULL; it failed the same way before the fix (run
  `20261222-095056-3TMVQ7`: the test's own count is 5, was 14; lines 231, 232, 682 and 999 are left).
  **Owner:** none. **Plan:** this entry. **Next:** find which switch or close should leave the
  partner's window foreground. **Done when:** line 999 passes and fgswitch still does.

- **A SYSTEM process given a desktop name without a window station lands on the service window
  station (OPEN, filed 2026-12-22 by rpi-bringup).** The winetest sweep runs as SYSTEM.
  `user32 input` starts a child with `lpDesktop` = "WineTest Desktop", which is on WinSta0, but
  `IntResolveDesktop` finds no inherited window station and sends the child to the service one
  (probe run `20261222-110504-vO0iQj`: `asked 'WineTest Desktop' found_winsta=0 luid=3e7`). The child then
  tests a desktop that is not shown. Three `SetForegroundWindow` checks in `test_ClipCursor_process`
  passed there only because win32k let a hidden window take the foreground; they fail since that was
  fixed, so the test's count went from 661 to 664. Reading the code, a process of the logged-on user
  goes to WinSta0. Not known: whether Windows sends a SYSTEM process to the service station here
  too; if it does, only the sweep is wrong. **Decision (user, 2026-12-23):** the live CD logs
  Administrator on by default, as a step towards more correct behaviour. The boot option
  `/NOLOGON` (`VIBEOS_QEMU_NOLOGON=1`) keeps the way without a logon, for debugging an early boot.
  The user's folder is `X:\Users\Default` on purpose: a read-only CD has no room for a copy of the profile.
  **Owner:** rpi-bringup. **Plan:** this entry. As Administrator the children on another desktop
  fail 4 checks, not 42 (`20261224-083015-E5ZhnG`). **Next:** find out which 4, and whether Windows
  sends a SYSTEM process to the service station here. **Done when:** the child passes, or each of
  the 4 has its own entry.

- **RPC server routines that fault while holding a lock leave it held (FIXED, landed 2026-12-22;
  filed 2026-12-21 by rpi-bringup).** rpcrt4 catches a server routine's exception and answers with
  a fault packet, so the process lives on, but the routine's frames are abandoned without running
  Drop: a lock it held is never released, and the next caller hangs. The C has the same flaw.
  Every direct lock call in services, samsrv, eventlog, schedsvc, rpcss, umpnpmgr, dnsrslvr,
  lsasrv and dhcpcsvc's RPC routines now goes through `seh_lock::{locked, with_critsec,
  with_resource_*}`, which release through a termination handler. `scan_rpc_unguarded_lock` keeps
  new ones out. The `lockfault` payload provokes real faults in services and samsrv: on the old
  servers 0 of 4 later services callers got in; on the fixed ones 4 of 4 do, in services and
  samsrv (i386 `20261222-093622-8BEehu`, amd64 `20261222-154630-xsZgux`, arm64 `20261222-145725-N5WzVP`). It also covers samsrv's `SamrOpenDomain`, which
  returned early with the lock held on an access-denied open, no fault needed.
  **Not converted:** svchost, combase, ole32 and msi (exempt by name in the rule, with reasons);
  their locks were judged by reading, not by a test. `SamrQueryDisplayInformation3` now holds the lock
  exclusively: it fills a global list, and the C let two callers do that at once. **Owner:** msvcrt-homebrew. **Next:** the four exempt
  crates, only if one turns out to hold a lock across a server routine. **Done when:** they are converted or shown not to need it.

- **amd64 net suite: outbound TCP echo-back sometimes never arrives (OPEN flake, filed 2026-12-21
  by fex).** `tests/qemu/test_net.py::test_outbound_tcp_client` sees the connect and send marker but
  not `MARK_OUT_RECV` ("outbound TCP recv (echo back) did not complete"). 4 of 171 saved amd64
  smokes: `20261220-164903-mpjm0q`, `20261221-043949-fhTuB5`, `20261221-073813-CV2noj` (with
  `test_tdi_selftest_roundtrip`) and `20261221-145241-0jpA25` (with that and
  `test_usermode_winsock_roundtrip`). Those tests use guestfwd ports 9999, 9998 and 9997.
  **Not the snapshot rewind:** in all four, the first echo and at least one retry were lost before
  the first `shell ready`, so before the suite's `savevm`. The engine then used up its 10 attempts.
  **Cause: the host's connection, not our network stack.** Windows accepts QEMU's connection to
  the harness's echo server and drops it before it reaches WSL. QEMU connects once, at launch, so
  that guestfwd is dead for the whole boot. Evidence: in `20261222-092030-caA8ki` (gate 500,
  `smoke-net-a1`, copied to `~/vibeos-rust-staging/net-echo-flake/`) and `20261222-065129-ENB63Y`
  the echo log for port 9999 (`gf2`) is empty, without even an `accepted` line, while 30 passing
  runs all have one. In `caA8ki` the guest sent 10 probes and QEMU printed 10
  `failed to WSAEventSelect()` warnings: one per write to the dead socket. The four runs above
  predate the echo logs, so for them this is inferred from the same warnings. Why Windows drops
  the connection is not known.
  **Fix:** the guestfwd chardevs carry `reconnect-ms=500` (`vibeos-test/src/vm.rs`,
  `guestfwd_chardev`). Tried on the Windows QEMU 11.1.0 against a server that drops the first
  connection: it never came back without the option, and did with it.
  That alone let a second case through: with the option QEMU connects in the background, and in
  `20261222-113320-tmU141` (logs in the same folder) all three connections took 31.6 s. The guest
  had sent its one-shot probes by then, and QEMU drops data for a socket that is not connected. So
  the harness starts QEMU paused and lets the guest run once every echo server has its connection
  (`Vm::release_guest`, 90 s at most).
  That was not enough either: in `20261223-220010-syk663` (logs in the same folder) the guest was let
  go after 90 s and the connections arrived at 102.2 and 103.3 s. QEMU went to 127.0.0.1, where
  Windows' localhost relay passes connections on to WSL. It now gets WSL's own address
  (`backend::own_ip`), which leaves the relay out. The first five smokes with that all passed, with
  every connection there within 1.2 s (`20261224-025419-aRsOM3` to `20261224-030255-v5CgjK`). The
  count to 50 starts again with them.
  **Owner:** fex. **Plan:** this entry. **Next:** watch the gates: a rescued run says
  `guestfwd gfN: rescued by reconnect` in its summary.json (the smoke's `net` stage, the gate's
  `smoke:net`). **Done when:** 50 net runs in a row pass.

- **net suite: two tests ask a DNS server on the internet (OPEN, filed 2027-01-01 by lint-rs).**
  `test_tdi_datagram_roundtrip` (`TDI dgram self-test: datagram upcall TIMED OUT`) failed in 6 of 1,748 saved net logs, the last
  one in batch 558's first gate, `20270101-203217-CA2KeE`, and then in every run from 22:27 on that evening, often together with
  `test_usermode_winsock_roundtrip`. Commit ef7fd17249c was green at 21:53 and red at 22:34.
  **Cause of that evening's failures:** both tests sent the same fixed packet, with query ID 0x1234, and 1.1.1.1, the first DNS
  server of the PC (the only one slirp asks), didn't answer that packet for a while: from 22:43:24, 0 of 60 answers, and 60 of 60
  to the same query with a random ID. Why it does that isn't known. It comes and goes: at 22:41 it answered 12 of 12.
  Each query has an ID of its own since batch 559. Whether the same was behind the earlier six isn't proven.
  **Owner:** lint-rs. **Plan:** this entry. **Next:** both tests ask a small DNS server of our own on the host, with fixed answers, and
  a query to the internet only warns. **Done when:** the net suite passes with the PC's internet connection off.

- **Driver write protection covers only drivers loaded after boot, and only on x86/amd64
  (OPEN, filed 2026-12-20 by fex; unowned).** `MiWriteProtectSystemImage`
  (`ARM3/sysldr.rs`) now maps each section of a driver loaded by `MmLoadSystemImage` with its
  own rights. Two gaps remain:
  1. Boot-loaded drivers are never protected. `MiReloadBootLoadedDrivers` now moves them into
     system PTEs (all but kdcom and bootvid), mapped read/write/execute as the loader had them;
     nothing calls `MiWriteProtectSystemImage` on them yet.
  2. arm64 is a no-op. Its PTE spells read-only through the AP bits and a software
     `Writable` bit, and nothing writes those yet.
  The first amd64 run with protection on caught mountmgr writing into its read-only `CUNC`
  template (BUGCHECK 0xBE, fixed on the same branch). Expect the same class of bug in boot
  drivers once (1) lands.
  **Owner:** none. **Plan:** this entry. **Next:** call `MiWriteProtectSystemImage` on each moved
  boot driver, then write the arm64 AP/`Writable` bits. **Done when:**
  every driver image, boot-loaded or not, is section-protected on all three arches.

- **Measuring text in a bitmap font hangs the thread (fix on `font-charmap-lock`, not yet landed;
  filed 2026-12-20, owner: upstream-sync).** Symptom: a thread that called GetCharWidth or
  GetCharABCWidths never returns from its next call on the same font; the census shows one
  GateWait on a push lock, "no signal ever". Cause: `NtGdiGetCharWidthW` and
  `NtGdiGetCharABCWidthsW` returned with the font still locked when no charmap of the face had an
  encoding, and FreeType gives a non-Mac .fon face none. Upstream now picks the charmap when it
  loads the font, so its width calls have no such return. Probably exposed by
  6bfc6fcd0bf (2026-12-05), which ships "MS Sans Serif" as a .fon. Found by `fontgrade` (amd64
  `20261220-084113-UFAmZ9`, gdi32_winetest `font`).
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** confirm on master: the fix landed with
  `font-charmap-lock`. **Done when:** `fontgrade` finishes gdi32_winetest `font` with no hung thread.
- **The System, Fixed and OEM bitmap fonts are not in the image (OPEN, 2026-12-26).** The registry
  names `vgasys.fon` for System and `vgafix.fon` for Fixed (`hivesft.inf`), but the tree has neither.
  `vgaoem.fon` is in `media/fonts` but left out of the build (`media/fonts/CMakeLists.txt`, upstream's
  CORE-17327), so `gdi32_apitest` `CreateFontIndirect` finds no `OEM_CHARSET` font where Windows has one.
  vgaoem.fon is not shipped because its licence isn't documented. When upstream shipped it in 2020,
  text disappeared in Firefox, and upstream took it out again.
  **Owner:** upstream-sync, after the 1.100 batch. **Plan:** this entry. **Next:** System and Fixed from
  Wine's `fonts/system.sfd` and `fonts/fixedsys.sfd` with its `sfnt2fon`, made at build time as Wine
  makes `vgasys.fon` and `vgafix.fon`. Wine's files are LGPL 2.1 or later, so the .sfd sources, their
  copyright lines and the licence text come along. The converter is a generator in `tools/vibeos-codegen`
  if that is a small job; otherwise Wine's tool as it is, listed in `vendor.yaml`. OEM stays out until
  there is a code page 437 bitmap source whose licence is documented; not the existing vgaoem.fon.
  **Done when:** System and Fixed are on the live CD with their licence text; the text height and width
  of `SYSTEM_FONT` and `SYSTEM_FIXED_FONT` match Windows 11; and no program loses its text (Firefox is
  the known example).
- **What Wine's `registry` and `time` suites report on amd64 (OPEN, filed 2026-12-20, owner:
  upstream-sync).** First run of both here, so there is no earlier baseline: payload `timezone`,
  `20261220-101009-zo2qJ0`. advapi32 `registry`: 1021 failures, of which 420 were the dynamic time
  zone test (fixed since). Most of the rest is three gaps: queries on HKEY_PERFORMANCE_DATA, _TEXT
  and _NLSTEXT (registry.c:4259-4562, ERROR_INVALID_PARAMETER), RegNotifyChangeKeyValue,
  which returns ERROR_INVALID_FUNCTION
  because the kernel's NtNotifyChangeMultipleKeys is a stub (4100-4229), and the 32/64-bit views of `Software\Classes` and `Wow6432Node` (2861-3413).
  kernel32 `time`: 210 failures, 207 of them GetCalendarInfoW (time.c:760), two the default zone
  (fixed since), and one a precise-time step over 1 ms.
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** implement the change-notify stub, the gap
  with the most users. **Done when:** what is left in both suites is in a committed baseline with a
  reason.

- **amd64: the performance counter is the raw TSC on every machine (OPEN, 2026-12-24).**
  `KeQueryPerformanceCounter` (`hal-rust/src/x86/tsc.rs`) returns the current processor's TSC and assumes
  that all processors count in step at a constant rate. Our own reset of the boot processor's TSC broke
  that (fixed 2026-12-24: 1,999 steps back of 4.7 s in 4,000 moves under WHPX, `20261224-120415-80OMLX`,
  0 after, `20261224-125919-pHINF2`); nothing checks the hardware's part. **Owner:** smp-bringup.
  **Plan:** choose once at startup: on real hardware the TSC only with the invariant bit (CPUID
  80000007h EDX.8), else the ACPI timer or HPET; under a hypervisor without the bit (WHPX and TCG don't
  report it) the TSC if the processors agree when they start, unless an ACPI timer read is cheap there. A
  later check only prints. **Next:** measure an ACPI timer read under WHPX and look for the Hyper-V
  reference time there. **Done when:** payload `qpcsync` passes under WHPX and on the OptiPlex, and the
  serial log names the chosen clock.

- **Prerequisites for arm64 kernel preemption (OPEN, latent, filed 2026-12-18 by smp-bringup).**
  arm64 never switches threads inside kernel code (`KiIrqEntry` returns with no switch point), so
  per-CPU reads that take two loads (`mrs tpidr_el1`, then the field) are safe today and become
  races the day it does. The worst are the HAL's IRQL (`halp_irql_slot`, so `KfRaiseIrql` could set
  another CPU's IRQL) and the software-interrupt paths that keep `halp_cpu_state()` across a lower.
  The full list is the `PCR_FETCH_ARM64` rows in `tools/lint-baseline/scan_prcb_unpinned.txt`;
  clear it first. `pinned_prcb()` already checks its callers on arm64.
  **Owner:** none. **Plan:**
  [`arm64-kernel-preemption-plan.md`](../engineering/arm64-kernel-preemption-plan.md). **Next:** clear
  the `PCR_FETCH_ARM64` rows. **Done when:** none is left in the baseline.

- **amd64: a CONTEXT carries no x87 state and no upper ymm halves (OPEN, by reading, 2026-12-24).**
  Exception and APC delivery and `NtGetContextThread`/`NtSetContextThread` go through `KeTrapFrameToContext`
  and `KeContextToTrapFrame` (`ke/amd64/context.rs`), which copy MXCSR and xmm only. When an exception
  handler or a user APC uses AVX or x87 and returns, the interrupted code may continue with other values:
  ordinary programs can meet that with completion routines or APC timers during heavy math. Windows 11
  keeps all of it in 100 of 100 exceptions (`fpexc` in payload `fpflags`, which prints its result here
  and isn't part of the verdict yet). **Also:** the WoW64 context isn't
  checked yet, and `KeSaveExtendedProcessorState` for drivers is a stub. The thread switch itself
  keeps x87, SSE and AVX since 2026-12-24, with and without XSAVE; before, ucrtbase's 32-bit `misc` steps went wrong 9,839 times in
  3,242,386 rounds at two processors without XSAVE (`20261224-085953-AKnYav`), and 0 times in 3,211,266
  after (`20261224-103951-gX8XHv`), which explains misc.c:1455 in gate run `20261224-050817-7drkHU`.
  **Optional later:** the compacted XSAVE layout and AVX-512, off in XCR0 until a test machine has them.
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** run `fpexc`, then carry the state in the
  CONTEXT (CONTEXT_XSTATE). **Done when:** `fpexc` keeps 100 of each in 32 and 64 bits and counts in the
  payload's verdict.

- **amd64 `-smp 2`: programs and DLLs with wrong page contents (OPEN, seen 2026-12-21, filed
  2026-12-24 by smp-bringup).** services.exe and lsass.exe faulted over and over on their own image
  pages in a conformance run (`20261221-141941-rHIMfv`, kept in
  `~/vibeos-rust-staging/services-av/runs/`), and sfc.dll had the same kind of damage. A guard that
  hashes image pages found no mismatch in the 22 runs kept from that day, and none of them crashed
  this way. A short paging read, fixed since (`78f3108ff99`), can only give zeros. The missed TLB
  flush fixed in batch 521 could explain it (not proven). **Owner:** conformance watches its sweeps.
  **Plan:** this entry. **Next:** on a recurrence, record in the fault handler the bytes through the
  address, the page-table entry, the bytes through a new mapping of that frame, and the bytes
  through the address again after `invlpg`: that tells a stale mapping from a wrong page.
  **Done when:** a recurrence is explained, or conformance's two-processor sweeps since batch 521
  stay clean for a month.

- **Dashed pens don't match Windows (OPEN, 2026-12-27, no owner).** The thin outlines of ellipses,
  round rectangles and arcs are solid with a dashed pen, because gdishapes gives its runs row by row
  and a dash needs the order along the curve. Straight dashed lines have other dash lengths than
  Windows, and with an opaque background the gaps stay empty instead of taking the background
  colour. **Done when** `windash.exe` gives Windows 11's 280 pictures
  (`~/vibeos-rust-staging/upstream-sync/shapes/windows11-dashes.txt`; 16 match today).
- **Shapes: what still differs from Windows 11 (OPEN, 2026-12-27, no owner, low).** 727 of 6,892
  measured shapes differ by 1 to 8 pixels, 1,308 pixels in all; ALGORITHM.md in gdishapes-rust says
  where. Three more:
  - Windows draws parts of a one-pixel outline twice, all but the ends of an ellipse one pixel wide
    or high, so R2_XORPEN takes them away again. Ours draws each pixel once.
  - Where a mapping stretches the axes differently, Windows' wide pen is an ellipse; ours is round,
    of the mean width.
  - Wide lines and the wide outlines of polygons and paths come from path.rs (PATH_WidenPath), whose
    corners and ends are not Windows' pixel for pixel.
- **Large curved shapes with a wide pen are slow (OPEN, 2026-12-28, no owner, low).** Time per shape on amd64 with a solid
  brush, before gdishapes-rust and with it, on a loaded machine: pie of 200 pixels with pen 5, 0.3 and 1.7 ms; ellipse of
  200 pixels with pen 5, 1.2 and 3.9 ms; at 680 pixels round rectangle and pie with pens 1 and 5 and ellipse with pen 5,
  2.4 to 3.8 times as long, 4 to 13 ms. Smaller ones come from the store of the last shapes and are about as fast as before or faster. **Next:** draw a wide outline in
  whole spans, where neighbouring rows differ only in where the edge lies, instead of working out each row; a larger
  store would only move the limit. **Measure:** `shapetime.exe` (`~/vibeos-rust-staging/upstream-sync/shapes/win/shapetime.c`).
  **Done when** none of them takes more than twice the old time (`shapes/before-2/st.txt` there).
- **amd64 win32k BUGCHECK 0x1E in ftGdiGetTextCharsetInfo under 32-bit wordpad (OPEN, found
  2026-12-18 by fex, 1 of 12 appstorm32 boots at `--smp 2`).** Run 6 of
  `/tmp/vibeos-cli/20261218-093343-SXFUwf-smoke-amd64` (`payload6/amd64-uefi_serial.log:11444`):
  `0x1E (c0000005, win32k.sys+0x87E75, 0xfffff8807490a830, 0)`, symbolized by the smoke as
  `win32k.sys!ftGdiGetTextCharsetInfo+0x25`, `sdk/lib/rust/win32k-rust/src/freetype.rs:5966`
  (the non-x86 `extern "C"` export; its body is `ftGdiGetTextCharsetInfo_impl`). Stack:
  `win32k.sys+0xD098D` (the caller), then ntoskrnl `+0x161F10`, `+0x1640F`, `+0x63FC`,
  `+0x92F48`, `+0x5EF7` (the syscall path). It fired just after appstorm32's mspaint passed,
  while the 32-bit wordpad was loading RICHED20 and oleaut32 from syswow64: a charset query
  from a WoW64 caller, so suspect a DC or font object the 32-bit path left NULL or stale, or a
  thunked `FONTSIGNATURE` pointer. The other 11 boots ran wordpad clean. Next step: symbolize
  `+0xD098D` against that run's win32k.sys and read `_impl` for the faulting dereference.
  It could also come from the missed TLB flush fixed in batch 521 (not proven). Counted from there
  on: the gate's daily appstorm32 lane at two processors, clean runs so far 1 of 35
  (`20261224-022406-kpZgTo`). At 1 crash in 12, a dozen clean boots would prove little.
  **Owner:** fex. **Plan:** this entry. **Next:** as above, symbolize the caller. **Done when:** the
  cause is fixed, or 35 such runs since batch 521 are clean.

- **A superfloppy install target does not boot (OPEN, found 2026-12-19 by crashpad-nopool).**
  Setup lays a blank removable disk out as a superfloppy (one volume, no MBR) and installs
  onto it by design (bootsup.c skips the MBR for a superfloppy). The FAT32 boot sector then
  loads FreeLdr, which stops at `No bootable (active) partitions found` / `Failed to get boot
  partition entry`: `DiskGetBootPartitionEntry` has no superfloppy (RAW) case, in the C as
  well, and the kernel would need the matching ARC name. Either teach FreeLdr + the ARC
  mapping to boot it, or have setup put an MBR on a blank removable target. Not on the D2
  path (bought sticks ship with an MBR); install-smoke's usb target now pre-partitions its
  stick like one. Run: `/tmp/vibeos-cli/20261219-111014-wjgua7-install-smoke-amd64-bios`.
  vfatlib's half is fixed: it used the disk driver's made-up FAT16 partition type for the
  superfloppy and formatted 4 GiB as FAT16 with 524030 clusters; it now sizes the FAT type.
  **Owner:** fex. **Plan:**
  [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). **Next:**
  choose between the two fixes above. **Done when:** an install onto a blank removable disk boots.

- **Struct layouts the C comparison newly reports or cannot check (OPEN, filed 2026-12-19 by
  lint-rs).** `scan_struct_vs_clang` used to skip these silently; they are the two marked blocks in
  `tools/lint-baseline/scan_struct_vs_clang.txt`. From reading the call sites, none of the seven
  named types misbehaves today.
  1. Six in kernel32-rust (owner: research).
     - `client/sysinfo.rs`: `_SYSTEM_NUMA_INFORMATION`, `_SYSTEM_REGISTRY_QUOTA_INFORMATION` and
       `_SYSTEM_FIRMWARE_TABLE_INFORMATION` are unused; the code uses ntdll-sys's bindgen types of
       the same name without the underscore. `_SYSTEM_LOGICAL_PROCESSOR_INFORMATION` is only a
       pointer type in `GetLogicalProcessorInformation`, which passes it through. Delete all four
       and use the bindgen type.
     - `client/vdm.rs` `_CONSOLE_API_MESSAGE`: the fields match, but a 256-byte pad in the union
       makes it larger than the C (i386 296 vs 160).
     - `wine/actctx.rs` `ACTCTX_SECTION_KEYED_DATA`: lacks the C's last two fields (`ulFlags`,
       `AssemblyMetadata`). It is only passed through by pointer; `size_of` on it would be wrong.
  2. bootvid-rust `HAL_PRIVATE_DISPATCH` (i386 48 vs 144, no owner): cut short on purpose after
- **Struct layouts the C comparison cannot check (OPEN, filed 2026-12-19 by lint-rs).**
  `scan_struct_vs_clang` used to skip these silently; they are the "not checked" block in
  `tools/lint-baseline/scan_struct_vs_clang.txt`.
  1. bootvid-rust `HAL_PRIVATE_DISPATCH` (i386 48 vs 144, no owner): cut short on purpose after
     `HalResetDisplay`. Its 12 fields match the C's first 12 in order, and it is only read through a
     pointer. Its row says "not checked" because `drivers/base/bootvid/common.c` has errors in
     the probe, so nothing guards that prefix.
  2. 125 "not checked" rows (owner: lint-rs): the C or the Rust does not compile in the probe.
     Start with ntoskrnl-rust's 19, which include `KTHREAD`, `KPCR`, `KTSS` and
     `KUSER_SHARED_DATA`.
  **Owner:** research (item 1), lint-rs (item 3), none (item 2). **Plan:** this entry. **Next:** delete the four `_SYSTEM_*` copies in `client/sysinfo.rs` and use ntdll-sys's types. **Done when:** both marked blocks in `scan_struct_vs_clang.txt` are empty, or each row left has a stated reason.

- **`scan_compare_const_vs_c` skips a function without a word when two C functions have its name
  (found 2026-12-24, i386 kernel cut).** It judges a Rust function only against exactly one C twin.
  Four functions in `hal-rust/src/x86/halpnpdd.rs` were first judged when `hal/halx86/legacy/halpnpdd.c`
  was deleted (same values under other names, baselined). **Next:** pick the twin that the file's
  `Translated from` line names, and print how many functions the rule skipped, so that a gap shows.
  **Owner:** none.
- **schannel has no live TLS handshake test (OPEN, filed 2026-12-17 by rustconv-speedrun).**
  Smoke never sets up a TLS session, and `schannel-tls-difftest` runs a real handshake only through
  the C backend (`schannel_mbedtls.c`), so in the Rust `mbedtls_ssl_set_bio` /
  `mbedtls_ssl_conf_rng` / `mbedtls_ssl_handshake` have no runtime coverage. Batch 420 showed
  the cost: the prelude declared those callbacks as `Option<Option<fn>>` (two words where the
  C passes one pointer). Every argument after the first callback would have been mis-passed on
  the first TLS session; only `rust_ub_deny`'s improper_ctypes caught it (fixed in
  e0a5098f559). Owed: a modrun suite (or a host difftest over a loopback BIO) that completes a
  client/server handshake and one encrypted round trip through InitializeSecurityContext /
  AcceptSecurityContext, C oracle against Rust.
  **Owner:** none. **Plan:** this entry. **Next:** write a modrun suite that runs a client and server handshake through schannel. **Done when:** the handshake and one encrypted round trip pass under both the C and the Rust.
- **mbedTLS doesn't use the processor's AES instructions (OPEN, 2026-12-31).** `MBEDTLS_AESNI_C` and `MBEDTLS_AESCE_C` are commented out in
  `vendor/mbedtls/include/mbedtls/mbedtls_config.h`, although CMake already passes the compiler flags for `aesni.c`. So schannel encrypts in
  software. Measured on a Linux PC with our sources: AES-128-GCM 165 MB/s, and 530 MB/s with `MBEDTLS_AESNI_C`.
  **Owner:** none. **Plan:** this entry. **Next:** switch on `MBEDTLS_AESNI_C` for i386 and amd64, which checks the
  processor while it runs. **Not `MBEDTLS_AESCE_C` as it is:** outside Linux `aesce.h` takes the instructions for granted, and the Pi 4 has none; it needs
  a check of its own, after "arm64: programs can't ask which instructions the processor has". **Done when:** an https download works with and without the instructions, and is faster with them.
- **framedyn's committed bindgen island has drifted from its generator (OPEN, filed 2026-12-17
  by rustconv-speedrun).** A fresh `tools/rustconv/gen_driver_types.sh framedyn` adds
  `CHString` / `Provider` / `CHStringData` / `CHeap_Exception` layouts and drops other items
  relative to the committed `types_{i386,amd64,arm64}.rs`. 89d5239abd2 therefore removed only
  the SSE/MMX intrinsic prototypes by hand instead of taking the regen. Owed: reconcile as a
  reviewed change. Diff a regen into `OUT_CRATE_DIR`, and check the C++ class layouts against
  the crate's own CHString/Provider before replacing the island.
  **Owner:** none. **Plan:** this entry. **Next:** regenerate framedyn's island into `OUT_CRATE_DIR` and diff it against the committed one. **Done when:** a fresh regeneration matches the committed island on all three arches.
- **shlobj.h declares every shobjidl interface and shtypes type at pack 1 (OPEN, owed, no lane
  yet; found 2026-12-18 by msvcrt-homebrew for conformance).** `sdk/include/psdk/shlobj.h:39`
  opens `<pshpack1.h>` and only then includes `<shtypes.h>` and `<shobjidl.h>` (Wine does the
  same). In a TU where shlobj.h is the first includer, an interface struct is alignment 1, so a C
  impl struct `{ IFoo iface; LONG ref; }` is 12 bytes on 64-bit where Rust and natural layout say
  16. Seen as struct_vs_clang findings for shell32's IApplicationDestinationsImpl /
  IApplicationDocumentListsImpl (baselined on winedlls11, f9ab2e8994b); benign while such
  structs stay TU-private. Fix = move those includes above the pshpack1, but that changes
  interface and shtypes (STRRET, SHITEMID) alignment in every shell module: check the MS SDK's
  shlobj_core.h first, then run it as its own lane with a full gate and drop the baselines. Field
  manual: "C 12 vs Rust 16 for a COM impl struct".
  **Owner:** none. **Plan:** this entry. **Next:** check how the MS SDK's `shlobj_core.h` orders its packing and includes. **Done when:** the includes sit outside the pack, a full gate passes and the two shell32 baseline rows are gone.

- **Text setup can leave the installed FAT short of a file's cluster chain (OPEN, found
  2026-12-13 by crashpad-nopool, intermittent: 1 of 2 NVMe installs).** The installed disk's
  first boot died at once: autochk exited 1, fastfat raised STATUS_FILE_CORRUPT_ERROR and smss's
  death bugchecked 0x4C. `fsck.fat -n` on the disk exactly as text setup left it
  (`/tmp/vibeos-cli/20261213-150452-vdbIzA-install-smoke-amd64-bios/pytest/install0/install.qcow2`):
  `COMDLG32.DLL`'s directory entry says 1,690,624 bytes and its FAT chain holds 106,496, and the
  "free" clusters after it were then handed to `sysfbprobe.exe` by the harness's mtools copy
  (cross-linked). So some FAT sectors setup wrote never reached the disk before the reset,
  although shutdown ran CcShutdownSystem / MmShutdownSystem ("wrote 0 dirty pages"). The other
  NVMe run and the USB run of the same build are clean (1188 files). Suspects: fastfat's FAT
  cache flush at shutdown vs. the NVMe queue, or a lazy-writer race; reproduce with
  `install-smoke --arch amd64-bios --target nvme --input xhci --memory 32G --smp 8`, then
  `fsck.fat -n` the stage-1 disk (extract the partition at 1 MiB).
  **Owner:** fex. **Plan:** this entry. **Next:** repeat the NVMe install recipe above and run `fsck.fat -n` on each stage-1 disk. **Done when:** the cause is fixed and repeated NVMe installs all leave a clean FAT.
- **Deleting a file's data section can deadlock with a flush of the same file (OPEN, found 2026-12-27
  by fex by reading; not seen).** When the last reference goes, `MmDereferenceSegmentWithLock`
  (`mm/section.rs`) sets INDELETE, and `FreeSegmentPage` then writes the pages that are still dirty,
  without the file's lock. fastfat flushes in places while it holds PagingIoResource exclusively
  (`read.rs`, `write.rs`, `fileinfo.rs`); that flush waits in `MiGrabDataSection` for INDELETE to end,
  and the write waits for PagingIoResource. It takes a page that is still dirty at the last reference,
  for example after a failed write. Taking the file's lock in `FreeSegmentPage` doesn't help, because
  INDELETE is already set. A write that fails there also loses its page without a word.
  **Owner:** conformance. **Plan:** this entry. **Next:** after `page-one-write`: write the dirty pages
  under the file's lock before INDELETE is set, and set it only if no new reference came in meanwhile.
  **Done when:** a kmtest that drops the last reference of a section with a dirty page while another
  thread flushes the file under PagingIoResource finishes, and the page is on the disk.
- **A file shortened to the middle of a page can keep that page's old bytes (OPEN, from reading, 2026-12-31; not
  seen in a run).** `CcSetFileSizes` clears them through the cache map. FAT sets one up first when the file has none
  (`FatSetEndOfFileInfo`, `FatSetAllocationInfo`), but if it finds one that is being given up by another handle's
  close, that one can be gone before the new size is set. The bytes past the end then stay in memory, and a file that
  grows again while the page is there shows its own earlier contents.
  **Owner:** conformance. **Plan:** this entry. **Next:** let both functions set up a map whenever this file object
  has none of its own (`PrivateCacheMap`), which keeps the map until the size is set. **Done when:** payload
  `overwrite` has a case that writes, closes, shortens to 1,000 bytes and lengthens again through a new handle, at
  different moments after the close, and a run with a pause at that place is red without the change and green with it.
- **A file with an open view can be replaced or shortened once its section handle is closed (OPEN, seen
  2026-12-28; arm64, FAT, 3 of 3 boots, batch 544 included).** Windows 11 answers CREATE_ALWAYS and a
  shorter end with error 1224 as long as a section or a view of the file exists, on NTFS and on FAT32.
  Here both work when only the view is left. By reading: `MmCanFileBeTruncated` (`mm/section.rs`) looks at
  `SectionCount`, which falls with the section object, and a view holds only the segment.
  FAT also deletes a file that a program has mapped, by a section or a view; Windows' FAT32 answers
  error 5 (NTFS deletes it).
  **Owner:** conformance. **Plan:** this entry. **Next:** count a program's views of a data segment, not the
  cache's own, and refuse while there is one. **Done when:** payload `overwrite` has no
  "(known)" rows left on FAT, and its list of them is gone.
- [ ] **`MmCreateDataFileSection` never sets the section's `Reserve` flag**, not even for SEC_RESERVE, nor
  does the C. `MmExtendSection` skips sections that have it, so the cache's own section gets a length once
  the file grows. Found by fex, 2026-12-31. **Owner:** none. **Plan:** this entry. **Next:** read who else
  looks at the flag and what `NtQuerySection` would report. **Done when:** the flag is set, or a comment
  says why not.
- **No thread gets a default input context, so input methods can't work (OPEN, 2026-12-31, read in the code).** `ImmGetContext`
  gives null. `IS_IMM_MODE` in win32k's `main.rs` always says no; the C, and our other files, look at `SRVINFO_IMM32`.
  `win32u_apitest` `NtUserGetThreadState` (:87 :212), `comctl32_apitest` `buttonv6` (:796), and probably the `imm32_apitest` rows.
  **Owner:** fex. **Plan:** this entry. **Next:** use the same check as `ime.rs`, with a boot test on amd64, arm64 and i386.
  **Done when:** those checks pass and all three start to the desktop.
- **amd64: every program is told that the system is a DBCS one (OPEN, 2026-12-31).** `GetSystemMetrics(SM_IMMENABLED)` returns 255
  (sweep `20261226-000629-bSh8Kx`), and `SM_DBCSENABLED` takes the same value: `metric.rs` reads `NlsMbCodePageTag` from the import's
  jump instruction. `message.rs` reads it correctly. **Owner:** fex. **Plan:** this entry. **Next:** use `message.rs`'s way in
  `metric.rs`. **Done when:** `user32_apitest` `GetSystemMetrics` :360 passes and `SM_DBCSENABLED` is 0 on an English system.
- **uxtheme clears a chosen visual style (OPEN, 2026-12-31, read in the code).** Three tests in `system.rs` are the wrong way round: the
  style's path, colour and size are cleared when reading them from the registry succeeds. The C clears them when it fails.
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** turn the three tests round. **Done when:** a style chosen in the display
  settings is still there in a program started afterwards.
- **A right click outside an open menu is ignored (OPEN, 2026-12-31, read in the code; `user32_apitest` `MenuUI`).** Without
  `TPM_RIGHTBUTTON` the menu stays open and keeps the mouse; the C does the same. Probably also: the click that closes a menu doesn't
  reach the window below it. **Owner:** upstream-sync. **Plan:** this entry. **Next:** end the menu on such a click whatever the flags.
  **Done when:** a right click on another window closes the menu and activates that window, as on Windows 11.
- **The suites' lists count failed checks and don't say which (OPEN, 2027-01-01).** A `lines` row in
  `tools/payloads/*/ratchet-*.txt` holds a number. If one old failure goes away and a new one comes in the same run,
  the number stays and the run is green. Two subtests are checked by name already, with a `steady` row: oleacc `main` and
  user32 `menu` of `wow64winetest`.
  **Owner:** lint-rs. **Plan:** this entry. **Next:** see in the saved runs which other subtests fail in the same checks every
  time, and give those a `steady` row. **Done when:** a new failed check is red even if another one went away.
- **A window activated from another thread gets the focus only later (OPEN, seen 2026-12-27 by
  merge-integrator in 2 of 16 wow64-wine boots of batch 539, amd64, 2 CPUs; in none of 30 boots
  before it, which is no proof that it is new).** `co_IntSetForegroundMessageQueue`
  (`win32k-rust/src/focus.rs`) makes the other thread's queue foreground at once, but only posts the
  activation (POSTEVENT_SAW), and the focus is set at the end of `co_IntSetActiveWindow` in that thread.
  - **oleacc `main` main.c:1074** (`20261227-171436-ScHisY`, `20270101-161445-ifip3c`): a second thread calls ShowWindow and
    reads the focus right after. ShowWindow doesn't wait, so GetGUIThreadInfo(0) finds the new queue
    without a focus. Clear from the code.
  - **user32 `menu` menu.c:658** (`20261227-172801-JKsXIK`), TrackPopupMenu returns 0: LIKELY the same,
    not shown. A deactivation posted earlier (POSTEVENT_DAW) would arrive in the menu loop,
    `IntDeactivateWindow` sends WM_CANCELMODE to the capture window, and `MENU_EndMenu` ends the menu.
    Which thread took the foreground is unknown.

  Both have a `repeat` row in `tools/payloads/wow64winetest/ratchet-amd64.txt`: the gate repeats the lane once if
  nothing else got worse. The rows go with the fix.

  **Owner:** conformance. **Plan:** this entry. **Next:** loop both tests on amd64 with 2 CPUs under
  load; log who took the foreground when a menu is cancelled; measure on Windows 11 whether the focus is
  always there when ShowWindow returns. **Done when:** the cause of the menu line is shown, and both
  tests pass 200 rounds under load.
- **A file flush writes every dirty page alone (OPEN, filed 2026-12-28; seen while smp-bringup measured
  writes to a USB disk).** `MmFlushSegment` hands `MiWritePage` one 4 KB page at a time and waits for each
  write before the next, so 64 MiB take 16,384 requests. In a boot counted as fast (arm64, 2 CPUs, FAT32 on a USB disk
  under QEMU, `20261228-045538-bF21ze-smoke-arm64`, lines `[BIGCOPY]`) the flush of 64 MiB takes 16 to 21 s
  on an idle machine and 50 s beside one busy thread per CPU, about 1 and 3 ms a page. Boots with a flush
  of 230 to 250 s are a question of their own, still being measured (smp-bringup).
  Things to keep: one write of a page at a time, a flush waits for a write under way, a page changed during
  its write stays dirty, and a failed write leaves all pages of its run dirty.
  **Owner:** conformance. **Plan:** this entry; fex's `fat-flush` changes the same function (write errors),
  so agree on the order. **Next:** write neighbouring dirty pages as one run with one MDL, up to a fixed
  size, in a memory change of its own. **Done when:** the write rate is measured before and after with the
  same copy on the same media (USB on arm64, the system disk on amd64), the flush needs clearly fewer
  requests and less time, and CcPinRead and the FAT flush test stay green.
- **pyright sometimes can't resolve rustconv's sibling imports under load (OPEN, unproven
  cause, seen twice 2026-12-13/14 by conformance).** `cpp_cohort`'s `from host_provenance
  import` / `from macro_contract import` give 5 errors in check-tooling
  (`/tmp/vibeos-cli/20261213-231558-4WLgbq-check-tooling-all`,
  `/tmp/vibeos-cli/20261214-004931-bRGXZi-check-tooling-all`); the same command re-run alone
  gives 0. A gate that hits it: re-run, don't bounce, and add the run dir here.
  **Owner:** none. **Plan:** this entry. **Next:** on the next hit, add the run dir here and compare pyright's import roots with a clean run. **Done when:** the cause is known and fixed; the entry gives no pass count.
- **amd64 appstorm32: cmd, msconfig, drwtsn32 and iexplore never show a window (OPEN, 51 of 55
  pass; compared 2026-12-20 by smp-bringup).** The same four fail the same way in all 29 boots that
  finished the suite: 10 on `67d73577b78`, 7 on `3b3cd1a7a6c`, 12 on `686250dd585`. Each has
  `windows=0 hung=0 errbox=0`. The order of work is in `x64-primary-plan.md`.
  - **msconfig, iexplore:** exit `0xc0000005`.
  - **cmd, drwtsn32:** exit 0 with no window seen. Cause not looked into.
  - The farm calls these boots `ok`: the payload gates on a list of items that must pass, so read
    the `[APPSTORM] app … FAIL` lines, not the farm's verdict.
  **Owner:** fex (assigned 2026-12-20). **Plan:**
  [`x64-primary-plan.md`](../engineering/active-lanes/x64-primary-plan.md#what-wow64-must-prove-before-the-i386-kernel-goes-2026-12-12)
  RESUME HERE items 3-4 (cmd, drwtsn32) and 5 (the `c0000005` apps). **Next:** item 3 there
  (cmd; items 1-2 landed with `wow64-nls-com`). **Done when:** an amd64 appstorm32 farm passes 55 of 55.
- **w32ksvc64.h gives `NtGdiMakeObjectUnXferable` 0 arguments; the function takes 1 (OPEN,
  found 2026-12-12 by msvcrt-homebrew).** Upstream table data, not a port bug: win32k-rust's
  generated napi.rs reproduces it on purpose (it must be byte-identical to the C table), and
  the user-mode syscall stubs are generated from the same header, so a caller's argument is
  never copied to the kernel. Fix the header row and regenerate both halves together; the
  scan_extern_arity baseline entry on napi.rs for this name goes with it.
  **Owner:** none. **Plan:** this entry. **Next:** set the row in `win32ss/w32ksvc64.h` to 1 argument and regenerate both halves. **Done when:** the `scan_extern_arity` baseline row for this name is gone and the gate passes.
- **`test_artifact_store.py::test_killed_producer_publishes_nothing_and_gc_does_not_wait`
  flakes under load (OPEN, unproven cause, seen once 2026-12-11 by lint-rs).** After the
  producer is killed, `store.gc(apply=True, grace_seconds=0)` found 0 staging dirs and 0 stale
  leases instead of 1 each (`tools/test_artifact_store.py:219`). Seen in a check-tooling run
  concurrent with another worktree's check; it passed 3/3 alone and on that branch's re-run.
  Suspect: GC deciding a lease's holder is alive (pid reuse, or the kill not yet reaped) at a
  grace of 0. A gate that hits it: re-run, don't bounce, and add the run dir here.
  **Owner:** none. **Plan:** this entry. **Next:** loop the test under load and log the lease holder's pid state when GC runs. **Done when:** the cause is fixed and the test passes a loaded loop.
- **BIOS freeldr links all of `core` whatever it uses (OPEN, owed, found 2026-12-10).** The
  amd64 BIOS image (`MAX_FREELDR_PE_SIZE` 0x7f000) reached 0x7fa00 and bug-checked every
  `smoke:amd64-bios` boot. Fixed for now: the `rust_lib` siblings build at `-C opt-level=z`,
  giving 0x7d200, and `freeldr_size` fails the build. That leaves 7.5K of headroom. The
  cause is structural: the builtin triple has no function sections, so the precompiled
  `core` (~197K) links as one object. The real fix is LTO or build-std for the loader;
  cnt-rust-lib's `-C no-prepopulate-passes` miscompile guard complicates LTO. Field manual:
  "The BIOS freeldr outgrew MAX_FREELDR_PE_SIZE".
  **Owner:** none. **Plan:** this entry. **Next:** try LTO or build-std on the BIOS loader alone, minding cnt-rust-lib's miscompile guard. **Done when:** the image no longer links all of `core` and smoke:amd64-bios passes.
- **A 32-bit program can't read or set another thread's registers, or look up a segment selector (OPEN, found
  2026-12-24).** The 32-bit half of the kernel32 winetest `thread` fails on it (`thread.c:1145` to `1303`, run
  `20261224-170820-58T9TE`). Two causes, both in `wow64-rust/src/wow64/wow64_manual.rs`: `NtGetContextThread` and
  `NtSetContextThread` refuse any thread but the caller, because the 32-bit registers are kept by the CPU layer of
  the thread itself; and `NtQueryInformationThread` doesn't convert class 6 (`ThreadDescriptorTableEntry`), so
  `GetThreadSelectorEntry` fails with 87. Debug registers aren't kept at all. Debuggers, garbage collectors and
  profilers use both; the `ssekeep` payload prints `refused` for the registers, which Windows 11 gives it.
  **Owner:** CRT. **Plan:** this entry. **Next:** class 6 first, which needs no register state: answer it from the
  fixed 32-bit selectors. Then on amd64 read the suspended thread's native context: if its CS is 0x23 convert that,
  else take the context in its CPU area. FEX has its own call for it.
  **Done when:** those checks pass in 32 bit, and `ssekeep` grades both calls on amd64 and arm64.
- **Two thread pool waits behave differently from what the kernel32 winetest `thread` expects (OPEN, found
  2026-12-24; cause not traced).** `UnregisterWait` called from inside the wait's own callback fails with 997
  (`thread.c:1402`, 100 times in the loop; marked as a known gap for Wine too), and a callback registered with
  `WT_EXECUTEINWAITTHREAD` doesn't hold up the thread's other waits (`thread.c:1385`). Same in 64 and 32 bit, run
  `20261224-174129-V5Sbkt`. **Owner:** none. **Plan:** this entry. **Next:** run the test on the Windows 11 VM for
  the first one, then read ntdll's wait code. **Done when:** line 1385 passes and 1402 matches Windows 11.
- **kernel32 `SetThreadStackGuarantee` reports success and changes nothing (OPEN, inherited from the C;
  found 2026-12-24).** 11 checks of the kernel32 winetest `thread` fail on it (`thread.c:1043` to `1076`, run
  `20261224-152041-JwHiYa`): the size isn't checked, `Teb->GuaranteedStackBytes` stays 0 and the old size comes
  back as 0. kernel32 alone can't fix it: the kernel's stack-growth code (`ARM3/pagfault.rs`) ignores the value and
  always keeps one page. If no memory is left when a stack has to grow, there isn't even that page, and the
  handler may run out of stack itself: the payload `stackfull` counts in how many of 16 places it runs (Windows 11
  and arm64: all 16; amd64: 10, run `20261228-004713-s8dPRw`). **Owner:** none. **Plan:** this entry. **Next:** let the stack-growth code keep that many bytes free below the
  guard page, then set the value in kernel32. **Done when:** those 11 checks pass in 64 and 32 bit, and `stackfull` counts 16 of 16.
- **kernel32 `GetStringTypeW(CT_CTYPE3)` is a semi-stub (OPEN, inherited from the C;
  found 2026-12-09 by the ucrt Tier 2 `_ismbc*` sweep).** ReactOS/Wine derive type 3 from
  type 1 instead of reading a CT_CTYPE3 table (`dll/win32/kernel32/winnls/string/locale.c:3137`,
  copied in `kernel32-rust/src/string/locale.rs:27318`). Every C1_SPACE character comes back
  C3_SYMBOL (TAB..CR, space), so msvcrt's `_ismbcsymbol` calls whitespace a symbol. Fix it in
  kernel32 with a real table, not in msvcrt; then the ucrt Tier 2 `_ismbcsymbol` rows lose
  that part of their DIFF.
  **Owner:** none. **Plan:** this entry. **Next:** add a real CT_CTYPE3 table to kernel32-rust's `GetStringTypeW`. **Done when:** the ucrt Tier 2 `_ismbcsymbol` whitespace rows match.
- **Windowed Chrome needs DirectComposition and a WARP D3D11 device (OPEN, DEFERRED by the
  user's decision 2026-12-12; found 2026-12-10 by rpi-bringup).** Because we report Windows 11 23H2 (build 22631, ≥ 22H2), Chrome's software
  compositor (even under `--disable-gpu`) takes `SoftwareOutputDeviceWinSwapChain`:
  `D3D11CreateDevice(D3D_DRIVER_TYPE_WARP)`, `CreateDXGIFactory1`, `DCompositionCreateDevice`,
  then `CHECK_EQ(hr, E_ACCESSDENIED)` on any failure. Ours fail twice over: Wine's d3d11 maps
  WARP to the hardware adapter (E_FAIL here), and `dll/win32/dcomp` is Wine's stub (E_NOTIMPL).
  The GPU process dies on the CHECK three times and the browser exits "GPU process isn't
  usable" (`20261210-023547-oDICKq-smoke-amd64`). Rung 3 passes `--disable-direct-composition`
  meanwhile, which Chrome honours by taking its GDI `SoftwareOutputDeviceWinDirect` path. The real
  fix is a WARP device plus a DComp that can present a composition swap chain into an HWND.
  `tools/payloads/chrome/compprobe.cpp` (sweep, before rung 3) replays Chrome's sequence and
  names the first failing step. 2026-12-12 (`20261212-005142-W2cWTE-smoke-amd64`):
  `D3D11CreateDevice` returns E_FAIL for every driver type (HARDWARE, REFERENCE, NULL, WARP),
  because wined3d has no GL adapter and its no-3D fallback answers feature level 5. So DComp is
  never reached. The real choices are (a) a resource/copy/present-only device on the no-3D adapter
  that refuses draws loudly, enough for Chrome; or (b) real software rendering (wined3d's Vulkan
  backend on a software ICD). Both also need a DComp that binds a composition swap chain to its
  target HWND.
  **Decision (user, 2026-12-12): neither for now.** Rung 3 keeps `--disable-direct-composition`.
  Real software rendering (a software Vulkan ICD such as lavapipe under wined3d's Vulkan backend)
  is to start Phase 1's GPU item, and a DComp that presents a composition swap chain comes with
  it. compprobe stays in the sweep as the tracker: it goes green only when the whole path works.
  **Owner:** none (deferred by the user). **Plan:** [gpu-acceleration-design.md](../engineering/gpu-acceleration-design.md). **Next:** none until Phase 1's GPU item starts with a software Vulkan ICD. **Done when:** compprobe passes and Chrome's window paints without `--disable-direct-composition`.

- **amd64 kernel bugchecks AFTER an advpack winetest run, under both the Rust and the C build
  (OPEN, found 2026-12-09 by winedlls4; owner: unassigned, mm/kernel).** 2 of 6 amd64 advpack
  payload boots crashed after the tests had finished: `0xA` in `MmMapViewOfSection`
  (`20261209-183323-DLRwf9`) and `0x19` bad pool header (`20261209-191703-62o2bi`), one under
  each build, so not advpack's port. Three special-pool runs and one plain re-run were clean, and
  `flake-report` has no matching signature. Serial excerpts:
  `~/vibeos-rust-staging/winedlls4-grades/amd64-bugcheck-*.txt`. Next: a `farm` soak of the
  advpack payload on amd64 with `--tripwire "SPECIALPOOL=*"`.
  **Owner:** none. **Plan:** this entry. **Next:** run the special-pool farm soak of the advpack payload named above. **Done when:** the cause is found and fixed and the soak is clean.
- **dbghelp's symbol search takes over five minutes when nobody is logged on (OPEN, 2026-12-24).**
  modrun `dbghelp.logic-x64`, Rust variant only: it runs into the 300 s limit at the first `from-name`
  line, in runs `20261224-080315-keaZp9` and `20261224-092953-kWPWt6`. With Administrator logged on
  (`20261224-100404-cjhmPt`) it passes, and so did two runs of another lane that logs on by default. The
  thread samples show it opening and mapping one file after another:
  `path_find_symbol_file` -> `do_searchW` -> `module_find_cb` -> `pdb_fetch_file_info`. The Rust of these
  functions reads like the C, so the difference is probably in what they are given. **Owner:** none.
  **Plan:** this entry. **Next:** print `full_path` and the directories `path_find_symbol_file` searches, in
  both variants, without a logon. **Done when:** `dbghelp.logic-x64` passes on a boot without a logon.
- **dbghelp StackWalk64 on arm64 stops after frame 0, in the C and the Rust alike (OPEN,
  found 2026-12-08 by winedlls3; owner: unassigned).** modrun dbghelp.logic on arm64
  (`20261208-003306-NBzOCd`) prints `frame 0 <probe>` then "stack frames 1 (depth 3)" under
  both variants, so it is not a translation diff. i386 walks 6 frames and amd64 (Rust, since
  211a4e1f7c3) walks 10. Owed: trace cpu_arm64's unwinder (.pdata/.xdata) on the probe's
  do_walk to see why it finds no caller. The case's expected frame shape can tighten once
  that walk is right.
  **Owner:** none. **Plan:** this entry. **Next:** trace cpu_arm64's unwinder on the probe's `do_walk`. **Done when:** modrun dbghelp.logic on arm64 walks past frame 0 to the probe's callers.
- **arm64 0x0A at `KiSynchronousExceptionEntry+4`, on a kernel stack while memory runs out (OPEN, seen once
  2026-12-25 by rpi-bringup).** The single-processor kmtest sweep
  `20261225-023733-AkL36h` stopped in MmMdl, while memory was nearly used up and just after "EX: Work
  Queue Deadlock detected": `0x0A (0xffff8000032d8040, 0xc, 1, ntoskrnl.exe+0x3788)`, SP
  `0xffff8000032d7f90`. The address is the exception entry's first store into its trap frame, and LR
  (`+0x3878`) is inside the same entry, so an exception was already being handled. **The mechanism, shown in
  other runs** (conformance, 2026-12-25): with too few free pages, a new kernel stack got physical page 0 for
  each missing page. On this machine page 0 is flash, which loses every write, so the exception entry reads
  back garbage from its trap frame. Two boots that listed the stack's pages stopped this way, with 0x1E:
  `20261225-101412-dwL58o` (9 of 18 pages missing) and `20261225-101415-SrADVx` (2 of 18). `AkL36h` did
  not list its pages, so for this run the same cause is likely, not shown. `no-page-refused` refuses such
  a stack: thread creation returns an error. **Next:** watch for this stop in arm64 sweeps that contain
  `no-page-refused`. The other 21 arm64 sweeps with that kernel in December were
  clean. Same address, but it looks like a different bug: the 0x1E in
  [`known-bugs-closed.md`](known-bugs-closed.md), "First symbolicated kernel-side instance
  (2026-07-26)", where SP was 80 KB below StackLimit. The run is pinned; a copy with the matching
  kernel is in `~/vibeos-rust-staging/arm64-mmmdl-0a/`. **Owner:** smp-bringup. **Plan:** this entry.
  **Done when:** the cause is fixed, or explained by a fix that has landed.
- **usbstorm fails on amd64-bios with two CPUs (OPEN, seen 2026-12-25, rpi-bringup).** Eight threads read
  two USB disks at full load for 8 minutes. One run each at 757a9e94f35, on a busy host:
  - Nobody logged on (`20261225-120211-jyNDMq`): all eight readers are even up to t=247 s. The report
    headed t=288 s breaks off after reader 7, and nothing more comes from the payload. In it, readers 2, 4
    and 6 have hardly moved since 247 s, while 1 and 5 have about 93,600 reads and 3 and 7 about 185,000.
    csrss held the win32k user lock for 164 s, and the kernel reported a work queue deadlock.
  - Administrator logged on (`20261225-120211-gsUW5D`): disk 1 stops at 76,630 reads after about 2 minutes.
    Disk 0 reads on to the end without errors, but single reads take up to 128 s; on both disks one read
    took 32 s. Verdict: two starved reader threads. kbswitch and explorer held the user lock for 78 s and
    82 s. thread32.exe ran at the same time, and its rung 8 timed out in WaitForMultipleObjects; whether
    that belongs to this is open.
  **On 531 (d2c6f63f2e6), no other lane building:** both ways hang within the storm's first progress interval, and
  only `DPC routine > 1 sec` follows, which here means a second of DPC time has added up, not one routine (`20261225-192558-F7TAne` without, `20261225-193859-NCgdHV` with a logon). In both,
  CPU 0 loops at DISPATCH_LEVEL in usbport (`USBPORT_EndpointWorker`, `USBPORT_MapTransfer`,
  `USBPORT_FlushMapTransfers` on the stack) while CPU 1 is halted. Transfers do get through:
  in the first run's memory image the readers had switched more than 160,000 times, the last time just then.
  Neither the logon nor other lanes' load is needed for it.
  **Cause (smp-bringup, from the two memory images):** CPU 0 never leaves `KiRetireDpcList`. Each completed
  USB transfer starts the next queued read, the readers on CPU 1 refill the queue, and the kernel looks at
  expired timers only before it starts on the queue. The payload's main thread was still in a `Sleep(1000)`
  that had ended 740 s earlier, so no progress lines came. The thread CPU 0 had interrupted, and in the first run
  csrss, waited as long. The C has the same gap. Whether this also explains the long user lock
  times of the first pair isn't shown.
  A third run of that image, with USBPORT_EPSTATS and other lanes building, passed
  (`20261225-195403-Z5VhYe`), but its longest reads took 42 s and 26 s. So a pass alone doesn't prove a fix.
  **Before the fix, with the limits in usbstorm (835cfa45892):** red (`20261225-200858-plz6Vw`): longest
  `Sleep(1000)` 96.7 s, longest read 84.1 s on disk 1 and 301 s on disk 0. Disk 0
  delivered nothing from t=309 s on, as disk 1 did in `20261225-120211-gsUW5D`.
  **Two faults fixed on branch dpc-timers; usbstorm is still red with two CPUs:**
  - Timers: `KiRetireDpcList` looks at expired timers after every DPC. That alone doesn't end the starvation.
  - A disk that stops for good: usbport put a request on its endpoint's pending list with no lock held, but
    removes it under two; the C does the same. A removal on the other CPU in the middle of the insert left the
    list's tail on a transfer that was gone, and the next request was linked where nobody looks. Shown in the memory
    image of `20261225-220200-lHy61C` (disk 0 stopped at t=353 s). Insert and removal now take the same locks.
    `20261226-041332-Ex4gni`, an unplug test on a build without that fix, stopped on the same list fault.
  - `20261225-215930-N2Te0Z`, with the timer fix only, crashed in `USBPORT_DoneTransfer` on a transfer without an
    endpoint. Probably the same list fault, which also wrote into freed memory; not shown on its own.
  With both fixes (255177fe908), five runs with two CPUs had no crash and no stopped disk, one of them with special
  pool on usbport's allocations (all but two of 4104 bytes). Longest `Sleep(1000)` / longest read:
  `20261225-223658-8FxTft` 27.5 s / 127.8 s and `20261225-225611-c5LUv3` 1.0 s / 60.0 s without a logon;
  `20261225-224632-Dau56o` 11.4 s / 33.9 s, `20261225-230543-EOPxw3` 3.9 s / 18.7 s and, with special pool,
  `20261225-231855-qhp6Wv` 82.1 s / 100.8 s with one. So it is red both ways. **With one CPU it passes**
  (`20261225-232800-38yVSp`): 1.1 s / 0.3 s.
  **Why threads starve:** CPU 0 spends all its time in DPCs and interrupts, so threads queued there wait for another
  CPU to take them, and only an idle one does (`ki_idle_schedule`). The live CD's own 32-bit boot tests run during the
  storm: `Thread32.c` rung 8 starts four threads that wait for each other with `Sleep(0)`, and `Fault32.c` rung 3b runs
  two busy threads. They keep CPU 1 from ever going idle. Two runs with both CPUs' registers sampled about four times a
  second (`VIBEOS_QEMU_PC_SAMPLE=0.25`: `20261225-235410-gZHZ1c`, `20261226-000343-JzOgY0`) show it: in the windows
  with long reads CPU 1 is not halted in a single sample or hardly any, and is largely in `NtDelayExecution`,
  `NtYieldExecution` and 32-bit user code; hardly any sample waits for a spin lock. While CPU 1 is halted 60 to 70% of
  the time, no read takes long. In JzOgY0 thread32.exe hung in rung 8 until winlogon ended it after 90 s. Any program
  that keeps the other CPUs busy would do the same.
  Other tests that time out under load may have the same cause.
  **On arm64 the guest falls silent for minutes** (2026-12-26, `usbunplug`, two CPUs, TCG, busy host). Three boots each
  of batch 534 (af9754c36a9) and of usbstor-remove (a9f092a3138), in turn, counters read every 15 s:
  | Boot | Longest silences | Rounds complete, end |
  |---|---|---|
  | 534 `20261226-095239-g03trB` | 176, 157 s | 0; disk not back after 339 s |
  | 534 `20261226-103328-ux2sDK` | 913 s | 1; 0x1E in `ObfReferenceObject` from `IoQueueWorkItem`, the old unplug fault |
  | 534 `20261226-112527-gHEzxx` | 338, 149 s | 1; disk not gone after 194 s |
  | branch `20261226-100608-ECkTTo` | 469, 179 s | 1; time limit |
  | branch `20261226-105724-8uVbZ9` | 692, 338 s (until the end) | 3; time limit |
  | branch `20261226-114006-cREHu2` | 331, 295 s (until the end) | 2; time limit |

  In a silence CPU 0 still counts 99 to 100 ticks a second, so it takes its clock interrupts, and queues 3,600 to 4,900 DPCs
  a second, no more than otherwise. But it stays on the same thread, a timer request is pending in every sample, and
  a DPC is running in 72 to 96% of them; CPU 1 is mostly idle. arm64 runs these DPCs on the way out of the
  interrupt (`KiRetireDeviceDpcs`), which by design never looks at timers.
  **Cause and fix (branch arm64-dpc-timers, 076c5c437f2):** two loops kept CPU 0 in DPCs. The DISPATCH software
  interrupt looked at timers once and then ran DPCs until the queue was empty (shown in one memory image so far,
  a silence of `20261226-114006-cREHu2`). The interrupt exit did the same, and with the device's next interrupt
  already waiting, the thread was interrupted again before it got anywhere. The first loop now looks at timers before
  each DPC. The exit runs only what was queued on entry, and while a timer request waits one such batch per clock tick,
  leaving the rest to thread context. Without that last step silences of up to 178 s remained
  (`20261226-122257-YQHlKm`). Old kernel (a9f092a3138) and new in turn, two CPUs, TCG, busy host:
  | Boot | Longest silence | Rounds complete, end |
  |---|---|---|
  | old `20261226-123344-JF9wkx` | 230 s | 1; disk not gone after 296 s |
  | new `20261226-130258-9VTBb4` | 21 s | 8; pass |
  | old `20261226-130738-ZQpBGj` | 1174 s (until the end) | 1; time limit |
  | new `20261226-133447-O8haMF` | 30 s | 8; pass |
  | old `20261226-134215-f1BsM1` | 145 s | 5; disk not back after 195 s |
  | new `20261226-140711-4q31Zl` | 42 s | 8; pass |
  | old `20261226-141219-mZO9ca` | 126 s | 0; disk not back after 259 s |

  In the new boots no sample shows a waiting timer request. But in two of them one disk was only noticed as gone
  after 65 and 81 s: see the entry below.
  **usbstorm still fails on arm64 with it** (two CPUs, 5 s limit each):
  | Run | Longest `Sleep(1000)` | Longest read | Reads per second |
  |---|---|---|---|
  | old `20261226-150722-8Ft8m8` | 317 s | 22.1 s | 1,291 |
  | new `20261226-143853-AxnovS`, passes | 1.0 s | 1.1 s | 1,157 |
  | new `20261226-152942-13uvGD` | 1.6 s | 58.2 s | 1,020 |
  | new `20261226-154030-MELhRg` | 5.2 s | 70.4 s | 911 |

  In `MELhRg` the long reads are single threads: thread 8, later thread 2, both last seen on CPU 0, read nothing for
  a minute while the other three on the same disk went on at 14 ms a read. CPU 0 was in DPCs and interrupts all the
  time, CPU 1 idle for 38%. An idle CPU takes ready threads from the other's queue, so these were probably not in it.
  **Cause, shown for the new kernel** in the memory of a storm that hung the same way (`20261226-172146-Wcgulh`, two
  CPUs, iostorm, not usbstorm): the stuck reader is CPU 0's running thread. The DPC loop runs on top of it
  (`KiSwapThread`, `KiDispatchSoftwareIntArm64`, a USBPORT DPC), and its finished read waits as an APC that can't
  be delivered before the loop ends. Placing or moving ready threads doesn't help there; only an end to the DPC
  loop does. For the old kernel this isn't shown.
  An unplugged USB disk took 36.6 s to go away in `20261226-050041-n2tVZK` (round 4): the hub handled the port
  change only when `Fault32.c` rung 3b had ended.
  **Windows 11 on the same storm** (two CPUs, four threads spinning with `Sleep(0)`, WHPX, one run, busy host,
  `20261226-002228-Qnyseu`): longest `Sleep(1000)` 1.04 s, longest wait of a spinning thread 1.7 s. One CPU spent
  up to 67% of a 30 s interval in DPCs while they spun, and up to 98% later. But its longest read took 41 s. Whether the request or the reading thread waited is open, and so is
  whether 5 s is a fair limit for a read.
  **Old and new kernel on a quiet host** (2026-12-27, two CPUs, 480 s, in turn; old = master 7df5166886d, new =
  3689089aa35; "up to" means that the run's reports stopped there, so its values are lower bounds):
  | Run | Storm finished | Longest `Sleep(1000)` | Longest read | Reads per second |
  |---|---|---|---|---|
  | old `20261227-061537-r5IKSb` | no, no report at all | ? | ? | ? |
  | old `20261227-064739-bm7mPU` | no, up to 31 s | 31.5 s | 30.8 s | 1,591 |
  | old `20261227-070100-qJIPrc` | no, up to 405 s | 382 s | 18.2 s | 1,681 |
  | new `20261227-062901-5BU49O` | yes | 1.08 s | 7.9 s | 1,539 |
  | new `20261227-063821-uOsDWJ` | yes | 1.01 s | 15.5 s | 1,531 |
  | new `20261227-071423-Nwhkmi` | yes | 1.28 s | 62.8 s | 1,526 |

  So timers are served in time now, and reads are slower, against only two old values: 4 to 6% over the first 31 s
  (new 1,493 to 1,521 per second) and 9% over the first 405 s (new 1,526 to 1,538). Why isn't known.
  **A lead for amd64, not a number** (iostorm, two CPUs, WHPX, one run each on a busy host): with ours
  (`20261226-154018-hXlNHd`) a finished read waited up to 46 s for its thread and a spinning thread up to 34 s; on Windows 11
  (`20261226-155305-veijhp`) a spinning thread waited 1.2 s at most, though single requests took up to 41 s in the driver stack.
  **Four CPUs, amd64 (lint-rs, 2027-01-02, `20270102-024903-qibQU0`, `usbunplug`):** the same starvation holds up a
  thread that has already been chosen. CPU 0 spent 193 of 196 clock ticks in DPCs while a csrss thread stood there as
  `NextThread`. The idle CPUs don't take such a thread: `ki_idle_schedule` looks only at the others' ready queues.
  The user lock's owner was held up too: 356 of the 358 ticks of one 5.6 s hold were DPC time. In round 33 a reader
  hadn't noticed after 180 s that its disk was gone.
  With the thread per CPU (dpc-thread-2 @ d810fd987ad) two runs passed all 40 rounds (`20270102-030327-aGYK3q`,
  `20270102-030716-7WclhC`), no lock hold over 0.9 s; they read 821 and 741 times per second, against 1,187 without
  the thread and without the stalled round (not a speed test, host load not equal).
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** a thread per CPU takes over the DPCs that a drain leaves
  behind (in work), so that the thread underneath goes on. Find the cause of the slower reads with it, since it
  changes the same path: reads per second must be at least master's above. **Done when:** eight usbstorm runs on the final commit with two CPUs, with and without a
  logon, and one with four pass, with no `Sleep(1000)` and no read over 5 s. (One `usbunplug` boot passing on arm64
  was part of this; three have.)

- **Listing the font families holds up all drawing for up to 141 ms (found 2027-01-02, small).** `IntGetFontFamilyInfo` keeps the
  font lock for the whole list: 47 to 141 ms for csrss in `20270102-024903-qibQU0`, on a busy host. **Owner:** nobody.
  **Done when:** no hold of the font lock in such a boot is over 50 ms.

- **A program's window that doesn't answer can still hold up device events (found 2027-01-01).** umpnpmgr's event thread
  sends `WM_DEVICECHANGE` with the event's data to each window registered for it (`RegisterDeviceNotification`) and
  waits for the answer (`event.rs`), since the data must stay valid until then. The general notice to all windows no
  longer waits. From reading the code, no test yet. **Owner:** CRT. **Next:** measure how long Windows 11 waits for such a
  window. **Done when:** `usbunplug` passes with a registered window that answers nothing.

- **Kernel stacks are never swapped out, and the worker threads' switch for it looks inverted (found 2027-01-01).**
  `ExSwapinWorkerThreads` (`work.rs`) skips the workers with `ExWorkerCanWaitUser`, as the C does, although those wait in
  user mode and so are the ones whose stack could go. Nothing ever calls it with TRUE either, so swapping stays forbidden
  after a wake-up. No effect today. **Owner:** nobody. **Done when:** whoever builds stack swapping has settled both.

- **arm64: an unplugged USB disk is sometimes noticed only after more than a minute (OPEN, found 2026-12-26,
  smp-bringup).** 65 s and 81 s in `20261226-130258-9VTBb4` and `20261226-133447-O8haMF` (`usbunplug`, two CPUs); all
  eight rounds still passed. It may be the starvation in the usbstorm entry above. That is settled only when the
  delays are gone with its fix. **Done when:** the cause is known, and no disk takes over 30 s in eight boots.
- **A USB disk can't be ejected (OPEN, found 2026-12-26, smp-bringup).** usbstor's PDO refuses every
  `IRP_MN_QUERY_REMOVE_DEVICE` while the disk is claimed, and classpnp claims a disk from when it is added until it
  is removed; the C does the same. Lifting that alone is wrong: an eject then went through with a handle open, because
  a disk opened through its device interface has no volume mounted that could refuse
  (`20261226-065905-5OWPcx`, `20261226-070349-5WPPph`; in the first the disk did not come back when it was plugged in again).
  The same branch has to hold back `IRP_MN_REMOVE_DEVICE` after a surprise removal: Windows sends it only
  ["after this IRP succeeds and all open handles to the device are closed"](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/handling-an-irp-mn-surprise-removal-request),
  ours sends it at once (`IopRemoveDevice`, `pnpmgr-rust/src/devaction.rs`).
  **Owner:** smp-bringup. **Plan:** this entry, own branch. **Next:** the PnP manager counts the open handles
  of a device's stack and refuses the query while there are any; the file system writes everything out before it agrees to one;
  REMOVE_DEVICE waits for the last handle; then usbstor agrees. **Done when:** the `usbremove` payload's eject is refused with a handle open,
  accepted without one, and the disk comes back when it is plugged in again, eight boots in a row with two CPUs.
- **A changed disk medium is not tested (OPEN, 2026-12-26, smp-bringup).** classpnp's media check counted its running
  time in the wrong field (e5f17c0199b): one check that was still under way when the next was due ended the
  detection for that drive until reboot. Seen as an assert (`autorun.rs:933`) in `20261225-223658-8FxTft`,
  `20261225-230543-EOPxw3` and `20261226-061713-CLJl5X`, on USB disks. Only disks use this
  check; CD drives have their own in cdrom.sys (`cdrom-rust/src/autorun.rs`). **Next:** a payload that changes the medium of a
  removable USB disk (QEMU usb-storage, `removable=on`) three times, once while a check is slow; then the same with the CD
  drive, as a test of cdrom.sys. **Done when:** each change is noticed.
- **Generic access to other object types may differ from Windows (OPEN, 2026-12-25, rpi-bringup).** For tokens
  it did: Windows 11 26300 maps a token's read, write and execute to 0x2001A, 0x201E0 and 0x20005
  (`NtQueryObject`, all types), and `SepTokenMapping` has the same values since the `tokenrights` payload,
  which checks them. **Owner:** rpi-bringup. **Plan:** compare every object type's mapping with Windows
  and list the differences before any is changed. **Done when:** a test makes that comparison on amd64 and
  arm64, and every difference is fixed or explained.
- **"Open with": an ordinary user's "always use this program" isn't kept (OPEN, 2026-12-27, owner rpi-bringup).**
  `COpenWithList` (shell32) writes the choice below HKEY_CLASSES_ROOT, where an ordinary user may not write, and
  says nothing. Read in the code, not tested. **Next:** see where Windows 11 keeps the choice of a user, then keep
  it there and look there first. **Done when:** userlogon chooses a program for an extension as an ordinary user
  and a file of that kind opens with it.
- **Starting a service doesn't start the services it depends on (OPEN, 2026-12-27, no owner).** The service manager
  keeps `DependOnService`, but `StartService` starts only the service itself. In `20261227-143856-yDoIG5` usbunplug's
  service, which depends on PlugPlay, ran before it and couldn't register for device events (error 1066). The test waits
  for PlugPlay now. **Next:** see on Windows 11 which errors a dependency that is missing, disabled or fails gives, and
  what a dependency on a group does. **Done when:** usbunplug passes without its wait.
- **A notification stays registered after its service has ended (OPEN, 2026-12-27, no owner).** Plug and Play keeps
  the entry of a service that never unregistered, tries it for each later device event and is refused (error 6,
  `20261227-144231-BpljL4`). **Done when:** the entry goes with the process that made it.
- **AppContainer: Chrome's network service runs without its sandbox (OPEN, 2026-12-27, owner rpi-bringup).** AppContainer
  tokens aren't supported here, so Chrome starts that service unsandboxed (`20261227-092835-sh4FkJ`, sandbox error 44).
  The plan, with what Windows 11 does: [appcontainer-plan.md](../engineering/appcontainer-plan.md). **Done when:** that
  service runs in an AppContainer in five runs, with a page over the network in each.
- **A download stood still while an ordinary thread waited 4.9 s (OPEN, seen once, 2026-12-27, rpi-bringup).** In
  `20261227-073722-4j0Vhr` one of 12 downloads stopped, and a thread of ordinary priority once waited up to
  4,859 ms for a processor. user32_winetest ran beside it, as it did in two runs without such a wait. The cause
  isn't known. **Next:** repeat httpsget with and without the 32-bit suite beside it. **Done when:** the wait is
  explained, or ten such runs show none above 1 s.
- **Routes: what still differs from Windows 11 (OPEN, 2026-12-27, owner rpi-bringup).** Programs can list, add,
  change and delete routes, and the routes steer the traffic (payload `netroute`,
  `20261227-182350-Ll7NCs`; with two adapters `20261228-015729-pW95Lw`; errors as an administrator and as a user in `userlogon`,
  `20261227-174630-BIdVWY`). What is missing:
  - The table has no loopback and multicast routes, and an adapter's own network can't be deleted (1168).
  - An adapter's own metric is 1 or 2, and `route add` doesn't add it to the metric it is given.
  - With two adapters, only the primary one's routes steer connections: all sockets live there.
  - `route -p` stores a route that nothing reads at the next start.

  **Next:** `route -p` and the adapter's metric. **Done when:** `route print` with one adapter and with two shows what
  Windows 11 shows, and a persistent route is there after a restart.
- **UDP datagrams larger than a packet don't arrive (OPEN, 2026-12-31, owner: none).** On amd64, datagrams of 1500 and
  3000 bytes sent over loopback never arrived; those of 1000 bytes did (`recvsize`, 20261231-130648-KZHrEy). Windows 11
  delivers both. netstack's packets take 1500 bytes, headers included, and smoltcp is built without
  `proto-ipv4-fragmentation`. **Next:** switch it on with buffers for 64 KB and look at the memory it takes; `recvsize`
  notes whether its 3000-byte datagrams came.
- **A UDP socket keeps up to eight datagrams more than `SO_RCVBUF` says (OPEN, 2027-01-01, owner: none).** netstack's
  own socket holds eight besides afd's queue: 208 of 1000 bytes for 200000, 9 for 0 (`recvsize`,
  20270101-100350-r568m6). Windows 11 keeps one for 0. **Next:** afd takes datagrams as they come, and drops those
  that have no room. **Done when:** `recvsize` asks for exactly one again.
- **A datagram in several buffers uses only the first (OPEN, 2027-01-01, owner: none, from reading).** `WSASendTo` and
  `WSARecvFrom` take a list of buffers; afd's datagram paths (write.rs, read.rs) look at the first. **Next:** copy
  through all of them, as the stream paths do. **Done when:** a payload sends and receives with three buffers, as on
  Windows 11. Without any buffer, `WSARecvFrom` gives error 10022 here and the datagram stays; Windows 11 gives 10040 and
  drops it.
- **A socket inherited from another process isn't known to Winsock (OPEN, 2027-01-01, owner: none).** A child process that
  gets a socket as an inherited handle can't use it: getsockname fails (`sockclose`, 20270101-134349-jajF8j); one passed on with
  `WSADuplicateSocket` works. msafd only knows the sockets in its own list (`GetSocketStructure`). **Next:** for an
  unknown handle, ask afd for the context that the creator left there and build the record from it. **Done when:** sockclose
  has no OPEN line for inherited sockets.
- **Wine's ws2_32 `sock` test crashes partway (OPEN, 2027-01-01, owner: none).** After 471 failures it jumps to address 1
  (c0000005), right after it skips the write-watch part (sock.c:7210); the same with and without the change to
  closesocket (`ws2_32winetest`, 20270101-185426-V8hy8y, 20270101-190746-DJmaEu). **Next:** find which call it makes there, then
  sort the failures. **Done when:** the test runs to its end and has a baseline.
- **GetPerformanceInfo fails in 32-bit programs (OPEN, 2027-01-01, owner: none).** wow64 passes `NtQuerySystemInformation`
  class 21 (`SystemFileCacheInformation`) through with the 32-bit size, 36 bytes, and gets c0000004
  (20270101-145850-5zzwq9). **Next:** convert the structure in wow64, as for the other classes with pointer-sized
  fields. **Done when:** a 32-bit program gets the same numbers as a 64-bit one.
- **closesocket fails on a duplicated listening socket (OPEN, 2027-01-01, owner: none).** In the process that got it, after one
  accepted connection: error 10038 (20270101-135859-XFNgNA). **Next:** find which check in `WSPCloseSocket` says so. **Done when:** sockclose has no OPEN
  line for duplicated sockets.
- **Two sockets can be bound to the same port (OPEN, 2027-01-01, owner: none).** The second bind succeeds, for UDP and TCP (same
  run); Windows 11 gives error 10048 unless `SO_REUSEADDR` is set. **Next:** netstack refuses an address that another one has,
  by afd's share mode. **Done when:** sockclose has no OPEN line for the port.
- **A bind that fails halfway keeps its address open (OPEN, 2027-01-01, owner: none, from reading).** In afd's
  `AfdBindSocket`, the socket stays unbound when `ObOpenObjectByPointer` fails after `WarmSocketForBind`, but its address
  file stays open, and the next bind overwrites it. **Next:** close the address file there, also when `WarmSocketForBind`
  itself fails after opening it. **Done when:** a bind after such a failure works and leaves no handle behind.
- **closesocket on a non-blocking socket that lingers counts its users wrong (OPEN, 2027-01-01, owner: none, from
  reading).** `WSPCloseSocket` takes one off `RefCount` before it waits for unsent data, and returns `WSAEWOULDBLOCK` without
  putting it back, so the next closesocket skips the clean-up. **Done when:** a payload closes such a socket twice, as on
  Windows 11, and gets its handles and memory back.
- **netstack: requests should fail alone when nonpaged pool runs out (OPEN, 2026-12-28, owner rpi-bringup).**
  **Next:** each request reserves its memory first and answers with an error if that fails. **Done when:** a payload
  shows that, and that the network works again afterwards.
- **A fixed IP address has no effect (OPEN, 2026-12-27, owner rpi-bringup).** iphlpapi's `AddIPAddress` and `DeleteIPAddress`
  send `IOCTL_SET_IP_ADDRESS` and `IOCTL_DELETE_IP_ADDRESS`, and netstack handles neither, so an adapter only ever has
  the address of its own DHCP client. Read in the code, not measured. **Next:** after the DHCP part, in which netstack
  owns the address and the DHCP service becomes its front end. **Done when:** a fixed address set in the
  adapter's properties is in use at once and after a restart, no DHCP request goes out meanwhile, and switching back gets a lease.
- **TCP and IP options of a socket have no effect (OPEN, 2026-12-26, rpi-bringup).** `setsockopt` succeeds for TCP_NODELAY,
  SO_KEEPALIVE, IP_TTL, IP_DONTFRAGMENT and IP_HDRINCL, but `wshtcpip` only queues them, sends the queue at `bind()`
  and ignores the answer. netstack acknowledges them without applying them. A browser or another Winsock
  program gets no error; it only runs without the option. Sending them also needs write access to `\Device\Tcp`,
  which only an administrator has: the check belongs to the request (a socket's own option, or the machine's
  configuration), not to the device. Read in the code, not measured.
  What a program would notice, in this order: TCP_NODELAY (small packets wait) and SO_KEEPALIVE (a dead
  connection stays open), both of which smoltcp can do; then IP_TTL.
  **Done when:** an option set before or after `bind()` reaches the connection, for an ordinary user too.
- **runas.exe never gets its password (OPEN, 2026-12-26, rpi-bringup).** It stays at "Enter the password", both with
  the password sent by `WriteConsoleInputW` and typed with `keybd_event` (`20261226-124231-dljZua`). It isn't known
  yet whether the console, runas or the test is at fault. `CreateProcessWithLogonW` itself works for the same user.
  **Done when:** the `userlogon` payload counts the program that runas starts.
- **A token's origin (FIXED, 2026-12-25, rpi-bringup).** The query for a token's origin returned the token's own
  logon session. It now returns the session that asked for the logon, as on Windows 11; the Secondary Logon
  service asks on behalf of its caller. Found on the way: `CreateProcessWithLogonW` never returned the new
  process's handles and ids. The C has both.
  The `tokenrights` payload passes with and without a logon (`20261225-221228-iMU9Yx`), and on Windows 11 as
  an administrator (`20261225-151814-cHDXkL`). **Open:** run there as SYSTEM, a child process of an ordinary
  user can't start another one with `CreateProcessWithLogonW` (error 127). That isn't understood yet, so
  that part has only our result.
- **usbstorm still has to be compared with a user logged on (OPEN, 2026-12-25, rpi-bringup).** The other five of
  the six payloads left over from the logon default ran as Administrator: fatprobe, waveprobe and fgswitch
  pass both ways, chrome's differences are the two chrome entries below, and hostapps ended all 43
  steps with exit code 0 (`20261225-150611-2jIgZf`; its FAIL was the harness, which took six silent CMake
  steps for ones that never ran, fixed with `silent_steps`). usbstorm fails with and without a logon,
  on a busy host (`20261225-120211-gsUW5D`, `20261225-120211-jyNDMq`) and with no other lane building
  (`20261225-193859-NCgdHV`, `20261225-192558-F7TAne`), so the logon is not the cause. smp-bringup found two
  faults, one in the kernel's timers and one in usbport, and lands the fixes. **Owner:** smp-bringup. **Plan:** this
  entry. **Next:** land them. **Done when:** usbstorm passes on them with and without a logon.
- **Modrun cases that fail on master with no entry of their own (OPEN, found 2026-12-24,
  rpi-bringup).** Seen while the live CD's logon default was compared, so none depends on it: they fail
  the same with and without a logon. Runs: amd64 `20261224-052241-syV0hg` and `20261224-054152-mnWTxr`,
  arm64 `20261224-085320-fCmfkE` and `20261224-090712-mDIdS8`. No cause has been looked for,
  except where it says so.
  *Both arches, Rust against the C:*
  - `advapi32_vista.reg`: RegLoadMUIString gives 13 where the C returns the text (plain and expanded
    strings), and 2 where it loads a resource string or reports 1010.
  - `itss.probe`: the display name of `::/no-such.html` differs. Both are wrong: the C cuts it to
    `::/no-`, the Rust has other text after that.
  - `setupapi.logic`: the version queries return 120 (not implemented) in the C and the values in the
    Rust. The Rust looks right, so the case needs an expectation instead of the comparison.
  - `shell32.classic` (no C to compare): the expected `csidl programs` line never comes.
  *arm64 only:*
  - `delprofile.all` and `longpath.all` (no C to compare): the probes can't create their folders on `C:`
    (error 3, path not found), so nothing is really tested. On amd64 the same folders are there. First
    check whether the arm64 run gets a formatted `C:` at all.
  - `setuplib.probe`: "system set" where the C says "system none".
  - `wintrust.probe`: a link with an unknown tag decodes; in the C it fails with 234.
  `mediabtns.*` and `d3d9.device-invalid` pass on both arches now: see known-bugs-closed.md.
  **Owner:** none. **Plan:** this entry.
  **Done when:** each case passes or has an entry with its cause.
- **Volume Control: the line for played sound has no name (OPEN, 2026-12-26, upstream-sync).** Seen on a live
  desktop with an AC97: Volume Control, CD Audio, Line In and Microphone have their names, the fifth column
  has an empty title. Its pin (`PIN_WAVEOUT_SOURCE` in vendor/ac97/mintopo.cpp) has the category
  KSCATEGORY_AUDIO and no name of its own, and ks.inf registers no name for that category; "Wave" is there
  for the legacy audio connector only. mmixer already treats the two alike when it picks the line's type.
  **Owner:** upstream-sync. **Plan:** this entry. **Next:** see which name Windows 11 gives such a line.
  **Done when:** each line shows its name.
- **`reg query` prints one garbage subkey after a key's values (OPEN, seen 2026-12-25, upstream-sync).**
  For `HKLM\...\ShellServiceObjectDelayLoad`, which has a value and no subkeys, a last line
  `(null)\` with a stray character follows. Not looked into; reg.exe or the enumeration of subkeys.
  **Owner:** none. **Plan:** this entry. **Done when:** the output ends with the value.
- **nslookup.localhost passes in some boots and fails in others (OPEN, seen 2026-12-24, rpi-bringup).**
  It changed between runs of the same code with and without a logon. Not looked into further; a program
  that reads on when a reply has no answers is the first thing to check. **Owner:** none.
  **Plan:** this entry.
- **modrun certutil.hashfile fails in both variants: hash extraction returns 234 (OPEN, found
  2026-12-08 by winedlls3; owner: unassigned, certutil's lane).** The case expects "no
  context" because, per `suites/certutil.yaml`, the live CD registers no CSP, so
  CryptAcquireContext fails first. On amd64 (`20261208-113250-T04luj`) the C and the Rust
  both print "CertUtil: -hashfile command failed to extract hash: 234" (ERROR_MORE_DATA)
  instead, identically, so it is not a translation diff. Either a CSP is now available and the
  hash path runs into a short buffer, or the suite's premise is stale. Owed: find which, then
  fix the buffer handling or update the case's expectation.
  **Owner:** none. **Plan:** this entry. **Next:** find out whether the live CD now registers a CSP. **Done when:** the hashfile case passes in both variants with a correct expectation.
- **CreateFileMappingW of a freshly written file fails 87 on amd64 and i386 (OPEN, found
  2026-12-08 by winedlls3; owner: conformance).** The modrun dbghelp probe writes
  a minidump with MiniDumpWriteDump (returns TRUE), then maps the same handle (opened
  GENERIC_READ|GENERIC_WRITE, CREATE_ALWAYS) with `CreateFileMappingW(file, NULL,
  PAGE_READONLY, 0, 0, NULL)`. On amd64 that call fails with ERROR_INVALID_PARAMETER (87)
  under the C and the Rust dbghelp alike (run `20261208-113250-T04luj`, "minidump map failed
  87 (mapping failed)"). i386 crashed at the same point before the probe checked the result
  (`20261208-012031-954L2R`). arm64 maps it and reads every stream back
  (`20261208-003306-NBzOCd`). Since f4fec0e24a6 the probe reports the failure and skips the
  read-back, so the minidump stream checks are ungraded on amd64/i386 until this is fixed.
  Owed: reproduce with a write-then-map test, then find which parameter NtCreateSection
  rejects (the file size after the write is the first suspect, since max size 0 means
  "the file's size").
  **Owner:** conformance. **Plan:** this entry. **Next:** write a small write-then-map test and find which parameter NtCreateSection rejects. **Done when:** the dbghelp probe maps its minidump on amd64 and i386.
- **Desktop and applet cosmetics seen in the README screenshots (OPEN, found 2026-12-08 by
  rpi-bringup).** Seen in one Pi 5 HDMI capture and in both x86 appstorm runs, each of which
  screenshots its 52 apps (`20261208-231616-7pyzGf-smoke-i386`, `20261208-231956-tDUSJ8-smoke-amd64`):
  - **Not a bug: the Pi 5 "clipped" icon labels.** In that capture Notepad's window starts at
    x=45 and covers the right half of each label; at 1280x800 amd64 they render whole.
  - **FIXED 2026-12-12: My Computer drew as a blank page on every arch.** vibeos's winlogon
    starts the shell alongside the live CD's syssetup, so the desktop resolved My Computer before
    RegistrationPhase2 wrote shell32's `CLSID\{20D04FE0-…}\DefaultIcon`, cached the blank-page
    fallback and kept it. shellprobe (`tools/payloads/shellprobe`) showed both lookups (HKCU
    override, HKCR) failing 41 s after logon and resolving to `SHELL32.dll,-16` after
    registration. syssetup now sends `SHChangeNotify(SHCNE_ASSOCCHANGED)` when it finishes with a
    shell already up, and the desktop redraws with the computer icon
    (`20261212-132540-Eqv0GW-smoke-amd64`).
  - **i386-kernel-only, dropped: timedate.cpl's analog clock draws as a few horizontal lines.**
    The same 32-bit applet under amd64 WoW64 draws the full face (shellprobe's 32-bit copy,
    `20261212-205717-mRFcH3-smoke-amd64`), so it belongs to the retiring kernel, not to 32-bit
    user mode.
  - **FIXED 2026-12-12: dxdiag's System page was blank on i386 and 32-bit dxdiag died under
    WoW64.** One bug: udmihelp-rust called `GetSystemFirmwareTable` (WINAPI) through an
    `extern "C"` pointer, so on i386 every SMBIOS read left ESP 16 bytes off. The i386 kernel
    lost the data (blank manufacturer/model/BIOS); WoW64 returned to `eip=0`. Now
    `extern "system"`, and both fill the page (`20261212-225918-wEKjIR-smoke-i386`,
    `20261212-233321-AKxfhP-smoke-amd64`). The new lint `scan_procaddr_cconv` found and fixed
    seven more of these: cmd's `dir`/`mklink`, comctl32's Animate control, msi, dxgi and
    iphlpapi (field manual, "A `GetProcAddress` result typed `extern "C"`"), and odbccp32 once
    master's copy arrived.
  - **FIXED 2026-12-13: 32-bit dxdiag under WoW64 had no memory or page file.** WoW64 passed
    `ProcessQuotaLimits` and `ProcessVmCounters` straight through at the guest's 32-bit length,
    which the kernel rejects, so `GlobalMemoryStatusEx` failed in every 32-bit process. wow64
    now narrows both records; 32-bit dxdiag reads "505MB RAM", "80 MB used, 372 MB available"
    (`20261213-042315-0wCmKC-smoke-amd64`).
  - **FIXED 2026-12-12: amd64 dxdiag's page file read "21 MB used, 17592186044362 MB
    available".** The C computes "available" as `ullTotalPageFile - ullTotalPhys`, which wraps
    when there is no page file (the commit limit sits just under RAM). It now reports the commit
    charge as Windows' dxdiag does (`ullAvailPageFile`).
  - **FIXED 2026-12-12: My Computer drew C: and X: as the red-X "not connected" drive (every
    arch, not just x86).** shell32-rust's `CDrivesFolder.rs` `GetDriveNumber` cast the pidl
    itself to `PIDLDATA` instead of `pidl->mkid.abID`, so it read the drive letter from inside
    the SHITEMID's `cb`, and every drive typed `DRIVE_UNKNOWN` (shell32 icon 54). Its
    `GetDrivePath` also built `"C\x02"` for `"C:\"`. After the fix C: draws as a hard drive
    (`20261212-213727-zHOsmq-smoke-amd64`).
  - **Branding: X: now shows the live CD's own `autorun.inf` icon** (`boot/bootdata/icon.ico`),
    which is the ReactOS logo. Right behavior, wrong art; it wants a VibeOS icon (there is no
    VibeOS .ico in the tree yet).
  - **Branding: the live CD's "Please wait… Installing devices" dialog shows the ReactOS banner**
    (seen in the 2026-12-12 amd64 captures while syssetup installs devices after logon).
  - **FIXED 2026-12-12: dxdiag named the machine "COMPUTERNAME".** That was the live CD's
    registry value itself (`hivesys.inf`, a placeholder setup replaces and the live CD never runs);
    it is now "VIBEOS".
  - **Not a bug: the taskbar clock shows UTC on every arch.** The live CD's zone is Greenwich
    Standard Time, bias 0 (`boot/bootdata/hivesys.inf`); arm64 reads its RTC as UTC
    (`ExpRealTimeIsUniversal`), and QEMU's x86 CMOS holds UTC. So 21:38 EST shows as 2:38 AM.
    Picking a zone at setup, or letting the Date/Time panel stick, is what would fix it.
  **Owner:** none. **Plan:** this entry. **Next:** make a VibeOS `.ico` for `boot/bootdata/icon.ico` and a banner for the install dialog. **Done when:** the live CD's X: icon and "Installing devices" dialog show VibeOS art.
- **Every process that ends keeps a few pages** (found 2026-12-23 by CRT with the `nothread`
  payload, and by research before that). 2 pages per process on amd64: 400 per 200
  processes. Ordinary processes lose the same: 376 to 400
  per 200, 32-bit and 64-bit (`threadend`, `20261223-172534-e9VTVP`). Cause of those 2, from
  reading: on amd64 and arm64 `MiArchCreateProcessAddressSpace` takes a page directory and a page
  table for hyperspace that `MmDeleteProcessAddressSpace` never gives back; the C does the same.
  Winlogon's applets add to the loss while they start: with `quiet: true` it is exactly 400 per 200
  in batch after batch (`20261223-195919-M51dwc`).
  **For the fix:** `MmInitializeProcessAddressSpace` initialises table, directory and PDPT in that
  order, and `MiInitializePfn` sets the share count to 1, which overwrites the reference the child
  just added. The counts are then table 2, directory 1, PDPT 1, so releasing child and parent all
  the way up would take the PDPT below zero. **Before freeing them:** show that no CPU
  still has the address space loaded or in its TLB; run with special pool and several CPUs. Then
  `KNOWN_LEAK` in `nothread.c` becomes 0, and the payload passes on amd64 and arm64. **Owner:**
  smp-bringup.
- **Session creation should return an error when no page is free** (2026-12-24). Creating stacks,
  processes and page tables does; `ARM3/session.rs` still takes its pages in five places without
  checking the result. **Plan:** check that enough pages are free under the PFN lock before the
  first is taken, or give back what was taken. **Done when:** kmtest `MmMdl`, or one like it,
  creates a session with no page free, gets an error, and the page count recovers.
  **Owner:** conformance.
- **An installed amd64 system runs 32-bit programs (DONE 2026-12-28, CRT).** `reactos.cab` carries the
  live CD's 710 x86 images and the other files of `SysWOW64` and the x86 `winsxs`; the probe guests of the live CD
  stay out. `install-smoke` starts the 32-bit Command Prompt on the installed desktop, checks its
  program-folder variables, and that every image in `SysWOW64` is x86. The cabinet's files are
  stripped of debug data, so the install CD shrank from 604 to 579 MB and an installation from 871
  to 650 MB. The build fails when an install CD exceeds 700 MB (737,280,000 bytes).
- **Network boot of FreeLdr on a BIOS is untested (OPEN, noted 2026-12-28 by CRT).** The BIOS loader
  has the code (`freeldr-rust`'s `pxe.rs`); on UEFI it is an inert stub. No test starts it, and the
  size check of `freeldr.sys` covers only loading from a disk or a CD. **Owner:** none. **Plan:** this
  entry. **Next:** start the loader over PXE in QEMU (its built-in TFTP server) and see whether the
  menu comes. **Done when:** a lane does that, or the code is removed.
- **A 32-bit program that opens a registry key missing from `Wow6432Node` gets the 64-bit key
  (OPEN, kept on purpose for now).** Windows reports the key as missing. The fallback
  (`config-rust/src/cmwow64.rs`) is there because `Wow6432Node` starts empty. Wrong answers are
  possible for an installer that looks for an earlier 32-bit copy of its program or runtime and
  finds the 64-bit one, for a program that takes a file path from there and loads that DLL (error
  193), and for uninstallers listing entries. A program that opens such a key to write changes the
  64-bit one. **Owner:** CRT. **Plan:** this entry. **Next:** compare
  what the 32-bit and the 64-bit DLLs register, and fill `Wow6432Node` in setup from that.
  **Done when:** the fallback is gone and `reg32` checks that a missing key is missing.
- **A bad address from a 32-bit program can fault inside the WoW64 layer (OPEN, found 2026-12-25 by
  CRT).** Many thunks in `wow64-rust` read the guest's structures directly, for example
  `Wow64pMarshalOa` (object attributes and the name's header). Windows returns
  `STATUS_ACCESS_VIOLATION` to the program. The frame's arguments (`capture_args`), renames, hard
  links and redirected names are read under a handler already. **Owner:** CRT. **Plan:** this entry.
  **Next:** let `Wow64pMarshalOa` report an unreadable structure, then the other shared marshalling
  helpers. **Done when:** a payload passes unreadable structures to the file, registry and object
  calls and gets the same status codes as on Windows 11.
- **`LoadLibrary` refuses a .NET DLL without native code that is marked for another machine (OPEN,
  from reading the code, 2026-12-25).** Windows loads an IL-only DLL marked 32-bit into a 64-bit
  process; `LdrpMapDll` looks only at the machine and returns error 193. **Owner:** CRT. **Plan:**
  this entry. **Next:** measure on Windows 11 which header flags decide. **Done when:** a payload
  loads such a DLL with the same result as Windows.
- **DirectMusic port methods are ungraded: dmsynth is not built (OWED, found 2026-12-06 by
  research).** `dll/directx/wine/CMakeLists.txt` comments out `dmsynth` (it needs
  fluidsynth), so `synth_port_create`'s `CoCreateInstance(CLSID_DirectMusicSynth)` fails
  and `IDirectMusic8::CreatePort` on the default (synth) port returns E_NOINTERFACE under
  both the C and the Rust (modrun `dmusic`, all three arches). Unreachable in the guest:
  every method of the synth port's four interfaces in port.c -- IDirectMusicPort
  (`synth_port_*`: PlayBuffer, SetReadNotificationHandle, Read, DownloadInstrument,
  UnloadInstrument, GetLatencyClock, GetRunningStats, Compact, GetCaps, DeviceIoControl,
  Set/GetNumChannelGroups, Activate, Set/GetChannelPriority, SetDirectSound, GetFormat),
  IDirectMusicPortDownload (`synth_port_download_*`: GetBuffer, AllocateBuffer, GetDLId,
  GetAppend, Download, Unload), IDirectMusicThru (`synth_port_thru_ThruChannel`) and
  IKsControl (`IKsControlImpl_*`). That includes the E_INVALIDARG range check on
  GetChannelPriority (merge-integrator, d1056050263), which `probes/dmusic.c` already
  exercises and will pin once a port opens. The MIDI ports (`midi_port_vtbl`,
  `midi_thru_vtbl`) need no synth and ARE graded (the probe's `midi_ports`), so the ungraded
  surface is the synth port alone. Owed: a dmsynth build, which needs a vendor.yaml decision
  on fluidsynth first; then the probe's port block goes live unchanged.
  **Owner:** none. **Plan:** this entry. **Next:** get the `vendor.yaml` decision on fluidsynth. **Done when:** dmsynth builds and `probes/dmusic.c`'s port block is graded on all three arches.
- **quartz vmr7 winetest faults in test_video_window_caption (OPEN, intermittent, found
  2026-12-05 by upstream-sync).** `quartz_winetest vmr7` sometimes exits 0xC0000005 in the
  test exe, reading up to a page boundary, right after vmr7.c:2478. The next code is
  test_video_window_caption, whose `wine_dbgstr_w(caption)` / `wine_dbgstr_w(text)` are the
  only string walks there. Seen with C quartz (fault 0x15E000) and with Rust quartz and
  strmbase (0x165000, amd64 `20261206-013625-9huWJP`); other runs complete with 1,757 tests
  and 116 failures. The Rust get_Caption matches the C and always returns a SysAllocString'd,
  terminated BSTR, so suspect the test's own `text[50]` from GetWindowTextW, or a
  GetWindowTextLengthW/WM_GETTEXT race on the renderer's window. Owed: symbolize
  0x140123ec0 against that run's quartz_winetest.exe.
  **Owner:** none. **Plan:** this entry. **Next:** symbolize 0x140123ec0 against that run's `quartz_winetest.exe`. **Done when:** the faulting read is named and fixed, and repeated vmr7 runs complete.
- **ramdisk: removing the bus device with a disk present hangs (OPEN, latent, inherited from
  the C; found 2026-12-05 by `scan_loop_invariant_cond`; owner: whoever takes ramdisk).**
  RamdiskRemoveBusDevice (ramdisk.c:1577, and the Rust beside it) loops
  `while (NextEntry != ListHead)` without advancing NextEntry. It relies on
  RamdiskDeleteDiskDevice to unlink the drive and release DiskListLock, but that is an
  `UNIMPLEMENTED_DBGBREAK` stub in both: it debug-breaks, then the loop re-acquires a fast
  mutex it already holds. Owed: a real RamdiskDeleteDiskDevice, after which the loop
  re-reads `ListHead->Flink`. The rule's baseline line is the only other record.
  **Owner:** none. **Plan:** this entry. **Next:** write a real `RamdiskDeleteDiskDevice` in ramdisk-rust. **Done when:** the bus device is removed cleanly with a disk present and the rule's baseline line is gone.
- **Mandatory integrity: processes and threads carry no label of their own (OWED, graviton
  lane, 2026-12-05).** Since e2970400dee the access check enforces an object's label
  (`se-rust/src/integrity.rs`), but Windows labels a process or thread object with its token's
  level plus NO_WRITE_UP|NO_READ_UP, and ours carry none, so they read as an unlabelled object:
  Medium, NO_WRITE_UP. What already holds: a Low process cannot open a Medium process for
  VM_WRITE / CREATE_THREAD / SET_CONTEXT. The gaps: (1) no NO_READ_UP, so a Low process can open
  a Medium process for VM_READ and read its memory; (2) levels above Medium are invisible, so a
  High or System process reads as Medium and a Medium caller is granted write to it. Fix: stamp
  the token's label (with NO_READ_UP) into the SACL of a new process/thread object at create.
  **Owner:** graviton. **Plan:** this entry. **Next:** label new process and thread objects at create, as `SepLabelTokenDescriptor` does for tokens. **Done when:** `ilprobe` shows a process and a thread carrying their token's level with both policies.
- **`WM_PRINT` with PRF_NONCLIENT|PRF_CHILDREN draws only a blank client background (OPEN,
  found 2026-12-05 by research).** Printing that dialog into a bitmap gave a grey client
  area: no caption, no frame and no controls (arm64 `20261205-003124-x0tc6p`, top-left of
  the shot). Pictures taken on time show the same: an empty grey area with black strips
  along its right and bottom edges (amd64 `20261226-052932-A3mdQO`, and from a committed tree amd64
  `20261226-064858-QV1SXg` and arm64 `20261226-063948-vBuLdI`). win32k-rust `defwnd.rs`
  still only prints a FIXME for PRF_CHILDREN and PRF_NONCLIENT. Owed: `DefWindowProc`/`DefDlgProc`
  WM_PRINT, and the PRF_CHILDREN walk.
  **Owner:** rpi-bringup, after the token work. **Plan:** this entry. **Next:** make the probe check the printed bitmap's pixels itself, on Windows 11 first, then handle PRF_NONCLIENT and PRF_CHILDREN in `defwnd.rs`. **Done when:** the probe's pixel check finds the dialog's caption, frame and controls in the printed bitmap, as it does on Windows 11.
- **widl outputs did not depend on the headers their IDL includes (PARTLY FIXED 2026-12-05,
  research).** Editing windns.h never regenerated dnsrslvr's RPC stubs on a warm build, so
  names crossed the wire under the old layout (gates build warm too). widl and wpp now take
  `--depfile` (`__REACTOS__`), and `add_rpc_files`, `add_rpc_file` and `add_rpcproxy_files`
  hand it to Ninja, and so do `add_idl_headers` and `add_typelib` since `c980809317f`
  (2026-12-19). Owed: the same for
  `generate_idl_iids` and `add_idl_reg_objects`. Their stale outputs show up as compile
  errors or a stale typelib rather than silent wire corruption. Converting them changes
  every widl command line, so every lane pays one regeneration, which is why it waited.
  **Owner:** none. **Plan:** this entry. **Next:** give `generate_idl_iids` and `add_idl_reg_objects` the same `_widl_depfile` call. **Done when:** editing an included header regenerates both outputs on a warm build.
- **Cancel routines of ten drivers: each request is cancelled or completed exactly once
  (OPEN, found 2026-12-26 by analyst, by reading).** The cancel routines and their start and
  completion paths in storport, serial, afd, ks, portcls, ndisuio, mountmgr, beep, wmi and
  usbhub3 were read. The owners have the list of what to fix. Done: wmi, ks and portcls (kernel
  test KsCancelQueue, and waveprobe stops streams with buffers waiting) and mountmgr.
  **Owner:** research for afd, on its own branch; smp-bringup, with the eject branch, for
  usbhub3 and beep; serial and ndisuio unassigned. **Plan:** this
  entry. **Next:** each owner re-reads their part of the list before fixing. **Done when:**
  each fix lands with a test that fails without it where QEMU can open the device (AFD, beep,
  sound): many requests cancelled at random moments on 2 processors, counting completions,
  as smp-bringup's IoUsbStorCancel kernel test does.
- **AFD close vs a completion routine already blocked on the FCB mutex (FIXED in the Rust
  2026-12-10, smp-bringup; never reproduced, so the fix is by construction, not by A/B).**
  `AfdCloseSocket` now drains before it frees (`afd_close_drain`, afd-rust main.rs). It
  re-takes the FCB mutex every 10 ms and re-cancels any non-null `InFlightRequest`, until
  all five slots are null under the mutex. Every completion routine clears its slot only
  after taking the mutex, so that state means none still holds the FCB. A transport that
  never completes a cancelled IRP now hangs close, loudly every 5 s, instead of a silent
  use-after-free. Still owed: the probe below, to show the race was real. Original finding
  (found 2026-12-05 by the msvcrt-homebrew lane, reading 783f8a266b6). The race:
  1. A TDI IRP is in flight (say the datagram receive); netstack's worker claims it to
     complete it, so netstack's cancel_routine (tditrans.rs:228) can no longer complete it.
  2. The closer, in AfdCloseSocket (afd-rust main.rs ~568-617), takes the FCB mutex and
     IoCancelIrp's each InFlightRequest; this one is not completed synchronously.
  3. The worker's completion (TdiAsyncComplete → e.g. PacketSocketRecvComplete) calls
     SocketAcquireStateLock and BLOCKS on the mutex the closer holds.
  4. The closer unlocks and frees FCB state with no wait for in-flight completions:
     Context, Recv.Window, Send.Window, AddressFrom, ConnectCallInfo (~main.rs:617-640),
     then the FCB.
  5. The worker's routine gets the mutex and runs on freed FCB memory.
  The IRP itself is safe (TdiAsyncComplete frees it only after the routine returns).
  Upstream afd/main.c has the same shape. Fix direction: a
  per-FCB in-flight count that close waits to drain, or a reference on the FCB per posted
  IRP. Probe: close a socket during a burst of inbound datagrams, with special pool on the
  AFD tags.
  **Owner:** none. **Plan:** this entry. **Next:** write the probe described above; only that is owed. **Done when:** the probe runs clean with the fix and shows whether the race was real.
- **amd64 `--payload chrome`: BUGCHECK 0x19 BAD_POOL_HEADER, P1=5, an `RMAP` (`pMrM`, Mm's
  reverse map) block overrunning the next header (OPEN, seen once 2026-12-05, graviton-spike;
  owner: Mm).** `*** BUGCHECK: 0x19 (5, ..d50, 0xeb, ..d20)`: the 0x30-byte RMAP block at
  `..d20` is followed by a header reading `prev=18 bs=7c type=75 tag=fffff880`, i.e. a kernel
  pointer written over it. Stack scan (noisy) names `MiDeletePte`, `MmMakeSegmentResident` and
  `MiRosStandbyDrainRepurposed`. Tree: master 327c98ac33d plus a user-mode probe (`handsnap`).
  NOT the batch-211 Chrome 0x19 (a `Toke` overrun). Run `20261205-081606-1NnkyB-smoke-amd64`
  (`payload/amd64-uefi_serial.log:180680`). One `SPECIALPOOL=pMrM` boot of the same payload,
  routing verified, did not recur (`20261205-095657-YU6kXG`); re-arm it whenever Chrome boots.
  **Owner:** none (the entry says only "Mm"). **Plan:** this entry. **Next:** re-arm `SPECIALPOOL=pMrM` on the next Chrome boots. **Done when:** the writer is caught and fixed.
- **amd64 `--payload chrome`: sandboxed Chrome children die at start-up in ntdll (OPEN, filed 2026-12-25 by
  rpi-bringup).** In the sandboxed step some child processes end with an execute fault at ntdll+0x4950,
  the start of `LdrOpenImageFileOptionsKey`, called from `LdrpInitializeExecutionOptions`; csrss ends each
  with 0x80. The step still exits 0 and renders its page, so only the `[KI-EXC] chrome.exe` lines show it:
  4 and 2 as Administrator (`20261225-144518-Ya1XWe`, `20261225-155955-W9X4Mb`), 7 without a logon (`20261225-154604-tppcAf`),
  and 3 in conformance's `20261226-075542-krKzoB`. The bytes at the
  address are the right code. **Cause:** the page protection
  after a stub is patched, fixed 2026-12-27 (6e69026ce32). One run with the fix, as Administrator, has no such line and
  exit 0 in the sandboxed step (`20261227-092835-sh4FkJ`). **Owner:** rpi-bringup. **Plan:**
  [`chrome-sandbox-quest.md`](../engineering/active-lanes/chrome-sandbox-quest.md). **Next:** five runs, one with a page over the network.
  **Done when:** a sandboxed run has no such line.
- **amd64 `--payload chrome`: one crash on `https://example.com/` (OPEN, seen once, filed 2026-12-25 by
  rpi-bringup).** Exit 0xC0000005 after 3.4 s, no sandbox, as Administrator (`20261225-144518-Ya1XWe`). The same
  step then passed once without a logon (`20261225-154604-tppcAf`) and once as Administrator
  (`20261225-155955-W9X4Mb`), so nothing ties it to the logon. No address: the payload did not print that step's
  dump. It does now, and a crashed step fails the run (`crashes_fail`). **Owner:** rpi-bringup. **Plan:** this
  entry. **Next:** read the dump when it happens again. **Done when:** the cause is fixed.
- **amd64 `--payload chrome`: Chrome runs time out, its crashpad handler stuck in `NtClose`
  (OPEN, graviton-spike, 2026-12-04/05).** A dump-without-crashing suspends the browser while
  crashpad writes it; the dump never finishes (0-byte .dmp), so the browser's children give up
  after 120 s ("Terminating current process after 120 seconds with no connection") and the
  sweep kills the run at 420 s. 1-3 of the 5 Chrome runs per boot since 2026-12-04 (before and
  after the `SystemExtendedHandleInformation` fix that lets crashpad snapshot handles).
  `handsnap` (crashpad's duplicate/query/close of every handle in the system) does NOT block on
  an idle system, so it needs Chrome's state. Until 2026-12-05 the payload graded these runs as
  a pass; a sweep timeout now fails every sweep payload but `apitest` (`allow_timeouts`).
  The trigger is the version: kernel32.dll's FILEVERSION said 42.x, Chrome judged the OS
  "Unsupported version" and asked for the dump. kernel32 now reports 10.0.22631 (version-lint,
  batch 284; `scan_nt_version_sync` keeps it equal to the kernel's), and with it unsupported=0 and
  the dumps stop. The NtClose hang itself is still unexplained.

  **2026-12-08: the dump COMPLETES, then crashpad kills its target with `0x80000003`.**
  FIXED 2026-12-09 (rpi-bringup, crashpad-nopool 7534da34b18). The crashed process is Chrome's
  first crashpad handler, killed by its `--monitor-self` watcher, after a CHECK (int3) at
  `chrome_elf.dll+0x11d0c1`: PartitionAlloc's free path refusing a pointer that is in no
  pool. Rate before: 20 of 43 boots, master included; a bisect of 291's merges showed master
  had only been lucky.
  - The freed pointer is `rdi`, `0x1_4031_af40` in chrome.exe's `.rdata`. `rbx` only lands in a
    pool because PA derives metadata from that bogus pointer; this entry used to suspect rbx.
  - The frame is chrome_elf's UCRT `destroy_ptd`. It frees `ptd->_pxcptacttab` when that isn't
    its own table, and here it held chrome.exe's.
  - Cause: ntdll `LdrShutdownThread` read `PEB.FlsCallback` as single pointers. The array holds
    `{Callback, Unknown}` pairs, so slot 2 (chrome.exe's UCRT) got slot 1's callback
    (chrome_elf's). kernel32's `BaseRundownFls` had already been fixed.
  - After the fix: 0 of 8 boots, 32/32 Chrome exits, no dumps (`20261209-004326-oSsaj4`). The
    payload's dumpinfo now prints the memory-info regions of every GPR, which is what settled it.
  **Owner:** graviton-spike. **Plan:** this entry. **Next:** find what `NtClose` waits on; the crash below it is fixed, the hang is not explained. **Done when:** the wait is named and fixed, or a forced dump completes repeatedly without it.
- **gdi32 winetest `font`, VDMX table not honoured (OPEN, unowned; 2026-12-05).** With
  wine_vdmx now loading cleanly, `font.c:1934-1937` still fail ~20 times per run
  (`wine_vdmx(15): tm.tmHeight 15 != 13`, ascent/descent/internal leading): heights for
  positive `lfHeight` are computed from the OS/2 metrics, never from the font's VDMX table.
  Pre-existing on 2.10.4 and 2.14.3 alike, so it is ours (win32k-rust `freetype.rs`,
  `IntRequestFontSize`), not FreeType's.
  **Owner:** none. **Plan:** this entry. **Next:** make `IntRequestFontSize` in win32k-rust `freetype.rs` consult the font's VDMX table. **Done when:** font.c:1934-1937 pass.
- **arm64 CRT: the apitests run there now; open items (OPEN, CRT lane; 2026-12-05).** crtgrade
  arm64 vs amd64 on one tree (`~/vibeos-rust-staging/crt-arm64-grade/`):
  - **Default-NaN sign, ~30 assertions:** an invalid operation (`acos(inf)`, `sqrt(-inf)`,
    `_y0(-1)`, ...) gives arm64's default NaN `0x7FF8...` where the tests expect x86's
    indefinite `0xFFF8...`. Kept: the Arm architecture defines that sign. By reasoning, not
    measured: we have no Windows-on-arm64 reference. `_j1(DBL_MAX)` is the same shape (the test has x86 and x64
    rows only).
  - **CommandLine:** `C:\cmdline.dat` not found on arm64 (8 failures); test data staging.
  - **ucrtbase setjmp.c:97:** an exception escapes the longjmp-through-`__finally` test.
  - **acosf(0):** 1 ulp low (`0x3fc90fda` for `0x3fc90fdb`).
  - **By value (2026-12-22):** payload `crtvalue` runs 114,981 math, conversion, string, printf
    and scanf calls in msvcrt, ucrtbase and ntdll against answers recorded on Windows 11 (x64, and
    32-bit for i386). arm64 and amd64 have no unexplained difference; the ones we keep are in its
    `known()`.
  - **Owed:** an arm64 `setjmp_helper.s` so the register-image test runs, and FPCR rows for
    `fpcontrol`. ucrtbase `ceil` keeps sNaN unquieted on BOTH arches (4 each).
  **Owner:** CRT. **Plan:** this entry. **Next:** add an arm64 `setjmp_helper.s` so the register-image test runs. **Done when:** each item above passes, or is recorded as a difference with a Windows arm64 reference.
- **ntdll's printf family stores a count for `%n` (OPEN, filed 2026-12-23 by the CRT lane, which takes it next).**
  Windows 11 prints the letter n and stores nothing. The formatter is `cnt-rust`'s `streamout`, which the
  kernel, HAL, boot loader and many drivers also link, so check their use first. (A NULL format, or a NULL
  buffer with a count, returns -1 since 2026-12-31.) **Done when:** `crtvalue` grades ntdll's `%n`.
- **`ntdll_apitest NtQueryVolumeInformationFile` ends early here and finishes on Windows 11 (OPEN, filed 2026-12-25 by
  rpi-bringup).** It ends with 0xC0000005, with and without a logon (amd64 `20261225-112220-KosOFv`,
  `20261225-112220-W8GhPU`, `20261231-192105-QSC3CO`; Windows 11 `20261225-112223-3fgNOb`). No cause has been
  looked for. Of the others in this entry, SystemFirmware and the two setupapi tests run to their end now, and
  `user32_apitest LoadImageGCC` ends early because it writes to the read-only live CD.
  **Owner:** none. **Plan:** this entry. **Done when:** it runs to its end.
- **ntdll exports that programs import and we lack (OPEN, filed 2026-12-22 by the CRT lane).** The
  import tables of about 37,000 installed Windows program files and 9,500 of Windows 11's own were
  compared with our export lists. 641 missing names, besides the C runtime's, have an importer;
  the 42 that installed programs import are below, the other 599 only Windows' own files. Every
  import counted here is a load-time one, never delay-loaded: **the program cannot start without
  it.** Counts are importing files, 32- and 64-bit together: installed programs / Windows' own.
  Names looked up with `GetProcAddress` are not counted. The Windows version is the one that
  first had the name, from memory: check it before relying on it. A program that needs a newer
  Windows than we report may refuse to run whatever we export. Don't add a stub that only
  returns success: a missing export is easier to diagnose than a wrong answer.
  - **Kernel objects (conformance).** Wait completion packets, 8: `NtCreateWaitCompletionPacket`
    6/11, `NtAssociate...` 6/11, `NtCancel...` 6/10. ALPC, Vista: `NtAlpcSendWaitReceivePort`
    5/72, `NtAlpcConnectPort` 5/55, `NtAlpcAcceptConnectPort` 5/38, `AlpcGetMessageAttribute` 5/32,
    `NtAlpcCreatePort` 5/32, `AlpcInitializeMessageAttribute` 5/30, `NtAlpcDisconnectPort` 5/23,
    `NtAlpcQueryInformation` 5/18, `NtAlpcImpersonateClientOfPort` 5/12. Windows 7:
    `NtAllocateReserveObject` 5/7, `NtSetIoCompletionEx` 5/7. Files: `NtFlushBuffersFileEx` (8)
    3/8, `NtQueryInformationByName` (10) 1/7.
  - **WNF, 8 (upstream-sync).** `NtQueryWnfStateData` 11/524, `RtlSubscribeWnfStateChangeNotification`
    9/595, `RtlUnsubscribeWnfStateChangeNotification` 9/409, `RtlPublishWnfStateData` 5/446,
    `NtDeleteWnfStateName` 2/43, `RtlUnsubscribeWnfNotificationWaitForCompletion` 1/295,
    `RtlQueryWnfStateData` 1/217.
  - **WinSqm, 7 (upstream-sync).** `WinSqmSetDWORD` 20/166, `WinSqmAddToStream` 5/231,
    `WinSqmIncrementDWORD` 4/177, `WinSqmIsOptedIn` 3/149, `WinSqmAddToStreamEx` 1/92,
    `WinSqmIsOptedInEx` 1/27.
  - **Rtl, Ldr and Etw (upstream-sync).** Vista: `LdrResSearchResource` 6/50, `RtlReportException`
    6/113, `EtwEventActivityIdControl` 3/93, `RtlExitUserProcess` 3/6, `EtwEventWriteNoRegistration`
    2/48. Windows 8: `RtlDecompressBufferEx` 2/23, `RtlFlushHeaps` 1/7, `RtlQueryPackageIdentity`
    1/48. Windows 10: `RtlConvertDeviceFamilyInfoToString` 9/23, `RtlInitializeSidEx` 8/9,
    `RtlIsMultiSessionSku` 5/193, `RtlGetNtSystemRoot` 2/53. Not placed:
    `RtlEthernetStringToAddressW` 1/7.
  - **msvcrt (CRT lane).** `__CxxFrameHandler4`, 64-bit, 39/884: the exception handler newer
    Microsoft compilers emit, with its own table format. Needs a plan, and tests with real
    binaries from a Microsoft compiler. Nothing else missing from msvcrt has an importer among
    installed programs once the `_libm_sse2_*_precise` functions are exported; `__ExceptionPtr*`
    and `_W_Get*` have at most 14 among Windows' own. Nobody imports what ucrtbase lacks.
  **Owner:** as marked; control-plane assigns. **Next:** the CRT lane's plan for
  `__CxxFrameHandler4`. **Done when:** each name above is exported and works, or is ruled out here.
- **The apitest corpus BUILD is ungated on i386 and arm64 (UNOWNED gap; 2026-12-04, found
  by the CRT lane).** The gate's conformance on those arches is kmtest-only, and apitest grading
  (`tools/conformance-baseline/amd64/apitest.txt`) is amd64-only. So `--apitests` had rotted on
  both and nobody saw it. i386's `rtl_unittest` failed to link (a stub missing for the Rust
  dispatcher), and arm64's `kernel32_apitest` failed to compile (the SSE test). Both are fixed.
  On arm64, `ninja -k 0` over the corpus then found 11 more failures in four suites that had
  never built there. The two still failing are left out on arm64 (ntdll in part) in
  `modules/rostests/apitests/CMakeLists.txt` (each is owed):
  - ~~msvcrt, ucrtbase~~: build and run on arm64 since 64ac7e4f3bf (CRT lane); results in the
    "arm64 CRT" entry.
  - **ntdll:** `RtlLocale` and `Win10Exports` build and run there since 2026-12-23
    (`testlist_arm64.c`, payload `ntdllexports`); the rest is owed. Known not to build:
    `NtContinue` (`CONTEXT_SEGMENTS`), `NtCreateThread` (`CONTEXT_ALL`), `RtlFls`
    (`FlsBadCallback` is defined under an x86 guard but used outside it), `RtlInitializeContext`
    (its non-x86 branch calls `_WARN`, a `debug.h` pragma macro the test never includes),
    `UserModeException` (`__cpuid`).
  - **umkm:** `SystemCall.c` ("Unsupported architecture", `__rdtsc`), `XStateConfig.cpp`.
  Also owed is the gate side, so it cannot rot again: at least build the corpus on every arch,
  and ideally baseline the i386 and arm64 apitest runs as amd64 does.
  *i386 half moot since batch 527 (`cf86ca76914`): i386 no longer boots, so there is no i386 apitest run to baseline; the arm64 half stays.*
  **Owner:** none. **Plan:** this entry. **Next:** add a gate step that builds the apitest corpus on arm64. **Done when:** the corpus, ntdll and umkm included, builds in the gate on amd64 and arm64.

- **`scan_unlocked_list_pop` baseline: 4 lists popped without their producers' spin lock
  (CLOSED 2026-12-10, smp-bringup; baseline now EMPTY).** All shapes are INHERITED from the C,
  not dropped by translation. Each SAFE verdict was re-read against the code on 2026-12-10 and
  now lives at the site as `// nolint: unlocked-list-pop <Field>: <proof>`. The rule flags a
  waiver with no reason, or one naming a list the function does not pop. Verdicts:
  - usbport `USBPORT_FlushMapTransfers` (C `usbport.c:2552`): **the bug** -- the -smp 2
    TransferList UAF in the entry below. FIXED (pop under `MapTransferSpinLock`); the landing
    dropped the baseline line, so the rule now guards this site.
  - storport `PortScheduleComingRequestsOnCompletion` (`AwaitingRequestsListHead`,
    `FdoBlockedRequestsListHead`): SAFE. Its one caller, `PortCompleteRequest`, holds the
    flow-control in-stack queued lock across the call (C `srb.c`, "Schedule next IO before we
    release flow control lock"; Rust `srb.rs` acquire/call/release). The rule cannot see a
    caller's lock; that is its accepted blind spot.
  - disk `DiskFlushComplete` (`FlushContext.CurrList`): SAFE by event handoff. It drains
    `CurrList` and then `KeSetEvent`s `FlushContext.Event`; the refill in the dispatch path
    waits on that event before taking `Spinlock` and refilling, so the two never overlap.
  - usbhub3 `HubFreeConfiguration` (`Config->Interfaces`, the one the 2026-12-06 triage missed):
    FIXED rather than waived. It runs on `SelectConfiguration`'s failure path, after the
    config was briefly published as `m_CurrentConfig`. Most of usbhub3 reads `m_CurrentConfig`
    without `m_ConfigLock`, so "no one else can see it" is not provable. It now pops each
    interface under `m_ConfigLock` and deletes it outside the lock. Not fixed by this: those
    unlocked readers could still hold a config across its free. That is unexamined, and no
    symptom has been seen.
  **Owner:** none. **Plan:** this entry. **Next:** read usbhub3's unlocked `m_CurrentConfig` readers; only that is left. **Done when:** each reader is shown safe or takes the lock.
- **THREAD_/PROCESS_ALL_ACCESS: 18 hand-written NT5 masks where the C now compiles NT6 (OPEN, owed
  by upstream-sync; 2026-12-04, baselined in `tools/lint-baseline/scan_const_vs_island.txt`).**
  Upstream 4b4063a01d6 (May 2026) made `THREAD_ALL_ACCESS`/`PROCESS_ALL_ACCESS` 0x1FFFFF under
  `__REACTOS__` in xdk and ndk `pstypes.h`. ps-rust registers those as ValidAccessMask
  (psmgr.rs `*_ALL_ACCESS_NT6`). The win32k-sys island, the last one still saying NT5, predated that until its regen in 780414ff18b (2026-12-04),
  so it still agreed with 0x1F03FF/0x1F0FFF constants written into atapi, kd, netstack, po, sdhc,
  se, vioblk, rtl-strings, smss and taskmgr.
  - Harmless today: those callers request a subset of the rights the C requests.
  - Fix per site, from the header its C actually takes:
    - kernel-mode (xdk/ndk with `__REACTOS__`): NT6.
    - user-mode psdk `winnt_old.h` at 0x502: stays NT5. taskmgr's value is right: clang with `-D_WIN32_WINNT=0x502 -D__REACTOS__` gives 0x1F0FFF/0x1F03FF through `winnt_old.h`, which ignores `__REACTOS__`. Baseline it permanently with that reason.
    - ntoskrnl-rust `ke/census.rs`: Rust-original and deliberately NT5 (its comment says why).
  - Then drop each line from the baseline.
  - Regenerate the driver `types_<arch>.rs` islands generated before the sync in the same change.
    atapi, e1000, kmixer, mmixer, pciidex, sptilib, sysaudio, wdfldr and wdmaud still say NT5,
    possibly more (CRT lane, 2026-12-04). Fixing the literals alone turns
    `scan_const_vs_own_island` red.
  **Owner:** upstream-sync. **Plan:** [upstream-sync-plan.md](../engineering/active-lanes/upstream-sync-plan.md). **Next:** regenerate the driver islands that still say NT5, with the matching literals, in one change. **Done when:** only the reasoned rows (taskmgr, `ke/census.rs`) are left in the baseline.
  Not looked at yet, found 2026-12-20: the same baseline also holds certmgr `Service`, two riched20
  `FONT_*` rows and the `CHECK` rows of the two inflate copies (dbghelp, wininet).

- **vibeos-test: `publication::tests::warm_cache_hit_does_not_invoke_the_copy_path` overflows
  its stack under `cargo test --release` only (OPEN, unowned; 2026-11-29).** Reproduced on
  clean master b3ac4ce2ab8: `cargo test --lib <that test>` passes, and the same with
  `--release` aborts "has overflowed its stack" (ulimit -s 8192, RUST_MIN_STACK unset). The
  abort kills the whole crate's test run, so nothing after it reports. NOT yet checked: which
  profile check-tooling's rust:vibeos-test stage uses (so whether the gate can hit it), and
  whether the shipped release binary takes the same path on its 8 MiB main thread. Test
  threads get 2 MiB, so it may be a test-thread-only overflow, but that is a hypothesis.
  **Owner:** none. **Plan:** this entry. **Next:** check which profile the rust:vibeos-test stage uses. **Done when:** `cargo test --release` passes for vibeos-test.
- **arm64 SMP: guest time stops and an x64 AV storm crawls until the VM lifetime cap (OPEN,
  fex lane; seen once).** Gate batch 217, `ladder:arm64-fex` first pass
  (`20261129-071451-DFiYD9`, run `smoke-arm64-fex-a1/20261129-071958-aCOJnX`, `--smp 2`);
  the retry was green. Classified LIFETIME_EXCEEDED.
  - Observed: fault64 rung 3b's AV storm, which is bounded by 10 s of `GetTickCount` OR 5000
    AVs, never ended. It got through about 3764 AVs in about 25 min (2.5/s; the green retry
    did 5000 in 4.6 s). winlogon's 30 s fault64 timeout never fired, and the periodic
    `[CENSUS]` scan printed nothing after the storm began (last at line 4242, storm from 5344).
  - Inferred, not checked: guest time stopped advancing while one CPU kept running the storm,
    i.e. the CPU that ticks the clock was wedged, and the AV path waited on it. The harness
    sampled no CPU state, so which CPU was where is unknown.
  - Possibly the same root as the 0x0A above (same SMP, fast x64 thread churn); unsupported.
    `[RQRUNNING] queuing a RUNNING thread` lines appear in both the hung run and the green
    retry, so they don't separate them.
  - What would settle it: a vCPU sample when LIFETIME_EXCEEDED fires, as payload launch
    timeouts already get (hang-cpustate.txt).
  **Owner:** fex. **Plan:** this entry. **Next:** sample the vCPUs when LIFETIME_EXCEEDED fires. **Done when:** a recurrence is explained from such a sample and fixed.
- **amd64-bios: SMSS stalled before loading win32k (open, 1 in 19, found 2026-11-08, fex
  lane).** In a full gate (`20261108-020815-xRELnn`, two CPUs, NVMe), `smoke:amd64-bios` went
  silent for 120 s (HANG_TIMEOUT). Kept at
  `~/vibeos-flake-farm/fails/auto/20261108-024954-JKt07d-smoke-amd64-bios-HANG_TIMEOUT`.
  - **Not netstack.** The entry first blamed the TDI self-test (`TDI op timed out`, `CONNECT
    FAILED 0xc00000b5`, a System thread exit), the last lines before the silence. Every boot
    prints those lines: all 12 clean boots of the 2026-12-04 farm did. They only came last
    because netstack's thread was still running.
  - **What stopped was SMSS.** It entered `_main` and got through its registry setup (the same
    six System-thread exits as a good boot). It never reached the next step a good boot
    shows, `[MODBASE] win32k.sys` and then `[CSRSS] _main entered`.
  - **Rate.** 6 more boots passed the same day (`20261108-025836-VHHwDs`,
    `20261108-030043-imRsDz`). A 12-boot farm passed on 2026-12-04 (`--arches amd64-bios
    --smp 2`, NVMe, media at `20c47a3bf4d`). Before `82724942c79`, `farm --arches amd64-bios`
    silently booted UEFI.
  - **Next.** The sample predates the drain's vCPU sampler, so it says nothing about where
    SMSS was. A recurrence needs `hang-cpustate.txt` (SMSS's thread and CPU0's stack) before
    it can be triaged.
  **Owner:** none. **Plan:** this entry. **Next:** on a recurrence, read SMSS's thread and CPU0's stack from `hang-cpustate.txt`. **Done when:** the stall is explained and fixed.

- **Pi 5: PlugPlay service intermittently stuck in START_PENDING (open, found 2026-11-08,
  msvcrt-homebrew lane).** Two `pi5 boot`s of the same staged image (`a64212cbd0f1`, sysfbprobe)
  differed: the first had PlugPlay RUNNING when the probe asked; in the second
  (`/tmp/vibeos-cli/20261108-141530-aXa2Ix-pi5-boot-arm64`, serial
  `D:\home\vibeos-rpi5-setup\serial-20261108-141048`) the SCM logged `START returned=0` and
  umpnpmgr's DeviceInstallThread was installing devices (`ACPI\BRCM5D12` failed, newdev error
  259), yet the service still read state 2 after 300 s. umpnpmgr's `ServiceMain` reports
  RUNNING unconditionally after creating its three threads, so it stalled between checkpoint
  1 and that last `SetServiceStatus`. Since DeviceInstallThread was already running, its
  `CreateThread` had returned, so the likelier stall is the final `SetServiceStatus(RUNNING)`
  or the SCM's handling of it: expect checkpoint 3. Not seen in QEMU (arm64 probe: RUNNING
  after 1 s). 2026-11-21: seven more `pi5 boot`s of one image (`20261121-171521-CbZh5c` through
  `20261121-174647-oTgu0G`), and eight more that evening (`20261121-193315-9JgnTk` through
  `20261121-202832-mKfexG`), all had PlugPlay RUNNING within 1 s, so the rate so far is 1 in 17.
  sysfbprobe prints the checkpoint (state 4 checkpoint 0 on those boots); the next stall names
  where it stopped.
  **Owner:** none. **Plan:** this entry. **Next:** on the next stall, read the checkpoint sysfbprobe prints. **Done when:** the stalled call is named and fixed; the entry gives no boot count.

- **llvm-mingw i686 console exe dies in WOW64 start-up (open, intermittent?, found 2026-11-07,
  graviton lane).** A console-subsystem build of `gdiprobe.c` died before main: 64-bit ntdll's
  activation context (`rtl-actctx` `add_entity` -> `RtlReAllocateHeap` for 0x2d0 bytes) raised
  STATUS_NO_MEMORY, exit 128. The GUI-subsystem builds (`gdiprobe32.exe` and the four
  `tools/payloads/chrome/w32start.c` variants, no CRT through gdi32) have started in every boot
  since, and the console build has not been re-run. Next: stage the console build beside them
  to tell "console only" from "gone".
  **Owner:** none. **Plan:** this entry. **Next:** read the `gdiprobe32con.exe` result, now in the Chrome sweep, from a recent run. **Done when:** the console build starts in repeated boots, or its failure is explained.

- **FASTFAT's verify of a hot-plug volume never settles (open, found 2026-11-07,
  amd64-bios).** classpnp marks a removable or hot-plug disk's volume `DO_VERIFY_VOLUME` on
  any `SET_POWER` for a sleep action, as Windows' does. The verify that follows here loops
  forever: `FatMountVolume -> 0x0` alternating with `Assertion failed at
  disk/geometry.c(1010): TEST_FLAG(..., FILE_REMOVABLE_MEDIA)`, 226K `RtlRaiseStatus(0x80000016)`
  in one run, and the guest wedges (`smoke --arch amd64-bios --payload sysfbprobe`,
  `20261107-193632-PREcUD`). Those mount and assert lines already appear earlier in a BIOS
  boot, before any power IRP, so the verify path is broken on its own. The power IRP only
  turns it into a livelock. Any real resume from sleep would hit it, so the power manager's
  sleep query does not send Windows' cancelling `SET_POWER(S0)` until this is fixed.
  **Owner:** none. **Plan:** this entry. **Next:** find why `FatMountVolume` succeeds and the verify still repeats on a BIOS boot. **Done when:** the volume verifies once after a power IRP and the sleep query can send `SET_POWER(S0)`.

- **`SetupDiGetClassDevs(NULL, NULL, NULL, DIGCF_ALLCLASSES | DIGCF_PRESENT)` failed with
  error 31 (NOT REPRODUCED with PlugPlay up, 2026-11-22; found 2026-11-07, amd64).** It was
  seen once, from the Startup folder, before the PlugPlay service was running. sysfbprobe now
  makes the call after waiting for the service and gets 40 present devices
  (`20261122-125149-qUYyoT-smoke-amd64`). Whether Windows also fails the call before its
  PnP service is up is unchecked.
  **Owner:** none. **Plan:** this entry. **Next:** make the same call on the winref Windows VM with the PlugPlay service stopped. **Done when:** our result matches Windows with the service down.

- **Running out of memory while loading Mesa BUGCHECKed 0x1E (FIXED by 2026-11-22; found
  2026-11-05). What remains is a stall: at 512M the guest runs out of physical pages and waits
  instead of failing the allocation (open).** On 2026-11-05 the first modrun process to load
  Mesa's 18 MB `libgallium_wgl.dll` (the d3d8 `device` case, default 512M) died on an
  uncaught `STATUS_NO_MEMORY`. Re-run 2026-11-22 on the same recipe (drop `vm_memory: 1536M`
  from `tools/payloads/modrun/payload.yaml`, `MODRUN_SUITES=d3d8`, boot amd64): 32 kernel
  raises of 0xC0000017, every one caught and none bugchecked. They come from `CcMapData`
  (`cc-rust/src/pin.rs:312`) under cdfs's `CdMapPathTableBlock` ← `CdLookupPathEntry` ←
  `CdFindPathEntry`, and cdfs's dispatch `try_except` handles them. The likely fix is the
  2026-11-06 SEH quest batch 2 (6cea71b5e6c), which restored the dead raise-class handlers,
  `FsRtlCopyRead`'s among them. That is inferred: the November 5 binary, and with it the
  original raise path, is gone. **Still open:** with `[MM] ... avail 0`, the C d3d8 process
  never finishes and one thread sits in `WrFreePage` until the 50-minute harness timeout.
  The live CD has no pagefile, and Windows would refuse the commit (`STATUS_COMMITMENT_LIMIT`)
  long before physical pages ran out. This belongs with "MM: reserving charges no commit for
  page tables" (commit accounting). Artifact: `/tmp/vibeos-cli/20261122-112536-sYri3V-smoke-amd64`.
  modrun keeps 1.5G.
  **Owner:** none. **Plan:** this entry. **Next:** repeat the 512M recipe and find which allocation waits instead of failing. **Done when:** the process gets a failed allocation and ends, not a 50-minute timeout.
- **The system stops when there is no memory to record a mapping (open, all architectures; from reading,
  2026-12-28).** `MmInsertRmap` (`mm/rmap.rs`, as the C) allocates its entry after the page is already mapped
  (`mm/section.rs`; also in `mm/rmap.rs` when a page-out is undone), and ends in MEMORY_MANAGEMENT when the nonpaged pool has none left.
  Going on isn't an option: a page with an unrecorded mapping can be freed while it is still mapped. No known run has
  reached it. **Owner:** none. **Plan:** this entry. **Next:** allocate the entry before the page is mapped and
  hand it to `MmInsertRmap`, so that only the request fails, with STATUS_NO_MEMORY. **Done when:** a boot that
  refuses every Nth of these allocations goes on, and only the programs concerned see an error.
- **A program ends with 0xC0000006 when no page is free for its own memory at that moment (open,
  found 2026-12-27, amd64).** `MmArmAccessFault` waits for one pass of the balancer, tries again if
  enough pages are free then, and otherwise fails the fault; only a process the system depends on
  waits up to 30 s (`mm/fault_reserve.rs`). Pages of mapped files are different: `MmAccessFaultInner`
  tries those again until there is a page. Windows waits in both cases. It is on purpose here: with no
  paging file, waiting everywhere once stood the whole machine still (the comment in the code names
  the run). In 24 boots of payload `reclaimtlb` with 1 GB and two processors, 22 had at least
  one program that ended this way, up to 4 in one: 23 programs in 12 boots of batch 535 (for example
  `20261227-091157-9zEmeL`), 25 in 12 boots with the page protection work of the same day (for example
  `20261227-085437-iGv6Kh`). Early versions of the test lost their own process that way, too
  (`20261227-020240-YF8i37`).
  arm64 has it too, in conformance while MmMdl has used up the memory: the write in ntdll's `RtlpFindAndCommitPages` (+0x31110 in batch 556),
  6 bytes before a page boundary in the runs whose address is known, not near the thread's stack
  (`20261231-201741-AYNSNq`, `20270101-001158-xScqtP`, `20270101-024200-AiUIJF`, `20270101-055233-i7CNum`, `20270101-055619-Eg3slf`).
  There the heap writes to a page it has just committed while no page is free. Since 31 December it has come in most such runs.
  In `AiUIJF` and `i7CNum` it was explorer. The system started it again, but the new one leaves the startup programs out, so probe `viewprot` never ran and the lane was red
  (PROBE_NEVER_RAN); the repeat was green. The guest had not died.
  In `20270101-125405-uHfmJU` explorer's first exception was the same 0xC0000006 one step later, in ntdll's
  `RtlpInsertFreeBlockHelper` (+0x303E4 there); more than a hundred faults while reporting it followed, so its exit code was 0xC0000005.
  A paging file alone would probably change little: the kernel never writes private memory (heap, `VirtualAlloc`) or shared memory without a file to it, only changed copies of mapped file and image pages (read in the code by research, not run). **Owner:** research. **Plan:** this entry; it needs private memory to be written out, which is research's next work after the paging-file branch and starts with a design. **Next:** measure on Windows 11 whether a driver can take the last pages through MDLs at all, and set the same limit if it can't; that design; then let the fault wait as long as pages can still be written out, and end or fail once none can. **Done when:** with a paging file `reclaimtlb` ends no program with 0xC0000006, and without one the machine still doesn't stand still.
- **arm64 has few system PTEs (owner: research, branch arm64-mappings, 2027-01-02).** It has 22,000
  (`MI_NUMBER_SYSTEM_PTES` in `arm/init.rs`, about 86 MB), amd64 484,000. An unbuffered read of 30 MB in
  one piece from a CD fails on arm64 with ERROR_NO_SYSTEM_RESOURCES (20270102-043101-dfKnrz); payload
  `bigtransfer` reads 17 MB as well. It accepts that refusal on arm64 only; take the exception out with
  the fix.
- **Payload `reclaimtlb` sometimes gives no result before the time limit (open, found 2026-12-27,
  amd64, 1 GB, two processors).** The program starts, uses up the memory, and nothing comes from it for
  the 12 minutes the test waits; the system goes on running. 1 of 12 boots of batch 535
  (`20261227-083232-KLBlwx`, processors idle) and 2 of 12 with the page protection work of the same day
  (`20261227-080809-YeBHz5`, `20261227-092128-On19hu`, processors busy). A passing boot needs 4 to 9
  minutes in all. **Cause (memory images of all three):** both processes of the test wait for a page of a
  mapped file (`MmAccessFault`, `MmRebalanceMemoryConsumersAndWait`), which is tried again without a
  limit. The test holds about 905 MB in private pages, no page is on standby, and with no paging file in
  use nothing can be written out; only the test could release memory, and it can't run on. That the
  missing page is one of its program's code is inferred, not read from the image. **Owner:** research.
  **Plan:** the entry above:
  it needs private memory to be written out. **Next:** repeat these boots once that is in. **Done when:** 24 boots in a row give a result.
- **arm64 kmtest: `MiIncrementPageTableReferences` counts a page table past 512 (open, found
  2026-11-01, one occurrence, recovered on retry).** A kernel Rust panic in the kmtest sweep:
  `assertion failed: new_val <= ntkrnl_sys::mm::PTE_PER_PAGE as u32` at
  `ntoskrnl-rust/src/shim_exports.rs:1615` (the non-x86 arm, reading
  `MMPFN.UsedPageTableEntries` of the PDE's page). BUGCHECK `0xE0525354`, P4 = 0x64F. 80 of
  81 launched tests had passed, and the retry went 104/104. It appeared in the gate
  `20261101-133030-vbj0pxqz` (shell32-com @ `99c26767a13`: the setupapi flip, which is
  user-mode only), with logs at `conf-arm64-a1/conformance.log` and `smoke-conf-arm64-r1/`.
  Not yet triaged. Likely shapes are an increment without its matching decrement
  (map/unmap imbalance) or a PFN read for the wrong PDE. Start with `farm --arches arm64`
  using the conformance payload, and arm the tripwire before reading the dump.
  **Owner:** none. **Plan:** this entry. **Next:** farm arm64 with the conformance payload and the tripwire armed. **Done when:** the unmatched count is found and fixed.
- **netshell lists no connections: the guest's NIC has no driver in the Net class (open, found
  2026-11-01, netstack).** The connection manager in both C and Rust walks
  `SetupDiGetClassDevs(GUID_DEVCLASS_NET, DIGCF_PRESENT)`, which returns no devices. The
  e1000 (`PCI\VEN_8086&DEV_100E`, virtio-net on arm64) is present with an empty class and no
  service. Separately, `GetAdaptersInfo` names the one adapter "netstack smoltcp adapter
  (Intel Ethernet)" where Windows gives its `{NetCfgInstanceId}` GUID, so even a Net-class device
  would never match it. probes/netshell.c's `replay` lines retrace each step
  (`20261101-150612-t3gz_kkw`). Network Connections stays empty until the netstack registers
  its adapter the way NDIS miniports do.
  The same name also blocks `netsh interface ip show config|addresses|dns` (ifmon, found
  2026-11-28, cpp-cluster): iphlpapi's `NhpAllocateAndGetInterfaceInfoFromStack` runs
  `RtlGUIDFromString` over the interface description, as the C does, so it fails with 87 and
  ifmon prints nothing. That is also why netcfgx's `ITcpipProperties` (re-translated
  2026-11-28) cannot be reached in the guest yet: ifmon is its only caller. To re-test, put a
  stdin case `add helper ifmon.dll` / `interface ip show config` in modrun's netsh suite
  (20261129-005916-THQoBp). It must be rust-only: `netsh_c.exe` fails `LoadLibrary(ifmon.dll)`
  with 998. The likely cause, inferred and not checked, is that helpers import `netsh.exe` by
  name, so a renamed oracle cannot host them.
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** register netstack's adapter in the Net class as NDIS miniports do. **Done when:** netshell lists the adapter and `netsh interface ip show config` prints it.
- **arm64 Pi 4: `services.exe` calls a null function pointer at boot, so no device installs
  (open, found 2026-11-01, graviton; 1 of 5 Pi 4 boots of master `b2564f11c37`+bwfm).** The kill
  record: `C0000005`, PC=0, LR=0, second chance, `Proc= services.exe`; the boot reaches the desktop
  but umpnpmgr (inside services.exe) never installs `VIBEOS\CYW43455`, so the Wi-Fi driver never
  loads. An earlier first-chance write to NULL in the same boot was at `0x7FFB7001488` (a DLL, not
  yet named). Serial: `serial-20261101-153827` (bench `D:\home\vibeos-rpi4-setup`), second boot.
  QEMU arm64 smoke does not show it.
  **Owner:** none. **Plan:** this entry. **Next:** name the DLL at `0x7FFB7001488` from the saved serial. **Done when:** the null call is fixed and repeated Pi 4 boots install `VIBEOS\CYW43455`.
- **arm64 Pi 4: a real user-mode FAULTLOOP on a stack page (open, found 2026-11-01, graviton;
  1 of 5 boots).** `[FAULTLOOP] VA=0x13BFFA PC=0x7FFB70376E0 ESR=0x92000047 DFSC=0x07`, the pager
  reporting success 64 times with identical registers (the detector that fires only on a true
  loop since 2026-10-04); X0=0x13AFF0, so a write just above the stack pointer region, in the same
  `0x7FFB7...` DLL as the null write above. PTE `0x00C0000034BB0743` is valid when reported. Same
  serial capture, third boot.
  **Owner:** none. **Plan:** this entry. **Next:** name the DLL and function at `0x7FFB70376E0` from the saved serial. **Done when:** the fault is explained and fixed and repeated Pi 4 boots show no FAULTLOOP.

- **A bad pointer given to a std copy still bugchecks a driver (OPEN, 2026-12-22).** panic-common
  hands a failed check on a plain `*p` to the handler that covers it, but `ptr::copy`, `write_bytes`
  and `from_raw_parts` use one message for NULL, misaligned and overlapping pointers, so those are
  left as a bugcheck. `scan_checked_copy_in_try` keeps them out of the text of a `try_except` body;
  it cannot see one in a function the body calls. A text search of the 87 driver crates with the
  checks on found 1,264 such calls, 42 of them in functions that also name `UserBuffer` or
  `Type3InputBuffer`. **Owner:** none. **Plan:** this entry. **Next:** read those 42, and use the
  kernel's `RtlCopyMemory` where the pointer is the caller's. **Done when:** all 42 are read.

- **A pin of more than 256 KB is cut short (OPEN, found by kmtest CcPinRead 2026-12-22).** `CcPinRead`
  returns success for a range longer than one cache view, but pins and marks dirty only the first
  256 KB, as the C does; Windows pins all of it (CcPinRead_drv.c:872). Nobody has
  checked whether a file system here asks for that much. **Owner:** none. **Plan:** this entry.
  **Next:** log pins longer than one view during a smoke; a fix needs a BCB that spans views.
  **Done when:** CcPinRead_drv.c:872 passes.

- **An installed amd64 system runs without its paging file (OPEN, seen in a VM, 2026-12-25).** The
  registry asks for `C:\pagefile.sys 0 0` (sized by the system), and C: had 3.5 GB free. After a boot
  to the desktop the file isn't on the disk, and fastfat never saw a paging file opened. Nothing in
  the serial log says why: smss drops the status of `SmpCreatePagingFiles` (`sminit.rs`). Not
  looked into further.
  **Owner:** fex. **Plan:** this entry. **Next:** log each descriptor's status in smss, and boot an
  installed system.
  **Done when:** `pagefile.sys` exists after the first boot of an installed system, and a refusal to
  create it names its status in the log.
- **A flush or a write-through doesn't reach every disk (OPEN, from reading the drivers, 2026-12-24).**
  uniata and NVMe disks flush; for uniata that was counted at QEMU's disk. Still open:
  - VirtIO disks get no flush. vioblk can send one, but reports `CachesData = FALSE` (`miniport.rs`), and
    scsiport then completes SRB_FUNCTION_FLUSH and SHUTDOWN itself. Counted on arm64, 2026-12-26: 1,790
    flushes in the guest, 1 at QEMU's disk. A power-cut test on such a disk proves nothing.
  - Write-through: classpnp sets the ForceUnitAccess bit only for a disk that reports a write cache in its caching
    page. uniata ignores the bit, and virtio-blk has no such page, so the bit never reaches it. On both, a file opened with
    FILE_FLAG_WRITE_THROUGH may sit in the disk's cache after the write returns. NVMe is done since batch 556: nvme.sys
    switches the drive's cache off at start, and if the drive refuses, it reports the page and passes the bit on (payload
    `diskerr`, `20270101-004625-Am7Ly9`).
    Idea: the driver sends a flush after such a write, once its cost has been measured.
  - USB sticks: usbstor only waits for its queue at SRB_FUNCTION_FLUSH. The stick gets SYNCHRONIZE
    CACHE at a flush only if disk.sys believes that it has a write cache, and it believes what the stick's own caching page
    says. A stick that has a cache but no such page gets the command only at power-down. Read in the code.
  - storahci refuses SRB_FUNCTION_FLUSH and SYNCHRONIZE CACHE. No device entry uses it (AHCI goes to
    uniata), so this matters only if that changes.
  - Two disks on one IDE channel: one that hangs in a flush holds up the other for the flush's whole
    limit, 40 seconds, at most once in five minutes.

  Not tested: a disk that never answers (QEMU itself stops, since it waits for the flush when the
  channel is reset), a disk without the flush command, and a controller that reports an error although
  it counted the whole transfer.
  **Owner:** fex. **Plan:** this entry. **Next:** measure write-through on uniata, with a flush after
  each such write.
  **Done when:** a write-through write and a flush are each followed by a flush at QEMU's disk on
  IDE, AHCI, NVMe, virtio and USB.
- **A page-in isn't retried when the file system runs out of memory (OPEN, from reading the code, 2026-12-26;
  never seen in a run).** `MmNotPresentFaultSectionView` (`mm/section.rs`) passes STATUS_NO_MEMORY on, and the
  fault is retried once memory is free. The run lists of FsRtl raise STATUS_INSUFFICIENT_RESOURCES instead,
  which becomes STATUS_IN_PAGE_ERROR: the program gets an exception although the file is fine.
  **Owner:** fex. **Plan:** this entry. **Next:** refuse the run lists' memory during page-ins and see which status
  arrives; then decide whether that one is retried as well, with a limit.
  **Done when:** a page-in that lacked memory once succeeds later in that test.
- **A BIOS installation leaves the backup boot sector marked dirty (OPEN, found 2026-12-24 with
  `fsck.fat`).** `InstallFat32BootCode` (`setuplib-rust` `fsutil.rs`) copies the BIOS parameter block
  of the mounted volume, dirty mark included, to the main and the backup sector; fastfat later clears
  the mark in the main one only. Harmless until someone restores the backup: the volume then counts
  as dirty and is checked once. The C is the same. **Owner:** none. **Plan:** this entry.
  **Next:** clear the mark in the copy that goes to the backup sector.
  **Done when:** `fsck.fat -n` reports no difference after an `amd64-bios` installation.
- **IDE disks stay in PIO on every untested chip (OPEN, 2026-12-24).** Only the PIIX3 and PIIX4 IDE
  controllers have run, so only they use DMA (`TESTED_IDE`, `uniata-rust` `dma_choice.rs`). The
  AMD/nVidia, VIA, HPT, Cyrix, CMD, ITE and SiI code has only been read (AMD and HPT timings compared
  with ReactOS's newer ATA driver), and so have the PIO timings in it, so those drives keep the timing
  the firmware set. SATA controllers in IDE mode count as untested, too. The boot line says
  "chip not tested, PIO", and `/IDEDMA` tries DMA. AHCI is not affected. **Owner:** fex. **Plan:** this
  entry. **Next:** run `idesum` with `/IDEDMA` on any such board, on a disk with nothing important
  (`optiplex-bench.md`, "Known gaps", has the first candidate). **Done when:** each chip a user reports is
  in `TESTED_IDE`.
- **uniata reports a disk over 2 TiB wrongly in one answer (OPEN, found by reading 2026-12-22).**
  `SCSIOP_READ_CAPACITY` and `IdeVerify` (`uniata-rust` `id_ata_part3.rs`) cut the sector count to 32
  bits. The first should answer `0xFFFFFFFF`, which tells the disk class to ask with
  `READ_CAPACITY16`; that one is right. The C has the same bug. **Owner:** none. **Plan:** this entry.
  **Next:** fix both, and add a 3 TiB `null-co` disk to `tools/payloads/ideprobe`, which grades sizes to
  the sector. **Done when:** ideprobe reads that disk's last sector.

- **`httpd`'s `tcp_hammer` lost 30-53% of its requests: FIXED, no regular run covers it (OPEN for that,
  smp-bringup, 2026-12-23).** A port kept about two sockets in LISTEN (`fc0ea0d919c`, July) and smoltcp
  resets a connection request that finds none: 559 of 1,280 requests lost on amd64, 5 with 16 sockets
  (`20261223-083424-omS3ip`, `20261223-085116-S9doJ3`), 172 of 640 on arm64
  (`20261223-112950-xGNPnN`). netstack now opens the socket when the request arrives, up to the
  program's own `listen()` backlog; 960 of 960 pass on amd64 (`20261223-121823-o2nuqX`) and on arm64
  (`20261223-132310-WV3sRd`). The last few resets were QEMU's: its port forward has a backlog of one.
  `payloads/backlog` compares full backlogs with Windows 11. **Owner:** smp-bringup. **Plan:** this
  entry. **Next:** a scheduled or gate run of `backlog`. **Done when:** one covers it.
- **A poll on a socket that is closed meanwhile ends as cancelled (OPEN, found 2026-12-27 with
  payload `tokioecho`, owner rustconv-speedrun).** Windows 11 ends `IOCTL_AFD_SELECT` with
  STATUS_SUCCESS and event 0x20 (local close) for that handle; ours ends with STATUS_CANCELLED
  and no event. mio 1.2.6 takes either: it drops the socket on 0x20 and ignores a cancelled
  poll. To change it, msafd's `SockAsyncSelectCompletionRoutine` first has to leave a closed
  socket alone when it sees the event: it stops today because the status is an error.
- **Closing a process's last handle to a file doesn't cancel its I/O if another process still has the file
  (OPEN, found 2026-12-28 with ntdll_winetest `pipe`, owner rustconv-speedrun).** On Windows a pending read
  that reports to a completion port, with a context and without an event, then ends as STATUS_CANCELLED and
  sends its packet (pipe.c:3137, "other_process 1, i 5"). The test ran for the first time once class 41
  (FileIoCompletionNotificationInformation) was there. `IopCloseFile` only unlocks at that point.
  **Next:** cancel such requests there. **Done when:** the four rows of pipe.c:3137 pass.
- **A program that waits for a named pipe is sometimes woken late (OPEN flake, found 2026-12-28, owner
  rustconv-speedrun).** kernel32_winetest `pipe` allows a waiter in WaitNamedPipe 100 ms after a new pipe
  server appears; it fails in 8 of 40 runs on master 3c9af7dbbdb (`20261228-082719-S1YS9e`,
  `20261228-083745-lqbjYi`; pipe.c:3912), on a busy host under TCG. The wait itself succeeds. Not known: whether
  it is only the slow host, or a missed wake-up that the test's next step makes good. **Next:** measure the time
  from the new server to the waiter's return. **Done when:** 40 runs pass, or the delay is shown to be the host's.
- **Sleeps and timers ended up to a tick early, and periodic timers ran slow (FIXED 2026-12-31, rustconv-speedrun,
  review smp-bringup).** Relative due times counted from the last tick, and a periodic timer from the tick that ended
  it. Now both count from the exact time (`ke/exact_time.rs`), as on Windows 11. `timerlen` on amd64 (WHPX): 16 and 15
  failed rows before (`20261231-080038-3u4sLn`, `20261231-080650-FF19o2`), after it only the threadpool timer's two
  (next entry; `20261231-103357-DMcEiF`, `20261231-104012-cix7ml`); a 20 ms period went from 31.3 ms to 20.2-21.3.
  arm64: no wait but the threadpool timer's fails any more (`20261231-083809-L5RukU`). Boot times are the same. Not measured: whether
  the four processors of a Pi show the same counter (rpi-bringup, at the next boot of a board).
- **arm64: the clock runs slow while its ticks are late (OPEN, found 2026-12-31, owner rustconv-speedrun).** On a
  Windows host that delivered the 10 ms tick only about every 15.6 ms, a 10 ms period lasted 15.6 ms and a 50 ms one 78, with and
  without the timer fix (`20261231-070344-YwHSml`, `20261231-083809-L5RukU`), and a 50 ms sleep at least 87. With
  prompt ticks they are exact (`20261231-035714-AH2GfS`). The likely cause: `next_deadline` (hal-rust arm64/clock.rs) skips whole periods that
  passed, and the interrupt time still moves by one tick. **Next:** let a late tick add the periods that it
  skipped, up to a limit for a paused machine; smp-bringup reviews. **Done when:** `timerlen`'s periodic rows pass on arm64 with late ticks.
- **The exact system time only moves with the clock tick, and threadpool timers fire early by it (OPEN, found
  2026-12-31, owner rustconv-speedrun).** `GetSystemTimePreciseAsFileTime` is forwarded to
  `GetSystemTimeAsFileTime`, so it lags by up to a tick (Windows: under 1 µs, by its documentation). ntdll's
  threadpool adds a relative due time to the same coarse time (`TpSetTimer`, rtl-threadpool): on arm64 a 10 ms timer
  fired after 1.06 ms at the shortest and 6 on average (`timerlen`, second boot of
  `20261231-010047-gTWH5o`); Windows 11's are at most about 1 ms early. **Next:** a system time between ticks for user mode, from
  the performance counter, and the threadpool on top of it; own branch, after `timer-due-time`. **Done when:**
  `timerlen`'s threadpool rows pass on both architectures and the precise time never steps back.
- **CreateWaitableTimerExW accepts CREATE_WAITABLE_TIMER_HIGH_RESOLUTION and ignores it (OPEN, found 2026-12-28,
  owner rustconv-speedrun).** The caller, Rust's std among them, gets an ordinary timer. Windows 11's is at most
  about 1 ms late (`timerlen`). **Next:** refuse the flag, or build such timers. **Done when:** one of the two is done.
- **amd64 STATUS_NONEXISTENT_SECTOR in-page error, 0x1E during the boot WoW64 self-tests
  (open flake, seen six times from 2026-11-01 to 2026-12-24, none since `28df22a367b`).**
  hostapps `20261101-123017-7ue7skcb`:
  `[MM] Failed to page data in! st=c0000015 off=10000` while `apc32.exe` created threads,
  then BUGCHECK 0x1E (0xC0000006). The rerun of the same media was clean
  (`20261101-123345-09ibq5oq`), as were five hostapps runs after it. First boot on the new
  XFS volume; most likely the CD through uniata. Not reproduced. Overnight soak 2026-11-22
  (`farm --arches amd64 --minutes 480 --polite`, run `20261122-002255-hmEvEu`): 180/180 boots
  clean on master `b895e8fddbf`'s amd64 media. The farm-report corpus is 230 amd64 boots, 0
  failures. Those boots used the plain smoke payload, which runs the same boot WoW64
  self-tests but not hostapps. The failing run was a hostapps boot, so this lowers the
  estimated rate without proving it gone.
  **Seen again 2026-12-10** (rpi-bringup, a modrun boot, master `3122f4e7722` + the dwrite fix):
  `/tmp/vibeos-cli/20261210-004619-7DMh9C-smoke-amd64`, `[MM] Failed to page data in!
  st=c0000015 off=c000` right after `[MODRUN] begin`, while services loaded sysaudio/ac97, then
  0x1E (c0000006) in `memcpy`. The rerun of the same media was clean
  (`20261210-005035-wQYdBg`). Same signature, so the CD read path, not the payload.
  **Seen four more times by 2026-12-24**, on four trees, each with `st=c0000015`:
  `20261222-171553-6oi04a` (off=20000), `20261223-155104-j3obGY` (off=20000),
  `20261224-032025-NzWBjq` (off=2bc000) and `20261224-143033-DxtsCC` (off=34000, kernel32.dll of a
  32-bit program, which ended with c0000006). The first three runs passed anyway, so search the logs
  for the `[MM]` line, not for red runs. cdrom.sys gives this status when the drive answers "illegal
  block address" (`SCSI_ADSENSE_ILLEGAL_BLOCK`), and it doesn't retry.
  None of the six trees had uniata's new handling of failed transfers (`28df22a367b`), so the next hit
  tells whether that changed anything.
  **Not seen since `28df22a367b` (uniata's handling of failed transfers), as of 2026-12-25; cause not proven.**
  Search of the serial logs and full.logs still under `/tmp/vibeos-cli` (nearly all from 2026-12-22 on), amd64
  runs sorted by whether their commit contains the fix: without it, 25 of 1136 runs have c0000015, 17 of them with
  the `[MM] Failed to page data in` line; with it, 0 of 370. At the old rate about 8 were to be expected (5 to 6
  with the `[MM]` line). Limits: payloads differ between the runs, uncommitted changes in the trees aren't
  accounted for, and the 8 hits without the `[MM]` line weren't read one by one. arm64 runs show c0000015 as well,
  from the RAWDISK test, on purpose.
  **Owner:** fex. **Plan:** this entry. **Next:** if it comes back, log the failing request in uniata (block
  address, length, sense data) and compare it with the size of the image; the smoke test is to warn about the
  `[MM]` line (fex). **Done when:** no c0000015 with the `[MM]` line in about 540 amd64 runs that contain
  `28df22a367b` (8 expected at the old rate of 17 in 1,136; 0 of 370 so far), per this registry's rule for flakes.
- **amd64 goes quiet for up to 4 s at a time late in boot (OPEN, found 2026-12-23, smp-bringup).**
  With QEMU's ATAPI trace on, the CD drive gets no commands for 0.3 to 4 s at a stretch after the
  desktop is up, in 10 of 11 boots of master `41a5e48aa70` (`20261223-010350-q9JftO-smoke-amd64`,
  one vCPU, TCG). The boots pass. Not known: whether the guest is busy with the start-up test
  programs, which use most of the CPU then, or is waiting for something. These gaps are in host
  time, so they are not the snapshot-restore artifact in the field manual ("A wait of many seconds
  in the last lines of a serial log"). **Owner:** none. **Plan:** this entry. **Next:** log idle and
  busy CPU time across one gap. **Done when:** the time is accounted for, and fixed if it is a wait.
- **arm64 kmtest ZwAllocateVirtualMemory: its two system threads now finish in the other order
  (open question, found 2026-10-19, research; benign for the ratchet).** The pass count moved
  576/579/582 on the version-flip + handle-biasing branch, where master reads 581. Thread 1's
  chunk count (476-480) is the same on both, so available commit did not shrink. What changed:
  on master thread 2 finishes second and reaches 159 chunks, on the branch it finishes first
  at 29-54, below `COMMIT_CHECKED_CHUNKS` (3 passes per checked chunk). The arm64 floor is 570,
  the most that race can cost (`a5f44ee4fcd`, header note). Why the order flipped is NOT
  explained; a scheduling change from the NT 10.0 client-scheduler move is the first suspect.
  Re-measured 2026-12-04 on master (`20261204-055834-nXsBHo-conformance-arm64`): the branch's
  order is now master's, thread 2 finishing first at 34 chunks and thread 1 at 453, pass 579
  against the 570 floor. Thread 1's count is within 5% of October's, so commit available to
  the test did not shrink. Which thread runs out first is the scheduler's call, not a contract
  of the test, and the floor already prices it in: no action unless the floor is hit.
  **Owner:** none. **Plan:** this entry. **Next:** none unless the count falls below the 570 floor. **Done when:** the owner accepts the order as the scheduler's choice and closes this, or the flip is explained.
- **Shared cargo link dir lost an uplifted `.d` (open flake, seen once 2026-10-18,
  integration).** Cold gate `20261018-182602-3__g5z_l` failed i386 at winlogon.exe:
  `cargo-depfile: No such file ... cell-link-v1-i386-15/.../release/winlogon.d`. cargo had
  just built it (`deps/winlogon-<hash>.d` present, but 357 bytes listing only `main.rs`), and
  the uplifted `release/winlogon.d` was absent. The warm rebuild was green with a 15 KB `.d`.
  Suspect: the shared `cell-link-v1-<arch>-<n>` shard dirs (`baa4ba3795a`/`fd9c0f4d64e`). The
  shard is not locked across the `cargo build` → `retarget_cargo_depfile.py` chain, so another
  cell's cargo in the same shard can run in that window. UNVERIFIED; this is the first sighting
  in any `/tmp/vibeos-cli` log.
  **Owner:** none. **Plan:** this entry. **Next:** check whether anything locks the shard between `cargo build` and the depfile retarget. **Done when:** the window is shown closed, or a lock covers the whole chain.
- **syssetup trails upstream's C (owed, smp-bringup).** The island was regenerated on 2026-11-06,
  replacing the 11 hand-corrected ids; the crate then needed `34bf566dd91` (Server Core install type)
  and the Gecko removal ported, both done. Our bootcd unattend.inf now says `InstallationType = 1`
  (Workstation, what `ProductOption = 1` meant) and `RappsDownload = no`. The remaining upstream
  syssetup commits are listed under `syssetup-rust` in
  `docs/engineering/active-lanes/upstream-sync-phase4-review-queue.md`.
  **Owner:** smp-bringup. **Plan:** [upstream-sync-phase4-review-queue.md](../engineering/active-lanes/upstream-sync-phase4-review-queue.md). **Next:** re-check that queue's list first: `DetachedProgram` and `UserExecute` are already ported (`7d9f03d4e0e`). **Done when:** every syssetup commit listed there is ported or declined.

- **arm64 FEX: a guest dies when a commit is refused at the limit (open, found 2026-10-17;
  environment-limited).** On 1G `VIBEOS_PAYLOAD=appstorm64` media, the ramdisk leaves a
  129 MB commit limit and no pagefile, and FEX's peaks reach it. In October the refusal killed
  iexplore (`20261017-141001-or20qi28`, 53/54). rpmalloc then wrote its page header into the
  uncommitted memory, because `os_mcommit` returns `void` and only asserts (compiled out). Since
  2026-11-02 rpmalloc reports the refusal and `malloc` returns NULL (vendor-patches/fex.md,
  "checked commit"). The guest still dies, one frame later: FEXCore's C++ callers do not check,
  e.g. `CreateX87StackOptimizationPass` stores through the NULL (apc32,
  `20261102-234710-fdmni2t4`; appstorm64 itself 55/55 there). The kernel's `[MM] commit limit:
  refused N pages` line just before names the cause. Windows would grow its pagefile at this
  point; surviving it here needs a pagefile on ramdisk boots or bigger media, not a FEX fix.
  Plain `VIBEOS_FEX=1` media and appstorm64 at 1088M and 2G are clean.
  **Owner:** none. **Plan:** [wow64-x64-guest-design.md](../engineering/wow64-x64-guest-design.md). **Next:** decide between a pagefile on ramdisk boots and bigger media. **Done when:** appstorm64 and the ladder pass on 1G appstorm64 media.

- **arm64 FEX: 32-bit programs do not see most floating-point exception flags (open, found
  2026-12-26).** FEX's `GetMXCSR` leaves out the flag bits, so MXCSR reads as if no SSE instruction
  ever raised one, and an invalid SSE operation gives arm64's positive NaN instead of the negative
  one. Of the x87 flags FEX keeps Invalid only, and `fld m64` of a signalling NaN does not raise
  that. Programs that use SSE have always met this; since the i386 DLLs are built with SSE2 it holds
  for their own arithmetic too. ntdll's, msvcrt's and ucrtbase's maths functions therefore take the
  NaN and Invalid of a domain error from the x87. What remains in ntdll, exact to the row in
  `tools/payloads/ntpow`: `pow`'s Zero-divide, Overflow and Underflow (864 rows), and Invalid of
  `_CIlog`, `_CIsin`, `_CIcos` and `_CIsqrt` for a signalling NaN, whose argument arrives loaded.
  **Owner:** fex. **Plan:** none. **Next:** read the flags from FPSR, which `ldmxcsr`, `fxrstor` and FEX's own arithmetic must then keep apart; raise Invalid in `fld`. **Done when:** ntpow fails on arm64 because these rows pass, and they leave its `KNOWN` list and `FEX_ROWS`.

- **mountmgr: unloading it while a unique ID request is waiting is not tested yet (open,
  2026-12-26).** **Owner:** research. **Plan:** none. **Next:** a test that holds such a request open. **Done when:** that test passes.

- **MM: finding free user address space is linear in the VAD count (open, found 2026-10-12).**
  `MiFindEmptyAddressRangeInTree` (`ARM3/vadnode.rs`, as ReactOS's C) walks every VAD in
  order, so N reservations cost O(N²). Upstream's x64 stress in kmtest ZwAllocateVirtualMemory
  (262144 x 1 MB) reached ~28000 in 133 s under TCG and the sweep killed it at 180 s, taking
  the 25 tests after it down with it. The test is capped at 4096 chunks until the search keeps
  per-subtree largest-gap data (or a free-range hint), as Windows does.
  **Owner:** none. **Plan:** this entry. **Next:** keep the largest free gap per subtree in `ARM3/vadnode.rs`. **Done when:** the kmtest runs its uncapped 262144 chunks inside the sweep's limit.
- **MM: reserving charges no commit for page tables (open, found 2026-10-12).** Windows x64
  ends an unbounded MEM_RESERVE loop with STATUS_COMMITMENT_LIMIT; ours never exhausts, which
  is the banked ZwAllocateVirtualMemory failure at line 613 on amd64 and arm64.
  **Owner:** none. **Plan:** this entry. **Next:** charge page-table pages in `ARM3/commit.rs` when a range is reserved. **Done when:** ZwAllocateVirtualMemory line 613 passes on amd64 and arm64.

- **A program that exits right after sending can lose its last 8 KB. OPEN** (2026-12-27, read in the code).
  AFD holds up to 8 KB that netstack has not taken yet, and `AfdCloseSocket` cancels that send. closesocket
  waits for it, so only a program that ends without closing is affected, and only while the peer reads slowly.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** a sendorder case whose reader is slow; measure
  Windows 11. **Done when:** it gets every byte Windows 11 delivers.

- **From about the seventh download at once, a connection gets a 4 KB window. OPEN** (2026-12-27). The first
  ones take a third of what is left each. With a 50 ms round trip twelve downloads took 85 s on e1000 while
  most of its 256 buffers were free, though one of the first was done in 9 s (`20261227-055726-vQa2H4`);
  without delay they take 10.5 s. The old driver needed longer than that for one.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** a minimum that depends on the ring. **Done when:**
  twelve at once with 50 ms take half as long on e1000, and no segment is sent twice.

- **virtio-net holds 64 received frames; QEMU's queue takes 256. OPEN** (2026-12-27). So a connection's
  window on virtio is at most 23 KB, against 64 KB on e1000, and a download with a 50 ms round trip takes
  14 s instead of 3. With 256 the kernel stack overflowed in netstack's self-test (BUGCHECK 0x50,
  `20261227-013416-dTqfqN`): virtio-drivers 0.13 keeps the queue's shadow descriptors in an array by value and
  builds it on the stack.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** put the array on the heap in the crate (and offer
  that upstream). **Done when:** virtio has 256 receive buffers and the net suite passes on amd64 and arm64.

- **Connections that programs in vibeos accept have 2 KB buffers. OPEN** (2026-12-27, read in the code, not
  measured). `SHADOW_BUF` in netstack's `tditrans.rs`: a server running in vibeos sends and receives at most
  2 KB per round trip. The buffers exist for every place in the backlog, so they can't simply be larger.
  The remote desktop server (10g) needs about 64 KB: at 50 ms it gets 40 KB/s now, and dragging a window takes 550 to 930 KB/s
  ([`rdp-server-design.md`](../engineering/rdp-server-design.md), "Traffic").
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** measure a download from httpd in the guest with
  50 ms. **Done when:** an accepted connection gets buffers like one that connects.
  **Order:** first rustconv-speedrun's change to how afd resizes a socket's buffers, then the larger buffers.

- **arm64: programs can't ask which instructions the processor has. OPEN** (2026-12-31, read in the code). Our amd64 kernel fills
  `ProcessorFeatures` in the shared user page (`ke/amd64/kiinit.rs`); no arm64 code that does it was found, so `IsProcessorFeaturePresent` says no to
  everything. Rust's std and other programs ask there for AES and SHA-2 (`PF_ARM_V8_CRYPTO_INSTRUCTIONS_AVAILABLE`) and stay with
  slower code. **Owner:** rpi-bringup, after the current leak and callback work. **Plan:** this entry. **Next:** fill the table from the ID registers, with what all
  processors have in common. **Done when:** a program prints the same answers as Windows 11 on arm64 for the same processor
  features, or matches the ID registers where no such machine is at hand.

- **The Pi's hardware random generator isn't used. OPEN** (2026-12-31, read in the code). ksecdd takes its seed from the processor's random
  instructions if there are any, and from timer jitter and system state (`ksecdd-rust/src/entropy.rs`). By their documentation the
  processors of the Pi 4 and the Pi 5 don't have the instructions, but both boards have a separate generator.
  **Owner:** rpi-bringup, after the current leak and callback work and before step 4 of the RDP plan
  ([`rdp-server-design.md`](../engineering/rdp-server-design.md)), whose service makes its own key. **Plan:** this entry. **Next:** read the
  `[KSEC-RNG] seeded: hw=N` line on both boards, then add the generator, or the firmware's `EFI_RNG_PROTOCOL` if it has one, to the seed.
  **Done when:** both boards log bytes from it at the first seed.

- **`SendARP` always fails. OPEN** (2026-12-31, read in the code; `iphlpapi_apitest` `SendARP`, 69 checks). iphlpapi asks the
  network driver with `IOCTL_QUERY_IP_HW_ADDRESS`; the C driver answered it (`DispTdiQueryIpHwAddress` at `5213cf717cf`), netstack
  doesn't know it. Network scanners get no hardware addresses, and our DHCP client takes every 169.254 address it picks as unused.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** answer the request in netstack: the card's own address, otherwise an ARP
  request with a time limit. **Done when:** the subtest passes, and the DHCP client avoids an address that another machine has.

- **Socket buffer sizes set before `connect` have no effect for TCP. OPEN** (2026-12-31, read in the code; `afd_apitest`
  `windowsize`). afd accepts them only on a connected socket, while `setsockopt` reports success. For `SO_RCVBUF` msafd also writes
  its limit of 8 KB into the caller's own value, which crashes a program that keeps it in read-only memory. The C does the same.
  **Owner:** rustconv-speedrun, after the change to how afd resizes a socket's buffers. **Plan:** this entry. **Next:** keep the size
  until the socket connects, and use a copy of the value. **Done when:** a size set before `connect` holds afterwards.

- **The first https download after a boot pauses 4 to 9 s. OPEN** (2026-12-27). On the wire the TLS handshake
  is finished and the guest sends nothing for that long before its request (httpsget, amd64 and arm64, every
  boot, e.g. `20261226-224444-wVrOlJ`); later rounds don't pause.
  **Owner:** none. **Plan:** this entry. **Next:** see where the thread is in that time (wininet's
  certificate check in crypt32 is the first suspect, not shown). **Done when:** the cause is known and the first
  https request goes out within a second.

- **httpsget: the first download gets no answer (FLAKE, count 1, seen 2026-12-26).** arm64 under TCG, 2 CPUs,
  run 20261226-185536-WhThQF, kernel a9f092a3138: `http round 1: no answer, err=12030 after 60390ms`. The guest's
  log shows the connection to 10.0.2.2:18080 established, but the server on the host never logged that request.
  The nine downloads after it were complete, and so were all ten in each of the five other boots of the same
  comparison. Whether the request left the guest isn't known.
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** on the next hit, capture the network traffic of the first
  connection (QEMU's `filter-dump`). **Done when:** it is known who loses the request, and it is fixed.

- **Windows-host QEMU launch fails all three attempts: conformance `L:no-guest-serial`, smoke
  `LAUNCH_FAIL` (FLAKE, host side, partly fixed 2026-10-11).** About 4% of conformance rounds
  over 10-10/11 (10 artifacts under `~/vibeos-flake-farm/fails/auto/*L_no-guest-serial`, every
  one `handshake_seconds` 15.00x with `UtilAcceptVsock: accept4 failed 110`). The guest never
  ran: WSL interop did not start `qemu-system-*.exe`. Fixed: retries shared a staging dir
  (attempt 2 died on attempt 1's still-open files), and an unconfirmed kill dropped the VM's
  lock, which leaked nine qemu.exe processes (about four cores, some for eight days; killed
  with the new `kill --stale`). OPEN: why one round's three attempts all fail while other
  launches in the same minute succeed. Field manual: "`L:no-guest-serial`: the guest never ran".
  **Owner:** none. **Plan:** this entry. **Next:** log the WSL interop state when all three attempts of a round fail. **Done when:** the launch failure is explained, and such rounds stop.

- **kmtest ExTimer.c:136, "Incorrect count of TimerApcRoutine calls: 0, should be 1" (FLAKE, first seen
  2026-12-24).** arm64 conformance in gate 523, run 20261224-091622-a2oT6l; the repeat passed. Likely
  reason, not proven: the timer is signalled first, and its DPC queues the APC only after that, so with
  several processors the waiting thread can count 0 calls and cancel the timer in between.
  Rate on arm64 under TCG with 2 CPUs and a busy host (2026-12-26, 20 runs per boot): 1 of 80 with the
  kernel at 94784e3a8fc (runs rkmZP9, rh3x33, G6OVAv, 2Ux6bF), 0 of 80 with the DPC changes on top, taken
  before they were committed (W7LhKT, LZAD49, Vo9HPb, 5Q7Khb), which failed once in an earlier run (NXDogy).
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** find out whether Windows 11 has
  the same order. If it does, the test must wait for the APC; if not, the kernel is wrong. **Done when:** the
  order is known and the test or the kernel follows it.
- **`apc32.exe` rung 4 "APC to a waiting thread lost" (FLAKE, open).** The WoW64 ladder's
  32-bit APC guest sometimes sees an APC queued to a thread in an alertable wait never run:
  the sleeper returns 0 and the guest exits 0xBA41. Seen 2026-10-10 in one amd64 queue gate
  (`queue-batch-01791615634859147470`, rejecting a89a87f06a30), and twice on arm64 in
  `flake-report`; the same tree then passed 6/6 `smoke --arch amd64 --ladder`, and the rung
  passed in 128 other gate boots. 2026-10-16: the only artifact
  (`fails/auto/20261010-031022-9huqnnxb-smoke-amd64-LADDER_FAIL`) shows exit `Code` 0, i.e.
  the 10 s join TIMED OUT with the sleeper still asleep. That fits a lost APC but equally an
  APC queued before the sleeper's routine started: thread init delivers it (rung 5), and
  SleepEx then sleeps 30 s. The old rung slept 200 ms and hoped, on a boot busy with PnP
  installs. The kernel's insert/wait pair serializes on the dispatcher lock (no window found
  by reading). Forcing the start race (no head start) passed 3/3, so it is NOT proven.
  The rung now waits for the sleeper's routine to signal before queueing, and on failure
  prints whether it started, the join result and `APCs run`. **Next hit: `APCs run 0` with
  a started sleeper = a real lost APC (kernel); anything else names the test.**
  **Owner:** none. **Plan:** this entry. **Next:** on the next hit, read `APCs run` and whether the sleeper had started. **Done when:** a hit is explained and fixed in the kernel or the test.

- **ntkrnl-sys `PCI_COMMON_CONFIG` has no header fields (OPEN, owed).** bindgen dropped the
  `PCI_COMMON_HEADER DUMMYSTRUCTNAME;` member, leaving a 192-byte `{ DeviceSpecific }` and a
  `size_of == 192` assertion that checks the wrong layout. Every user works around it
  (pci-rust's own struct, hal-rust's alias, e1000-rust reads the header type, atapi-legacy,
  acpi). The fix is running `bindgen_ms_anon_members.py` in ntkrnl-sys's own generation and
  deleting the workarounds.
  **Owner:** none. **Plan:** [bindgen-consolidation-plan.md](../engineering/bindgen-consolidation-plan.md). **Next:** run `bindgen_ms_anon_members.py` in ntkrnl-sys's generation. **Done when:** `_PCI_COMMON_CONFIG` has its header fields, its size check is corrected and the workarounds are gone.

- **Unattended install from the bootcd (`vibeos-cli install-smoke --arch amd64-bios`)**
  (PASSING 2026-10-09, ~10 min: CD -> text setup -> reboot -> GUI setup -> reboot -> Explorer). New gate: `bootcdregtest.iso` installs onto a blank disk, then
  the disk boots alone to Explorer (`tests/qemu/test_install.py`). Its first runs found, in order, every
  step of setup broken, all fixed: the setup loader's `RtlStringCbPrintfW` stub (every boot
  driver registered as `"%S\%S"`, then a `len - 4` panic); txtsetup.sif listing pruned
  drivers (sacdrv/isapnp/floppy, a "Cannot load boot driver" message box); usetup's cabinet
  header stride, CFFILE walk and over-dereferenced language list (smss.exe AV, 0x71); a
  bitwise `!Success` that quit every install; fastfat's `FlagOn` read as a byte (no volume
  lock, so no chkdsk); Mm extending files with info class 2 instead of 20 (all 964 copied files
  lost); disk.sys's persistent-SRB flag cast to `u16` (0xC2 on the first flush); `CmLoadKey`'s
  check flag 1 for 2 (every hive REGISTRY_CORRUPT); cmlib's permuted KEY_HIVE_EXIT/ENTRY (0x1E
  on hive unload); a special APC dereferencing its NULL NormalContext (0x1E at reboot); and the
  cargo-built smss/csrss/winlogon missing from reactos.cab (an installed system would have
  none); txtsetup.sif's display rows still naming the pruned VGA miniports (setup stopped at
  "failed to update display registry settings" behind an ENTER prompt; usetup now prints every
  popup to the debug port and the test fails on it); and po's volume flush taking
  `CONTAINING_RECORD` at offset 0 for the extension's last field (0x1E at setup's reboot);
  `IoShutdownSystem` moving its initialized KEVENT (0x109 at the reboot); `usbxhci`/`fltmgr`
  never copied to the disk (a "Cannot load boot driver" box on the first installed boot);
  i386/amd64 `MmDeleteVirtualMapping` reading the dirty bit from the PTE it had just zeroed
  (every file written through a mapping -- all 984 cab-extracted files -- was zero-filled);
  po treating every reboot as a power-off (POWER_ACTION 5/6 swapped); and ntkrnl-sys's
  `IS_DIRTY_SSE` testing a share-count bit, so `MiShutdownSystem` looped forever.
  Text-mode setup runs to "installation succeeded", and the installed disk boots on its own
  to winlogon, GUI setup and Explorer (run 32). Each class has a `vibeos-cli check` scanner now (see the field manual). Trying the
  install with 2 GB also found the amd64 BIOS loader triple-faulting with more than ~1 GB of
  RAM (its page lookup table placed past the 1 GiB it maps; `bios-boot.md`), fixed.
  Setup's reboot now completes (run 39), and the installed disk's first boot reaches
  winlogon, GUI setup and Explorer. GUI setup then stopped at "InitializeProfiles() failed":
  userenv loaded the profiles path into the wrong buffer, copied the profile name into the
  wrong one, and used a local `IDS_PROFILEPATH = 0` (resources.h: 1) -- all three fixed.
  GUI setup then got further: kernel32's `FindFirstFileW("*.*")` failed on every empty
  directory (a narrow `b"*.*"` compared with a UTF-16 pattern), so CopySystemProfile failed.
  Once setup finished, its reboot did nothing, because **no Win32 shutdown, reboot or logoff
  worked anywhere**. winsrv's hand-copied `USERTHREADINFOCLASS` made `ExitWindowsEx` fail,
  and this fork's winlogon never created its SAS window, so win32k's `LN_LOGOFF` went nowhere
  (field manual: "`ExitWindowsEx` returns TRUE and nothing shuts down"). With both fixed, GUI
  setup reboots the machine itself (run 49). The second installed boot then hit boot-start
  INF services for drivers setup never copied (machine.inf `isapnp`, hdc.inf `atapi`).
  Both fixed; the full run passes twice in a row (runs 50 and the `install-smoke` verb).
  **UEFI installs (2026-10-09): amd64-uefi PASSES** (`install-smoke --arch amd64-uefi`, 11m45s):
  setup now installs uefildr.efi as `\EFI\BOOT\BOOT<arch>.EFI` when the loader block says
  UEFI. That needed the firmware type to exist at all (rosload never set `BootViaEFI`; the
  kernel now answers `SystemBootEnvironmentInformation`), a system disk with no BIOS
  numbering, and a `multi()` ARC path uefildr can open. **i386-uefi is OWED**: it reaches the
  end of the file copy (after fixing classpnp's empty `MmPrepareMdlForReuse`, which leaked
  every split transfer's PTEs into a 0x3F, and txtsetup naming HALs this tree never builds),
  then setup's registry flush faults: inside fastfat's `__finally` for
  `FatCommonFlushBuffers` (sehtry.c's `RtlSehTryFinally` → `call_finally`), `ebp` comes back
  holding a code address and execution lands on the stack (Eip = a stack address, then
  0x23 from `FatExceptionFilter`). i386-only (amd64 runs the same flush). Ruled out with
  tripwires: the SEH trampolines' bodies (callee-saved regs incl. ebp intact), every
  `IofCallDriver` dispatch and completion routine (no esp drift), and Rust↔C stub link
  conventions. The diagnostics are `~/vibeos-rust-staging/i386-flush-ebp-diag.patch`.
  Still owed besides: deciding whether install-smoke joins a scheduled run (its own verb,
  ~10 min, not a gate stage). It should include `--target nvme`: from 18 to 31 December a system
  installed on an NVMe disk stopped at 0x7B, and only that run shows it (the gate's installs use
  an IDE disk, and the NVMe disk of `--decoy nvme` isn't the one that boots). arm64 needs a non-IDE disk layout first.
  **amd64-uefi took 42-50 min from 2026-10-15; FIXED 2026-12-23, 7m31s**
  (`20261223-152453-TZpoXU`; text setup 3 min, from 35). 95% of the CPU samples in setup's stalls
  were in blue.sys, filling the text screen. It programs an 80x50 text mode and then believed the
  VGA registers, which under UEFI's 1280x800 graphics mode say 160x800: 32 times the cells, far
  past the end of the text memory. It now uses the size of the mode it programmed.
  **Owner:** none. **Plan:** this entry. **Next:** decide whether install-smoke joins a scheduled run. **Done when:** arm64 has a disk layout and the schedule is decided. (i386-uefi was dropped with the i386 boot: `qemu/start.sh:62` refuses it.)
- **No gate lane runs the NMI test (OPEN, filed 2026-12-25).** `tests/qemu/test_nmi.py` checks that an NMI nobody claims ends in bugcheck 0x80 on amd64, with 1 and 4 processors. It only runs by hand, so a regression would go unnoticed. Not tried either: an attached debugger, a real machine. The fix itself is in `known-bugs-closed.md`.
  **Owner:** fex. **Plan:** this entry. **Next:** measure how long the test takes, then propose a gate lane for it to merge-integrator. **Done when:** a gate lane runs it on amd64.
- **A window on a desktop that isn't shown still draws on the screen (OPEN, found 2026-12-24).** In the
  arm64 gate pictures a coloured line lies across Notepad at rows 318-322; sometimes msgina's whole
  logon status dialog is there (rows 213-322). Earliest evidence of the line alone:
  20261222-010316-55Rpt1, smoke-arm64-a1. **Cause not reproduced yet:** msgina repaints that line from
  a 20 ms timer (msgina-rust gui.rs) on the Winlogon desktop, after the switch to Default. The fix
  belongs in win32k, not in msgina's timer.
  **Owner:** rpi-bringup. **Plan:** this entry. **Next:** a window that repaints on a timer on a second
  desktop, then a switch away from it. **Done when:** no pixel of it reaches the screen.
- **A flush can report success although a page was not written (OPEN; the FAT part is fixed 2026-12-26).**
  `FlushFileBuffers` left a grown file's new clusters out of the FAT on the disk, so a power cut could cut
  the file off, the registry's hives included. Four causes. Three were in fastfat and are fixed:
  `FatFlushFat` asked Cc for pages that still have a Bcb, and Cc frees a Bcb with its last unpin; a
  sector left `DirtyFatMcb` after its write, and took the note of a change made meanwhile along; a page
  was marked dirty before the change, so a write in between made it clean again. A flush now also waits
  for FAT writes that began before it.
  Test: threads extend and flush files on four FAT volumes (amd64), every write is recorded at the
  virtual disk, and each file is checked there as of the last disk flush. Incomplete before the last two
  fixes: 59 of 10232 flushes (1 processor), 49 of 11927 (2 processors), 228 of 12134 (2 processors, 8
  threads for each volume). After: 0 of 9892, 0 of 9918, 0 of 10428, three runs each.
  **Open, in Mm:** `MmFlushSegment` drops the error when the disk rejects a write. (Since batch 540 it waits
  for a page that is being written at that moment; before, it skipped it.) No incomplete file in the test came from it. "Text setup leaves the
  installed FAT short of a cluster chain" may have had the same cause; not checked.
  **Owner:** fex. **Next:** branch `fat-flush` (Mm waits for the page and passes errors on), and this test
  in the repository. **Done when:** a rejected write makes the flush of any file fail, and the test in the
  repository demands 0.
- **On arm64, SysWOW64 lacks most of the system's 32-bit programs (OPEN, found 2026-12-27; owner:
  upstream-sync, until fex takes it).** The arm64 image has 16 programs there, most of them test guests; amd64's has
  137. A 32-bit program that starts `at.exe`, `reg.exe` or `regsvr32.exe` by name gets ERROR_FILE_NOT_FOUND
  (`cmd.exe` is there). `qemu/mkramdisk.sh` stages the DLL closure and a list of its own, while amd64's set
  comes from `system32_twins` (`tools/vibeos-build/src/payload_closure.rs`). The 124 programs of amd64's
  media list are 46 MB without debug data, and the arm64 image is a RAM disk, so that memory is gone at
  run time. **Next:** decide between all of them and a chosen few, then take the list from `system32_twins`.
  **Done when:** a 32-bit program on arm64 starts `at.exe` from SysWOW64 (then the suite apilayout32 no longer
  needs its own copy).
- **On arm64, each ended thread of a 32-bit program keeps about 1.1 MB (OPEN, found 2026-12-26; owner:
  fex).** Seven blocks stay per thread, 1.13 MB committed and 1.2 GB reserved, whether it returned or was
  terminated; after 100 threads free commit fell from 149,856 K to 33,596 K (payload thrloss, run
  `20261226-082922-m24gWB-smoke-arm64`; Windows 11 keeps nothing after a normal end). Cause, from
  reading: FEX frees a thread's memory in `BTCpuThreadTerm`, and our wow64 never looks that function up or
  calls it. The two 1 MB blocks are the thread's stacks, which have nothing to do with FEX: on
  amd64 a 32-bit thread's stack stays too (conformance). **Next:** wow64 calls `BTCpuThreadTerm` before it ends
  a thread of its own process. **Done when:** thrloss keeps nothing per thread after a normal end on arm64.
  Until this is fixed, the payload `ssekeep` stops on arm64 before these lines, which have never been
  graded there (run `20261226-043349-3uyLON`): suspend and resume; x87 word after a changing APC; x87
  word after a changing callback; MXCSR after a changing APC; MXCSR after a changing callback; control
  words, APC; control words, sent message; control words, kernel callback; control words, callback
  after a wait. Run them as part of the fix: `tools/payloads/ssekeep/build.sh`, then
  `VIBEOS_FEX=1 VIBEOS_PAYLOAD=ssekeep ./vibeos-cli build --arch arm64` and
  `./vibeos-cli smoke --arch arm64 --payload ssekeep`.
- **A failed disk write can trip an assert in classpnp (OPEN, found 2026-12-26).** `xferpkt.rs:1276`: a
  finished packet's sense buffer is not its own. Seen only with 2 processors, after a test host had begun
  to reject writes. Comes with the FAT driver from before the flush fix (2 of 3 runs) as well as with
  the fixed one (2 of 9). Suspected, from the code: scsiport swaps the pointer for its own and
  restores it from `SaveSenseRequest`, which two requests may share for a moment.
  **Owner:** fex. **Next:** log which packet the pointer belongs to. **Done when:** the cause is shown and
  30 runs with rejected writes have no assert.
- **A registry hive caught in mid-write isn't recovered from its log (OPEN, found by reading 2026-12-26;
  analyst, control-plane, fex).** amd64: the kernel's recovery (`HvpRecoverHeaderFromLog`,
  `HvpRecoverDataFromLog` in cmlib-rust `hiveinit.rs`) is compiled out, as in the C, so SOFTWARE, DEFAULT,
  SAM or SECURITY with an unfinished write is refused with STATUS_REGISTRY_CORRUPT. arm64 has it, but
  takes the blocks at 1024 and reads 512 bytes of bitmap, which only fits 508 blocks; an installed
  SOFTWARE has 1047, with its blocks at 2048. freeldr (`registry.rs`) refuses every log: wrong file type,
  offset, signature and dirty mark. **Don't correct those four alone:** the running system keeps SYSTEM.ALT
  instead of SYSTEM.LOG, so that log is from text setup, and freeldr tries it before SYSTEM.ALT without
  comparing time stamp or sequence. It would put setup's blocks into the hive.
  **Owner:** fex. **Next:** one function in cmlib for the bitmap's size and the blocks' place, for the writer
  and both readers; a log that is too short or doesn't belong to the hive is refused; recovery on amd64.
  **Done when:** a host test recovers logs of the real writer (below and above 508 blocks, cut off, stale), and
  a guest boots with the right values after SYSTEM and SOFTWARE were cut in mid-write.
- **A dirty disk is checked at boot, but not repaired (OPEN, found 2026-12-24).** BootExecute is
  `autocheck autochk *`. A clean FAT volume adds no measurable time; a dirty one is read whole and
  reported on, and nothing on it is changed (fresh install, 1685 files: about 4 s). Volumes that are
  not FAT get one line. fastfat keeps the dirty bit until a repair clears it, so after one power cut
  this happens at every boot. `chkdsk` without `/F` exits with 0 even when it finds damage.
  **Repairs** need a volume that can be locked: `chkdsk D: /F` makes all of them, `autochk /R *` only
  those that lose nothing (lost clusters become files, a broken FAT copy is replaced, the free count,
  the dirty bit). Before its first write it sets bit 7 beside the dirty bit, "tried"; a volume that
  still has it is reported on and left alone.
  C: can't be locked, so autochk first looks without writing. If a repair is due and loses nothing,
  fastfat flushes and stops writing (`write_stop.rs`), autochk looks again, repairs, reads all of it
  back and restarts the machine. No restart without the mark on the disk, so it can't go round.
  Tried with `/R` in one boot (amd64, 2026-12-25) on eight 64 MB partitions: dirty bit, free count and
  lost clusters were repaired, fsck.fat was satisfied, the lost file came back whole; clean,
  cross-linked, differing FATs, tried before and NTFS got no write at all. Without `/R` nothing was
  written anywhere. C: of a fresh install, also with `/R`: dirty bit and lost clusters were repaired,
  the machine restarted and reached the desktop; clean, cross-linked and tried before went on to the
  desktop without a restart. QEMU's disk saw mark, flush, repairs, flush, clean boot sector, flush.
  From those recorded writes, every state that a power cut during the repair can leave was built (28
  for the two repairs of C:): each was untouched, marked as tried, or sound. An install with uniata
  from before its flush fix sent none of the flushes, and 3 of 24 states claimed to be clean and
  weren't: the order rests on a disk driver that flushes.
  Host tests (vfatlib-difftest) fail every single write and read in turn, and do the power cuts too.
  The entry's first test had set the wrong mark: what counts is bit 0 of byte 0x41 (FAT32) or 0x25
  (FAT12/16) of the boot sector, not the "clean" bits in the FATs.
  A first try at power cuts under a write load says nothing yet about repairs: of 80 states 79 were
  damaged in ways that are only reported, mostly by the open part of the FlushFileBuffers entry above.
  **Owner:** fex. **Plan:** this entry. **Next:** once that is fixed, cut the power under a write load
  many times, repair, and compare the files that weren't being written. **Done when:** that has lost
  no file and the user has decided whether repairs are on by default.

- **amd64: one BUGCHECK 0x1E (c0000006) creating a process** (FIX LANDED, NOT YET REPRODUCED,
  2026-10-08; seen once in eight `modrun` boots, `/tmp/vibeos-cli/20261007-225948-ecqnwhgp-smoke-amd64`).
  Symbolicated against the kernel that booted (flake-farm `kernels/2d34ef08c870`), the fault is
  `PspCreateProcess -> MmCreatePeb -> RtlImageNtHeader`, an in-page error on the new image's
  header; the earlier "MiAllocatePagesForMdl" came from symbolicating a later build. The
  translated `MmNotPresentFaultSectionView` turned a page-in's STATUS_NO_MEMORY (which
  MmAccessFault retries) into STATUS_IN_PAGE_ERROR, and MmCreatePeb had dropped the C's SEH
  around the header read; both fixed. A recurrence now prints `[MM] Failed to page data in!
  st=...` with the real status instead of bugchecking.
  **Owner:** none. **Plan:** this entry. **Next:** run repeated `modrun` boots on master, which has both
  fixes (`460f52664fb`), and search the logs for `[MM] Failed to page data in!`. **Done when:** that
  message appears without a bugcheck, or an agreed number of boots stays clean.
- **Pi 4: an 8 MiB TCP echo stalls a few KiB short, and the echo listener then stops
  accepting** (OPEN, 2026-10-09). Polled GENET and interrupt-driven GENET both fail it
  (1 MiB passes on both); the GEM on the Pi 5 passes 8 MiB. After the stall pings still
  answer, but a new connection to :7777 times out. Not the interrupt path, then: suspect
  GENET RX drops under a 1 Gb/s burst (256-entry ring, no drop counter read yet) plus the
  echo socket not re-listening after an aborted connection (netstack engine.rs).
  **Owner:** none. **Plan:** this entry. **Next:** read GENET's RX drop counter during an 8 MiB echo. **Done when:** 8 MiB echoes back intact and :7777 accepts a new connection afterwards.
- **Crates re-declare their own functions in `extern` blocks, which hides type mismatches from rustc
  (OPEN, owed; split 2026-12-25 from the closed "FAT file dates showed as 01/01/1601").** 13,141 such
  declarations across 104 crates when counted on 2026-10-08. Converting them to `crate::` imports, as was done
  for fastfat's timesup, is the fix. Field manual, "An `extern` declaration for a symbol YOUR OWN CRATE
  defines". **Owner:** none. **Plan:** this entry. **Next:** run `tools/codegen extern-to-use --census` and
  convert crates to `crate::` imports. **Done when:** the census shows no crate re-declaring its own functions,
  and a lint keeps it so.

- **arm64: keystrokes sent through QMP to the default virtio keyboard do not reach the
  desktop's windows** (OPEN, 2026-10-06, seen while gating nvme.sys). On a quiet arm64 boot,
  Win+R opened no Run dialog and typed text never appeared in the focused Notepad, while
  `[ARM64INPUT] KBD-DELIVERED` (a one-shot oracle, so it proves only the first key) and
  `[WIN32K] RIT first keyboard input` both fired. The same keystrokes through the xHCI rig's
  USB keyboard (`VIBEOS_QEMU_XHCI=1`, which drops the virtio devices) work, so
  `tests/qemu/test_nvme.py` types that way on arm64. Not yet narrowed: whether keys after
  the first leave arm64input at all. Row 10a's migration to USB HID input would retire the
  path; until then a person typing into an arm64 QEMU window likely hits the same wall.
  **Owner:** none. **Plan:** this entry. **Next:** log every key arm64input delivers, to see whether any after the first leaves the driver. **Done when:** Win+R and typed text work on arm64 with the default keyboard, or USB HID replaces that path.

- **Stock x86-64 apps run under FEX on arm64** (2026-10-08). The `appstorm64` payload sweeps the
  stock amd64 build of ~40 apps and applets as x86-64 guests. 25 pass, each verified to be an
  x86-64 process. Later the same day rapps and iexplore pass too (an unstaged rsaenh), and
  control.exe and the applets turned out slow, not hung, once appstorm could sample x86-64
  threads. Since then the taskmgr close deadlock is fixed, and so is the 0x7A on an exhausted
  machine (it now retries). Per-syscall cost is cut to about native (2026-10-11: the cnt CRT's
  memset/memcpy were unoptimised byte loops). Windows-style commit accounting landed (2026-10-12,
  `ARM3/commit.rs`), with vendored FEX committing memory on first touch. cleanmgr opens once
  msvfw32 is staged. **Owed:**
  - a full sweep on a quiet host;
  - free RAM still drifts ~70 MB across a sweep, in memory commit accounting does not track
    (image pages, cache, pool);
  - done 2026-10-17: copy-on-write image pages, PEB/TEB and paged pool are charged (`ARM3/commit.rs`);
  - done 2026-10-17 to 11-06: the cnt CRT's string scans (`wcslen`, `strlen` and the rest) are asm;
  - win32k callbacks cost ~2x native under FEX;
  - done: the gate boots FEX guests in its `ladder:arm64-fex` stage whenever it builds all three
    arches. A narrower gate skips it, so run the ladder by hand then.

  See `../engineering/wow64-x64-guest-design.md`. Two arm64 kernel
  paging bugs it found are fixed: Access-Flag livelock, and written pages paged out as clean.
  **Owner:** none. **Plan:** [wow64-x64-guest-design.md](../engineering/wow64-x64-guest-design.md). **Next:** run the full `appstorm64` sweep on a quiet host. **Done when:** the sweep passes, and the free-RAM drift and callback cost are fixed or accepted.
- **Explorer crashed on Enter in a Start menu with nothing selected** (FIXED 2026-10-06,
  an upstream ReactOS defect). Ctrl+Esc opens the menu with no hot item, and
  `CMenuBand::_MenuItemSelect(MPOS_EXECUTE)` calls through a NULL `m_hotBar`; the Rust now
  ignores that Enter, as Windows does. **Still a gap:** letter mnemonics (R for Run…) do
  nothing in the Start menu. The C++ never handled them either.
  **Owner:** none. **Plan:** this entry. **Next:** handle letter keys in menuband-rust; only the mnemonics are left. **Done when:** R opens Run from the Start menu, as on Windows.
- **Pi 4 (real hardware): a loopback UDP `sendto()` never returned** (FIXED 2026-10-04,
  `e0674df2c66`). With no NIC netstack drives, the engine worker exited while TDI kept pending
  IRPs into its dead inbox. They now fail fast with STATUS_NETWORK_UNREACHABLE. QEMU never showed
  it because every smoke boot has QEMU's default NIC. **Still owed:** loopback with no NIC fails
  rather than WORKS (Windows always has a loopback interface). That wants a smoltcp loopback
  device in the engine, worth doing alongside the Pi's GENET driver.
  **Owner:** none. **Plan:** this entry. **Next:** add a loopback device to netstack's engine that runs with no NIC; only this is owed. **Done when:** a loopback send and receive works with no driven NIC.
- **A folder moved to another folder stays half moved when its own first cluster can't be read
  (OPEN, found 2026-12-27).** `FatSetRenameInfo` writes the entry in the new parent and deletes the
  old one before it reads the page with the folder's `..`. If that read fails, the program gets
  `ERROR_IO_DEVICE`, but the folder is in its new place and `..` still points to the old parent
  (`fsck.fat`: "Invalid '..' entry in the second slot"). Its files are there. fileinfo.c has the same
  order. Seen on amd64, FAT32, with a disk that refuses reads of that one cluster.
  **Owner:** fex. **Plan:** this entry. **Next:** read and pin the `..` page before the first entry
  changes. **Done when:** the same test leaves the folder in the old place and `fsck.fat -n` finds
  nothing.

- **A deleted file can stay behind empty when memory runs out (OPEN, found 2026-12-27).** FASTFAT
  frees a deleted file's clusters when its last handle closes, too late to report an error. If the
  memory for that is refused, the entry stays with size 0 and keeps its clusters (`fsck.fat`:
  "File size is 0 bytes, cluster chain length is > 0 bytes"). cleanup.c accepts it too. Seen on
  amd64 with run list allocations refused on purpose, on FAT12, FAT16 and FAT32.
  **Owner:** fex. **Plan:** this entry. **Next:** get that memory while the delete can still be
  refused. **Done when:** the same run ends with the file gone or the delete refused, and
  `fsck.fat -n` finds nothing.

- **fastfat: the free-dirent bitmap goes stale, then every create in that directory raises
  STATUS_FILE_CORRUPT_ERROR** (OPEN, 2026-10-04). Wine's ole32 `storage32` test (olewinetest
  payload, amd64) drives about 100,000 raises in 120 s. They are caught, so the test times out
  rather than crashing, but the files are never created.
  - Raiser: `FatCreateNewDirent`'s "assert that the dirents are in fact unused" check
    (dirsup.rs:396). `FreeDirentBitmap` calls a slot free that is in use on disk.
  - `FatCreateNewDirent` and `FatDeleteDirent` both read faithful to dirsup.c. The suspect is
    another path that writes a dirent without setting its bit: rename, tunnelling, or the
    rescan.
  - Found with `RtlRaiseStatus`'s new backtrace (image base + RVA per frame). For an amd64
    kernel frame, symbolize against `ntkrnlmp.exe`.
  **Owner:** fex. **Plan:** this entry. **Next:** log each dirent write whose bitmap bit is not set, starting with rename, tunnelling and rescan. **Done when:** ole32 `storage32` creates its files with no STATUS_FILE_CORRUPT_ERROR raises.
- **rostests i386 build: 5 targets fail under llvm-mingw** (OPEN, 2026-10-04). After the
  shell32/shlwapi/ole32 export fixes (`--rostests`, `ninja -k 0`): `dllimport_test.dll`
  (lld: framedyn `CHString` "should not refer to special section 0"), `menuaccels.rc` (llvm-rc
  rejects its ACCELERATORS statement), `interop_unittest` LocaleTests.cpp (libc++ `<__locale>`
  `enum result { ok, ... }` collides with the test `ok` macro), `wine.combase.test.dll`
  (`-llibcombase` not found), `user32_winetest` monitor.c (`ddk/d3dkmthk.h` not on its include
  path; it lives in sdk/include/wine/ddk). Two have source fixes since: LocaleTests.cpp
  (`b8a13801cbb`) and monitor.c (`f037ae0c574`). The other three are not re-checked.
  **Owner:** none. **Plan:** this entry. **Next:** rebuild with `--rostests` and `ninja -k 0` to see which of the last three still fail. **Done when:** the i386 rostests build has no failed target.
- **ucrtbase's ~70 C99 math stubs** (FIXED, 2026-10-03): `acosh` ... `trunc`, their `f`
  forms, `_fpclassf`, `_dpcomp`/`_fdpcomp`, `_Cbuild`/`creal` are `ucrt-rust/src/c99math.rs`
  -- the algorithms from the `libm` crate (musl's, MIT; the code Wine itself runs), the UCRT
  errno contract ours. Graded by `tools/payloads/c99math` (value vs glibc within a stated ulp
  budget, errno vs Wine's tables) on all three arches. Two things it took: i386 ucrtbase moved
  to the SSE2 baseline (libm cannot compile under `-sse`), which in turn exposed
  `sdk/lib/crt`'s x87-only i386 `_control87`/`_statusfp`/`_clearfp` -- replaced by Wine's
  both-unit versions in `fenv.rs`; and `rint`/`nearbyint` on arm64 are `frintx`/`frinti`,
  because `libm` ignores rounding modes. `pow`/`exp`/`log`/`exp2`/`log2` (and f32 forms) come
  from `sdk/lib/rust/musl-math` instead of `libm` -- a port of musl's current algorithms,
  bit-exact against the musl C -- because libm's are FreeBSD's older ones (see the field
  manual). i386 msvcrt.dll moved to SSE2 too (2026-10-03), and cnt-rust's exp/log/pow/log10/
  fmod now carry Wine's errno/`_matherr` contract in both CRTs (`__cnt_math_error`). The rest of
  cnt-rust's C89 set (trig, sqrt, ldexp, _logb, ...) got the same contract, and the Bessel
  functions moved onto libm, in `a08453c928c` (2026-10-04). Still `-stub`: the `_d*`/`_fd*` internal helpers
  (`_dexp`, `_dnorm`, `_dpoly`, ...). `_except1` is real since 2026-10-15 (Nmap imports it):
  Wine's ladder in `ucrt-rust/src/fenv/except1.rs`, host-tested. Owner: ucrt-rust.
  **Owner:** ucrt-rust. **Plan:** this entry. **Next:** decide whether `_dexp`, `_dnorm`, `_dpoly` and their float forms are worth writing; only these are left. **Done when:** they have graded bodies, or are recorded as deliberate stubs.
- **arm64 boots the livecd file set and runs first-boot setup** (2026-10-03). arm64's
  media was ~250 hand-staged files against the livecd's ~1100; `qemu/mkramdisk.sh` now lays out
  the same `livecd.<config>.lst` x86's mkisofs reads (tools/ramdisk_tree.py) and arm64 builds
  the same `livecd` target, so `setup -mini` runs on every boot as on x86 (COM registrations,
  Tcpip/Dhcp/Dnscache, device installs). In the same pass arm64 stopped skipping: winlogon's
  RPC server, notifications, GINA and lsass wait; the bulk Start=1 driver load (was a fixed
  three-driver list); `/MININT` (and the kernel now creates `Control\MiniNT`, dropped by the
  port on every arch); the per-arch window-station/desktop security descriptors; bugchecks on
  IoInitSystem/PsInitSystem/SeRmInitPhase1 failure. Bugs the full media exposed, fixed:
  setupapi did not know PROCESSOR_ARCHITECTURE_ARM64; netkvm/e1000 miniports bound under
  netstack (see smoltcp-netstack-design.md M11); fastfat enumeration lost entries
  (`NextVbo` reset per iteration; Marlett never loaded); ks pin lists, fltmgr context
  terminator, pcix power/IPI spins. appstorm arm64: 40/43, cpl-appwiz and cpl-ncpa now pass.
  OPEN:
  - **rapps on arm64**: database download FIXED 2026-10-04 (netprobe payload: DNS, TCP and
    wininet https to rapps.reactos.org, 2.4 MB rappmgr2.cab, VERDICT=PASS). Four layers were
    broken: netstack never published its DHCP DNS servers to `Tcpip\Parameters\Interfaces`
    (iphlpapi found none), smoltcp's single interface-wide ARP silence starved later lookups
    (netstack now warms the router and on-link DNS servers), AFD select wrote poll status
    into the IRP's copy rather than the caller's buffer, ws2_32 dropped `LUP_RETURN_BLOB` so
    gethostbyname got no hostent; and bcrypt's ECDSA was a stub, so Let's Encrypt's chain never
    verified (upstream bcrypt restored over mbedTLS 3.6). SO_RCVTIMEO/SO_SNDTIMEO FIXED 2026-10-04: msafd
    waited forever (upstream's own FIXME; a 3s timeout blocked 9 minutes), and now cancels the
    request and fails with WSAETIMEDOUT (netprobe `rcvtimeo`: 2010ms on all arches). Still
    OPEN: the OK-only error box ignoring WM_CLOSE; smoltcp's ARP silence is still global
    (a per-address limit is a vendor patch, deferred).
  - **arm64 appstorm, 2026-10-04 (after the network fixes; 5 soak boots).** rapps now really
    downloads, which exposed and fixed a netstack bug (TDI IRPs could not be cancelled: BUGCHECK
    0x1E when a socket closed mid-connect, see smoltcp-netstack-design.md). What is left:
    - **rapps "close timeout" while "Updating Database"**: FIXED 2026-10-04, two bugs. (1)
      appstorm judged the startup download dialog; closing it makes rapps start the download
      again from its main window (upstream gui.cpp CheckAvailable), so it never closed in 10s.
      appstorm now waits past that dialog (`wait_past`, ~45s on arm64 TCG) and judges the main
      window. (2) The extraction that then runs crashed: cabinet-rust's `FDINOTIFICATION` lacked
      fdi.h's `pshpack4`, so on 64-bit rapps' fnNotify read `pv` as NULL/garbage. Packed and
      offset-asserted; arm64 rapps now opens "ReactOS Applications Manager" and closes OK.
      Two pre-fix boots hung on the old close path, unexplained: 20261004-161901-c5mgnl_5 went
      silent right after "shot rapps" (likely the garbage-`pv` extraction, unproven), and
      20261004-163220-whatl493 stopped inside appstorm's close-timeout thread dump, after the
      UI thread and before the download thread (blocked in an ntdll syscall), with no
      FAULTLOOP report. Inference, not shown: GetThreadContext waiting on a thread whose
      kernel wait blocks the suspend APC.
    - **Applets open no window: uxtheme reads another property as its WND_DATA** (FIXED
      2026-10-05). `RtlpCheckIntegerAtom` took any name pointer with bits 16-31 clear for an
      integer atom, so once NtAddAtom/NtFindAtom captured names into a pool block at
      `...0000_xxxx`, every new global atom in the boot was `xxxx`. uxtheme's `ux_WndContext`
      then equalled shell32's `CPLFlags` and rundll32 faulted in `OnPostWinPosChanged`
      (cpl-timedate/-access/-inetcpl/-powercfg, dxdiag; about half of arm64 appstorm boots,
      20261005-214751-gc94fnsa and -214756-ypxnsi6z). Fixed in rtl-strings' atom test.
    - **cpl-appwiz then opens no window** (NOT REPRODUCING since 2026-10-04): 0 failures in
      54 consecutive arm64 boots (50 fleet appstorm boots, then 4 runs of `APPSTORM_ONLY=rapps,cpl-appwiz`,
      20261006-143726-b4mar90g). 9 of its 10 recorded failures came straight after a failed
      `rapps` (the "Updating Database" close timeout and error box, both fixed 2026-10-04): rapps
      /appwiz then starts with a broken first instance around. Not the atom bug: at least 5 of
      those 50 boots showed the atom failures (timedate/access/inetcpl/powercfg/dxdiag) and appwiz
      passed in all of them. The one standalone failure, 20261004-173345-lbmi6pz6 (rapps passed
      first; `exit=0x1` is control.exe's, rapps PID 1000 stayed alive with no window), stays
      unexplained; appstorm now dumps rapps' threads, so a recurrence will say where it waits.
    - **DONE 2026-12-07 (vibeos-lint's `scan_struct_vs_clang` compares them with the C; was
      OWED): hand-declared user-mode FFI structs have no layout gate.** `verify_offsets.py`
      covers ntkrnl-sys only; a struct a crate declares by hand (cabinet's FDI types, the
      `IMAGE_*`/`DROPFILES`/`SHFILEINFO` copies in shell32/version/crt-startup) is checked by
      nothing unless someone wrote an `offset_of!` assert. Wanted: the verify_offsets recipe
      (clang offsets with the module's flags -> generated rustc asserts) for user-mode crates.
    - cpl-joy passed every run today.
  - **arm64 `-smp 2`: BUGCHECK 0x1E in `CmpCreateKeyControlBlock`** (FIXED 2026-10-05). Two
    threads setting values under different keys of one hive hold the registry lock only
    shared, so `HvAllocateCell` ran on both CPUs at once: both edited the free lists and both
    could `HvpAddBin`, which reallocates `BlockList`, frees the old one and publishes its own.
    The 0x1E read a garbage `CM_KEY_NODE` (0x0014000000000026; not the KCB hash chain, as first
    written here) while the other CPU looped in `HvFreeCell` on a NULL `BinAddress`. Windows
    serializes this under `CMHIVE.HiveLock`, which ReactOS declares and never takes; cmlib-rust
    now takes it (`hivelock.rs`). Proven with the new `regstress` payload (4 writers resizing
    values and subkeys in one hive, 2 readers verifying self-describing contents): with the lock
    compiled out, 2/2 `-smp 2` boots trip `ASSERT (*Free).Size < 0` and bugcheck 0x50 in
    `HvpAddBin`'s copy of a freed `BlockList`; with it, 0 failures (50,764 writes at `-smp 1`,
    19,733 at `-smp 2`). Artifacts: `~/vibeos-flake-farm/fails/regstress-smp2-20261005/`.
  - **arm64 `-smp 2`: push-lock release livelock** (FIXED 2026-10-05). The port of upstream
    f42ee0e23bb adopted the failed CMPXCHG's value only in the not-Waking arm of
    `ExfReleasePushLock[Shared]`, so a release that found another thread already waking spun
    forever on a stale value. It was the unexplained HANG_TIMEOUT 20261005-002201-1b2o74m7
    (CPU1 in `ExfReleasePushLock+308`) and hung every regstress `-smp 2` boot until fixed.
  - **arm64 `-smp 2` under regstress: user pages lost to a local-only TLB flush** (FIXED
    2026-10-06; it was filed as "timed waits stop expiring", which was wrong). About 1 in 3
    regstress `-smp 2` boots stopped with no further heartbeat. Every failing boot had a user
    access violation in ntdll's heap right after `[REGSTRESS] start` (free entry with `Size`
    0 in `RtlpRemoveFreeBlock`, or a NULL `Flink` in `RtlpInsertFreeBlockHelper`), and no
    passing boot had one. The idle CPUs the hang capture showed were a process stalled
    behind its dead worker, not a timer bug. A probe showed the page under the bad entry
    was 512 of 512 qwords zero, at the guard-entry slot the heap writes just below a
    decommit. Cause: `MiProcessValidPteList` (decommit), `MiDeletePte` (release),
    `MiRemoveMappedPtes` (view unmap) and `MiFlushTbAndCapture` (protect) flushed with
    `KeFlushCurrentTb`, as the C does, so the other CPU kept translating the VA to a frame
    MM had freed. Its writes went to that frame while this CPU recommitted the VA to a zero
    page, and the frame's next owner was overwritten (the BAD_POOL_HEADER 0x19 seen once
    during regstress startup fits this). Fix: those four sites use `KeFlushProcessTb`
    (`tlbi vmalle1is` on arm64, the shootdown broadcast on x86 SMP). Same latent bug on
    amd64/i386 SMP, fixed by the same change. Measured on arm64 regstress `-smp 2`:
    before, 6 of 17 boots failed this way; after, 23 of 24 completed with no heap fault (the
    24th was the vioblk ISR race below, now fixed; 12 of 12 with both fixes, runs
    20261006-232117-0slrdumx and 20261006-232124-1r91etyp).
    Field manual: "User pages lost after a decommit". Repro (pre-fix):
    `VIBEOS_PAYLOAD=regstress ./vibeos-cli build --arch arm64 && ./vibeos-cli smoke --arch arm64
    --payload regstress --smp 2 --repeat 6`.
  - **arm64 `-smp 2`: vioblk ISR ran inside a synchronized routine** (FIXED 2026-10-06). One
    regstress `-smp 2` boot died before the desktop in a Rust panic in vioblk.sys
    (virtio-drivers `queue.rs:477`, `assert_ne!(buffer.len(), 0)`):
    the completion interrupt was serviced on CPU 1 while `HwStartIo` on CPU 0 had queued the
    request but not yet recorded its token and chunk. `KiDispatchInterruptArm64` called ISRs
    without `Interrupt->ActualLock`, which `KeSynchronizeExecution` takes; it now holds it, as
    i386 and amd64 do. Run 20261006-225733-kmwzj46r payload3.
  - **amd64-bios `-smp 2`: boot wedges at a service START, `RQRUNNING` warnings first** (FIXED
    2026-10-11: the same silent wedge as the EventLog/services entry below, whose root cause
    is two lost-handoff races in usbport and usbstor). `flake-report` had graded it 6 of 157
    `smoke:amd64-bios` runs (3.8%); it rejected an innocent lane at the merge queue (research
    `22f22594238a`). Runs: `fails/auto/20261010-234505-spgv3441-smoke-amd64-bios-HANG_TIMEOUT`
    (Spooler), `20261010-031022-mwjaap28` (SamSs), `20261008-213019-klr7vs60` (EventLog). The
    `RQRUNNING` lead was not one: those warnings fire on 136 of 148 PASSING amd64-bios boots
    (all smoke summaries under /tmp/vibeos-cli since 10-07).
  - **amd64-bios `-smp 2`: paging reads fail with `C0000006`** (FIXED 2026-10-08, root cause;
    the 10-07 fix below was real but not this bug). It came back: 35 of 65 amd64-bios boots on
    10-08 failed, 19 of 33 merge-queue gates retried the lane (a HANG_TIMEOUT costs ~13 min)
    and all 5 red gates that day were this lane, rejecting innocent lanes; the mean gate went
    from ~12-15 min to 24.5. Cause: usbport's `DPRINT_URB` and the rest of the USB/serial
    debug-print family were no-op FUNCTIONS (drvtrace-shim), so their arguments were
    evaluated where the C's `if(0)` macros evaluate nothing. `USBPORT_QueueTransferUrb` ends
    with a `DPRINT_URB` loop over `*Urb->TransferBuffer` after handing the URB to the
    endpoint; on two CPUs the transfer completed on the other one, setting
    `TransferBufferLength` on usbstor's MDL-only URB whose `TransferBuffer` is NULL. That NULL
    read at DISPATCH_LEVEL came back from MM as `STATUS_IN_PAGE_ERROR | 0x10000000` (or
    `STATUS_UNSUCCESSFUL` on the ROSMM path), no trap handler checks for it, and it was
    dispatched as an in-page exception that cdfs's try/except caught inside a paging read
    of the isohybrid stick: the read failed `d0000006`/`c0000001` and smss or csrss died. Fix:
    the family are `macro_rules!` that evaluate nothing (drvtrace-shim exports them, no
    same-named symbols remain); `MmAccessFault` bugchecks 0xA (shown as 0xD1 with the driver
    named) when a kernel trap above APC_LEVEL cannot be resolved, so the next one is loud;
    MmArmAccessFault's dropped `MM:***PAGE FAULT AT IRQL > 1` print is restored; and
    `scan_macro_fn_shadow` now harvests every argument-discarding C macro from the headers
    and flags an empty Rust fn of that name in any crate (+53 inherited findings baselined:
    ASSERT, WARN_/ERR_/TRACE_ shims, analysis annotations, owed). Every failed amd64-bios
    gate attempt on 10-08 (25 hangs, 10 bugchecks) carries `0xC0000006`. After: 19/20
    amd64-bios `-smp 2` boots, 0 in-page errors, 0 raised-IRQL faults (runs
    20261008-213019-klr7vs60 9/10 on the macro fix, 20261008-220051-ep79fjwh 10/10 on the
    final tree); the one failure is a different hang, the next entry. Diagnosed with runs 20261008-210602-gnxprtk4 (cdfs completes
    the failing read itself), 20261008-211124-y5oh5tam (the in-page exception, VA 0) and
    20261008-212149-yl4k8096 (the fault: `USBPORT_QueueTransferUrb+0x134`, IRQL 2, CPU 1).
    The cdrom-rust MCN-sync-IRP fix in the next entry was a real contributor too (it moved
    the IRQL>1 traffic off scsiport); the REOPENED entry and the 10-07 one are kept for the record.
  - **amd64-bios `-smp 2`: csrss/SMSS die with `C0000006` under the batch gate** (FIXED
    2026-10-09 by the root-cause entry above; was REOPENED 2026-10-08). Every `smoke:amd64-bios` HANG_TIMEOUT in the merge
    queue over 10-07/10-08 (~30 of them) was csrss.exe exiting `0xC0000006` while loading
    winsrv, and every BUGCHECK 0xF4 was SMSS taking the same in-page error; `-smp 1` never
    fails. The 10-07 fix's 16/16 was measured alone, not under the gate's concurrent boots.
    The in-page status is `STATUS_IN_PAGE_ERROR|0x10000000`, MmArmAccessFault's "PAGE FAULT
    AT IRQL > 1" path: kernel code at DISPATCH_LEVEL faulting on Va 0 with RIP outside every
    image's `.text` -- a call through a bad pointer on the page-in path. The Rust had
    dropped the C's register dump there; it now prints Va/IRQL/registers plus RIP and the
    stack as `module+offset` (`KiPrintPcAndStack`). Two contributors fixed 2026-10-08:
    cdrom-rust compared its MCN sync IRP against `const RequestSetupMcnSyncIrp = 0` instead
    of the function's address, so its own IRP went down to scsiport every timer tick
    (`unknown ioctl code: 0x7C0C8` ~700/boot) and was completed there at DISPATCH_LEVEL on
    whichever CPU, racing the next tick; and that chatter kept the harness from fast-failing
    the wedged guest (13 min per hang instead of ~2). After: 21 of 22 `-smp 2` boots green
    under 6-8 concurrent VMs and two full gates green (20261008-231753-kzuu49zq,
    20261008-233332-nlk4h1lh, a1 passed both). The residual 1/22 (20261008-225946-tllwzl5t
    boot1: RIP fffff80000a08234, RCX fffff80000a2422b, both past the kernel's 0x32B000 runtime
    image) was the same fault: 0xa08234 - usbport.sys+0x30234 (run 20261008-212149-yl4k8096)
    = 0x9d8000, a page-aligned load base, so it is the `DPRINT_URB` NULL read above. Earlier
    entry follows for the record.
  - **amd64-bios `-smp 2`: paging reads fail with `C0000006`** (FIXED 2026-10-07; found
    2026-10-06, 15 of 80 `smoke:amd64-bios` runs over 10-06/07 across lanes). The lane boots
    from a USB stick over xHCI with an NVMe disk attached. Usually csrss took `0xC0000006`
    (STATUS_IN_PAGE_ERROR) on a data read in ntdll and the boot hung; sometimes a kernel-mode
    BUGCHECK 0x1E with the same code. Cause: classpnp's `ddk_shims.rs` defined
    `RtlInterlockedPushEntrySList`/`PopEntrySList` as no-op stubs, and a local definition beats
    the importlib, so the transfer-packet free list and the SRB lookaside never held anything:
    every request allocated fresh and leaked. Its `SimplePopSlist` also skipped the C's
    `Next = NULL`, which was the 9 `ASSERT FAILED: !Pkt->SlistEntry.Next` per boot. Fix: the
    shims forward to `ExpInterlocked*` (64-bit) and FASTCALL `Interlocked*` (i386), verified as
    imports in classpnp.sys; `create.rs` takes the real lookaside inline instead of a
    null-returning stub. After: 16/16 amd64-bios boots, 0 in-page errors, 0 asserts (runs
    20261007-144313-uhji_66e, 20261007-145433-6emhz3k9). How the leak turned into a failed
    read was never established, and it did not: 16/16 at the 10-07 rate (~19%) is a 3% fluke,
    and the failures returned. Earlier runs: 20261006-041704-og7v50sd,
    20261006-222526-njeik_14, 20261006-235154-7ixyr41r (gates).
  - **amd64 `-smp 2` boots ~5x slower when the host starves QEMU of cores** (OPEN, measured
    2026-10-09; gate smokes boot UP so the gate does not pay it). Pinned to one host core, a
    UP boot takes 70-111 s and an `-smp 2` boot 400-711 s; with a core per vCPU, `-smp 2` is
    ~78 s. `stress --sample-pcs` puts 92.5% of non-halted samples in `ki_tb_shootdown`
    (`ke/amd64/ipi.rs`), split between the ack wait and the sender lock: every x86 SMP
    `KeInvalidateTlbEntry` and `KeFlushProcessTb` is a synchronous broadcast, and
    `MiReserveSystemPtes` alone calls the latter on every reservation (upstream does too, where
    it is a local CR3 reload). Two vCPUs sharing a host core pay a host timeslice per round
    trip, since `pause` does not yield under TCG. Callers (stack-scan sampler): user-mapping
    teardown `MmDeleteVirtualMappingEx` ~46%, `MiMapPagesInZeroSpace` ~16%,
    `MiReserveAlignedSystemPtes` ~9%. **Withdrawn 2026-12-23 (batch 521):** since 10-09
    (`367e1bf85fe`) single-VA flushes of USER addresses went only to the process's
    `ActiveProcessors`; the starved boot went 711-760 s -> 480 s. But only `KiSwapProcess` updated
    that set, with XOR, and `KiSwapContextResume` loaded CR3 without it, so a processor running
    another thread of the process kept its old translation. Payload `staletlb` (`--smp 2`, six
    processes per case and boot), without and with the broadcast:

    | Case | Without | With | Runs |
    |---|---|---|---|
    | `VirtualProtect(PAGE_NOACCESS)`, a second thread writes on | 24 of 24 | 0 of 24 | `20261223-222641-LmludW`, `20261223-222706-M6cXaw` |
    | copy-on-write, a second thread reads the old page | 18 of 18 | 0 of 18 | `20261224-020749-YIEzU6`, `20261224-023941-tpeqDf` |
    | first write to the program's own global variables | 12 of 12 | 0 of 18 | `20261224-031711-sUi71R`, `20261224-034157-K289n9` |

    Unmap and decommit never failed, and Windows 11 passes all cases
    (`20261224-025812-Bx3gcr`). By reading, pages the balancer takes from another process
    (`mm/rmap.rs`) used the same flush; payload `reclaimtlb` didn't show it in two boots that
    reached the kernel's low-memory path, and stays as a stress test. csrss running a zeroed code
    page at 1 GB (`20261223-234120-sYmqrW`) is possible from this, not measured.
    The set is right now: `KiSwapProcess`, which thread switches use too, sets the bit before it
    loads CR3 and clears the old one after, and `ki_tb_check_listed` asserts it at each flush of a user address. On
    the old handling that check names 16 user processes in one boot
    (`20261224-035333-WJCRW5`). Nothing but the flush ever read the set.
    **The broadcast stays.** It costs nothing measurable at two processors: gate 521 against 520,
    one run each, appstorm32 803 s (838), wow64-wine 367 s (368), wow64-wine-slow 502 s (507);
    eight boots, mean 20.2 s (20.1). The 480 s came from a kernel that skipped flushes it needed.
    **Scope again only when** a real workload shows a cost at 4 and at 8 virtual processors on
    free host cores (one that unmaps and protects a lot from several threads, and a normal boot
    plus programs); the check has stayed quiet over many gates; the flush is told which process
    the address belongs to and broadcasts when the caller can't say; every caller that changes
    another process's page tables has been read; and the flush broadcasts for the page tables that
    System and the idle process share, since each has its own set. **Cheaper, and first:** one
    flush for a range or a batch of pages instead of one per page.
    **Still owed:** the kernel-VA broadcasts (system-PTE reserve ~25%, zero-space wrap
    ~18%) need batching rather than scoping, and i386's packet transport has no scoping yet.
    Runs 20261009-212808-1of2ir0n (before), 20261009-214354-tejagsx_ (after).
  - **amd64 `-smp 2`: BUGCHECK 0x1E in win32k `ProcessTimers`** (FIXED 2026-10-10). The fault is
    `win32k.sys+0x60BCD`, reading `pTmr->pti->TIF_flags` with `pti == NULL`, on the raw
    input thread. It hit a 10-09 queue gate (20261009-224122) and 1 of 4 boots of
    20261010-174440-21ri_15w. Seen on the live VM: the timer list held a timer with
    pti/rate/flags/pfn/nID all zero and countdown -16. Cause: `CreateTimer` linked the
    zeroed timer into `TimersListHead` before `IntSetTimer` set any field, and without
    `TimerLock`. Upstream ReactOS has the same code, so the race is invisible on one CPU.
    When the creating vCPU stalls for two 10 ms ticks, `ProcessTimers` on the other CPU
    decrements the zeroed countdown, then dereferences the NULL pti. Fix
    (`win32k-rust/src/timer.rs`): link the timer only once it is initialized, under
    `TimerLock`.
  - **amd64-bios `-smp 2`: the boot goes silent at a service start or image load** (FIXED
    2026-10-11; first seen 2026-10-08 as services.exe stuck in `CreateProcessW(EventLog)`).
    Rate: about 7% of gate boots on 10-09/10-10 (2/34, 3/37), about 0% solo, because it needs
    the host load of a gate's parallel boots to widen the window. It stopped at a different
    place each time (EventLog `CreateProcessW`, SamSs/Spooler START, csrss `LoadServerDll
    'winsrv'`), both CPUs in `KiIdleLoop`, no fault. Root cause, read off three kept VMs
    (`smoke --smp 2 --attach-on-fail`, 4x10 in parallel: 3 wedges in 17 boots): **every stuck
    thread waits for a read from the boot volume** (cdfs on the USB stick): page-ins at
    APC_LEVEL, and creates whose `IOCTL_CDROM_CHECK_VERIFY` is pending in disk.sys. The xHCI
    controller was idle with an empty event ring. Two upstream ReactOS races, each a busy check
    that drops the request instead of handing it to the CPU that is busy:
    - usbport `USBPORT_FlushPendingTransfers` (2 VMs): its try-lock returned when another CPU
      held it, after that CPU had already found the pending list empty, so usbstor's CBW sat on
      the bulk endpoint's `PendingTransferList` forever (pending=1, active=0, lock 0).
    - usbstor `USBSTOR_QueueNextRequest` (1 VM): returned on `ActiveSrb != NULL` without
      `IoStartNextPacket`, when a request on the other CPU had claimed `ActiveSrb` between the
      finished request's terminate and that check; the claimant waited behind a StartIo slot
      no one released (`CurrentIrp` a recycled IRP, device queue Busy holding the claimant).
    Fixes: the flush lock is a request count, and the holder makes another pass if anyone asked
    while it ran (`usbport-rust/src/queue.rs`). `QueueNextRequest` releases the slot when its
    caller retired the slot owner (`usbstor-rust/src/queue.rs`). After: 40/40 under heavier
    load than a gate (4x10 in parallel during two builds, load average 80-93; runs
    20261011-025249-0qf6e8t_, -025252-x0hlm2yj, -025255-w5frwzbg, -025258-nfmt1cgl).
    Two earlier readings were wrong. The cdrom MCN IRP (fixed f3e634bb8cf) was not the cause,
    since the wedge recurred without it. The census's `Suspended=1` was usbport's worker
    thread, which uses `Suspended` as a generic wait reason: passing boots end before the
    census prints a histogram, which made it look like a discriminator (field manual, "A busy
    check that drops the request instead of handing it to the CPU that is busy").
  - **arm64 kmtest `ExFastMutex` bounced the merge queue** (FIXED 2026-10-08, deterministic
    part). `conformance:arm64` reported `ExFastMutex: pass 204 -> 202/203` on 72 of 255 gate
    runs (i386: 3 of 250; amd64 skips the test), rejecting innocent lanes as CONFORMANCE_RED
    (e.g. research@6b775b9b9c99, which then landed unchanged). Cause: the arm64 HAL's
    `ExTryToAcquireFastMutex` (`hal-rust/src/arm64/halstubs.rs`) stored `OldIrql` before the
    compare-exchange, so a failed try overwrote the HOLDER's saved IRQL with APC_LEVEL and the
    holder's release left it at APC_LEVEL (lines 57/59/76/78/133/283, every run). i386 forwards
    to ntoskrnl's correct `Exi*`. Fix: store it only on success, as the C does. After: 3/3
    rounds with no regression, pass 209-215 (runs 20261008-010705-u8wibif3,
    20261008-011551-njv_6fyb, 20261008-011852-d36dvtvt). The baseline (204) was never raised,
    so a later timing-only drop no longer fails the ratchet.
  - **arm64: a new thread is not blocked on its mutex within 50 ms** (FIXED 2026-10-08,
    9573606b304). `TestFastMutexConcurrent` (ExFastMutex :283-:315) lost its 50 ms races on
    one vCPU: the new thread sat Ready for the whole wait because livecd setup.exe's COM
    registration (33-42 s of priority-8 user mode) was still running. kmtest-sweep now waits
    for setup.exe to exit; arm64 ExFastMutex 219/0 and the baseline is raised.
  - **SMP `KiIdleSummary` bits are never cleared** (FIXED 2026-10-08). The C only clears them
    in its `#ifndef CONFIG_SMP` path (`thrdschd.c:310-322`) and the Rust copied that, so after
    boot every CPU read as idle forever: `KiSelectNextProcessor` sent a readied thread to its
    ideal processor even when that one was busy and another sat in WFI/hlt. Fix (NT's rule):
    `KiDeferredReadyThread` clears the bit when it hands an idle processor a thread, and the
    arm64 idle loop clears it when it takes work off its own ready list. Same class on the DPC
    side: `KiInsertQueueDpc` skipped the wake IPI for "idle" CPUs, trusting them to poll, but
    ours halt and never set `Sleeping`; the IPI is now always sent for a remote high-importance
    DPC. Exposed the AP TTBR0 bug below, and kmtest `KeEvent`'s one-CPU assumptions (see
    the `-smp 2` baseline entry).
  - **arm64 APs ran System threads on the trampoline's identity map** (FIXED 2026-10-08). An
    AP leaves the HAL trampoline (`hal-rust/src/arm64/mpboot.rs`) with TTBR0 = a temporary
    identity map, and `KiSwapProcess` only reloads TTBR0 when the process changes; every
    System thread shares the idle process's directory, so nothing ever replaced it. A System
    thread touching a user-half VA on CPU1 (the ntdll view `PsLocateSystemDll` maps into
    System) took a level-0 translation fault the pager could never satisfy: `FAULT LOOP`,
    then `PspInitializeSystemDll FAILED subcode=7`, BugCheck 0x6B. Latent on master because
    threads rarely ran there; with the idle-summary fix it hit 3 of 4 arm64 `-smp 2` boots.
    Fix: `KiSystemStartupBootStack` installs the idle process's directory in TTBR0/TTBR1 on
    each AP. After: 3/3 arm64 `-smp 2` smokes green (20261008-104247-pcb01hej).
  - **arm64 `-smp 2`: a CPU woken by IPI_DPC stopped requesting its own DPCs** (FIXED
    2026-10-08). kmtest `KeDpc` 316/0 -> 36/70 on master at `-smp 2` (`DpcCount = 0`, the
    re-insert returns FALSE: the queued DPC never ran). `KiIpiServiceRoutine` sets
    `DpcInterruptRequested` for every IPI_DPC, and `KiDeferredReadyThread` sends one just to
    wake a CPU for a readied thread; arm64's `KiDispatchSoftwareIntArm64` only cleared the flag
    inside `KiRetireDeviceDpcs`, which it skips on an empty queue. The flag stuck at 1, so
    every later local `KeInsertQueueDpc` pended nothing and DPCs waited for the idle loop. The
    gate boots one vCPU (no IPIs), so nothing caught it. Fix: clear it on the empty-queue
    path. After: KeDpc back to 316/0 (run 20261008-113025-wj76_5zu).
  - **`-smp 2` kmtest rows "below the smp2 baseline" were mostly a stale baseline** (CLOSED
    2026-10-08; the entry that called them master regressions was wrong). The
    `kmtest-smp2.txt` files date from 2026-08-01. arm64 `ZwCreateSection` 281/48,
    `NtSystemDebugControl` 22/20, `MmMdl` 569 and i386 `MmMdl` 587 equal the 1-vCPU
    baselines' banked values, explained there (`/MININT` livecd boot since 10-03;
    ZwCreateSection grew from 10 to 329 asserts). Re-banked with `--only`. What was real:
    - `KeEvent` asserts one-CPU preemption order in two places; both threads of the
      scheduling section are pinned to processor 0, and `TestEventConcurrent` waits for
      each waiter to be `Waiting` rather than merely signalled (`KeEvent.c`, commented).
      arm64 and amd64 `-smp 2` back to 42601/0.
    - i386 `KeDpc` 316/0 -> 36/70: the same stuck `DpcInterruptRequested` as arm64, in
      `KiDispatchInterrupt`. Fixed; 316/0.
    - **i386 APs ran with CR0.WP clear** (FIXED): kernel-mode writes ignored read-only
      PTEs on every CPU but the boot one. `KeStartAllProcessors` precedes `KeInitSystem`
      in Phase 1, so APs copied the boot CPU's CR0 before `KiSetCR0Bits` set WP, and the
      C sets it only on the CPU it runs on. kmtest `ZwMapViewOfSection` :492 (a write to
      a PAGE_READONLY view raised no access violation) failed on 3 of 3 i386 `-smp 2`
      sweeps, with or without the idle-summary fix. `KiInitMachineDependent` now sets it
      inside its per-processor affinity loop.
    - **amd64 idle CPUs slept through IPI_DPC** (FIXED): the rows first written off as
      timing (amd64 `ExResource` :480/:620, plus a knock-on :301) were a whole-guest
      slowdown. amd64 `-smp 2` swept in 775 s against 250 s at one vCPU and reached the
      sweep at +423 s against +105 s; sampling both vCPUs over gdb found a halted idle CPU
      with a `NextThread` already assigned in over half the samples. amd64 sends IPI_DPC
      as the DISPATCH soft vector 0x2F, and on amd64 IRQL is the APIC TPR, so a target
      idling at DISPATCH_LEVEL held it pending and slept until the clock tick. `KiIpiSend`
      now also rings 0xE1. After: sweep 234 s, starting at +109 s; ExResource back to its
      banked 879/2; `-smp 2` smoke green (run 20261008-174402-8rgmbt0d).
    - **i386 `PsQuota` was the kmtest harness charging quota mid-test** (FIXED):
      `KmtRunKernelTest` starts its user-callback thread and issues `RUN_TEST` at once;
      that thread's parked `AWAIT_REQ` IOCTL is METHOD_BUFFERED, so its system buffer is a
      quota allocation (12-byte packet + 4-byte process pointer + 8-byte header = the 24
      bytes PsQuota saw). On one CPU it parks after the test, on two during it. The
      kmtest driver's `RUN_TEST` now waits (bounded, 5 s) for the callback thread to park.
      i386 `-smp 2` PsQuota 12/0 (run 20261008-174152-p1jx1zfg).
    - **`IoDeviceObject` "+-1 flicker" was an unterminated registry path** (FIXED; not SMP,
      it flipped at one vCPU on every arch): `IopUnloadDriver` passed the counted service
      name to `RtlQueryRegistryValues` as a PWSTR, and DriverEntry's RegistryPath had no
      terminator, so `:300` depended on the pool WCHAR after it (a gdb probe caught
      `NtOpenKey` opening `...KMTEST-IODEVICEOBJECT` plus garbage). Both sites fixed; the
      terminator sits outside `MaximumLength` (`:191`). 185/4 on all three arches; the
      1-vCPU rows and arm64 smp2 (stale 180/9) re-banked, `assert? :300` removed.
  - **User-pointer double-fetch (TOCTOU) sweep** (2026-10-07). A new `tools/scan_double_fetch.py`
    (`vibeos-cli check`, baseline-gated) flags the same user address captured twice on one
    control-flow path — the TOCTOU that SMP turns exploitable, since a thread on another CPU
    can change the value between the validating read and the sizing read. Arm/early-exit/
    advanced-source awareness cut 31 raw candidates to 3. The real bug: **SeCaptureSecurityDescriptor**
    re-read `Control` from the absolute-descriptor copy after branching on it in the header copy,
    so a racing SE_SELF_RELATIVE flip made it copy absolute pointer fields and then rebase them as
    self-relative offsets — a wild kernel address into `RtlValidSid`; fixed by pinning the
    self-relative decision from the first read (the absolute re-read can no longer flip it). Baseline (reviewed, not bugs):
    `NtGdiCreateDIBSection` (header then full BITMAPINFO, size pinned from the kernel copy) and
    `NtUserInitializeClientPfnArrays` (owed, low-severity, init-time client-callback tables). Still
    blind: a fetch split across a syscall and a worker it calls. Field manual: "The double-fetch is
    the same hazard in TIME".
  - **arm64 FAULTLOOP was the detector, not a loop** (RESOLVED 2026-10-04). The report
    fingerprinted a fault as (VA, PC, TTBR0); a stream of DISTINCT faults sharing those --
    Cc reading many small files (rapps' cab extraction), each new VACB recycled onto the same
    view VA and taking one first-touch soft fault in memcpy, or the heap re-committing one
    page -- counted as "the pager succeeded 64 times on the same fault". Measured before the
    fix: every round entered with AT(VA) faulting and left it valid (a fresh view, not a
    stale TLB or a lying walker), the reader's VACB was live and correct each time, the PFN
    differed per round, and MM freed/recreated the area between rounds with no reader
    registered. The fingerprint now includes a hash of the faulting registers: a real loop
    re-faults with identical state, churn does not. Two appstorm boots after: zero reports.
    The probes stay: AT on entry/report, faulting args, frames named module+offset, and an
    unmap tripwire armed only while a loop is live. Whether the DFSC 0x06 Thread32Next case
    was a real hang is not settled -- the two silent appstorm hangs today printed no report.
  - **The dropped RpcTryExcept class**: FIXED 2026-10-04 for the user-mode RPC clients.
    ntdll now exports the kernel's SEH trampolines (`RtlSehTryExcept`, sehtry.c built
    `-DSEHTRY_USER_MODE`) and `ntdll_sys::seh::rpc_try` restores each C handler. 245 stub
    calls go through it: dnsapi's 6 by hand, the rest in advapi32 (scm, sctrl, eventlog,
    lsa), netapi32, samlib and wlanapi rewritten by `tools/rpc_try_wrap.py` from the C's own
    `RpcExcept` bodies. netprobe's
    rpc-raise step: OpenSCManagerW/OpenEventLogW on a missing host return 1722. Other
    user-mode crates with DUMMY_PSEH-dropped handlers (non-RPC) are not yet audited.
  - **Safe boot is missing from the Rust kernel on every arch**: ex-rust neither parses
    `SAFEBOOT:` nor creates `CONTROL\SAFEBOOT\Option` (init.c Phase1InitializationDiscard).
  - **The arbiter stack is ported but nothing drives it yet** (2026-10-10). arbiter-rust is
    upstream's #9484 engine, pnpmgr-rust/arb the five root arbiters, pcix-rust #9502's bus
    arbiters. As upstream does (ffa4164e70d), the root arbiters are not initialized
    (`ROOT_ARBITERS_ENABLED`), and IopAssignDeviceResources never asks an arbiter. Every arch
    still binds pci.sys, but pcix.sys now boots as the PCI bus driver on all three
    (2026-10-11, Pci `ImagePath` -> pcix.sys, smoke green, amd64 net green). What it took:
    acpi.sys answers GUID_PCI_BUS_INTERFACE_STANDARD on PNP0A03/08 (`acpi-rust/pcibus.rs`)
    and the arm64 HAL on its root buses, segment 0 included (no longer a hive-seeded
    `Root\*PNP0A03`); pcix takes the root's base bus from its boot configuration; and the PnP
    manager returns an assigned list in requirements order with each requirement's share
    disposition (pcix maps assignments onto BARs by that order, and had zeroed arm64's
    virtio-disk BARs under the running driver). pcix routes INTx (2026-10-11,
    `pcix-rust/irqroute.rs`): a root FDO asks the PDO below for VibeOS's routing interface
    (acpi.sys's `_PRT` walk, `acpi-rust/pciroute.rs`; on arm64 the HAL answers with QEMU
    virt's GPEX map) and each function's interrupt requirement names exactly its routed GSI,
    or its Interrupt Line where nothing routes it. Upstream's C asked for any vector and left
    `_PRT` to acpi.sys's interrupt arbiter, which ReactOS never had. **First real hardware
    (OptiPlex 9020, 2026-10-12):** QEMU's smoke machines have no PCI-to-PCI bridges, and the
    OptiPlex's root ports hit five upstream bugs, all fixed: a breakpoint stub when a bridge's
    bus starts (`PciFdoIrpStartDevice`); the instance-ID walk up the bridges never advanced and
    overran its 256-byte stack buffer; bridge window requirements had Length 0, so PnP
    assigned empty windows; `PPBridge_ChangeResourceSettings` closed every window and never
    wrote the assigned ones back (the loop was UNIMPLEMENTED); and the scan read a whole PM
    capability into a 2-byte header, which on this stack layout ended bus 0's scan after the
    first root port. Remove and stop stubs no longer breakpoint either. With those, pcix
    boots the OptiPlex to the desktop: every function routed from `_PRT` (the I217 to GSI 23,
    where the BIOS's Interrupt Line says 128), the NVMe behind root port 00:01.0 working on
    its pin interrupt. Fixed 2026-10-12: the Renesas USB card behind 00:1c.0 read all-ones
    because `PciBridgeIoBase` read the IOLimit register (upstream's C does too), so the
    bridge's closed I/O window decoded as a live one at e000, and START then shifted the
    memory window into the I/O slot and closed it. And the `[UNIATA] SATA hotplug` flood
    (about one boot in five) was pcix sizing the AHCI BARs while uniata, which found the
    controller by its own scan, already had its ISR on GSI 18. A function whose decodes are
    on is now sized with every CPU held, and uniata ignores an all-ones status and clears
    SError before PxIS. The card, its hub and every device behind it now enumerate under
    pcix. Still open: netstack reads the raw Interrupt Line rather than the routed GSI. Still owed before pcix can be the default:
    RootBusCapability (_OSC) is not provided. Owed later: that arbiter
    itself (8259-mode link `_SRS`, line accounting, MSI) behind pcix's stubbed
    `INT_ROUTE_INTERFACE_STANDARD` (`routeintrf_Constructor` breaks in). The HAL legacy PIR arbiter (cf89458d9e2) is
    **blocked, not owed work**: it serves only the legacy (non-ACPI) x86 HAL's root PDO, and
    vibeos builds no legacy HAL flavor (`legacy_halpnpdd` is `#[cfg(any())]`; every arch boots
    the ACPI HAL with acpi.sys as root bus), so a port would be dead code. Port it with the
    legacy HAL if that flavor ever returns. Resolved 2026-10-11: cmtypes.h's resource
    constants are `ntkrnl_sys::cmres` on every arch (the arbiter prelude imports them), and
    rustconv decides `#if NTDDI_VERSION >= NTDDI_VISTA` at the module's profile, so the dead
    arm never reaches the model (the arbiter port had 22 hand fixes for it).
  - **Boot configs are not reserved at enumeration** (upstream ReactOS behaviour, found
    2026-10-09). The resource map gets a device's resources only when IopAssignDeviceResources
    assigns them, so a legacy detector that runs first sees free ports: legide's
    IoReportResourceForDetection (a real Silent=TRUE check) ran before PIIX was added and
    took 0x1F0 (i386 `smoke --isa-ide` run 20261009-204110, before the 0x1F0/0x170 skip;
    PIIX ch1 then failed IoConnectInterrupt with 0xc000000d). Windows reserves
    boot configs through its arbiters at enumeration. Not a one-line fix: the map check
    cannot tell the requesting device from the owner, so writing a PDO's boot config there
    makes its own later assignment conflict. Needs the PnP manager to reserve boot configs
    through the (now real) root arbiters, which upstream has not done either.
  - Remaining arm64 divergences: winlogon still creates `\Windows\WindowStations` and csrsrv
    skips CsrConnectToUser on arm64; the csrss stack-commit patch in mkramdisk's overlay;
    shell32 CDefView skips SHChangeNotifyRegister on arm64; winlogon's arm64-only notepad and
    cmd spawns. (i386 `cpl-appwiz` opens "Add/Remove Programs" again: appstorm 20261005-184453.)
  **Owner:** none. **Plan:** this entry. **Next:** pick one OPEN item above and give it its own entry; the list is too mixed for one lane. **Done when:** every item above not marked FIXED, CLOSED or RESOLVED is closed or has its own entry.

- **Hardware faults in a Rust try body: all three arches catch a breakpoint; arm64's
  access violation too** (2026-09-27). The per-boot
  `[SEH-TRY] rust hw faults` self-test (ex-rust init.rs: an int3/brk, an access violation
  and a pool-tracker breakpoint, each under try_finally inside try_except) runs everywhere.
  **i386 FIXED:** a kernel-mode int3 is dispatched with interrupts still disabled and the
  hand-built catch in ntoskrnl/sehtry.c resumed by `__builtin_longjmp`, which restores no
  flags, so the next page fault bugchecked 0x0A with P2 = -1; `RtlSehTryExcept` now records
  IF at try entry and restores it on the catch. **arm64 brk FIXED:** every kernel brk was
  skipped in the trap handler, because DbgBreakPoint and DebugService shared `brk #0xF000`
  and only x0 told them apart. DebugService now uses `#0xF002` (Windows ARM64's service
  immediate), a kernel `#0xF000` is dispatched as STATUS_BREAKPOINT, and an unhandled one
  steps past the brk and continues (the amd64 policy). User-mode brk is still skipped, and
  `#0xF001` (assertion) is unchanged. **arm64 AV FIXED (2026-09-27):** VA 0x10 read physical page 0 through FreeLDR's
  never-torn-down identity map. `MmFreeLoaderBlock` now unmaps VA 0-64K
  (`MiUnmapLowGuardArm64`; serial `[MM] arm64: low guard ... MmIsAddressValid(0x10)=0`,
  QEMU and Pi 4). The Pi4 spin table was not a reason to keep it: APs start by PSCI CPU_ON
  with their own identity map, and hal-rust never touches PA 0xd8-0xf0. **The rest of that
  identity map went too (2026-10-12):** FreeLDR's VA == PA mappings of every RAM run in the user
  half let a System-process probe read physical memory (`MiUnmapLoaderIdentityRamArm64`; field
  manual, "A kernel probe of a user address succeeds on arm64").
  **Owner:** none. **Plan:** this entry. **Next:** decide what a user-mode `brk #0xF000` should do
  on arm64 and dispatch it as STATUS_BREAKPOINT in `ke/arm64/trap.rs`, where the kernel case
  already is. **Done when:** a user-mode breakpoint reaches an `__except` on arm64, as it does on
  i386 and amd64.
- **Pre-seal translations lost statements: `rustconv body-audit` leads — OPEN** (2026-09-26,
  updated 2026-09-27). Crates translated before call sealing (fastfat, cdrom and the other
  early DeepSeek lanes) were never checked for dropped calls. `rustconv body-audit --all`
  (about a minute, $0) pairs every flipped-out C function with its Rust: 130 modules, 46
  clean, **9 silent stubs**, 249 `high` (state-changing callee missing), 988 `medium`, 110
  `low`. Leads, not verdicts: read each against the C. FIXED from the audit so far:

  **Owner:** upstream-sync. **Plan:**
  [upstream-sync-plan.md](../engineering/active-lanes/upstream-sync-plan.md). **Next:** rerun
  `rustconv body-audit --all` and take the first cluster still under "Owed, by cluster" below.
  **Done when:** every `owed` verdict in `tools/rustconv/data/body_audit_reviewed.toml` (213 on
  2026-12-20) is fixed or re-judged.

  - fastfat `FatCreateNewDirent` never marked new dirents used (entry above).
  - fastfat `FatFsdPnp` stopped at `return Status` (its source was truncated): every PnP
    IRP left the thread inside `FsRtlEnterFileSystem`'s critical region, kernel APCs
    disabled for good, plus a stale top-level IRP. Fixed independently the same day by the
    fastfat real-SEH lane (`bf8bbd0d86c`), whose version is the one in the tree.
  - fastfat `FatLockVolumeInternal` dropped `FatCloseEaFile`: a FAT12/16 volume with an
    `EA DATA. SF` kept an extra Vpb reference, so FSCTL_LOCK_VOLUME failed ACCESS_DENIED.
  - shell32 `SHUpdateImageW`/`A` and `SHHandleUpdateImage` had taken Wine's `#else` FIXME
    arm: icon changes were never announced or decoded.
  - classpnp `ClasspScanForSpecialInRegistry` was empty: registry quirk bits never applied.
  - kernel32 `BaseComputeProcessSearchPath` ignored `SafeProcessSearchMode` and
    `SetSearchPathMode()`.
  Checked and FALSE (each became a rule in the tool): shell32 `ILFindChild` (dead `#else`
  arm), cdrom `DeviceEvtFileClose` (delegates to live C glue), hal
  `HalpQueryPciRegistryInfo` (cfg twin), fastfat `FatAddToWorkque` (macro expansion),
  `FatAllocate/DeallocateDiskSpace` (macros defined in the .c), `FatCommonCreate`'s
  `if (_SEH2_AbnormalTermination())` unwinds (dead under DUMMY_PSEH), `FatMountVolume`'s
  `NTDDI_VERSION > NTDDI_WIN8` block. Checked, divergent but benign: fastfat
  `FatConstructNamesInFcb` stores an extended-character LFN Unicode-only, skipping the
  C's OEM round-trip attempt (no leak).
  `FatProcessException` was completed by the real-SEH lane. A crate on real SEH
  (`ntkrnl_sys::seh`) owes its except handlers and `AbnormalTermination` unwinds, and the
  audit now detects that per crate instead of assuming DUMMY_PSEH everywhere.
  **Second pass (2026-09-27): 48 clean, 2 silent stubs, 195 `high`** (was 46 / 9 / 249).
  The silent stubs split into two classes. First, **upstream work that landed on C already
  flipped to Rust**, which nothing re-ports:
  - win32k raw input: upstream #9498 added `rawinput.c` plus a device list in `input.c`
    after ntuser went Rust-only, so `GetRawInputDeviceList` and `GetRawInputDeviceInfoW`
    (forwarded straight to the syscalls by user32.spec) always reported no devices. Ported
    (`win32k-rust/src/rawinput.rs`, the list in `input.rs`, user32's
    `GetRawInputDeviceInfoA`/`GetRawInputBuffer`). This needed the win32k-sys island
    regenerated, whose generator had broken four ways (`rust-in-kernel.md`).
  - gdi32 `GetCharWidth*`/`GetGlyphIndicesA` lacked the DC validation of upstream #8690 and
    #8747, found by upstream-sync (`docs/engineering/archive/upstream-sync-diff-shape-wave2.md`) and never applied:
    a stale or non-DC handle went straight to the syscall. Ported; the ntgdi (kernel) half
    of both commits stays with upstream-sync.
  - netcfgx `ApplyPnpChanges` is one face of upstream's nine-commit `tcpipconf_notify.c`
    rewrite (adapter list instead of `pCurrentConfig`), tracked by upstream-sync as the
    "netcfgx cluster". OPEN there.
  Second, faithful stubs the audit misread, now rules in the tool: wlansvc
  `_RpcEnumInterfaces` (its body sits under a commented-out `GET_IF_ENTRY2_IMPLEMENTED`);
  gdi32's `EMFDRV_*` (Wine's old `enhmfdrv/` is on disk but in no CMake list, and the live
  `emfdrv.c` stubs replacing it are FIXME by design; a name defined by live C is no
  longer a translation pair). Further rules: `NTDDI_VISTA`-style version aliases (fastfat
  `FatOpenVolume`), an inline-expanded `IoSetCompletionRoutine` (`FatSingleAsync`), and a
  nested macro the Rust calls by name (`FatUnpinBcb`, `CdFreePool`,
  `RtlInsertElementGenericTable`). fastfat and cdfs are down to one benign lead each. condrv
  `ConDrvDispatch` is FALSE (the C only traces). Re-translate (with sealing) only what the
  audit and a reading of the C confirm.
  **Burn-down (2026-10-04): every high and medium lead read. 0 open high, 0 open medium**
  (from 198 / 951); 214 owed, 329 false/benign in `data/body_audit_reviewed.toml`, 55 `low`
  unread. About 70 real bugs fixed, among them: hal DMA locks that only raised IRQL (no
  exclusion on halmp) and S/G transfers over 64 KiB failing; cdrom completions skipping
  `RequestCompletion` (no verify-required marking); classpnp registry overrides passed as
  narrow strings (every override kept its default) and hotplug info a stub (every disk
  non-removable); scsiport parsing the service key as the DeviceN key; disk's invented SMART
  codes; kernel32 `UnhandledExceptionFilter` with scrambled constants (no post-mortem
  debugger, wrong crash box, a debugger-attached crash re-faulting forever) and
  `GetModuleHandle` misses returning stale errors; userenv shortcuts never written; csrss
  creating `\Session` instead of `\Sessions`; gdi32 never loading lpk.dll; ks stream IRPs
  with a NULL header; user32 button state overwriting the font handle on 64-bit; ole32
  property dictionaries unreadable. **2026-10-11 sync (64 commits, 9084ff1c3d8):** ported into
  the Rust: the NT6 HAL dispatch tail, 256 PCI buses, multiple I/O APICs with every input
  (4e98ffc52b0), kernel32's BaseGetNamedObjectDirectory, mode's ParseModes, npfs's connection
  attributes, regedit's address toolbar; six keyboard layouts generated. Declined: the NT5-isms
  commit (no-op at our NTDDI apart from two inverted fiber tests it introduces in
  LdrShutdownThread and DeleteFiber). freeldr's UEFI PCI scan needs nothing: ours predates it.
  pciidex's HighPoint chipset (7ca81431042) was ported 2026-10-12: `hpt.c` translated sealed on
  Haiku ($0.01), plus the controller's BusLocation, the VT6421 DMA fix and its CriticalDeviceDatabase
  entries (routed to uniata, our boot storage driver). Still owed from it: shell32's 13 files
  (taken by the shell32-com lane), and mmc_new's ten commits (master's translation is of the C before them;
  `CActionWnd.cpp` is commented out). **2026-10-15 sync (64 commits, upstream c25e4fd7dec):**
  ported into the Rust: NtGetNextProcess/NtGetNextThread as syscalls (ntdll's user-mode
  NtGetNextThread retired), the NT6 thread/process access masks with
  THREAD_QUERY/SET_LIMITED_INFORMATION (thread open procedure, ObpIncrementHandleCount
  settling GrantedAccess before it), NtQueryInformationThread's per-class rights,
  KeRemoveQueueDpc's removed flag, x64 handle enumeration (it skipped every other handle),
  the balancer wait under AddressCreationLock, syssetup's unattended display settings for
  inactive adapters, serial's PnP queries, comctl32 TB_SETMETRICS, dhcpcsvc RegCloseKey,
  kbd103 generated. Already ours: TrimWsList's flush, NtRemoveIoCompletion's zeroed status,
  AmILastThread on ActiveThreads, the fiber checks. Then translated sealed on Haiku and integrated ($0.10): DeviceProperty (`pnpprop.c` -> ntoskrnl-rust pnpmgr/pnpprop.rs, plus its hooks: the property-change event, interface keys, release on IopDeleteDevice, kernel-mode Rtl locale table) and x86/x64 cache enumeration (`cacheinfo.c` -> ke/x86x64, with both KiGetCacheInformation rewritten onto it; amd64 cpu.rs had Intel/AMD swapped against ketypes.h since 0e95a343b33). Storport re-ported over its old crate with `rustconv port` (owner's call, 2026-10-16; all 8 TUs incl. upstream's new `ioctl.c`/`srb.c`, plus inline.h; $0.25 Haiku, 0/0/0 from a $0 `port replay`). Done since (2026-10-16): IoGet/SetDeviceInterfacePropertyData exported from pnpprop.rs, and ntoskrnl_vista's NOT_IMPLEMENTED copies removed so drivers import them (upstream's copies forward through MmGetSystemRoutineAddress for kernels without them, 3cc9aa99292; ours always has them; cdrom's extern was cdecl), with upstream's `IoDeviceProperty` kmtest added to the sweep (653/0 on all three arches); shell32's RegenerateUserEnvironment ported (c25e4fd7dec; its apitest 8/0 on amd64). Then (2026-10-17, owner approved the re-buy) mmc_new's views (c0f01460800, 857f521a704) and CActionWnd.cpp (88da81d9b8b): 37 functions re-bought on Haiku ($0.34), the rest replayed from banks; the stale banks fixed by hand, CActionWnd on the module's own ATL window machinery, and five list-slot casts, a swapped icon-mode pair and two C bugs (a never-set selected node, a VARIANT leak) fixed after review. Owed, by cluster (upstream-sync): pciidex rewrite
  (~15K lines), PCIX arbiters/ECAM, netcfgx alternate configuration (dhcpcsvc half done 2026-11-22: upstream IDL restored, RequestParams/EnableDhcp/FallbackRefresh/alternate config ported; netcfgx's dialog and ITcpipProperties are cpp-cluster's next), freeldr
  disk registration and boot menu, the Wine 10 ole32/oleaut32/mlang/crypt syncs, msgina and
  syssetup branding. **The msgina branding commit (6ae2d5ab43f) deleted IDI_ROSLOGO/IDI_BAR,
  so every logon, status and shutdown dialog shows no banner today: visible, on the boot
  path.** Decided (2026-10-08): the cdrom `DeviceEvtIoInCallerContext` shadow concern is moot — the
  C body is dead-on-disk (cdrom.c is in the flip's replaced list, not compiled), and `nm`
  shows exactly one definition of the symbol (the Rust `#[no_mangle]`); no
  `--allow-multiple-definition` in the cdrom CMake. The APIC error-LVT divergence was a real
  dropped-mutation bug: the C mutates one LvtEntry template, the LINT1/NMI step clears
  `Mask`, and the error-LVT step inherits it (unmasked, "Enable error LVTR"); the Rust
  rebuilt the value and wrongly set the mask bit. Fixed to match C (`a25b78d8675`).
  **ntkrnl-sys was stale against the post-merge headers — FIXED** (2026-09-27): regenerated
  the kernel and HAL islands. Nine structs had drifted: `KPRCB` (upstream `144fe39589b`'s
  `StartCycles`/`CycleTime`), `EJOB`/`PS_JOB_TOKEN_FILTER` (Rust still had the leaked
  `pack(1)` layout — upstream-sync wave-2 finding 19(b), which was INCONCLUSIVE), the
  arbiter's 64-bit `Length`/`Alignment`, `RTL_BSD_DATA` (three new items, ported into
  `BsdItemTable`), `EPROCESS`/`ETHREAD`'s `CycleTime` tails, `IO_BUS_TYPE_GUID_LIST`,
  `KIPCR`. The NT6 OB callbacks (`07217d32458`) no longer need the transmutes ob, iomgr,
  config and lpc carried past the old typedefs, and bindgen 0.73 now places a union's
  bitfields (`RTL_BALANCED_NODE`'s `Red`/`Balance`) at bit 0 as C does. Nothing caught
  the drift because `verify_offsets` was not gated and could not run on arm64 at all;
  `check_committed_drift` now regenerates the size/offset asserts in every gate (`check --strict`).
  The regen also let `scan_const_vs_island` see amd64 `MI_NUMBER_SYSTEM_PTES = 22000 * 22`
  (upstream `4cba65d760a`, #8613) against the Rust's 22000. Baselined, not ported: that MM
  layout change spans i386/amd64 init and is upstream-sync's (phase-4 review queue).
- **The ucrt Tier 2 case generator reads the WRONG headers, and drops what they lack
  without a word. OPEN, owed** (2026-09-26). `gen_ucrt_tier2_cases.ast_functions` parses
  `#include <mbstring.h>` etc. with no `-I`, so clang resolves the llvm-mingw toolchain's
  own mingw-w64 headers, not `sdk/include/ucrt`. Any UCRT export mingw does not declare
  is never generated and is not in the "held out" announcement either: found because
  `_ismbcblank`/`_ismbcblank_l` (declared at `sdk/include/ucrt/mbstring.h:1134`) were
  missing from the ismbc takeover check. Fix: parse the UCRT headers the DLL is built
  against, then regrade the whole table, since the case set will move. Until then the
  table's coverage is "what mingw declares", not "what ucrtbase exports".
  2026-10-03: `sdk/include/ucrt` is deleted, so "the headers the DLL is built against" is
  now sdk/include/crt, which declares less, not more. The honest source of the export
  list is `ucrtbase.spec`; the declarations for the ones mingw lacks come from git
  history at ucrt-difftest's `REFERENCE_REV` (af738a3b14e, which still carries
  `sdk/include/ucrt`), the same place the reference C now lives.
  **Owner:** none. **Plan:**
  [ucrt-tier2-difftest-design.md](../engineering/active-lanes/ucrt-tier2-difftest-design.md).
  **Next:** since ed4bf167f58 the export list comes from the spec and the exports left out are
  written to `libucrt_ref.ungraded`; what is left is the declarations, so add `REFERENCE_REV`'s
  `sdk/include/ucrt` to the header parse in `tools/vibeos-codegen/src/ucrt_cases/mod.rs`. **Done
  when:** `_ismbcblank` and `_ismbcblank_l` are graded rows and no export is ungraded only because
  mingw lacks its declaration.

- **`test_bindgen_generation` fails under PARALLEL check-tooling and passes alone — it
  blocked a land. OPEN** (2026-09-25). Five of its eleven cases failed inside
  `./vibeos-cli check-tooling` with
  `bindgen: refusing output in another worktree: /tmp`, which is
  `tools/bindgen-stage.sh`'s ancestry walk deciding that `/tmp/.git` exists. Run on its own
  the same file is 11/11, and the very next full `check-tooling` was 69/69, so the guard is
  reacting to something transient rather than to the test's own tmpdir — **what creates a
  `/tmp/.git` is NOT identified**, and no such path exists at rest. Same class as the two
  load-sensitive tests below: the cheap discriminator is running the single file, and it
  should be run before believing a lane broke this.
  It is not free to ignore: this is a `land` PREFLIGHT, so a transient failure rejects the
  submission of whichever lane happens to hit it.
  **Owner:** none. **Plan:** this entry. **Next:** run the file inside a full parallel
  `check-tooling` with a watch on `/tmp/.git`, to find what creates it. **Done when:** the creator
  is fixed, or the ancestry walk in `tools/bindgen-stage.sh` no longer trips on it, and the test
  passes in parallel runs.

- **App sweep findings, 2026-09-25 (`tools/payloads/appstorm`). OPEN.** 38 stock apps and
  applets launched, checked and screenshotted per arch. Fixed on the way: an i386 0x1E in
  `ExAcquirePushLockShared` from `CmpQueryKeyName` (a local lock helper skipped the KCB hash);
  `GetClassNameW/A` dropping the terminator; user-mode `DbgPrint` returning failure; Toolhelp
  snapshots with their counts overwritten; every kernel-built file-object name two characters
  short (`IopQueryNameInternal` used 8 for `FIELD_OFFSET(FILE_NAME_INFORMATION, FileName)`, so
  process names read `svchost.e`). The kmtest sweep now waits for setup's PnP device-install
  burst (~25-35s, measured) before its first test: started inside it, the load-sensitive tests
  failed on every attempt. Still open:

  **Owner:** none. **Plan:** this entry. **Next:** rerun the amd64 rpmprobe payload to see whether
  the missed-marker item still happens after e45b787b39c, then take the "Small" items. **Done
  when:** every item below marked OPEN, Small or pending is fixed or closed as not reproducing.

  - FIXED: folder windows opened from another process never appeared (`explorer.exe <path>`,
    Control Panel, `ncpa.cpl`). Two bugs. (1) `gen-delaylib.py` bound browseui's `NONAME` export
    `SHOnCWMCommandLine` by name, so explorer's `CWM_COMMANDLINE` handler raised `0xc06d007f`
    (all arches). (2) CControlPanelFolder handed its IShellFolder2 pointer to the view as the
    IShellFolderViewCB, so the view's first `MessageSFVCB` ran `ParseDisplayName` and faulted in
    CRegFolder. appstorm on amd64: explorer-folder, Control Panel (18 applets drawn) and
    Network Connections all PASS.
  - FIXED: closing a folder window faulted at RIP 0 in `browseui!CShellBrowser::OnDestroy`
    (`fCurrentShellFolder.Release()` on a freed folder). `CDefView_OnCreate_body` released
    `pdt` and `ppf2` explicitly AND through their CComPtr guards, so every view creation cost
    its folder one reference. Found with a gdb probe logging each AddRef/Release of the folder.
  - FIXED (2026-10-07): with that fixed, browseui warned `Unexpected RefCount > 0 (1)` for the
    view at close, so every folder window leaked its CDefView. `OnNCCreate` AddRefs the view
    for the window's lifetime and `OnFinalMessage` releases it, but the port's `AtlWindow`
    impl never overrode `atl_on_final_message`, whose trait default was empty. The hook is now
    required. amd64 appstorm: 0 warnings (was 4), all 5 folder views freed, 43/43
    (run 20261007-223230-inn5gugc).
  - FIXED: the i386 Control Panel "hang" was a thread busy loading applets while boot-time
    `setup -mini` was still installing devices (7.8s to answer). appstorm now waits for setup
    to exit and gives a slow window 60s, sampling its PC; on amd64 and i386 explorer-folder,
    Control Panel and Network Connections all PASS with titled windows.
  - FIXED: a process that loaded and FreeLibrary'd its only user32 importer (Control Panel's
    applet enumeration in a console process) unloaded user32; the reload failed DllMain on the
    thread's stale `CI_INITTHREAD` (1114), every later user32 importer failed (1450), and
    `powercfg.cpl` hung on i386. user32 now pins itself once connected. `tools/payloads/cplreuse`
    replays it: 12/12 loads on amd64 and i386.
  - FIXED: amd64 setup.exe faulted (RIP `0x1b85ac0`) as registration began. A gdb write-watch
    showed `LdrpManifestProberRoutine` being set by the real setter, from a SECOND kernel32
    mapped at `0x1b50000`: ucrtbase's api-set load went through a redirect that returns a bare
    host name while claiming `RedirectedDll`, so the already-loaded check compared it against
    full paths and never matched. The loader now looks bare redirected names up by base name.
    Registration then reached the csrss crash below.
  - FIXED: registration crashed csrss in `winsrv!ConSrvGetConsole` (0xF4):
    `GetThreadConsoleDesktop` read `ServerData[1]` (basesrv's slot) instead of
    `CONSRV_SERVERDLL_INDEX` (2). amd64 now logs `registration done`.
  - NOT REPRODUCING (2026-10-07), amd64: dxdiag faults in `RtlFreeHeap` (fixed, see the
    `GlobalSize` entry below); explorer raises `0xc06d007f` (a delay-load import that does not
    resolve; arm64 too). No `c06d007f` in any of the 150 newest payload serials on disk, which
    include 53 appstorm sweeps (48 arm64, 3 amd64, 2 i386). Reopen on any recurrence.
  - FIXED: amd64 bugchecks under long GUI runs: 0x1E `c000009a` from a pool allocation, and
    0x1E `c0000005` in win32k (`REGION_Delete(NULL)` from `IntSelectClipRgn` and
    `VIS_ComputeVisibleRegion`). All one bug. `NtUserFindExistingCursorIcon` had a stray
    capture of the module name INTO the resource-name slot, so no LR_SHARED icon ever matched
    (IDC_ARROW looked up 4139 times, never found). Each LoadCursor/LoadIcon made a new icon + two
    bitmaps and leaked a pool string; a repainting WOW64 app reached the 10K GDI quota, region
    allocations returned NULL, and the pool ran dry. Found by counting create vs delete per
    handle type in the WOW64 syscall trace, then logging the icon-cache calls
    (`[WOW64-CURICON]`).
  - OPEN, harness: `smoke --payload rpmprobe` on amd64 FAILED with "`[RPMPROBE] done` never
    appeared" although the serial file has it (line 4201, byte 236K, `VERDICT=PASS`). Boot
    output was 78K bytes; the drain then ran its whole 600s budget over a 39.8MB serial (WOW64
    trace) without matching. The file shows `shell ready` three times for one payload run, so the
    `ready` snapshot restore is the first suspect: the reader may be following a timeline the
    marker is not in. Read the serial for the verdict until this is fixed.
  - ADDRESSED, pending recurrence (2026-09-26): cdfs now has real exception handling
    (`ntkrnl_sys::seh`), so a `STATUS_CANT_WAIT` raise reaches `CdProcessException` and is
    retried or posted instead of bugchecking. Original report: BUGCHECK 0x1E `0xC00000D8` (`STATUS_CANT_WAIT`) during
    boot, in the WoW64 `async32` guest's overlapped `ReadFile` right after
    `[async32] start`, before appstorm launched. `RtlRaiseStatus(0xC00000D8)`, which is the
    field manual's "DUMMY_PSEH defeats cdfs's raise->catch->post async model" class: a
    non-blocking read that has to wait raises, and the catch that would post it to a worker
    never runs. The `[RAISE]` dump held only stack residue, so the raiser (cdfs or Cc) is
    unconfirmed. Run `/tmp/vibeos-cli/20260926-110052-gc3j9quv-smoke-amd64`. Not seen in any
    other serial log on disk.
  - FIXED, harness (a different miss): an amd64 appstorm sweep with 38/38 PASS failed "output
    lacks `[APPSTORM] done VERDICT=PASS`", and the tail it quoted was `[APPSTORM] done VER`.
    `drain_for_marker` returned as soon as the launch marker (a PREFIX of the verdict line)
    appeared, even mid-line. It now finishes the line, bounded at 10s.
  - FIXED: the pushlock `ASSERT FAILED: (*WaitBlock).Signaled != 0` (pushlock.rs 495/643, on
    UP i386 too) was a false positive: the waker's DBG-only `Signaled = 1` was compiled out
    while the ASSERT was live. appstorm i386 38/38 with 0 assertions (was 4).
  - FIXED: amd64 app sweeps were starved, not failing. `Wow64TraceSyscalls` was still 1, and
    every amd64 boot runs user32_winetest under WoW64, so the serial reached ~40MB and apps
    missed their window timeouts (then the run was reaped). Off: serial 2.2MB, 17 min, 36/38.
  - NOT REPRODUCING (2026-09-26), amd64: `sysdm.cpl` and `powercfg.cpl` open but did not close
    (appstorm close=TIMEOUT). Both closed in three sweeps after the WoW64 trace went off and master
    was merged. appstorm now dumps every thread of a process that ignores WM_CLOSE, so a return
    brings its stacks.
  - FIXED: the amd64 print spooler never started. localspl failed `_OpenEnvironment` with 1805,
    because the `Windows x64` environment is in `[AddReg.NTamd64]`, which mkhive (the livecd hive
    builder) never applied. Under dummy PSEH, every winspool RPC to the dead spooler then ended in
    `RpcRaiseException` → `ExitProcess(1)`, so wordpad died before its window and winver died on
    close. mkhive now takes `-a:<arch>`, like setup. arm64 got a `Windows ARM64` environment and a
    winprint destination as well, but its ramdisk does not ship spoolsv yet.
    amd64 appstorm: 38/38.
  - FIXED: amd64 BUGCHECK 0x1E in `REGION_bOffsetRgn` from `co_WinPosSetWindowPos`, after
    ~8,000 `failed to free. pvAlloc=0` lines (2 of 3 appstorm sweeps once `--repeat` soaked the
    payload). A GDI handle leak: a census at the first failed insert showed all 65,536 entries
    live, ~63,000 of them REGIONS owned by `osk.exe`, the WoW64 i386 osk winlogon starts and
    leaves running. Its gdi32 deletes regions through the TEB32 GDI batch, which
    `NtGdiFlushUserBatch` reset without executing, so none was ever deleted; once the table
    filled, every Create* returned NULL. The NULL frees were only pens failing to insert.
    Fixed by executing the guest batch (see the WoW64 GDI-batch entry). `GDIOBJ_hInsertObject`
    now says `Could not get a free entry` as the C did, and dumps `[GDI-CENSUS]` by type and
    owner once. Harness side note: appstorm's own `osk` FAILs with `windows=0` because
    winlogon's instance holds the single-instance mutex, not because osk is broken.
  - FIXED: dxdiag's heap corruption (`RtlpRemoveFreeBlock`, amd64). kernel32-rust `GlobalSize`
    ran its translated `_SEH2_EXCEPT` arm unconditionally, so GlobalSize/LocalSize returned 0
    for EVERY block on every arch. The edit control sizes its undo buffer from
    `LocalSize()/2 - 1`, which wrapped to a 0-byte allocation it then wrote into. Found with
    `APPSTORM_PAGEHEAP=1`, which faulted at the write (`EDIT_WM_Create`, `*es->undo_text = 0`).
  - OPEN, page heap: under `APPSTORM_PAGEHEAP=1` wordpad faults in comctl32
    `TOOLBAR_AddBitmap` storing through the NULL that `ReAlloc` (LocalReAlloc) returned. Without
    page heap wordpad passes, so the suspect is page-heap allocation failing (it spends >= 2
    pages per block), met by comctl32 not checking ReAlloc. Also: upstream's page heap never
    implemented its normal-heap fallbacks (`FIXME` + `ASSERT(FALSE)`); the translation dropped
    those ASSERTs, so hitting one returns NULL silently instead of stopping.
  - OPEN, SMP lane (2026-09-25, handed off): `tools/payloads/rpmprobe` has a race phase (per CPU,
    one thread copies across a page boundary with Read/WriteProcessMemory while another
    commits/decommits that page). Run with `VIBEOS_QEMU_SMP=N ./vibeos-cli smoke --arch X
    --payload rpmprobe` and read `[RPMPROBE] ... race` in the serial.
    i386 `-smp 4`: PASS (46,273 copies ok, 686,336 clean errors, 0 silent, no bugcheck).
    arm64 `-smp 2`: the 2026-09-25 race-phase wedge is GONE (re-run 2026-10-04: PASS, 84,671
    copies, 0 silent; presumably fixed by the 09-26 KNODE/affinity/spinlock work). arm64
    `-smp 4`: PASS 3 of 4 (59,153 / 63,700 / 902 copies, 0 silent). The fourth died BEFORE the
    probe ran, in first-boot setup: `BUGCHECK 0x50` on `0xfffffa800041d560`, faulting in
    `CmpFindSubKeyByName` entry (`cmlib-rust/src/cmindex.rs:1201`) under setupapi's install
    work, i.e. a key-node pointer that was no longer mapped. It was 1 in 8 arm64 `-smp 4`
    boots that ran past setup. 2026-10-05: the hive cell-map race (HvpAddBin freeing a
    `BlockList` other CPUs still index) was found and fixed under `-smp 2`; it matches this
    shape. CLOSED 2026-10-07 on that fix: 8/8 arm64 `-smp 4` boots and 8/8 rpmprobe races
    (43,929-62,117 copies, 0 silent, no bugcheck; runs 20261007-105543-x416okl3 and
    20261007-112018-ezkfnnie). Reopen on any recurrence. Artifact: `~/vibeos-flake-farm/fails/smp-arm64-cm0x50-20261004/`.
    The `ke/ipi.rs` `== SYNCH_LEVEL` assert was already re-contracted to `>= DISPATCH_LEVEL`
    and no longer prints.
    amd64 `-smp 2` and `-smp 4`: FIXED 2026-10-04. The boot death seen 2026-09-25 was
    intermittent (2/8 and 9/16 `-smp 2` boots reached the desktop), with five unrelated-looking
    faces: csrss `0xC000001D` twice at the same basesrv address, `0x6B`/`0xC0000032`, a kernel
    `0x1E` at a garbage PC, `0x4C`/`STATUS_INVALID_IMAGE_FORMAT`, and double faults in the
    unwinder. Cause: amd64's lazy-idle TLB let a CPU woken from `hlt` by a DEVICE interrupt
    run the ISR with deferred shootdowns unserviced; the IDE ISR wrote PIO sector data through
    a stale translation of a recycled system VA, so successful reads left their pages zero
    and some other page took the data. `KiInterruptDispatch` now services the deferral first.
    After: 8/8 `-smp 2` boots to desktop with zero corrupt reads; rpmprobe passes the race at
    `-smp 2` (84,240 copies) and `-smp 4` (76,114), 0 silent, where `-smp 4` had hung. Field
    manual: "Successful reads that leave their pages ZERO".
  - FIXED: `ReadProcessMemory` over an uncommitted page bugchecked (0x1E from
    `MmProbeAndLockPages` in `MiDoMappedCopy`). See the `MmCopyVirtualMemory` entry below.
  - FIXED: `SystemProcessorPerformanceInformation` reported no idle time. The ex-rust helpers
    that read the idle thread's KernelTime/UserTime were placeholders returning 0. They now read
    it, and cpuprof on i386 shows 10000ms idle per 10s once the PnP burst ends.
  - Small: Date/Time's analog clock is not drawn; Add/Remove Programs' info pane draws text as
    a column; the Properties size line loses its closing parenthesis; comprobe hangs after
    closing the sheet (not yet shown to be a product bug).
  - Kernel `ASSERT FAILED: (*WaitBlock).Signaled != 0` at `ex-rust/src/pushlock.rs:643`,
    seen once during an i386 sweep.
- **Retire the other modules' printf/varargs C shims the way shell32's went. USER-MODE SIX
  DONE 2026-09-25; the rest OWED.** desk, msgina, sysdm, netcfgx, userenv and syssetup compile no
  shim now. The strsafe printf family is `strsafe_rust::StringCchPrintfW!`/`StringCbPrintfW!`/
  `StringCbPrintfExW!`, which CALL msvcrt's variadic `_snwprintf`. The modules' own variadics
  (sysdm `ResourceMessageBox`, syssetup's exported `pSetupDebugPrint` and `FatalError`) RECEIVE
  their arguments the va-slots way. userenv's two data globals are `#[no_mangle]` Rust statics
  now; its shim's `StringCchPrintfW` also passed `cchDest` where strsafe passes `cchDest - 1`.
  Graded by `strsafe-difftest` against the genuine strsafe.h: 59,853 cases over every size, flag
  and NULL out-param, and it catches a planted off-by-one in either the bound or the remaining
  count. **Still owed**, each its own class:
  - variadic RECEIVERS: aclui `LoadAndFormatString`, wldap32 `ber_printf`/`ber_scanf`, dhcpcsvc,
    msvcrt's 30 CRT shells;
  - the kernel drivers' debug-print shims (pcix, pciidex, uniata, scsiport, storport, usbhub,
    usbport, usbstor, acpi). These cannot call msvcrt, so they would be va-slots receivers;
  - ~~usersrv's `usersrv_rust_strsafe_shim.c`~~ DONE 2026-12-10, along with win32k's
    `freetype_rust_shims.c`: both call strsafe-rust's ntstrsafe now.
  **Owner:** none. **Plan:** [stable-toolchain-plan.md](../engineering/stable-toolchain-plan.md).
  **Next:** convert aclui `LoadAndFormatString` to a va-slots receiver and delete its
  `rust_varargs_shim.c`. **Done when:** no module under "Still owed" compiles a printf or varargs
  C shim.
- **amd64 payload gate misses a launch marker that IS in its own serial log. UNOWNED**
  (2026-09-23). `smoke --arch amd64 --payload regdiff` failed twice with "'[REGDIFF] done'
  never appeared" after draining its full budget, while `payload/amd64-uefi_serial.log` from
  the SAME run holds that line (line 1820, after the last `shell ready` at 1285). So the
  bytes reached the log file but not `vm.serial_output()`, which the test reads; i386 and
  arm64 see the same payload's marker fine. The log also carries three `shell ready` lines —
  check whether the fixture rebooted and the reader stayed attached to a dead stream.
  Evidence: `/tmp/vibeos-cli/*-smoke-amd64/payload/{pytest.log,amd64-uefi_serial.log}`.
  **Owner:** none. **Plan:** this entry. **Next:** rerun `smoke --arch amd64 --payload regdiff`:
  e45b787b39c (2026-12-06) changed how snapshot-restored boot output reaches the test, and nobody
  has checked it against this case. **Done when:** regdiff passes on amd64, or the reader that
  loses the marker is named and fixed.

- **`afd` BUGCHECK 0x1E on a pending receive: `FCB->ReceiveIrp.InFlightRequest != Irp`.
  OPEN** (2026-09-21). Found by the new apitest harness on its third boot, running
  `afd_apitest send`. Signature: `*** ASSERT FAILED: FCB->ReceiveIrp.InFlightRequest == Irp
  at read.rs:662`, then `BUGCHECK 0x0000001E (0xc0000005, ...)` with
  `TrapFrame.Rip = afd.sys+0x89C6`. **The translation is FAITHFUL** — `read.c:279` does the
  same `ASSERT` followed by the same unconditional `InFlightRequest = NULL`, in both
  `AfdConnectedSocketReadComplete` and its datagram sibling at `:558`. So the defect is not
  that shape; the defect is that the invariant is FALSE by the time we get here, i.e. the IRP
  completing is not the one recorded in flight. That is the lead: who sets
  `ReceiveIrp.InFlightRequest`, and which path completes a receive without going through it.
  (I first wrote this entry blaming read.rs's structure, having read only our side — the C
  was one grep away and says the same thing.) Reproduce:
  `tools/payloads/apitest/quarantine-amd64.txt` currently skips
  `afd_apitest.exe send`; remove that line and run the apitest payload.
  Quarantined only so the other 61 suites can be characterised, NOT because the test is wrong.
  **Owner:** smp-bringup. **Plan:** this entry. **Next:** `send` has been out of the quarantine since
  01e3d2135fb (2026-12-04, one sweep with no crash), so run `afd_apitest send` repeatedly on amd64
  and watch for the assertion. **Done when:** the path that completes a receive without
  `InFlightRequest` is found and fixed, or enough repeats pass to close this as not reproducing.

- **amd64 conformance: `services.exe`, `lsass.exe` or `setup.exe` faults in the second pass, or the
  sweep hangs. OPEN, probable cause fixed** (filed 2026-12-21). Every fault placed so far came
  after the harness's second snapshot restore: the ten runs tallied in
  `~/vibeos-rust-staging/services-av/rewind-tally.md` (build host), plus `kjZM5R` and `UcQ57B`.
  None was in the first pass, which does the same guest work.
  - `setup.exe`, four runs, all on commits without the fix below: `20261221-073028-so2UJe` and
    `20261220-182215-uwcXUU` fault at the same address, 000007ffb7030868; `20261221-134819-UcQ57B`
    faults elsewhere; `20261220-210140-kjZM5R` is a breakpoint (80000003), not an access violation.
  - **Probable cause:** QEMU 10.2+ kept stale translated code across our `stop` + `loadvm`; the
    harness flushes it since d4ed700a908 (field manual, "After a `loadvm`, processes run another
    image's code"). That QEMU skips the flush is measured; that it causes these faults is not proven.
  - **Test, one medium, 8 boots each way:** faults 1 of 8 without the flush, 0 of 8 with it
    (p = 0.50); faults or hangs 3 of 8 against 0 of 8 (p = 0.10). Supporting evidence only: pooled
    after the fact with fex's 6 and 6 boots, which used a different script, faults or hangs are
    7 of 14 against 0 of 14 (p = 0.003) and faults alone 3 of 14 against 0 of 14 (p = 0.11).
  **Owner:** conformance. **Plan:** this entry. **Next:** a run with d4ed700a908 that shows such a
  fault or `PROBE_HUNG` is a new bug: send its run dir to the owner. **Done when:** enough amd64
  gates with the flush pass clean to close this, or a fault with the flush in shows another cause.

- **`advapi32_apitest RtlEncryptMemory` crash-loops `services.exe`. OPEN** (2026-09-21).
  Serial shows `[EXIT-THR] image=SERVICES.EXE` and `eventlog.exe` repeating and the guest
  never advances. Subtest-level skip in the apitest quarantine.
  **Owner:** none. **Plan:** this entry. **Next:** the subtest has been out of the quarantine
  since 01e3d2135fb (2026-12-04, one clean sweep), so repeat it alone on amd64 and check that
  `services.exe` stays up. **Done when:** the crash is root-caused, or enough repeats pass to
  close this as not reproducing.

- **`opengl32_apitest` wedges the guest during subtest enumeration. OPEN** (2026-09-21).
  It never reaches the `Valid test names:` output, so the whole suite is quarantined rather
  than one subtest.
  **Owner:** none. **Plan:** this entry. **Next:** the suite has been out of the quarantine since
  01e3d2135fb (2026-12-04, one clean sweep), so repeat it alone on amd64. **Done when:** the wedge
  is root-caused, or enough repeats pass to close this as not reproducing.

- **Subtests that finish since the hangs are gone, without a baseline. OPEN** (2026-12-25). Four
  subtests released from the quarantine on 2026-12-04 now run to the end but fail some of their
  checks, with the same counts in 4 boots on master `d308c1b0a35` (amd64, solo image): `cmd_apitest`
  `attrib` 114 of 610, `cmd_apitest` `pushd` 6 of 195, `msvcrt_apitest` `static_construct` 2 of 28,
  `user32_apitest` `GetUserObjectInformation` 208 of 2041. `apitest.txt` has no rows for them, so a new
  failure in them would not show.
  2026-12-26, in the eight full sweeps of the spawn/teardown closure (`known-bugs-closed.md`), where each
  suite starts in a writable folder of its own: `attrib` fails 0 checks. `pushd` still fails 6; lines 118,
  124 and 125 of the test use `C:\Program Files`, which the live CD's scratch disk C: doesn't have, so
  that is test setup. `static_construct` (2 of 28) is unchanged.
  Windows 11 passes `attrib`, `pushd` and `static_construct` in full, and in `GetUserObjectInformation`
  fails 130 other checks, none of ours (`tools/conformance-baseline/win11-amd64/apitest.txt`). The
  `static_construct` failures come from DLLs with thread-local data staying loaded (entry "DLLs loaded at
  runtime stay in memory"). `GetUserObjectInformation` passes all 2041 since win32k checks the whole
  buffer before it answers (2026-12-26, twice in `20261226-144659-9lHxXo`; 208 failed before).
  Runs: `20261225-152005-SlSWQ3`, `20261225-152008-YInBZW`, `20261225-153201-Myx0Dc`, `20261225-153204-x9gfxr`, `20261225-154013-gqZu9w`.
  **Owner:** conformance. **Plan:** this entry. **Next:** record today's counts as the baseline in
  `apitest.txt`. **Done when:** the four have baseline rows; working out which failures are ours
  continues from there.

- **browseui's auto-complete thread can use its object after it is gone. OPEN** (2026-12-27, conformance).
  `browseui_apitest IAutoComplete` ended with c0000005 in five of six full sweeps, always at
  `browseui.dll+55964`: `CAutoComplete::DoThreadWork` reads `m_hWnd` of the object after sorting its list
  (20261227-002240-G29pMj). The sixth ran to the end with 4 failures (20261227-020558-6C7LuF). The thread
  is started with the bare pointer and holds no reference, in the C++ as well. By reading, not proven:
  the test releases the object meanwhile. A reference for the thread would do, but the last release must
  not then destroy the windows from the thread. A simpler way (2026-12-31): give the thread a block of its own, with
  its job, the window and a "cancelled" flag, so that it never touches the object; about 60 lines. The sort it runs is
  wrong as well, see "What the shell can't do yet". **Done when** the test runs to the end in ten boots.
- **A region that is millions of rows high can't be slanted here. DELIBERATE, not a bug** (2026-12-27).
  `ExtCreateRegion` and painting stop at 4 million rectangles (`MAX_TRANSFORMED_RECTS` in win32k's
  region.rs) and fail with error 8. Windows 11 takes a single slanted rectangle of 100 million rows and
  works on it for 5 to 11 s; 1,000 rectangles of 10,000 rows each it refuses with error 8 too
  (20261227-000623-DZI2hM, copied to `~/vibeos-rust-staging/stub-audit/bigrgn/`). The limit bounds the
  time a call spends in the kernel with the region locked. Raise it only for a program that needs it.
- **A DC keeps working after ReleaseDC. OPEN, small** (2026-12-26). For `GetDC(NULL)` followed by
  `ReleaseDC`, Windows 11 refuses `SelectObject` with a region, `OffsetClipRgn` and `ExtTextOutW` on
  the old handle; here they succeed, because win32k keeps the DC for the next `GetDC`. A program that
  uses a DC too long draws on the screen here and doesn't on Windows. Measured with one program on both
  (ours: 20261226-230652-lw01pN, Windows: 20261226-203444-H45rgP). It also showed that `ExtTextOutW`
  leaves the last error 0 on Windows when it succeeds or the DC is gone; ours leaves it alone or sets
  0x57. No known program depends on either. **Owner:** none. **Next:** what `DceReleaseDC` would have
  to do so that the handle is refused until `GetDC` returns it again. **Done when:** `gdiown` checks it.
- **FrameRgn draws a frame of the wrong width when the DC scales or turns. OPEN, small** (2026-12-26).
  Without a transform, mirrored, moved, at half size or turned by 90 degrees it matches Windows 11; in 10
  of 20 measured cases it doesn't (20261226-212509-yI40y5; Windows: 20261226-190849-9ySxhW, copied to
  `~/vibeos-rust-staging/stub-audit/paintrgn/`). We make the frame first and transform it. At a scale of
  1.3 Windows' picture fits a frame made afterwards: its height is the exact 1.3, its width is rounded up
  to whole pixels. The turned cases aren't understood. No known program or apitest row depends on it.
  **Owner:** none. **Next:** find a rule that fits all 20 cases on the host, then `NtGdiFrameRgn`.
  **Done when:** `gdiown` checks the frame in all 20 (`painted_regions`, the zeros in its table).
- **137 apitest subtests that Windows 11 passes fail here (OPEN, 2026-12-26; a list to measure
  against, not one bug).** In eight full amd64 sweeps (531's code, built with `fdc7ae227ad`; the runs are
  in the closed spawn/teardown entry in `known-bugs-closed.md`), 137 subtests that Windows 11 passes in
  full fail at least one check in every sweep. None fails in only some sweeps. Counted by failed checks,
  not by exit code. The rows, with failed checks per sweep:
  [`apitest-amd64-vs-windows11.md`](../engineering/apitest-amd64-vs-windows11.md).
  - Three are test setup and not judged: `user32_apitest` `LoadImageGCC`, `ntdll_apitest` `NtReadFile`
    and `NtWriteFile` write below `%SystemRoot%`, which is the read-only CD in a sweep. Of the other 134,
    `cmd_apitest` `pushd` and four of `cd`'s seven failures are test setup too (`C:\Program Files`).
  - 13 break off, so their later checks are not seen. Six in `shlwapi_apitest` stop on 0x80000100 inside
    shlwapi: `CharUpperNoDBCS`, `IStreamPidl`, `MapWin32ErrorToSTG`, `NextPath`, `SHGetFileDescription`
    and `SHInvokeCommandsOnContextMenu`. Seven stop on 0xC0000005: `ntdll_apitest` `_vsnprintf`,
    `_vsnwprintf`, `sprintf` and `NtQueryVolumeInformationFile`, `kernel32_apitest` `SystemFirmware`,
    `shlwapi_apitest` `SHPropertyBag`, and the setup row `LoadImageGCC`.
  - `user32_apitest` `SetCursorPos` is a real bug: the low-level mouse hook is called twice for one
    movement.
  - Account and session differ. Windows: a local administrator, elevated, session 1, on the console
    (`20261226-041016-5lHnCL`). Ours: Administrator, logged on automatically on the live CD; session 0
    from reading the code, not printed. No failure message points at that, but a row that depends on it
    without saying so would not show; a failure only the account explains isn't our bug.
  - Fixed since the count: 34 rows, 21 of them GDI (2026-12-31). 100 of the 134 are left; the list names the fixed ones.
  - Good small first ones: `msvcrt_apitest` `static_construct` (cause in the entry below).
  **Owner:** conformance. **Plan:** this entry and the list. **Next:** make the sweep report compare a sweep
  with the list. **Done when:** the list is on master and the sweep report flags a row that gets worse.
  The failures themselves aren't part of it.
- **DLLs loaded at runtime stay in memory after the last FreeLibrary if they have thread-local data.
  OPEN** (2026-12-25). Since `244c0422339` (2026-11-05) ntdll keeps every such DLL until the process
  ends (`ldr/tlsdyn.rs`), a deliberate stopgap: a thread created after an unload would copy its
  thread-local template from unmapped memory. About two thirds of the DLLs in an amd64 build have
  thread-local data, so most of our DLLs never leave, and mistakes in unloading (a thread or callback
  still running in the DLL) have stayed hidden; they are expected to show with the fix.
  `msvcrt_apitest` `static_construct` fails 2 of 28 checks because of it (Windows passes all 28). Probably also `appshim_apitest`
  `ignorefreelib`, 3 checks: `msi.dll` and `esent.dll` have thread-local data and stay, `avifil32.dll` has none and goes.
  **Owner:** conformance. **Plan:** this entry. **Next:** build and boot branch `tls-dll-unload`, whose
  `tlsprobe` checks that the DLL is gone after the last FreeLibrary, starts a thread and waits for it,
  loads the DLL again and checks for fresh values, then runs 200 load/unload rounds. **Done when:**
  `static_construct` passes, `tlsprobe` gives Windows' answers for unload and reload, the full sweep
  shows no new crash or hang against the eight sweeps of 531's code, and Chrome and the hostapps payload run through.

- **A registry key's full path comes back in capitals. OPEN** (2026-12-31). `NtQueryKey` with `KeyNameInformation` gives
  `\REGISTRY\MACHINE\SYSTEM\CONTROLSET001\SERVICES\...`; Windows keeps the spelling the key was created with. Programs see it, and so
  does every driver in the path its `DriverEntry` gets (kmtest `IoDeviceObject`, `IoDeviceObject_drv.c:188`, which Windows 11 passes).
  `CmpQueryNameInformation` (`config-rust/src/cmapi.rs`) copies the names from the cache, which holds them in capitals; the C does the same.
  `CmpConstructName` in the same crate takes them from the keys.
  **Owner:** research. **Plan:** this entry. **Next:** build the answer with `CmpConstructName`, and add a check that compares the case to
  `ntdll_apitest` `NtQueryKey`. **Done when:** that check passes here and on Windows 11, and `IoDeviceObject_drv.c:188` passes.

- **Shortcuts (`CLSID_ShellLink`) have no `IPropertyStore`. OPEN** (2026-12-31, read in the code; `com_apitest` `windows_storage` reports
  it too). Installers use it to put a taskbar ID (AppUserModelID) on a shortcut; ours answers `E_NOINTERFACE`. ReactOS doesn't have it either.
  **Owner:** none. **Plan:** this entry. **Next:** implement it in `shell32-rust/src/shell_link.rs` and keep the properties in the
  `.lnk` file. **Done when:** a program sets the ID, saves the shortcut, loads it again and reads the same ID, and Windows 11 reads it from the file too.

- **Windows parts that Chrome asks for and VibeOS lacks. OPEN** (2026-12-31, from the "class not registered" lines of a Chrome run,
  `20261228-104536-e0nMBg`). Chrome goes on without them:
  - sound devices (`MMDeviceEnumerator`): `dll/win32/mmdevapi` is in the tree but not built; part of the Vista audio stack
    ([`modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md), "HD Audio");
  - the network state (`NetworkListManager`, `netprofm.dll`): not in the tree;
  - jump lists (`CLSID_DestinationList`): not implemented;
  - `directmanipulation.dll` and `twinapi.dll`: not in the tree.

  **Owner:** none. **Plan:** this entry. **Next:** `NetworkListManager`, which other programs can use to ask whether there is a connection.
  **Done when:** each part is built, or a line here says why not.

- **The Windows 11 column for kmtest is from 2026-10-12 and lacks 33 tests that run here** (2026-12-31), among them the cache manager's.
  So it isn't known whether the 27 checks that `CcMapData`, `CcPinRead`, `CcCopyRead` and `CcCopyWrite` fail here fail on Windows 11 too.
  **Owner:** conformance. **Plan:** this entry. **Next:** a new `vibeos-cli winref kmtest` run at the next opportunity.
  **Done when:** `tools/conformance-baseline/win11-amd64/kmtest.txt` has every test of our own baseline.

- **A thread killed with TerminateThread can still lose its TEB while a DLL with thread-local data
  loads. OPEN, rare** (2026-12-26, from reading). ntdll gives every thread of the process a block
  (`ldr/tlsdyn.rs`). A thread that ends by itself can't leave the loader meanwhile, but a killed one
  passes no lock: if its TEB goes between the read and the write, and something else takes the address,
  the TLS pointer is written there. Windows does this step in the kernel
  (`NtSetInformationProcess(ProcessTlsInformation)`), with the thread protected against its end.
  **Owner:** conformance. **Next:** implement ProcessTlsInformation, with the 32-bit TEB of a WoW64
  process, and use it in `tlsdyn.rs`. **Done when:** ntdll's walk writes to no other thread itself, and
  `tlsprobe` passes its rounds with killed threads in 64 and 32 bit.

- **THE APITEST WEDGE CLUSTER: the "bounded `WaitForSingleObject` that never times out"
  root cause is FALSIFIED. The timeout DOES fire. OPEN, and back to un-attributed**
  (2026-09-24, corrected 2026-09-25).

  **2026-12-04: ntdll_apitest is OUT of the cluster, and it does not wedge on today's
  master.** Run alone with the quarantine ignored it BUGCHECKed 0x1E, deterministically, at
  NtCreateThread (KeContextToTrapFrame trusted a user context's selectors and EFLAGS NT),
  then NtQueryInformationProcess (OutputBounce passed a NULL user buffer straight through)
  and NtSystemInformation (SSI_* handlers loaded the caller's buffer outside any fault
  protection). All three fixed in dd01ab6eecb; ntdll now reaches `done` (140 subtests) and
  is released from the quarantine on a full sweep (675 subtests). **The rest of the cluster
  (msvcrt x4, kernel32, cmd x3) does not reproduce either**: each suite alone with the
  quarantine ignored reached `done` with 0 timeouts, and the full sweep with every entry back
  in reached `done` (749 rows, 3 survived per-subtest timeouts), so all are released
  (4f949135af8). Treat this entry as NOT REPRODUCING; re-open it only with a fresh serial.

  **Owner:** none. **Plan:** this entry. **Next:** have someone decide how many clean full sweeps
  close this, then run them with `characterize.py --arch amd64`. **Done when:** that many sweeps
  reach `done`, or a fresh serial of a wedge reopens the hunt.

  **2026-12-21: REOPENED, and one instance EXPLAINED from a live guest** (research;
  20261221-194426-v0OJPD, wow64-wine on f113383bc7f, ONE vCPU, `user32 monitor`). It is not a
  lost wakeup or timeout. The sweeper is past the child wait and the 15 s pump join, inside
  `CloseHandle(rd)`: IopCloseFile waits, with no timeout, for the pipe FILE_OBJECT's Lock, which
  the sweeper's own pump holds while its ReadFile waits for data. The read never ends because a
  process the test left behind (pid 1956, `user32_winetest`) is still alive; that it holds the
  pipe's write end is inferred. sweep.c now never closes a pipe under a pending read: it prints
  `[APITEST-SWEEP] ORPHAN`, dumps and kills what was left, and fails the subtest.
  **The OS bug, FIXED** (consrv guiterm.rs, `GUI_REQUEST`): pid 1956 waited for csrss, whose API
  thread waited with no timeout in GuiInitFrontEnd for a console window. The request was a
  posted thread message, and another console's PM_DESTROY_CONSOLE emptied that queue (guiterm.c
  does the same). `constorm` hangs the old code in 5 of 6 boots (LPNaz8, O45C3C, hPxcXZ, Ztd6Oo,
  8LLSZ0; not qc6NIx) and the fixed code in 0 of 7. That the drain is what ate v0OJPD's own
  request is inferred: its queue was empty and its window never made.
  **A second case, CLOSED by the same fix:** 20261222-014917-MJ2Jzi (`input`, 2 vCPUs, a build
  without it). In its RAM the test's child waits in kernel32's console connect, and csrss tid 508
  sits in ConSrvConnect > ConSrvAllocateConsole > ConSrvInitConsole on an event never set.
  Evidence: `~/vibeos-rust-staging/fresh-eyes/MJ2Jzi/` (ram.bin, threads.txt, mj.py).
  **Probably the same, no dump:** 20261221-165628-IwxiJy (`class`, 2 vCPUs) and master's
  20261221-194333-cB92CS (`input`, 2 vCPUs). Neither build has the fix, and both payload logs
  (`payload/amd64-uefi_serial.log`) stop inside that test, as MJ2Jzi's does. They are not the
  setup stall below: the run's own `serial.log` ends during driver installs, but that is the
  smoke boot, which always stops at the desktop marker.
  A stall now ends the lane after 5 minutes (`progress_stall_secs`), and `hang-cpustate.txt`
  lists every thread with its state, wait objects, timer and run-queue place
  (`vibeos-test/src/thread_dump.rs`); `VIBEOS_HOLD_ON_HANG=<secs>` keeps the VM. Evidence, with
  the guest's RAM: `~/vibeos-rust-staging/research/wow64-native-compare-20261221/`.
  **Owner:** research. **Next:** keep the two unexplained sightings open until the wow64-wine
  lane has run clean for a while; the next one leaves a thread dump.

- **LiveCD setup never finishes: a driver installer stops for good (CAUSE FOUND and FIXED,
  2026-12-22).** A thread could be opened between PspCreateThread listing it and inserting it; the
  open took its create information, so the creation failed and the thread died unstarted (exit
  status 0xC000004B). The plug and play service lost its RPC listener that way, and rundll32
  waited for its answer for ever. The opener was the service's own DeviceInstallThread: starting
  rundll32 loads a DLL with thread-local storage, and ntdll then opens every thread of the process.
  ObOpenObjectByPointer now refuses a thread or process that is not inserted yet.
  Seen in 20261222-174257-MuEv1K (RAM image) and 20261222-032116-APxymG (same exit status, no RAM
  image). Holding the window open for 5 s hung setup in 20261222-200312-3LORLe and named the opener.
  Test: the ObOpenCreating kernel test. Field manual: "CreateThread fails now and then with
  ERROR_INVALID_PARAMETER". Not known: whether the older Root\RamDisk stall was this too.
  Evidence: `~/vibeos-rust-staging/research/sweeper-stall-20261222/` and
  `~/vibeos-rust-staging/research/thread-open-proof-20261222/`.
  Left over: see what Windows and Wine do when a service cannot create its RPC listener thread (we
  log it and the service runs on without one). Also, srvsvc logs `RpcServerListen() failed (Status
  6b1)` (RPC_S_ALREADY_LISTENING) in every setup boot looked at; the C logs it and returns just the
  same, so it is probably harmless, but who listens first has not been checked.

  The previous entry here claimed the cluster was a 120s `WaitForSingleObject` failing to
  expire, and unified it with the winlogon hang as one kernel bug. **One isolated boot
  with the quarantine disarmed refuted it**, and the refutation was one command away the
  whole time:

      $ gen_suites.py --arch amd64 --only msvcrt_apitest.exe --ignore-quarantine
      $ characterize.py --arch amd64 --rounds 1 --only msvcrt_apitest.exe --ignore-quarantine
      [APITEST-SWEEP] exit    msvcrt_apitest.exe _wsystem code=0          <- PASSES
      [APITEST-SWEEP] exit    msvcrt_apitest.exe system  code=3           <- PASSES
      [APITEST-SWEEP] TIMEOUT msvcrt_apitest.exe log10 (120s) - terminated <- TIMEOUT FIRES
      [APITEST-SWEEP] done total=1 launched=1 subtests=55 failstart=0 timeouts=1

  **`log10` is the control the earlier run had and did not use.** It is the same
  `WaitForSingleObject(pi.hProcess, 120000)`, on the same object type, in the same boot,
  and it expired on schedule. A bounded wait that demonstrably times out 120s after a
  hung child cannot also be the mechanism that never times out.

  What survives from the earlier investigation, and what does not:

  - **FALSIFIED — "the wait never expires".** `log10` times out in the same boot. The
    argument was "`sweep.c` bounds every wait, so it must advance within ~145s"; that is
    true of the *waits* but the stalled span also holds `CloseHandle(wr)` and
    `CreateThread`, which are not waits and are not bounded either. The reasoning
    enumerated two candidates and there were four.
  - **FALSIFIED — "the wedge is SELF-CONTAINED".** Isolated msvcrt with every quarantine
    entry ARMED reaches `[APITEST-SWEEP] done`: 55 subtests, 3 bad, 4m49s. The wedge needs
    something the isolated run lacks — cross-suite residue, or it is a rare race. Note the
    earlier isolated boot *did* stall at `_wsystem` under the same restriction, so it is
    intermittent, which is also why one green isolated run must not un-quarantine anything.
  - **UNSUPPORTED — the unification with the winlogon hang.** That rested entirely on the
    shared never-expiring-wait mechanism. Same call and same object type is a shared
    *predicate*, not a shared cause; the winlogon entry itself asked whether it was "a
    coincidence or the link" and the answer is still unknown. They are two entries again.
  - **STANDS — the box is ALIVE while the sweep is stuck.** The serial grew 779 bytes in
    25s (eventlog, LSASS) during the stall. That measurement is independent of the wait
    hypothesis and still overturns `quarantine-amd64.txt`'s "the box is dead, not the
    harness waiting". It is one stuck process, not a dead guest.
  - **STANDS — `CreateProcessA` returned.** The `spawned` line printed in the observed
    stall, so process creation is excluded from that instance.

  **Next:** the stall is somewhere in `spawned` → `closed` → `waiting` → the wait, and
  `sweep.c` now prints all three, so the next occurrence localises itself with no new
  build. Do NOT go looking at timer insertion/expiry first: the whole chain
  (`KeWaitForSingleObject`, `KxSetTimerForThreadWait`, `KiComputeDueTime`,
  `KiInsertTimerTable`, `KiComputeTimerTableIndex`, `KiCheckForTimerExpiration`,
  `KiTimerExpiration`, `KiTimerListExpire`) was read against the C it was translated from
  and is faithful, and upstream had made **zero** commits to `ntoskrnl/ke/` or
  `ntoskrnl/ob/` **as of its 2026-09-22 tip `9dc3ca87209`**, so the bug oracle was silent
  on the wait path. That measurement went stale the same night: upstream `091855fc4f9`
  (2026-09-25, `ke/i386/thrdini.c`, NPX ownership flush) arrived in a later fetch and has
  since been ported. It does not touch the wait path, so the conclusion here stands — but
  re-run the range check rather than trusting this sentence, which is a timestamp and not
  a property. One known latent
  quirk, shared with upstream and therefore not our regression: `TIMER_TABLE_SIZE` is 512
  while `DISPATCHER_HEADER.Hand` is a `UCHAR`, so hands 256-511 truncate on store and
  `KiRemoveEntryTimer` does its bucket-empty bookkeeping against the wrong slot.

  Proximate context, offered as context and NOT as a cause: `_wsystem`'s grandchild fails
  `co_UserCreateWindowEx(ConsoleWindowClass): NCCREATE` just before the stall — but that
  message is AMBIENT (counted 11-16 times in all 42 archived serials including healthy
  ones), so its position there is suggestive only.

  **Method note, because this cost a wrong root cause in the repo:** the refuting artifact
  was a run I was already going to do, and I wrote the conclusion first. The specific trap
  was circular and is now closed in the tool: the quarantine entry that RECORDS a wedge is
  also what SUPPRESSES it, so `--only msvcrt_apitest.exe` printed `SKIP ... _wsystem` and
  completed clean — a green run that proves nothing about the bug it was launched to
  reproduce. `gen_suites.py --ignore-quarantine` (and `characterize.py --only /
  --ignore-quarantine`, which implies `--no-quarantine`) exist so that reproducing a
  quarantined wedge does not mean hand-editing the file that records it.

- **`user32 menu` in the wow64-wine lane sometimes hits the 120 s limit (OPEN, 2026-12-22).**
  Killed there in 20261221-171605-fL059M and 20261221-194426-v0OJPD. It finished in every run where
  it came before `input` (7-14 failures) and, with `wow64-csr-trace` cutting the LPC log, in three
  after it (11-12). With `quiet: true` it finished in both runs that got that far (16 failures,
  20261222-030924-WEKSqE, -032033-HEdgeU). So load is the likely cause: the LPC trace, or winlogon's
  applet tour. Which one is not shown, and no run was on a quiet host. **Owner:** fex. **Next:** if
  it times out again with both gone, run it alone on a quiet host.
- **Idea, unmeasured: cdfs asks for a media check on each uncached read.** CdVerifyVcb sends
  IOCTL_CDROM_CHECK_VERIFY, and cdrom.sys answers from a work item on a priority-12 kernel worker,
  so a program paging in from the live CD costs 500-770 worker switches a second. It is what the
  C does. Trusting a recent answer for a moment might speed up live-CD boots. **Next:** count the
  requests in one boot and time it with the check skipped. **Owner:** none.
- **`NtGdiGetBitmapBits` BUGCHECKs 0x1E and the ntoskrnl address is a RED HERRING.
  OPEN** (2026-09-24). `0x0000001E (0xffffffffc0000005, ntoskrnl.exe+0x2B6B0, ...)`,
  reproducing at the identical address across runs days apart. The quarantine recorded
  this as "the fault is in ntoskrnl rather than win32k, so it may be a different cause".
  Resolved now: `ntoskrnl.exe+0x2B6B0` = VA `0x42B6B0` (ImageBase 0x400000), which lands
  inside `NtShutdownSystem` (`0x42B6A0`–`0x42B6C3`) — **but MID-INSTRUCTION**, at the
  last byte of the `mov $0x4,%edx` at `0x42b6ac`. A PC that is not an instruction
  boundary is not a legitimate execution point, so this is a WILD CONTROL TRANSFER, not a
  fault inside `NtShutdownSystem`. The ntoskrnl symbol says where control landed, not
  where the bug is, and chasing ntoskrnl here would be chasing the landing site.
  Redirect: find the indirect call on the `NtGdiGetBitmapBits` path (a surface or DIB
  engine function pointer is the obvious candidate) and check it for NULL/garbage. Needs
  `vibeos-cli debug start amd64 --gdb`; a bare serial cannot show which call transferred.
  **Owner:** rustconv-speedrun. **Plan:** this entry. **Next:** run the subtest repeatedly on amd64 under the
  current master: the row copies in `win32k-rust/src/bitmaps.rs` are fault-tolerant now and the
  2026-12-04 full sweep had no bugcheck, but nobody tied either to this crash. **Done when:** the
  faulting path is identified and fixed, or enough repeats pass to close this as not reproducing.

- **`user32_apitest GetUserObjectInformation` triggers BUGCHECK 0xF4
  (CRITICAL_OBJECT_TERMINATION). OPEN** (2026-09-23). `P4 = ntoskrnl.exe+0x198FF0`. A
  critical process died; distinct from the ScrollDC crash above in both bugcheck class and
  faulting module, so `user32_apitest`'s failures are genuinely independent bugs rather than
  one suite-wide cause — which is why it is quarantined per-subtest and NOT as a suite.
  2026-12-25: alone on master `d308c1b0a35` (amd64), 15 repeats in 5 boots, no bugcheck, at most
  1.2 s each. Runs: `20261225-152005-SlSWQ3`, `20261225-152008-YInBZW`, `20261225-153201-Myx0Dc`, `20261225-153204-x9gfxr`, `20261225-154013-gqZu9w`. Supporting evidence only: the old crash was in a full sweep.
  **Owner:** conformance. **Plan:** this entry. **Next:** find the old rate (the one sighting of
  2026-09-23 and the sweeps of that time) and count full amd64 sweeps since `d1e957df5ab` (out of the
  quarantine 2026-12-04) that reached the subtest, naming the search. **Done when:** the dying
  critical process is identified and fixed, or, by the flake rule, counted over full amd64 sweeps:
  enough clean sweeps that 8 bugchecks were expected at the old rate. With no September rate, the
  sweeps of that time and their hits give a rough one, and the entry says so; with neither, 30
  clean full sweeps.
  2026-12-26: not seen in 8 full amd64 sweeps (531's code, built with `fdc7ae227ad`; run ids in the closed
  spawn/teardown entry in `known-bugs-closed.md`), 8 of the 30 clean full sweeps its Done when asks for.

- **Wine's conformance suites now run under WoW64, and the first two subtests found
  four separate bugs. OPEN** (2026-09-21). `user32:wsprintf` passes clean (46 tests, 0
  failures). `user32:class` is the interesting one, and the native i386 A/B run of the
  SAME binary splits its failures three ways:
  - **Ours, not WoW64** (identical on bare i386, same source lines): `GetModuleFileName
    failed` (class.c:1286/1299), `IME window proc implemented in` (1290/1303),
    `CreateDialogParam returned NULL` (919).
  - **WoW64, FIXED**: all eight `GetClassLongW value doesn't match what was set`
    (class.c:164) — class extra bytes read off the WoW64 snapshot instead of the class.
  - **UNATTRIBUTED, and the tempting answer is wrong**: the wndproc-identity cluster
    (class.c:700-784, `Wrong ANSI wndproc: FFFF02BE vs 77A4A570`, where `FFFF02xx` is a
    winproc HANDLE where a real address belongs). It does not appear in the native run —
    but the native run HANGS in the child-process section before reaching line 700, and
    the WoW64 run CRASHES 0xC0000005 before reaching the child-process section. The two
    never overlap on that block, so "absent" means "not reached". A first theory that the
    SERVERINFO `apfnClientA/W` arrays are misread under WoW64 is DISPROVEN by the log:
    the values are valid *guest* user32 addresses (77A4A570 = the guest's DefWindowProcA),
    so the widths are fine and the A/W decision is what is wrong.
  Unblocking it needs the console hang below fixed first — that is what stops the native
  control from ever reaching line 700.
  **Owner:** none. **Plan:** this entry. **Next:** fix the child-process hang in the next entry,
  then rerun native i386 `user32:class` so it reaches line 700. **Done when:** the
  wndproc-identity cluster is attributed to WoW64 or to us, and the "Ours" failures are fixed.

- **A deterministic failure was classified `CONFORMANCE_FLAKE`, and the wrong LABEL cost
  more than the retries. LABEL FIXED 2026-09-26; the discriminator is still OPEN** (2026-09-19).
  Renamed `CONFORMANCE_RED` (owner-approved) — it names the observation, not a cause. It
  recurred the day of the rename: `rustconv-speedrun` @ `e50515abfab5` was rejected
  "CONFORMANCE_FLAKE, 3 attempts" for an i386 BUGCHECK 0x1E identical on all 9 surviving
  rounds (an un-gated empty stub shadowing a self-patching asm routine). What is still owed is
  the signature diff below: the final verdict still cannot say "reproduced identically". Verbatim from `land-status`:

        REJECTED: shell32-com @ 3607b8d766e0 (CONFORMANCE_FLAKE)
                  conformance:i386: CONFORMANCE_FLAKE, 3 attempts

  It was not a flake. It reproduced **9/9** — three arches x three rounds — and again on the
  lane's own machine first try; root cause was 58 `#[no_mangle]` names capturing live C++
  symbols (entry above). It blocked the merge queue for **75 minutes**.
  **The retry count is the symptom, not the defect.** `--retries 2` was behaving correctly;
  it was obeying a classifier that had already decided the failure was nondeterministic. So
  raising or lowering the retry number fixes nothing. **A failure whose signature is IDENTICAL
  across attempts is by definition not a flake, and the harness holds both attempts already** —
  retry once, diff the signature, and bail as deterministic when it matches. That costs 2x
  instead of 3x *and* produces a truthful verdict. Compare something stabler than elapsed
  time; `launched: 0 / sweep_rc: 1` is the shape that works here.
  **The label is the expensive part**, and this is the reason to fix it: `CONFORMANCE_FLAKE`
  is precisely the verdict that invites a blind resubmit. The lane's own read of "flake, 3
  attempts" would reasonably have been "unlucky, try again" — another three rounds of blocked
  fleet before suspecting its own tree. It only went the other way because someone hand-
  delivered the artifacts. A classification is what a lane reads to decide whether to
  investigate or requeue, so a wrong one buys a second outage.
  **Owner:** none. **Plan:** this entry. **Next:** keep the failure signature of each attempt in
  the gate and compare them before the retry; `tools/vibeos-test/src/gate_child.rs` still returns
  a constant `CONFORMANCE_RED`. **Done when:** a failure that repeats identically is reported as
  deterministic after two attempts.

- **WIRING a translated TU is already a partial cohab flip, and the linker is silent about
  it. UNOWNED (gap), lane-owned (instance)** (2026-09-19). `shell32/utils.rs` defines **58**
  `#[no_mangle]` names that the LIVE C++ shell32 objects also define as unmangled externs —
  including 16 `*_RustBridge` wrappers other Rust modules call, plus
  `SHGetShellStyleHInstance` / `SHGetUserDisplayName`, both on the taskbar `OnCreate` path
  that froze. **No duplicate-symbol error was produced**: lld resolves archive members
  against object files in a defined order and simply picks one, so 58 live entry points
  silently rerouted into Rust that had never executed. Bisect confirmed the mechanism rather
  than a bad body — un-wiring `utils` alone cleared the taskbar hang and exposed a SECOND
  independent blocker in the other wired module, which is what symbol capture predicts and a
  single bad function does not.
  **`scan_duplicate_symbols` cannot catch this and says so in its own docstring**: it
  ratchets Rust `#[no_mangle]` names defined in more than one *kernel-linked crate* —
  Rust-vs-Rust. The dangerous direction is **Rust shadowing C++ across the cohab boundary**,
  where the linker is silent by design. The check is cheap and belongs in `check`:
  `llvm-nm --defined-only` over the module's C++ objects, keep `$2=="T"`, drop `^__Z`, strip
  a leading `_` and any `@N`, intersect with the crate's `#[no_mangle]` set. **A non-empty
  intersection means wiring and flipping are ONE change** and must be gated as one.
  **Confirmed by bisect, and the instance is closed**: tip froze in `OnCreate` (launched=0);
  `utils` un-wired moved the freeze to after `shell window ready` (still launched=0); BOTH
  un-wired ran full startup to `kmtest-sweep.exe`, **launched=91 ok=88, ratchet holds** —
  identical to a same-host control. One blocker per wired module. Every compile repair and
  real bug the work found is innocent and stays (the `NM_*` catch-all that had made
  CDefView's whole `OnNotify` dead, a cdecl/stdcall mismatch, the substrate consolidation).
  Note *why* it happened: the deleted banner read "ORPHAN-BY-DESIGN: the module is not wired
  into the crate **yet**", **a guard that reads like a to-do item** to anyone holding "wired"
  as the goal. Reworded to open "DO NOT WIRE THIS MODULE. That is the invariant this file is
  held to, not a status line", and to name the old phrasing so the next reader sees their own
  reading anticipated rather than a bare prohibition.

  **FOLLOW-UP, unowned and the real fix: an orphan module is NOT COMPILED, so the guard buys
  correctness and pays in rot.** That is precisely how CDefView reached 799 errors before
  anyone looked. The banners now carry a manual re-verify recipe (wire temporarily, `cargo
  check` all three targets for both `shell32-rust` and `menuband-rust` — which `#[path]`
  -includes `types.rs`/`shellcom.rs` — then un-wire before building or landing, with a
  last-verified date), and that is a weak manual ratchet by construction. The mechanism that
  would actually close it is a **check-only cfg/feature that COMPILES orphans without LINKING
  them**, so `vibeos-cli check` covers them continuously and the staticlib never sees their
  symbols. Deliberately not invented inside the change repairing the incident.
  **Owner:** none. **Plan:** this entry. **Next:** write the `check` lint described here: a
  crate's `#[no_mangle]` names against the symbols its module's C++ objects define. **Done when:**
  the lint is in the gate, and orphan modules are compiled by `check` without being linked.

- **`smoke` structurally cannot catch a hang that happens after its marker. OPEN, by design**
  (2026-09-19). A batch whose i386 guest froze inside the taskbar's `OnCreate` passed
  `smoke` on **all three arches** in that same batch. Not a flake and not a harness fault:
  `[WIN32K] shell ready` is at line **1266 in both** the failing tree and a green control,
  and the hang is at line **1891**. Smoke's contract is "reached a graphical desktop", and the
  guest genuinely did. AGENTS.md already warns that the screenshot is captured *at* the marker
  before the taskbar renders; this is the same gap with teeth — **everything explorer does
  after the marker is unguarded by the north-star test**, including `ProcessStartupItems`,
  which is what launches the conformance sweep. The failure surfaced only in `conformance`,
  ~400s later, as `launched: 0`. Worth deciding whether a post-marker liveness check belongs
  in smoke, or whether conformance's `launched` count is the intended guard and simply needs
  to be a louder verdict than "0 tests ran, in baseline (OK)".
  **Owner:** none. **Plan:** this entry. **Next:** a person has to choose: a liveness check after
  the marker in smoke, or a louder `launched: 0` verdict in conformance. **Done when:** the chosen
  guard fails on a guest that freezes after `shell ready`.

- **`test_nested_cargo_deps` is load-sensitive and bounces `land` preflights —
  REPRODUCED, OPEN** (2026-09-19). **Three independent observations, three DIFFERENT steps
  of the same test, two different parametrisations** — so this is one invalidation bug that
  hits whichever step lands unluckily, not a bug in a particular crate-type or input kind:

        research  ["staticlib"]          build(15) got 6    <- shared/src/lib.rs edit
        msvcrt    ["staticlib","rlib"]   build(33) got 15   <- body/asset.txt edit
        control   ["staticlib"]          build(60) got 150  <- shared/Cargo.toml feature edit

  Read the assertion correctly: `build(N)` asserts the *program prints* N, so a low number is
  the PREVIOUS value still linked. It is not a count of cargo invocations.
  **Load-sensitive, now measured:** 1 failure in 16 test instances with the fleet saturated
  (a conductor gating + 2 lane builds); **0 in 36** once load dropped; 0 in 18 earlier at
  moderate load. `land` runs `check-tooling` at preflight, so at ~1-in-8 under load this
  rejects innocent lanes — and it does it worst exactly when the queue is deepest.
  **Not a code difference:** the reporting lane's branch had `test_nested_cargo_deps.py`,
  `cargo_deps.rs` and `retarget_cargo_depfile.py` byte-identical to master. Master is **not**
  deterministically red — it passes here 54/56 instances — so do not chase a phantom hard
  failure.
  **Disconfirmed:** mtime granularity, the obvious candidate. Both `/tmp` and the repo are
  ext4 with nanosecond stamps (~0.7ms measured, 6/6 distinct writes).
  **Best current hypothesis, untested:** that a manifest-only edit can also fail points at
  `outer/build.rs` not re-running at all — which would starve every input kind uniformly,
  since the nested cargo only runs from inside it. Emitting ANY `rerun-if-changed` disables
  cargo's default whole-package watching, so an incomplete watch list from
  `cargo_deps::watch` would do exactly this. Next step: catch a failure and read the
  leftover `invocations` file under `/tmp/pytest-of-*/` — it counts `build.rs` executions and
  settles which layer went stale in one look.
  **Owner:** none. **Plan:** this entry. **Next:** run the test repeatedly on a loaded host, since
  cc291a356d7 (forced, ordered mtimes) and 607d16244b8 came after this report. **Done when:** it
  passes an agreed number of loaded runs, or the stale layer is named from the `invocations` file
  and fixed.


- **Kernel symbols resolve against the WRONG image since the MP promotion — TOOLING FIXED,
  HAND RESOLUTION STILL SUSPECT** (2026-09-13). Every medium carries both kernels and boots the MP one
  (`livecd.ini:59` → `/KERNEL=ntkrnlmp.exe /HAL=halmp.dll`), so anything that resolves a
  kernel symbol against `ntoskrnl.exe` is answering for an image the machine is not running.
  Hit independently by two lanes within hours, by different routes and neither looking for it:
  `qemu/gdb-helpers/find-kbase.py` relocates by matching the export Name against
  `VIBEOS_KERNEL`'s basename and matched the UP image, so `run-until.sh --break <sym>` set
  breakpoints the guest never executes and timed out silently (smp-bringup; fixed by
  `0280df67353`, **verified on origin/master 2026-09-13**). And by hand, with no script
  involved: `build-arm64/ntoskrnl/*.exe`
  lists only `ntoskrnl.exe` while the MP image is a directory deeper in `ntkrnlmp/`, so a
  glob steers you to the wrong file.
  **The danger is that the wrong answer is PLAUSIBLE, not empty.** The same fault address
  resolved two ways:

        ntoskrnl.exe  -> KeSetIdealProcessorThread +0x1c     (wrong image, real symbol)
        ntkrnlmp.exe  -> RtlRaiseStatus +0x44                 (booted image)

  Only incoherence caught it — BUGCHECK 0x1E is KMODE_EXCEPTION_NOT_HANDLED with
  P1 = STATUS_FILE_INVALID, and an ideal-processor setter raising a file-status exception fits
  nothing, while `RtlRaiseStatus+0x44` fits exactly. Had the fault been anywhere near
  scheduling, the wrong symbol would have been believed.
  **The helper fix does not close the hand path, which is why this entry stays open.** No
  script was involved in the second route, so no script fix reaches it: any
  `llvm-symbolizer`/`nm`/`objdump` resolution done between the 2026-09-12 promotion and the
  fix is still suspect, and a backtrace or fault symbol from that window should be re-derived
  rather than trusted. The durable defence is the directory layout, not the tool — reach for
  `ntoskrnl/ntkrnlmp/ntkrnlmp.exe`, and confirm against what the boot actually loaded
  (`ramdisk(0)\reactos\system32\ntkrnlmp.exe` appears in the serial).
  **Owner:** none. **Plan:** this entry. **Next:** move the warning about hand resolution into the
  field manual; the tools pick the booted image now (`kernel_is_mp`,
  `tools/vibeos-test/src/verdict.rs`). **Done when:** the field manual carries it and this entry
  is closed.

- **A 32-bit guest doing real file I/O BUGCHECKs the arm64 kernel — OPEN** (2026-09-13).
  Found on the first writable-volume run of `sqlite32.exe`, the third-party stress guest
  (`tools/stress/sqlite/build.sh`). Real SQLite creating and writing a database on arm64:

        *** BUGCHECK: 0x0000001E (0xffffffffc0000098, 0xfffff800421cbba4, ...)
        P1 = 0xC0000098 STATUS_FILE_INVALID
        P2 = ntkrnlmp.exe+0x3BBA4 = RtlRaiseStatus+0x44

  KMODE_EXCEPTION_NOT_HANDLED: a kernel path raised `STATUS_FILE_INVALID` with nothing to
  catch it. `NtCreateFile` had already returned SUCCESS on
  `\??\X:\reactos\syswow64\sqlite32.db`, so the file was created and the fault is in what

  **Owner:** fex. **Plan:** this entry. **Next:** run `sqlite32` on a writable arm64 volume on a
  quiet host, now that fastfat fails the request instead. **Done when:** `sqlite32` finishes with
  exit 0x600D on arm64 in repeated runs, with no stop.

  follows, not in the open.
  **Symbolicate against `ntkrnlmp.exe`, not `ntoskrnl.exe`** — the MP kernel is the default
  boot on all three arches since 2026-09-12, and the UP image resolves the same RVA to
  `KeSetIdealProcessorThread`, which is nonsense that fits nothing. The deeper stack frames
  do NOT symbolicate reliably from the export table (they land past the last symbol and come
  back as `HalAdjustResourceList +0x24d4d8`), so the caller is UNIDENTIFIED — a GDB break on
  `RtlRaiseStatus` with the guest running is the next step, not more log reading.
  **amd64 does not show it, and that is not evidence of an arch difference**: the amd64
  livecd volume is read-only, so the guest takes its in-memory fallback there and never
  exercises the file path at all. An earlier build of the same guest, writing to a different
  path, got as far as `NtLockFile => c0000054` (FILE_LOCK_CONFLICT) and
  `NtUnlockFile => c000007e` (RANGE_NOT_FOUND) on ranges SQLite picks not to overlap — the
  wow64 marshaller for both looks correct (`ByteOffset`/`Length` are layout-identical
  `LARGE_INTEGER*`), so FsRtl byte-range locking is a second, separate lead.
  **The BUGCHECK is one sample of an UNSTABLE path, not a reproducible failure.** Four
  consecutive arm64 runs of the same guest produced four different outcomes: the lock
  conflict above, an execute-at-NULL before `main()`, this BUGCHECK, and a hang at guest
  thread startup. Do not tune a fix to any single one of them. The last runs were also made
  while the fleet saturated the host (a conducting 3-arch gate plus conformance on two
  arches, all TCG), which is exactly the condition under which a slow TCG boot starves, so
  determinism has NOT been established either way -- re-run this on a quiet host before
  drawing conclusions. What IS solid: on-disk SQLite on arm64 does not survive, and one of
  the ways it fails takes the kernel down.
  **REPRODUCED (2026-09-13, later): the BUGCHECK arm is not a one-off.** A separate arm64
  ladder boot on a different build hit the SAME stop with the SAME parameters -- 0x1E,
  P1 `0xC0000098` STATUS_FILE_INVALID, P2 resolving to `RtlRaiseStatus+68` at
  `sdk/lib/rust/rtl-diag/src/exception.rs:48` -- again immediately after `NtOpenFile` on
  `sqlite32.db` returned `00000000`. So of the four outcomes, this one at least recurs
  identically, which makes it the arm to chase first. Two caveats that keep this honest:
  the host was again NOT quiet (load 45-50 on 24 cores), so this does not settle the
  starvation question; and two samples is a recurrence, not a determinism claim -- the owed
  measurement is still a quiet-host run.
  **Lead: the raiser is almost certainly `fastfat-rust`, and the stop is SECOND-ORDER.**
  `STATUS_FILE_INVALID` is not a status the kernel raises casually -- grepping every raiser in
  the tree, the reachable ones on this path are `FatVerifyFcb` (`FcbBad`, and
  `FcbNeedsToBeVerified` that fails to re-verify) and `FatVerifyVcb` (`VcbBad`) in
  `sdk/lib/rust/fastfat-rust/src/verfysup.rs`, plus the cdfs equivalents. arm64 boots a FAT
  ramdisk (`mkramdisk.sh` stages with mtools) so fastfat is the live filesystem; amd64's livecd
  is ISO/cdfs AND read-only, which is the same reason the guest takes its in-memory fallback
  there. **Every one of those raisers fires because the Fcb/Vcb was ALREADY marked bad**, so
  the BUGCHECK is the symptom of an earlier I/O failure, not the failure itself -- which means
  a GDB break on `RtlRaiseStatus` lands one whole event too late and will show a stack that
  merely reports the damage. Break instead on the FIRST transition to `FcbBad`/`VcbBad`
  (`FatDetermineAndMarkFcbCondition`, `FatMarkFcbCondition`), the same "instrument the first
  event, not the loudest one" shape the stock-app NULL cascade below needs. This is a LEAD from
  reading raisers, NOT an observed stack: nothing has yet confirmed the fault goes through
  fastfat at all.
  **2026-09-26: the BUGCHECK arm should now be a failed request.** fastfat runs on real SEH
  (dummy-pseh-verdict.md step 3), so a `FatVerifyFcb`/`FatVerifyVcb` raise reaches
  `FatExceptionFilter` as an expected status and `FatProcessException` fails the Irp instead
  of the raise finding no handler. The lead above still stands: if sqlite32 now opens and
  gets `STATUS_FILE_INVALID` back, the first `FcbBad` transition is the bug to chase.

  **Ordering consequence, now fixed:** this guest can take the whole boot down, so anything
  winlogon launches after it loses its verdict silently. That is exactly what happened when
  `lua32` was added behind it -- the run graded 9/9 parity PASS and said nothing about lua32,
  because the machine was gone. `sqlite32` is now LAST among the optional guests
  (`winlogon.rs`); keep it there while this bug is open.

- **The stock-applet ladder exists ONLY on amd64, which biases every WoW64 finding toward
  "amd64-only" — OPEN** (2026-09-20). `wow64cpu/CMakeLists.txt` stages notepad, mspaint,
  charmap, taskmgr, winver, regedit and the rest onto the amd64 **livecd**; arm64 stages via
  `qemu/mkramdisk.sh`, whose syswow64 set is the purpose-built probe guests plus
  testgui/doom/lua/sqlite and **no stock applets at all** (measured: a FEX-staged arm64
  ladder boot logs `STOCK i386 app` zero times). So the entire applet robustness surface is
  unobservable on arm64.

  **Why this matters beyond coverage:** this registry has now mis-filed WoW64 findings as
  amd64-specific three times, and the x64-primary plan flags the same habit in itself. Part
  of that is not bias in the reader — it is *structural*: the only place that runs stock
  32-bit GUI apps is amd64, so any bug in that class can only ever be seen there, and
  "observed on amd64, not on arm64" is guaranteed regardless of whether the bug is
  arch-specific. The GDI-batch fix above is the live example: its arm64 half is written and
  compiles, and arm64 CANNOT confirm or deny it — a FEX-staged arm64 boot never reaches the
  batch-full path, so `Wow64ResetGuestGdiBatch` logged nothing. Not a green and not a red.
  Staging even two or three applets into the arm64 ramdisk would turn the largest remaining
  WoW64 blind spot into a measurable one.

  **The arm64 run itself: `ladder: 11/11 guests PASS` (+2 non-parity), boot PASS, 0
  bugchecks — so the fix's arm64 half causes no regression, which is the strongest claim
  the media supports.**

  *(Noticed while trying to validate the GDI-batch fix on arm64 rather than assuming
  parity.)* Observed in the same boot and NOT investigated: **`testgui.exe EXITED =
  0xc0000005`** while the ladder reported 11/11, with 61 guest faults in the boot. testgui
  is a STOCK unmodified i386 GUI binary and arm64 already stages it — so it is a better
  arm64 hook for the applet class than adding notepad would be, and the
  "green ladder next to an unhealthy stock-app surface" shape is exactly what started the
  amd64 investigation.
  **Owner:** none. **Plan:** [wow64-guest-set-plan.md](../engineering/wow64-guest-set-plan.md)
  (stage 2). **Next:** make arm64 stage the applets from `guest-set.json`, as that stage says.
  **Done when:** an arm64 FEX ladder boot logs the stock applets with their results.

- **An amd64 boot could lose EVERY 32-bit guest at one address, during 64-bit loader init.
  NOT REPRODUCIBLE since 2026-09-20 — 0 in 29 boots. Kept because the mechanism was never
  proven and it was the confounder behind several of this lane's verdicts**
  (2026-09-20). Symptom: `PASS=0 EXITED=16`, every ladder guest AND every stock applet
  exiting `0x80`, including ones that never otherwise fail (winmine) and the non-GUI parity
  guests (sqlite32). MEASURED 13 / 12 / 0 PASS across three boots of *identical* media
  (`/tmp/vibeos-cli/20260920-144018-b4b1xg22-smoke-amd64`).

  **Owner:** none. **Plan:** this entry. **Next:** have someone decide whether 0 in 29 boots is
  enough to close it; if not, count `EXITED=16` boots in the retained amd64 ladder serials. **Done
  when:** the mechanism is proven and fixed, or the entry is closed as not reproducing.

  It is not sixteen application failures, it is one boot-level failure. The tells:

  - A wipeout boot's serial log is **~14k lines against ~180-250k for a healthy one** — the
    applets die instantly, they do not run and then crash.
  - **Not one `[FEX-WOW64C]` line is printed all boot.** `BTCpuProcessInit`,
    `Wow64LdrpInitialize`, `entering guest` — the entire CPU-layer bring-up is absent, so
    no guest ever begins executing i386 code.
  - But the CPU layer is not where it breaks. `ldrinit.rs` prints `[LDR] WoW64 process:
    init routines done, loading wow64.dll` immediately before it loads wow64.dll, and a
    wipeout boot prints that **0 times against 30 in a healthy one**. So every guest dies
    during ordinary 64-bit loader init — the import walk and the dependencies' DllMain —
    *before* WoW64 enters the picture at all. The missing `[FEX-WOW64C]` output is the
    consequence, not the cause. (Checked the Rust: `dll/ntdll/ldr/ldrinit.c` is
    cohab-flipped and inert, so its `DPRINT1`s never fire and their absence means nothing.)
  - Every victim faults at the **same address in the same instruction**:
    `rip=addr=000007ffb7030093`, which is ntdll.dll (64-bit, based 0x7ffb7000000) at
    `RtlpUnwindInternal+0x13` — `movq %r9, 0x70(%rsp)`, the first store into the 0xA88-byte
    frame that the immediately preceding `subq $0xa88, %rsp` just allocated. So the 64-bit
    loader is already unwinding an earlier exception, and runs out of stack doing it.
  - `pci.pDeskInfo=0000000000000000` on every one, against real per-process values in a
    healthy boot.
  - The kernel then prints `user dispatch FAILED: pre-fault of stack page ... = 0xc0000005`
    and the process is terminated `0x80`, which is why the original cause never surfaces.

  Distinct from the guard-page entry above in WHERE it lands: those are **guest** faults
  (`80000001`, 3 per boot, rotating victim, late, after real GUI work); this is a **host**
  64-bit fault at process startup, identical across every guest, with `guardpage=0` all boot.

  **But symbolicating both sides says they are one bug, not two.** The healthy-boot applet
  deaths land at `rip=7e018191`, which is i386 `ntdll.dll` (based 0x7e000000) at
  `RtlpAllocateMemory@8+0x11` — `pushl $0x0`, a stack store. The wipeout deaths land at
  64-bit `RtlpUnwindInternal+0x13` — `movq %r9,0x70(%rsp)`, also a stack store, the first
  into a frame `sub rsp,0xA88` just opened. Same shape on both sides of the 32/64 boundary:
  a store just past the stack limit that the kernel declines to grow, `0xc0000005`, then
  `user dispatch FAILED: pre-fault of stack page`. Both therefore point at
  `MiCheckForUserStackOverflow` — which is the function the reverted change was aimed at,
  and is a second reason to re-derive that verdict rather than leave it standing.

  Note also how much stack growth a WoW64 process needs before it can do anything: the guest
  image (winmine.exe) declares `SizeOfStackReserve=0x100000` with `SizeOfStackCommit=0x1000`,
  so the 64-bit loader runs its whole import walk and every dependency's DllMain on a stack
  that starts at ONE committed page and must grow by guard-page fault the entire way. If
  growth is unreliable, a WoW64 process is the most exposed thing in the system.

  **It stopped happening, and the honest summary is "not reproducible", not "fixed".**
  Measured across four media: 1/3 before the TEB32 work, then 0/5, 0/4, and a 24-boot
  `farm` soak at **0/24** — pooled **0 of 29** post-change. Under the 1-in-3 originally
  quoted that outcome has probability ~1e-5, so the rate really did drop; but the
  disappearance coincides with `7261000a5110` (GdiBatchCount read from TEB64 on the
  user-callback path), and coincidence across media is not attribution. A bisect would
  settle it and has not been run. The mechanism that FITS: a guest's TEB64 GdiBatchCount
  is a field nobody writes, so a garbage count drives user-mode callbacks to flush a batch
  that does not exist, and recursive callbacks eating a megabyte of native stack is exactly
  the observed signature. Plausible, unproven; do not repeat it as the cause.

  A cheap way to detect a recurrence without a ladder run, which is how the 24 boots were
  scored: a wipeout kills the LADDER guests at startup, long before the desktop marker, so
  a plain 45s `farm` boot shows it as **zero `[LDR] WoW64 process` lines**. No `--ladder`
  needed, and n=24 costs half an hour instead of four.

  **The rate was not 1 in 3 and I should not have quoted one.** That figure came from a
  single 3-boot run (13 / 12 / 0). A 5-boot run on current media saw **none**: PASS
  13 / 14 / 11 / 14 / 14, EXITED 1 / 0 / 3 / 0 / 0, every boot reaching the desktop
  (`/tmp/vibeos-cli/20260920-154737-z5kel22e-smoke-amd64`). Pooled that is 1 in 8, and the
  two runs are not even the same media — `7261000a5110` (the TEB32 GDI-batch fix on the
  user-callback path) landed in between and is a live candidate for having reduced it.
  Nothing here is yet enough to claim a fix; it IS enough to say the number was soft, and
  it is the third estimate of mine today that needed softening once n grew.

  **Why it matters beyond itself:** a bug that wipes the entire applet population, in
  exactly the units this lane measures, will confirm whatever you were hoping to see. It
  already did once — see the corrected postmortem above. Until it is understood, no
  single-boot amd64 applet comparison means anything; use `--repeat` and report the
  distribution, not a boot.

  **Usable baseline as of 2026-09-20**, for whoever grades the stack-growth fix: 5 boots,
  PASS 13 / 14 / 11 / 14 / 14, and `pre-fault of stack page` failures 4 / 4 / 6 / 4 / 4 —
  present in EVERY boot, which makes that count the sharper before/after signal than the
  PASS count, since it does not depend on which applet happened to be unlucky.

- **`taskmgr.exe` EXITED = 0xc0000005 on one boot — OPEN, likely a flake or a distinct
  bug** (2026-09-20). Seen on the stack-fix boot while charmap (the applet that fix
  targeted) passed; the PREVIOUS boot was the exact reverse — taskmgr PASS, charmap dead.
  The applet population has been race-dependent throughout this investigation, so this is
  **not** filed as a regression from the stack change, but it is also not yet shown to be
  unrelated. Needs a repeat boot before anyone theorises.
  **Owner:** none. **Plan:** this entry. **Next:** run the amd64 ladder with `--repeat` and count
  how often `taskmgr.exe` exits 0xc0000005. **Done when:** the fault is root-caused, or it does
  not recur over the repeats.

- **Nothing caps `/tmp/vibeos-cli` retention — OPEN tooling gap** (2026-09-06). A long soak
  writes one artifact dir per round with a ~7MB `serial.log` in it, forever; `pytest`'s
  `tmp_path_factory` keeps its last 3 runs but the CLI keeps everything. Found while the host
  root filesystem hit 100% (the actual weight that day was ~400G of sibling worktrees plus a
  148G sccache, NOT this — but the gap is real and unbounded). The failure mode is worth
  recognising: at 0 bytes free the agent harness cannot run ANY shell command, because it
  creates each command's stdout file under `/tmp` first, so even `true` fails with ENOSPC and
  it presents as a broken tool rather than a full disk. Retention belongs in the CLI, not in
  each lane remembering to clean up (`vibeos-cli prune` is delete-only and manual).
  **Half-addressed 2026-09-12 by the MP promotion, and the half that is left is still
  the retention cap.** A failed boot no longer depends on `/tmp` surviving: `Run.finalize()`
  copies the serial, summary, cpustate and screenshot to `~/vibeos-flake-farm/fails/auto/`
  and parks the kernel, HAL and symbol index content-addressed under `kernels/<sha12>/`
  (one copy per build, not per flake), because a preserved serial without its index is
  unreadable after the next build. So evidence loss on a RED run is closed. Everything a
  GREEN run writes is still uncapped and still grows forever.
  **Measured again 2026-10-10** when WSL fell to 97G free: the fleet's worktrees had grown
  1.4T -> 1.6T (mostly `sdk/lib/rust/target` at 30-52G and `build-<arch>` at ~6G each, per
  tree), with no retention anywhere. One manual sweep got back to 272G free, all regenerable:
  `~/vibeos-rust-staging/port/*/target-*` (35G; the `.rs` and `.responses` beside them are
  paid and were kept), idle `/tmp/claude-1000/*/scratchpad` (8.9G), run dirs older than a
  day (7.3G), `prune --trim` (1.2G), three leftover subagent worktrees and two finished
  lane worktrees, and build output of worktrees no lane claimed. Owed: those age rules
  inside `vibeos-cli prune`, so this is one command, not a census. Trap met on the way: `find` here is bfs, which rejects
  `-newermt '-24 hours'` (every age check silently came back empty, so every directory
  looked idle); use `-mmin`/`-mtime`. Pending: remove the `vibeos-rustconv-speedrun`
  worktree (build output already deleted) once that session ends.
  **Owner:** none. **Plan:** [disk-optimization.md](../engineering/disk-optimization.md).
  **Next:** `prune --runs` and `prune --trim` now cover old run dirs and `port/*/target-*`; add
  the rule for idle `/tmp/claude-1000/*/scratchpad` and check whether the hourly retention service
  calls `--runs`. **Done when:** green run dirs, port targets and idle scratchpads are all trimmed
  by age without a manual census.

- **Fleet disk exhaustion interrupted landing — OPEN, admission slice implemented locally**
  (2026-09-06; owner: bughunt/Codex). The shared WSL filesystem reached zero
  available bytes during `land`'s tooling preflight; the failure summary itself
  then failed with `ENOSPC`. User reclaimed space (163 GB available afterward).
  `disk-status --sizes` and cooperative build/tooling disk reservations now expose
  footprint and refuse new work without headroom. Disk refusals are inconclusive
  infrastructure failures, not lane regressions. Not a physical quota: legacy
  lanes, other writers, and larger-than-estimated growth remain unaccounted for.
  Follow-up: measure growth and tune reservations, establish bounded retention, and make cleanup
  targeted, host-locked, and safe for active lanes and paid translation output.
  Preserve enough headroom to record failure evidence. Do not treat manual
  cleanup as prevention or silently skip checks when space runs out.
  **Owner:** bughunt/Codex. **Plan:** [disk-optimization.md](../engineering/disk-optimization.md).
  **Next:** measure real growth per build against the reservations in
  `tools/vibeos-build/src/diskspace.rs`. **Done when:** reservations are tuned from measurements,
  and scheduled retention keeps the configured free space without touching active lanes.

- **Binary-lint corpus depends on existing artifacts — OPEN** (2026-09-06;
  owner: bughunt/Codex). `tools/scan_ud2.py::find_rust_binaries` discovers existing
  `.sys/.dll/.exe` files beneath the selected build directory and filters with
  `nm`; missing optional outputs are not an inventory failure. Claude flagged
  the ARM64 corpus gap; the exact missing binary/example is still requested.
  Follow-up: derive required scan inputs from the build/media contract, report
  expected/scanned/missing inventories, fail on missing required inputs or failed
  symbol/disassembly tools, and test identical verdicts in fresh and populated
  worktrees. Preserve separate kernel scanning and staging-copy exclusions.
  This is separate from the source-partition migration; no corpus fix is claimed
  by moving lints earlier.
  **Owner:** bughunt/Codex. **Plan:** this entry. **Next:** compare the native `scan_ud2` corpus
  (`tools/vibeos-lint/src/binary/ud2.rs`, a walk of the build tree) with the livecd list and
  report what is missing; today only an empty corpus fails. **Done when:** a missing required
  binary fails the lint, and fresh and long-lived worktrees give the same verdict.


- **msafd interprets a FAILED `AFD_SELECT` as success — upstream wart, OPEN but no longer
  reachable here** (2026-09-05, re-checked 2026-09-06). The `select()` = 5 on a single-socket
  `fd_set` is explained: `WSPSelect` never checks the IOCTL status before walking `PollInfo`, so
  a failed IOCTL leaves the guest's own REQUEST mask sitting in `Handles[].Events` and the loop
  reads it back as the RESULT, `FD_SET`ting sockets that were never ready. It returns the count
  rather than `SOCKET_ERROR`, though it does set `*lpErrno` — so a caller checking only for
  failure sees five ready sockets. Byte-faithful to the C, so this is upstream behaviour and is
  left alone. With the refusal above fixed the precondition is gone (the rung now returns 0 and
  passes), but the wart would resurface behind any future IOCTL failure.
  **Owner:** none. **Plan:** this entry. **Next:** decide whether to keep the upstream behaviour
  or return `SOCKET_ERROR` when the IOCTL fails. **Done when:** `WSPSelect` checks the status, or
  the entry is closed as deliberate upstream parity.
- **UNREPRODUCED since #43's fix (task #39), 2026-09-25: 0 in 102 arm64 MP rounds; flake
  entry retired, see the #43 entry above. History follows. PARTLY FIXED: the arm64 `--smp 1`
  wedge reaches an EL1 user PC;
  exception handling hid the first fault, and the jumper is not yet found.** A 300-round
  soak on fixed media hit it 5 times (1.7%), and every capture showed the same shape: a vCPU at
  **EL1h with `PC=0x10000`**, register file byte-identical across samples, every timed wait
  dead, serial stopped one `DbgPrint` before `CreateProcessW`. `KiSynchronousExceptionHandler`
  sent the same-EL instruction abort to `MmAccessFault`, whose valid-PTE path only bugchecks an
  instruction fetch when the PTE is **U**XN — a user-executable page passes and returns
  `STATUS_SUCCESS`, so the handler eret'd to the same PC forever. AArch64 makes every
  EL0-writable page implicitly PXN, so that retry could never succeed. Fixed: EC 0x21 below
  `MmUserProbeAddress`, or on a permission IFSC, now dispatches as a kernel AV and bugchecks
  `0x1E` with the frame plus a new `[KSTKW]` kernel-stack-word dump. **Still open: who sets an
  EL1 PC to `0x10000`.** The captured frame had `LR=0` and every callee-saved register zero,
  with `X18` a TEB and `X28` a user start-context, so the stack words are the lead. This is the
  last flip blocker for `DefaultOS`. Field manual: "An EL1 instruction fetch on a user page
  loops silently forever". OWNED BY the smp-bringup lane.

  **Owner:** smp-bringup. **Plan:** [smp-bringup.md](../engineering/active-lanes/smp-bringup.md).
  **Next:** nothing until a recurrence; then read the `[KSTKW]` stack words of the new capture for
  the jumper. **Done when:** the code that sets the EL1 PC is found and fixed, or the lane closes
  this as fixed by #43.

  **Correction 2026-09-06:** dispatching the fetch AV did not close the whole path.
  `KiDispatchException` then treated execute faults as data probes, advanced PC by four,
  and could zero registers. The later `0x250000`/zero-register captures therefore cannot
  identify the original jump. The dispatcher now excludes execute faults from that fixup
  and dumps the original integer registers, thread, and process. Fresh patched captures
  (`20260906-220136`, `221936`, `222818`, `223301`, `224348`) now stop at **PC/LR/FP zero**,
  an EL1 instruction-fetch AV (`ESR=0x86000007`) in `lsass.exe`; the semaphore-release frame
  and waiter registers survive. The same-commit control reproduces the old `0x250000`
  signature. Artifacts and exact binaries: `~/vibeos-flake-farm/fails/smp39-20260906-first-fault/`
  and `smp39-20260906-control/`. The earlier fault is exposed; the underlying return/branch
  defect remains open. Next: watch the saved return and record any preceding exception recovery.
  **Update 2026-09-11:** the software-PTE Protection shift is fixed (`bc2c4d3810d`,
  `MM_PTE_SOFTWARE_PROTECTION_BITS` 6 -> 1 on arm64; writers disagreed with the reader, so
  `MmDecommittedPte` came out as the Prototype bit and decommitted faults fell through to
  demand-zero with Protection 0). That removes the SILENT-WEDGE mechanism, not the fault: a
  60-round `--smp 1` soak on top of it still took `BUGCHECK 0x1E` three times, all during boot
  before any kmtest launched. Those three captures are LOST — they were left in
  `/tmp/vibeos-cli`, which is cleaned within days; the durable `conformance.jsonl` rows prove
  the hits and nothing else. Re-run and copy each fail into `~/vibeos-flake-farm/fails/` at
  capture time. A per-thread flight-recorder dump (`flightrec_dump_thread`, wired into the
  bugcheck sidecar) is in the tree to answer whether the crashing thread took an EARLIER
  kernel fault it recovered from -- the last-32 tail window can neither show nor exclude that.
  **Update 2026-09-13 — the hunt has a tool now.** `./vibeos-cli rr` records one boot under
  QEMU's instruction-counted record mode and replays it instruction-for-instruction, with gdb
  instruction-for-instruction. Recording is verified on arm64 `--smp 1` (the MP kernel on one
  CPU — precisely this bug's configuration): boot to desktop in ~90s vs ~40s normally, 10MB
  trace, and a replay whose guest serial matched the recording line for line as far as it ran.
  **But the two things that would close #39 with it do not work yet**: under gdb a replay can be
  run but never STOPPED — stepping, attaching mid-run and even a breakpoint HIT all abort
  QEMU 9.0.2 with `Playback shouldn't have to iowait` — so `reverse-continue` from the zeroed
  frame is unreachable, not merely unattempted; and replays WEDGE — they stop consuming the
  trace about two thirds through, at a near-deterministic point, while burning CPU (verified on
  a correctly finalised trace: read position frozen at byte 2,342,912 of 10,666,166 for ten
  minutes, and at the IDENTICAL offset through two different harnesses -- so it is one specific
  recorded event that replay cannot pass, not a race). A separate,
  now-fixed record-finalisation bug produced TRUNCATED traces that abort rather than wedge;
  the two were conflated for a while.
  So this is not yet a route to "who set PC to 0" — it is a deterministic capture of a
  crashing boot, which is still more than a soak ever gave us.
  Both limitations, their measurements, and what to re-test on a QEMU upgrade are in
  `docs/engineering/qemu-record-replay.md`.
  **Update 2026-10-03 — half of that is fixed, and #39 closed by another route.** A replay
  CAN be stopped: `./vibeos-cli rr replay --break-at <icount>` arms a QMP `replay-break`
  over the harness's own QMP connection and the guest pauses at the requested instruction.
  The constraint is arithmetic, not a QEMU defect. Each `EVENT_INSTRUCTION` in the log means
  "run N more instructions, then read the log again", so only the cumulative sums are legal
  targets; a mid-chunk target aborts with `Playback shouldn't have to iowait (insn total
  <end>/<remainder> left)`, which is QEMU reporting the remainder it was asked to skip.
  `rr breaks <trace>` prints the legal set and `--break-at` snaps forward to the next one.
  So the earlier "even a breakpoint HIT aborts QEMU" reading was a mid-chunk stop, not an
  inability to stop — verified prospectively, with the prediction written before the run:
  the boundary target PAUSED and the mid-chunk target aborted with the exact predicted
  remainder (`insn total 2100388618/624674 left`).
  The **wedge** is still open and is what still blocks replaying a whole boot. It is
  structural, not a guest point: two independently recorded traces diverge at guest line
  1,120 yet stall within ~1% of each other, and each replay passes the other's stall point.
  Log-position quantities cluster tight (trace bytes 0.85%, lines 1.21%) while guest-work
  quantities spread (icount 6.69%, exceptions 23.01%). Not block I/O — all 2,277
  `EVENT_ASYNC` records fall in the first 1.5% of the trace (ramdisk boot).
  And the motivation has moved: **#43's fix retired #39, so rr did not close it.** rr stands
  on its own as a deterministic-capture tool, and its next customer is the #19/#23
  physical-page-reuse cluster rather than this bug.
- **`Cannot open winsta` x229 per boot is winlogon thread teardown — ROOT-CAUSED, benign, OPEN**
  (2026-09-05). Instrumented boot: 228 of 229 come from PID 0x9c (winlogon), all with
  `hWinSta = NULL` and `STATUS_INVALID_HANDLE` (not an access denial), all from one call site —
  `UserCloseClipboard()`, reached from `ExitThreadCallback` (win32k `main.c:798`), which calls it
  **unconditionally for every exiting GUI thread**. Byte-identical in the C, so faithful. Two
  takeaways: the ERR is upstream false-alarm noise on a cleanup path (~10% of the boot log), and
  the number means **winlogon tears down 228 GUI threads during boot**, which is worth a look in
  its own right.
  **Owner:** none. **Plan:** this entry. **Next:** find why winlogon starts and ends 228 GUI
  threads in one boot. **Done when:** the thread count is explained, and the message is either
  quieted or accepted as upstream noise.
- **`Sending to Suspended Thread Msg 121` x333 per boot — benign, OPEN** (2026-09-05). `0x121` is
  `WM_ENTERIDLE`, which a modal loop sends purely to say it is idle; dropping it with
  `STATUS_UNSUCCESSFUL` costs nothing. `IsThreadSuspended` and both its accessors
  (`KTHREAD.SuspendCount`, `PsGetThreadFreezeCount`) were diffed against the C and are faithful.
  Noted because winsta.rs ties this exact message to the DUMMY_PSEH cursor path historically.
  **Owner:** none. **Plan:** this entry. **Next:** decide whether to keep the message as upstream
  noise or to skip it for `WM_ENTERIDLE`. **Done when:** the decision is recorded here and the
  entry is closed.
- **75 newly-visible same-name/different-value constants — baselined work queue** (2026-09-04).
  `scan_const_contradictions` could only parse integer literals, so every
  `u32::from_*_bytes(*b"..")` pool tag was invisible to it. Now evaluated; the backlog includes
  `TAG_CM` at four values inside `config-rust`, `TAG_HW_RESOURCE_LIST` at five inside
  `freeldr-rust`, `TAG_HAL` at three, and byte-reversed pairs in `pcix-rust`, `win32k-rust`,
  `fltmgr-rust` and `classpnp-rust`. One of this family wedged the arm64 boot (field manual,
  "The same-named constant with a DIFFERENT value per driver"). Burn down per crate.
  > **Pool-tag tier CLEARED, 770 -> 731** (2026-09-05). Six constants, 15 wrong definitions,
  > every one evaluated against its C macro rather than eyeballed. Two were real defects, not
  > accounting noise: `config-rust` ALLOCATED the hive `ViewLock`/`FlusherLock` in `cminit.rs`
  > under one `TAG_CMHIVE` and FREED them in `cmapi.rs` under another (`ExFreePoolWithTag`
  > mismatch on the registry path, 4 values for one macro); and classpnp's
  > `DICTIONARY_SIGNATURE` was WRITTEN with the byte-reversed value while
  > `TestDictionarySignature` compared against a function-local shadow holding the correct one,
  > so every dictionary validity check failed. `TAG_CM` was wrong at 7 of 14 sites, `TAG_USTR`
  > 3 of 13, `TAG_DIB` and `TAG_FAT_IO_CONTEXT` 1 each. Fixing `TAG_USTR`/`TAG_DIB` also
  > repaired latent CROSS-CRATE mismatches (rtl-strings vs ntdll/win32k; dibobj vs
  > dib_helpers). 3 further entries cleared by another lane's `ICIF_SET_SIZE_VARIABLE` fix
  > arriving in the same merge. Remaining 731 are Tier 2 semantic constants (~25: oleaut32's
  > `VT_*_PRIO` table, samsrv, `PARTITION_FAT_16`, `SP_UNTAGGED`) and Tier 3 debug/trace enums
  > (~32 cdrom/disk `TRACE_*`, serial `DPFLTR_*`) which corrupt only log filtering.
  > **Tier 2 (semantic) CLEARED** (2026-09-05): 10 constants, 16 wrong definitions, each
  > checked against its SDK header. Three had real behaviour behind them.
  > `SRB_FUNCTION_STORAGE_REQUEST_BLOCK` (srb.h `0x28`) was WRITTEN into `srbEx.Function` as
  > `0x10` and TESTED against `0x16` in the same file — the SRB-Ex branch could never be
  > taken; a third copy in `disk.rs` invented `0xF0`. `RTL_ENCRYPT_OPTION_*` had all three
  > values PERMUTED in one block (`SAME_PROCESS=1, CROSS_PROCESS=0, SAME_LOGON=3` vs the
  > header's `0/1/2`) — the recall failure a seal cannot catch, because the SET is right and
  > only the slots are wrong. A `VK_DBE_CODEINPUT`/`NOCODEINPUT` shadow held `0xF8`/`0xF9`,
  > which are the real `ENTERIMECONFIGMODE`/`FLUSHSTRING`: not wrong numbers but two
  > DIFFERENT keys aliased. Plus `SAM_SERVER_INITIALIZE` (both copies wrong; `0x04`),
  > `PARTITION_FAT_16` (`0x06` is `PARTITION_HUGE`) and `SP_UNTAGGED` (wrong in three files).
  > **And 10 entries were FALSE POSITIVES, annotated not fixed**: oleaut32's `VT_*_PRIO`
  > ladders look like one table shifted by one, but variant.c declares TWO function-local
  > `enum coerceprio`s that reuse the same member names with different values, and both Rust
  > ladders match their own enum member-for-member. Now carry
  > `// nolint: const-contradiction (function-local C enum)` with the reasoning, so the next
  > agent does not re-investigate. **The baseline is a work queue, not a defect list** —
  > classifying is as much of the job as fixing.
  **Owner:** none. **Plan:** this entry, with `tools/lint-baseline/scan_const_contradictions.txt`
  as the queue. **Next:** take one crate's lines from the baseline (235 entries on 2026-12-20) and
  check each against its C header. **Done when:** the baseline is empty, or holds only entries
  annotated as deliberate.

- **Kernel asserts that hung the box — 92 FIXED, remaining work is mechanical** (2026-07-26).
  A Rust panic in kernel mode reaches a `#[panic_handler]` that prints to debugcon and loops
  forever: a silent hang, no bugcheck, no dump. Fixed in two passes — **31** spelled
  `panic!`/`unreachable!` (now gated by `scan_assert_to_ub.py`, baseline empty) and **61**
  spelled `assert!`, migrated to the new `ntkrnl_sys::ASSERT!`/`NT_ASSERT!` macros which expand
  to `RtlAssert`: loud, non-fatal, matching C under `-DDBG=1`. Deliberately left alone: 599
  `size_of`/`offset_of` layout checks, 8 uniata `const _: () = {}` register-layout locks, and 4
  kdbg `#[cfg(test)]` asserts — all of which *should* be compile-time or fatal.
  **`debug_assert!` — DONE for kernel crates, 454 sites** (2026-07-26, `migrate_debug_assert.py`).
  The population was never 1962: that counted bindgen boilerplate (16 `__BindgenBitfieldUnit`
  bounds checks per island × 3 arches × ~30 crates), 149 `cfg(debug_assertions)` gates and 8
  comments. **490** real invocations — 454 kernel, 36 usermode. Kernel is migrated to
  `ntkrnl_sys::ASSERT!`; usermode needs an ntdll-side macro (`RtlAssert` is exported there too,
  with `PCHAR` rather than `PSTR`) and is the remaining slice, along with the two crates whose
  local `macro_rules! ASSERT` expands to `debug_assert!` (usbaudio, mouhid).
  Two things made this safe rather than a risk decision: the shipping `RtlAssert` is **Rust**
  (`rtl-diag/src/assert.rs` — `assert.c` is inert cohab source), and it prints only the first
  **20** failures then returns, so no assertion can hang or flood the log however many go live.
  Making them live immediately paid: `hidusb.sys` failed to link on amd64 because
  `KeGetCurrentIrql` is HAL-exported on i386/arm/arm64 but a CR8 FORCEINLINE on amd64 — the C
  `ASSERT` at `hidusb.c:410` had been dead in Rust, so nothing had ever referenced the symbol.
  Field manual, "`NT_ASSERT`/`ASSERT`/`PAGED_CODE` are DIAGNOSTICS" + §9.135.
  **Owner:** none. **Plan:** this entry. **Next:** give user-mode crates an `ASSERT!` that calls
  ntdll's `RtlAssert`, then migrate kernel32-rust (23 `debug_assert!` lines on 2026-12-20);
  usbaudio and mouhid already use the live macro. **Done when:** no user-mode crate uses
  `debug_assert!` where the C has a live `ASSERT`.
- **`.try_into().unwrap()` — FIXED where it mattered; the rest is cosmetic** (2026-07-26).
  All 234 sites in the Rust tree were audited. Exactly one was reachable and it was a
  usermode-triggerable **kernel** panic: `handle_internal_message`'s `WM_ASYNC_SHOWWINDOW` arm
  (`win32k-rust/src/message.rs`) narrowed a 64-bit `WPARAM` to `INT` with `.unwrap()`.
  `NtUserShowWindowAsync` takes `nCmdShow` as a `LONG` straight from usermode and range-checks
  only the top (`> SW_MAX`), so `ShowWindow(hwnd, -1)` sign-extends to
  `0xFFFF_FFFF_FFFF_FFFF` and panics in win32k. The C — recovered from history, the file was
  retired in `8d3c33ee41e` — is `co_WinPosShowWindow(pWnd, wparam)`, whose implicit truncation
  round-trips `-1` correctly. Fixed to `wparam as INT`.
  The other 233 cannot fail: 146 have compile-time-constant receivers, and the two big runtime
  families are same-width identity conversions (allocation sizes into `RtlAllocateHeap`'s
  `SIZE_T = ULONG_PTR`; message args into externs declared `wParam: usize` / `lParam: isize`).
  **So task #19 is mechanical cleanup, not a backlog of live panics** — worth doing for the
  named-anti-pattern reason, but it needs the compiler as the per-site oracle for the target
  type, so it is a build-bound batch. Owed: a gate so new ones cannot land (`crate-repair`
  refuses to *generate* the pattern, but nothing stops one being hand-written). Field manual,
  "Semantic rewrites that flip meaning".
  **Owner:** none. **Plan:** this entry. **Next:** add a `vibeos-lint` rule that rejects new
  `.try_into().unwrap()`, with the present sites as its baseline. **Done when:** the rule runs in
  the gate.
- **OPEN: `NtUserGetMouseMovePointsEx` never fills its output buffer** (`win32k-rust/src/
  ntmouse.rs`, `GMMP_USE_DISPLAY_POINTS`) — it probes `lpptOut` and returns `nBufPoints`
  without writing a single point, so `GetMouseMovePointsEx` hands every caller an
  uninitialized array. Pre-existing and **not** WoW64-specific; found while scoping E22, which
  deliberately left the call unmarshalled rather than convert an honest failure into a
  success with garbage. It stays on the marshalgen-audit baseline until the kernel side is
  real (2 entries).
  **Owner:** none. **Plan:** this entry. **Next:** write the points in
  `NtUserGetMouseMovePointsEx` as the C does. **Done when:** `GetMouseMovePointsEx` returns filled
  points, and the 2 marshalgen baseline entries are deleted.
- **`msvcrt-difftest`'s `the_fd_layer_works_and_reports_length` is FLAKY under cargo's
  parallel test threads → spurious DIFFTEST_FAIL that convicts an innocent lane — NEW, OPEN**
  (2026-08-01). A shell32-com batch whose only delta was a **parked** `shlexec.rs` plus
  comments was rejected `DIFFTEST_FAIL`; the queue's own base-alone control run then came back
  `✓ msvcrt-difftest` on the same base. Same code, one red, one green — so it is a flake, and
  difftest is treated as a DETERMINISTIC stage, which is exactly why it convicts the lane
  rather than being retried like a smoke.
  The failure is a **mangled filename**, not a missing one: the test asks for
  `/tmp/msvcrt-ref-<pid>-fd` and `siblings_of` reports `/tmp` holds `msvcrt-ref-<pid>-fdek`.
  `fd` is written over the tail of the concurrently-running `seek` test's path (`…-seek` is
  exactly two chars longer) without re-terminating, so the mangle is offset-aligned — shared
  or stale buffer, not a random corruption. Ruled OUT so nobody re-walks them: `path_from_wide`
  and `msvcrt_wstrdupa` both `malloc`, `_sopen_dispatch` frees its `wstrdupa_utf8`, and
  nlsimpl's iconv descriptor caches are `__thread`. The remaining suspect is stale heap bytes
  in a freshly-`malloc`'d wide-path buffer that a short conversion failed to terminate.
  **ROOT CAUSE, and the crate already documents its own fix.** Every `[[test]]` target in
  `msvcrt-difftest/Cargo.toml` carries `harness = false`, for the reason stated there: the crate
  exports a `#[no_mangle] getenv` that shadows glibc's, so *"libtest reads RUST_TEST_THREADS
  through it, gets NULL, and misbehaves. A plain single-threaded `fn main()` runner never calls
  getenv and never spawns threads."* `tests/file_substrate.rs` has **no `[[test]]` entry at
  all**, so it is cargo-AUTO-DISCOVERED and runs on the default libtest harness — which spawns
  threads — and its five tests then race on process-global CRT state. Four of them drive real
  files, which is why `fd` and `seek` collide.
  (Three other targets are auto-discovered the same way — `nls_thread_safety`, `printf_port`,
  `printf_probe` — so "the only threaded binary" is NOT the discriminator, and an earlier
  revision of this entry saying so was wrong. The discriminator is that `file_substrate` is the
  only auto-discovered one whose tests touch the fd table at all; the other three make no file
  or `_open` call, and `nls_thread_safety` threads DELIBERATELY as its whole subject.)
  Fix is the one the file's own author already prescribes: give `file_substrate` a `[[test]]`
  entry with `harness = false` and a single-threaded `fn main()` runner, like its ten siblings.
  Do NOT "fix" it by renaming the tags to equal length — that hides the mangle instead of
  removing the race, and equally do NOT exempt difftest from the queue's deterministic-stage
  conviction, which would let real rust-vs-C divergences through.
  Cost: a full ~25-minute gate plus a ~25-minute control gate per hit, and it blocks the
  merge queue for every other lane while it runs. Owner: `msvcrt-homebrew` lane
  (`sdk/lib/rust/msvcrt-difftest/`).
  **Owner:** msvcrt-homebrew. **Plan:** this entry. **Next:** add a `[[test]]` entry with `harness
  = false` for `file_substrate` in `sdk/lib/rust/msvcrt-difftest/Cargo.toml`, with a
  single-threaded `fn main()`. **Done when:** the five tests run in one thread and repeated
  difftest runs pass.

- **x86 `-smp 2` MP conformance deltas, separated into deterministic vs flaky — NEW, OPEN**
  (2026-07-29, 37 i386 + 16 amd64 recorded rounds against the `kmtest-smp2` baselines). These
  are MP-vs-MP-baseline regressions, i.e. the MP kernel got *worse* than its own recorded
  floor, so they gate the flip independently of the arm64 blocker.

  **Owner:** none. **Plan:**
  [conformance-ratchet-quest.md](../engineering/active-lanes/conformance-ratchet-quest.md).
  **Next:** run `conformance --arch <a> --smp 2 --repeat 5` on the current master and drop the
  bullets below that no longer show. **Done when:** the soaks hold the `kmtest-smp2` baselines on
  both x86 arches, and each bullet below is closed or has its own entry.

  **SPLIT 2026-07-29 by baseline archaeology (no host time needed).** These were recorded as
  one class of "MP regression". They are three different things, and only one is real:
  - **`FsRtlLegal` 2504/24 → 2496/32 — CLOSED 2026-07-30. It was never a flake: it was
    out-of-bounds READ UB, deterministic per BUILD.** `fsrtl-rust`'s three DBCS legality
    helpers dropped the `(SCHAR)(C) < 0 ? DEFAULT_RET` short-circuit that opens the
    `FsRtlTestAnsiCharacter` macro (fsrtlfuncs.h:1632) and indexed
    `LEGAL_ANSI_CHARACTER_ARRAY_DATA` — a `[u8; 128]` — with the raw byte, so every character
    ≥ 0x80 answered from up to 128 bytes past the end of a static. The 32 failing assertions
    are exactly the names `"\x80"` and `"\xff"` × 8 flag combinations × {Fat, Hpfs}; the 24
    variant is the same set with one of those four groups happening to read a byte with the
    right bit set. Fixed → **arm64 measured 2496/32 → 2528/0**, a pure conversion of failures
    into passes. The earlier archaeology was sound about the *numbers* and wrong about the
    *cause*: counting run dirs cannot distinguish "rare per boot" from "fixed per build" when
    the corpus is dominated by one build. **Recognition rule: before calling a two-valued
    conformance row a flake, check whether the two values partition by BUILD rather than by
    boot — UB whose answer comes from the link layout looks exactly like a rare coin.**
    This also re-frames the co-occurrence lead below: at least the `FsRtlLegal` half of it does
    not vary boot-to-boot at all, so "whatever varies boot-to-boot moves both" is the wrong
    question for that half. Whether `ZwAllocateVirtualMemory`'s 843 is the same shape is
    untested and still owed.
  - **`IoDeviceObject` 185/4 vs 184/5 — a ~50/50 FLAKE, not a regression** (closes the old
    "blessed with no rationale" framing, task #48). The baselines disagree only because each
    is a single sample of one flaky assertion: at `049840353ee` the i386 smp2 baseline was
    seeded reading 185/4 while the i386 UP baseline on the SAME TREE read 184/5, and today
    amd64 UP records 184/5 against amd64 smp2's 185/4. Measured: 52/100 i386 rounds and 24/52
    amd64 rounds land on 184/5. **Re-seeding any of these baselines just re-samples the coin**
    — name the assertion first.
    **UPDATED 2026-07-30 — it is NOT x86-only, and on arm64 it is not one assertion.**
    Tallying every banked run dir per arch:
    - i386 — 184/5 ×75, 185/4 ×68 (two outcomes, ~52/48)
    - amd64 — 184/5 ×40, 185/4 ×28 (two outcomes, ~59/41)
    - arm64 — 180/9 ×19, **181/8 ×66**, 182/7 ×26, 183/6 ×2 (**four** outcomes)
    Two values on x86 is consistent with one racing assertion; a four-wide spread on arm64 is
    not — that is ~3 independent flaky assertions, or one race with a variable victim count.
    So the old "one test, one assertion, both x86 arches ⇒ one genuine race" reading was an
    artifact of only ever having looked at x86. The arm64 baseline does at least sit on the
    mode (181/8). Naming the assertions is still the prerequisite for any re-seed.
  - **`ExPools` on arm64 — an arm64-ONLY flake, ~29%, NEW 2026-07-30.** Surfaced by a 10-round
    3-arch soak on `dd3411c76d45` (arm64 round 3 reported `ExPools: pass 14 -> 13`), then
    quantified against the banked corpus: arm64 reads 14/4 in 105 runs and 13/5 in 42
    (~71/29), while **i386 is 19/1 in 144 of 144 runs and amd64 17/1 in 68 of 68** — both
    perfectly deterministic. One flaky assertion, one arch. Unlike the rows above this is not
    just a baseline-sampling artifact: a pool test that is stable on two arches and not on the
    third is an arm64 lead. The baseline holds the lucky side (14/4), so it reads as a
    regression ~29% of the time.
    **ROOT-CAUSED 2026-09-13, and it is ONE event, not "one flaky assertion".** The two modes
    are `{119,135,178,210}` at 14/4 and `{119,135,176,181,210}` at 13/5, never any other
    combination — `:178` and the `{:176,:181}` pair are mutually exclusive, which is not a
    noise shape. `ExPools.c:175-181` reads `PoolType = KmtGetPoolType(Memory); ok(PoolType !=
    0); PoolType--; ok(PoolType & QUOTA_POOL_MASK); ok((PoolType & BASE_POOL_TYPE_MASK) ==
    PagedPool || ...)` with `PoolType` a `USHORT`. `KmtGetPoolType` returns **0 as a sentinel**
    for "page-aligned, so no POOL_HEADER to read" (kmt_test_kernel.h:136), so on that path
    `:176` fails, `0--` underflows to `0xFFFF`, `:178` **passes spuriously** because
    `0xFFFF & QUOTA_POOL_MASK` is nonzero, and `:181` fails on the garbage. Observed in serial,
    not inferred: the bad mode prints `:176: PoolType is 0` then `:181: PoolType = ffff`, the
    good mode prints `:178: PoolType = 2` (raw header value 3). Consequences for the floor:
    `:178` is **not** bistable — it is anti-correlated with `:176` by construction, and its
    `assert?` mark records a consequence as independent debt; `:176` is the only line carrying
    signal. The residual kernel question is narrow: `KmtGetPoolType` returned 0 for a 16-byte
    `ExAllocatePoolWithQuotaTag` block, meaning either the block was page-aligned (the
    sentinel) or its header's `PoolType` field was zeroed. The printed values cannot separate
    those — the test prints no pointer on the success path — but both say the arm64 pool
    intermittently hands back a small allocation whose `POOL_HEADER` does not describe it, and
    the good mode proves the header is normally readable there. **Rate is worse than the ~29%
    banked here:** 2 of 4 arm64 sweeps on 2026-09-13 took the bad mode and it took a full
    3-arch gate RED through all 3 conformance retries (`20260913-021807-fbitjxpy`). **Not the
    same bug as `IoDeviceObject_drv.c:198/206`**, despite the identical `KmtGetPoolType(x) - 1`
    idiom and adjacency at the top of the intermittent list: tested, they fire independently,
    and their `KmtGetPoolTag` returns `0x0062005c` / `0x0073006f` — UTF-16 `\b` and `os`, i.e.
    those Buffers point into the middle of an allocation rather than at its start.
    **SUPERSEDED SAME NIGHT — it IS the same bug, and it is in the HARNESS, not the pool.**
    `modules/rostests/kmtests/include/kmt_test_kernel.h` keeps a private `POOL_HEADER` whose
    64-bit layout is gated on **`_M_AMD64`**; the kernel's (`ntoskrnl/mm/ARM3/miarm.h:372`)
    is gated on **`_WIN64`**. arm64 is `_WIN64` and not `_M_AMD64`, so the kernel writes a
    16-byte header (its own `C_ASSERT(sizeof(POOL_HEADER) == POOL_BLOCK_SIZE ==
    sizeof(LIST_ENTRY))` compiles on arm64) while kmtest's copy is 8 bytes. `KmtGetPoolType`
    and `KmtGetPoolTag` do `Header = Memory; Header--`, so on arm64 they step back HALF a
    header and read `PoolTag`/`ProcessBilled` as `Ulong1`. That predicts every observation:
    `PoolType` is bits of the quota slot that `ExAllocatePoolWithQuotaTag` sets to the process
    or NULL (hence the two modes), `:178` fails stably because the quota bit is never where
    kmtest looks, `KmtGetPoolTag` returning `0xfffffa00`/`0xfffff800` is the high half of a
    kernel pointer, and IoDeviceObject's `0x0062005c`/`0x0073006f` is the previous block's
    payload. **There is no pool corruption and no arm64 kernel defect here.** The arm64-only
    pattern recorded above — i386 144/144, amd64 68/68, arm64 alone unstable — was the tell:
    an arch-selective macro produces exactly it. Fix is `_M_AMD64` -> `_WIN64` in that header,
    affecting three call sites (ExPools.c:175, IoDeviceObject_drv.c:198/206), but it is a
    CONFORMANCE TEST change that will move many arm64 assertions at once and wants a
    deliberate arm64 re-seed — owner's call, not a drive-by.
    **CLOSED 2026-09-13 — fixed, re-seeded, and confirmed.** Owner approved and scoped the
    rule that had been holding it: a build-flag / arch-gate correction is not a semantic
    change to a conformance test and needs no approval; approval is for changes to what a test
    MEANS in a direction that favours us, i.e. that would pass here and fail on real Windows.
    The three `#ifdef _M_AMD64` in `kmt_test_kernel.h`'s `POOL_HEADER` are now `#ifdef _WIN64`
    (real Windows' header is 16 bytes on every 64-bit target; the union's `ProcessBilled`
    pointer forces it). arm64 ExPools: `pass=14 fail=4` `{119,135,178,210}` ->
    `pass=17 fail=1` `{210}`, stable across four boots — **identical to amd64's baseline row**,
    which is the real confirmation: the two 64-bit arches now agree. `:210` is the shared
    64-bit 2GB-quota case, not this bug. Baseline re-seeded with `--only ExPools`, and the
    stale `:176`/`:178`/`:181` marks removed — they described the misread, so keeping them
    would have left the floor tolerating a failure that can no longer occur. A
    `C_ASSERT(sizeof(POOL_HEADER) == sizeof(LIST_ENTRY))` now guards the struct; restoring
    `_M_AMD64` fails it at compile time on arm64, so this was verified as a discriminator
    rather than assumed. Six weeks of "arm64 kernel lead" was a one-word arch gate.
    **A PREDICTION, recorded before it can be confirmed.** The fleet-wide census
    (`5255a32d74e4`, 196 real gate runs) counts ExPools as the LARGEST single contributor to
    arm64 conformance redness at 30 distinct batches. That census predates this fix, so the
    next one must show ExPools dropping out of the top of that list. If it does not, the fix
    is not what closed it and this entry is wrong -- which is the point of writing the
    prediction down while it is still falsifiable rather than noting the agreement afterwards.
    **Confirmed against the toolchain, not just read out of the headers.** `_WIN64` IS a
    clang builtin: `.build-tools/llvm-mingw/bin/clang -target <t> -dM -E </dev/null` gives it
    for both `aarch64-w64-mingw32` and `x86_64-w64-mingw32` and not for `i686-w64-mingw32`.
    **`_M_AMD64` is NOT a clang builtin on any mingw target** — a bare `-dM -E` reports it
    absent even for x86_64, so read the `_M_AMD64` column below as "in a real TU that includes
    the SDK", not as something `-dM -E` will show you.
    It cannot reach arm64 by any path, structurally rather than incidentally: both definition
    sites are gated on x86_64 — `sdk/include/reactos/msvctarget.h` defines it at :16 inside an
    `#elif defined(__x86_64__)` arm of a mutually exclusive chain whose `#elif
    defined(__arm64__)` arm (:28) is the one arm64 takes, and `sdk/include/vcruntime/
    _mingw_mac.h:85` gates its copy on `defined(__x86_64)`. `CMakeLists.txt:279` passes
    `-D_ARM64_ -D_M_ARM64 -D__arm64__ -D__aarch64__ -D_WIN64` for arm64.
    | arch | `_WIN64` (compiler) | `_M_AMD64` (with SDK) | kmtest | kernel | agree |
    | i386 | no | no | 32-bit | 32-bit | yes |
    | amd64 | yes | yes | 64-bit | 64-bit | yes |
    | arm64 | yes | **no** | **32-bit** | **64-bit** | **NO** |
    That is exactly the i386-144/144, amd64-68/68, arm64-only-unstable shape recorded above,
    and the amd64 row is the one to confirm before touching the header: it is why the fix is
    demonstrably arm64-only across the three call sites.
  - **MEASURED 2026-09-13: an arm64 conformance sweep goes RED 3 times in 9, from THREE
    distinct causes.** 9 sweeps of the same media at `11669999159` (arm64, smp=0, i.e. the MP
    kernel on one vcpu), banked in `~/vibeos-flake-farm/conformance.jsonl`: **6 clean, 2
    `ExPools`, 1 `Example`**. Per-sweep red rate **33%**. That is the number the retry budget
    and the `CONFORMANCE_FLAKE` gating question below turn on, and it had never been measured —
    the ~29% figure in the ExPools entry is the rate for ONE test, not for the lane.
    **Correcting a claim made earlier the same night from n=4:** ExPools was reported at ~50%;
    over 9 sweeps it is **2/9 = 22%**, so the banked ~29% stands and the 50% was small-sample
    noise. The lane-level 33% is higher than any single test's rate precisely because the
    causes are independent and compose — which is the real finding, and it survives the
    correction that prompted it.
  - **CENSUS of the fleet's real gate artifacts, n=201 (2026-09-13). SELF-CORRECTED: the
    "ten distinct tests" first written here was WRONG — inflated by exactly the two-mode
    conflation the same census identified.** Counts every `conformance-arm64`
    `summary.json` on disk, rather than one lane's flake farm.

    **Two modes, and they must not share a denominator.** 8 of the 201 runs are a LOST BOOT:
    `BUGCHECK 0x1E`, `ok`/`bad` both 0, and every baseline test reported `in baseline (OK) but
    never launched`. The other 193 are ordinary sweeps. **Mode-1 red rate: 45 of 193 = 23.3%**
    (the 27% first written here pooled both modes; use 23.3%).

    **Why the cause list was wrong.** A mode-2 run names the WHOLE baseline as regressed, so it
    adds a constant +8 batches to *every* test's count. Splitting by mode:

    | test | mode-1 batches | mode-2 batches |
    |---|---|---|
    | `ExPools` | 25 | 8 |
    | `NpfsConnect` | 9 | 8 |
    | `KeEvent` | 4 | 8 |
    | `IoInterrupt` | 4 | 8 |
    | `KeDpc` · `Example` · `IoDeviceObject` | 1 each | 8 |
    | `CmSecurity` · `ExCallback` · `ExDoubleList` · `ExUuid` · `IoFilesystem` · `ZwMapViewOfSection` · `HalSystemInfo` · `FsRtlTunnel` · `RtlCaptureContextKM` | **0** | 8 |

    So the genuine mode-1 set is **`ExPools`, `NpfsConnect`, and marginally `KeEvent` /
    `IoInterrupt`** — not ten. Everything in the bottom row is mode-2 collateral: those tests
    have never once been observed regressing in an ordinary sweep, and filing them as flakes
    would file nine tests nobody has seen fail. **`CmSecurity` in particular has ZERO mode-1
    occurrences** and should not be registered as a flake.

    **The caveat that must travel with any of these (from the conformance lane's own scar):
    batch spread proves NOT-ONE-LANE'S-DEFECT. It does not prove flaky.** `ExPools` had 30
    batches of perfect spread and was a deterministic HARNESS bug — the `POOL_HEADER` arch-gate
    — reproducible on every run. "Fleet-wide, cause unknown, determinism unknown" is the honest
    filing; deterministic failure is evidence AGAINST a kernel bug.

    **Determinism is mostly UNDECIDABLE from this data, and saying so beats leaving it open by
    omission:** 151 of 170 batches contain only ONE mode-1 run, so there is nothing to compare.
    Where a batch has 2-3: `ExPools` regressed in ALL runs of 10 batches and SOME of 15;
    `NpfsConnect` ALL of 6, SOME of 3; `KeEvent` and `IoInterrupt` ALL of 4, SOME of 0. The
    `ExPools` split spans the `POOL_HEADER` fix, so it is not clean evidence either way.

    **Consequence for the retry budget.** Three attempts discriminates mode 1 — a `-1` subtest
    is an independent trial, so independent 23.3% ⇒ ~1% spurious rejections, matching the
    observed trickle. It does NOT discriminate mode 2: the test never RAN, so re-booting a
    media that dies the same way is not an independent trial. Mode 2 wants a coverage check —
    *did the sweep launch what the baseline says exists* — computable from ONE run with no rate
    at all. **No single averaged rate should appear in the design.**

    **THE CORPUS THIS WAS COMPUTED FROM NO LONGER EXISTS, and these figures cannot be
    re-derived — this entry is the record.** The 2026-09-14 disk loss took `/tmp/vibeos-cli`
    with it: zero conformance `summary.json` survive, and `~/vibeos-flake-farm/` is gone.
    Verified 2026-09-14.

    **The durability lesson is about WHERE, not whether — and the obvious diagnosis is wrong.**
    It is tempting to say conformance kept no record: `vibeos-ledger.jsonl` holds **19,711 rows
    with ZERO conformance rows** (build 6152, smoke 4741, check 3543, gate 1265, farm 1194,
    land 1087, difftest 692), because `_ledger_append` was a `Run` method and `conformance.py`
    does not use `Run`. But conformance was recording all along, via `_append_round`
    (`conformance.py:299`) into `~/vibeos-flake-farm/conformance.jsonl`.

    **Two ledgers; the difference was which DIRECTORY the restore covered.** `vibeos-ledger.jsonl`
    lives beside the worktrees under `Projects/os-playground/` and came back whole.
    `~/vibeos-flake-farm/` is under `$HOME` and did not come back at all. Not a flush, fsync or
    format problem — conformance was writing diligently, to the location that evaporates.
    **Anything else written under `$HOME` rather than into the project tree is in exactly that
    position right now**, and that is the transferable half of this.

    Fixed in `b10ce2351ee`: `ledger_append` extracted to module level so a command with no `Run`
    can record an outcome at all, and conformance now appends a durable row carrying `shape` —
    the mode classification — alongside launched/ok/bad/bugcheck/regressions. `shape` is the
    load-bearing field: it separates a lost boot from a flaky assertion AT WRITE TIME, so the
    next census never has to reconstruct the two-mode partition this one had to discover.

    **Consequence: the `ExPools` prediction below is currently UNGRADEABLE** — it stands as
    stated, but the baseline it would be graded against is gone and rebuilding one needs gates.
    Saying so plainly beats leaving it looking falsifiable.

    **Falsifiable once a corpus exists again:** if the `POOL_HEADER` fix is what closed
    `ExPools`, the next census must show it dropping off the top of the mode-1 column. If it
    does not, that fix is not what closed it. Note what such a census still could NOT settle:
    **"regressed in SOME runs of a batch" is not "nondeterministic cause".** Before its fix
    `ExPools` misread the header on EVERY boot; what varied was which of `ProcessBilled`'s bits
    happened to be set. A deterministic fault with a variable observable looks exactly like a
    flake in a pass/fail tally.

  - **`CmSecurity` and `KeDpc` on arm64 — NOT flakes. Mode-2 collateral, filed so nobody
    registers them as intermittents.** Both were nominated for this registry off the first
    (wrong) version of the census above, which pooled the two failure modes; both had zero
    prior mentions anywhere in this document, and that absence was correct.

    Split by mode over the same n=201: **`CmSecurity` has ZERO mode-1 occurrences** — all 7 of
    its batches are lost boots — and **`KeDpc` has exactly 1**. Neither has been observed
    failing in an ordinary sweep in any quantity that means anything. The apparent batch counts
    came from the arithmetic, not from the tests: a mode-2 run (`BUGCHECK 0x1E`, `ok`/`bad`
    both 0) reports the ENTIRE baseline as `in baseline (OK) but never launched`, so it adds a
    constant +8 batches to *every* test in the baseline at once. Seven more names arrived the
    same way — `ExCallback`, `ExDoubleList`, `ExUuid`, `IoFilesystem`, `ZwMapViewOfSection`,
    `HalSystemInfo`, `RtlCaptureContextKM`, `FsRtlTunnel` — all at 0 mode-1.

    **The generalisable trap: a failure that reports per-ITEM but fails per-RUN will manufacture
    N findings out of one event, and they look like N independent corroborated findings because
    each carries its own count.** The tell is a constant: every one of these tests showed
    *exactly* 8 mode-2 batches, because there were exactly 8 lost boots. Any per-item tally
    drawn from run-level artifacts should be checked for a shared constant before it is
    believed. Registering these would have filed nine tests nobody has ever seen fail, and each
    would then have cost someone an investigation.

  - **`Example` on arm64 — a THIRD undocumented intermittent, found 2026-09-13.** One
    occurrence in 9: `pass 31 -> 29`, NEW failing `Example_user.c:39` and `:40`. `Example` is
    **31/15 on all three floors** and neither line is marked `assert?` anywhere. Unrelated to
    the ExPools POOL_HEADER mismatch — `Example_user.c` does not touch `KmtGetPoolType`.
    **LOCALISED, and unlike ExPools this one is a REAL KERNEL DEFECT, not a harness artifact.**
    `:39`/`:40` check that an `IOCTL_SEND_MYSTRUCT` round-trip came back MODIFIED — the driver
    writes `{456, "!!!"}` into the second half of the buffer and sets `*OutLength`
    (`Example_drv.c:181-185`). In the failing round user mode read `MyStruct[1] = {0, ""}`.
    The driver side was entirely healthy: **both rounds executed exactly 46 assertions**
    (`Example: 46 tests executed`, 17 failures vs 15), and none of the handler's own
    diagnostics printed in either — not `ok_eq_ulong(*OutLength, 2 * sizeof)` at `:177`, not
    the `skip("Cannot write to buffer!")` guard at `:181`. Equal assertion counts are what
    rules out the competing explanation: had the handler not run, its `ok_*` calls would be
    missing from the total. So the handler ran, saw correct lengths, and performed the
    `RtlCopyMemory` write-back — and the data still did not reach the user buffer. That
    localises it to the **METHOD_BUFFERED output copy-back on IRP completion** (SystemBuffer
    -> UserBuffer, length from `Irp->IoStatus.Information`), intermittent on arm64, with
    `DeviceIoControl` returning ERROR_SUCCESS throughout — `:36`/`:37`/`:38` all still pass, so
    every caller believes it worked. n=1, so no rate; the localisation is what is solid.
    **Narrowed further by source inspection (no new run needed).** The copy-back is
    `iomgr-rust/src/irp.rs:555-577`: under `IRP_BUFFERED_IO | IRP_INPUT_OPERATION` and a
    non-error status it does `safe_copy_raw(UserBuffer, SystemBuffer, IoStatus.Information)`
    and, **on failure, sets `STATUS_ACCESS_VIOLATION`**. `Example_user.c:38` asserts the
    `DeviceIoControl` returned `ERROR_SUCCESS` and it PASSES in the failing round — so the copy
    did not fault, and the fault-handling branch is not involved. That leaves exactly two
    shapes, both of which are silent and both of which match zeros in the user buffer:
    (a) `IoStatus.Information` was **0** at completion, so a zero-byte copy "succeeded" and the
    user buffer was never touched — note the driver sets `*OutLength = 2 * sizeof` at
    `Example_drv.c:184`, so this would mean that value failed to reach `Information`; or
    (b) the copy wrote to a **valid but wrong address** — the buffered copy-back runs in a
    special-kernel APC, and in the wrong process context the same user VA can be mapped and
    writable, so the write silently lands in another address space rather than faulting.
    **One datum separates them**: `IoStatus.Information` and the current process at the moment
    of the copy. The serial log cannot supply it; a breakpoint at `irp.rs:568` on a live
    soak can, at the observed ~1-in-9 rate — once `0280df67353` lands, per the trap below.
    **Record/replay can now too (2026-10-05):** an arm64 kmtest recording replays the whole
    sweep deterministically (docs/engineering/qemu-record-replay.md), so a recording that
    catches the bad round is a session: `rr replay --break-at` near it and read the IRP.
    **Two traps for whoever picks this up, both of them absences that mean nothing.** First,
    `Example_drv.c:227`'s `IRP!` trace does NOT print for these device-control IRPs in either
    round, so its absence is not evidence the IOCTL never arrived — the clean round looks
    identical there and passes. Two independent reasons, both worth knowing before re-digging
    it: it is a `DPRINT` (debug-only, unlike the `trace()` calls beside it that DO print), and
    `TestIrpHandler` only ever sees the Example device's CREATE/CLOSE anyway — the three IOCTLs
    go to **kmtest_drv's** device, whose `DriverIoControl` sets `Information = Length` at
    `kmtest_drv.c:541` and completes. That is the `Information` in shape (a).
    **Third trap, if you go near `qemu/symbols-*.tsv`:** it holds **linked-image addresses
    with preferred base 0x400000, not RVAs**, so treating an entry as an RVA breaks 4MB past
    the function and the breakpoint never fires — another absence that means nothing. Found by
    smp-bringup, which spent two rounds attributing it to replay before the arithmetic.
    **Instrument note, because the obvious one does not fit:** a breakpoint at `irp.rs:568`
    fires on EVERY buffered IRP completion — thousands per boot — so `run-until.sh --break` is
    not usable there without a condition, and the ~1-in-9 rate means a lot of boots. The
    instrument that fits is a filtered debug print in the copy-back (log `Information` and the
    current process when the completing device is kmtest's), which is a kernel change plus a
    soak rather than a debugger session. Second, **every kernel symbol resolution on this
    path is against the wrong image unless you name `ntkrnlmp.exe` explicitly** — by hand as
    much as by tool. Since the 2026-09-12 MP promotion the media boots `ntkrnlmp.exe` +
    `halmp.dll` (`qemu/freeldr.ini:2`/`:51`), but `build-arm64/ntoskrnl/*.exe` contains ONLY
    the UP `ntoskrnl.exe`; the MP image is one directory deeper at
    `build-arm64/ntoskrnl/ntkrnlmp/ntkrnlmp.exe`. A glob or a tab-complete in the obvious
    directory therefore hands you the wrong kernel, and **it answers instead of erroring**.
    `0280df67353` fixes `find-kbase.py` only, so gdb breakpoints will time out silently until
    it lands — looking exactly like "the copy-back path is never reached", the wrong
    conclusion — but hand symbolication stays exposed afterwards. Break on something you know
    executes before believing any silence, and pass the MP binary by name.
  - **amd64/i386 count drifts in `NpfsReadWrite` and `KeEvent` — ROOT-CAUSED and FIXED
    2026-10-03.** The worst live flake at the time: 16 amd64 NpfsReadWrite hits in 8 days,
    plus 10 KeEvent hits on i386, all at a different assertion each time. The cause was
    winlogon's boot-time ladder (WoW64 guests, then stock i386 applets under FEX) running during
    the sweep and holding a uniprocessor guest's only CPU past the tests' 100 ms windows.
    `[NPFS-WAIT]` shows the miss as `idle 0`, against `idle 109` for an expected block.
    Conformance boots now pass the per-boot tripwire token `QUIET`, and winlogon skips the
    ladder. Smoke and the gate's ladder lane still run it from the same media. amd64: 4 quiet
    rounds with 0 misses, against 10 loud rounds with misses in 8. Field manual: "A kmtest
    count drift on a UP guest is the boot-time ladder, not the scheduler". MmMdl's amd64 drift
    was a separate thing, already settled by `c8228e5` (the count depends on free system VA).
    **`KeEvent` RECURRED after the fix (found 2026-10-05):** 7 count drops (6 or 8 fails, once
    1) in sweeps whose serial log carries `QUIET`, so the ladder is not the whole cause. i386:
    `20261003-225707-54bluib3`, `20261004-092328-21kqrgdc`, `20261004-111018-zzsx3q0o`,
    `20261004-165018-vyz3y237`, `20261005-193425-lqtlcoq8` (a queue gate attempt); amd64:
    `20261004-073303-11khe67v`, `20261004-171841-f8gc6gdx`. Failing asserts are the
    timeout/thread ones (`KeEvent.c:201/205/207/223`). Counted with the 2026-10-05 parser,
    which no longer mistakes serial interleaving for regressions.
    **Likely the second load source (2026-10-08, inferred, NOT yet measured for KeEvent):**
    livecd setup.exe's COM registration burst, which runs after PnP goes quiet and so
    overlapped the sweep despite `QUIET`. It is proven for arm64 ExFastMutex (next bullet).
    kmtest-sweep now waits for setup.exe to exit. If KeEvent drops again in a sweep whose
    serial shows `[KMTEST-SWEEP] setup.exe exited`, this hypothesis is wrong.
  - **arm64 `ExFastMutex` floor drift (204 -> 202/203, red for every lane on 2026-10-07) —
    ROOT-CAUSED and FIXED 2026-10-08, now 219/0.** Two causes. (1) A real HAL bug:
    `ExAcquireFastMutex`/`ExTryToAcquireFastMutex` (hal-rust arm64) stored `OldIrql` before
    owning the mutex, so a blocked waiter or a failed try overwrote the holder's saved IRQL
    and the release lowered to the wrong level. That was the "real arm64 divergence" fail=10
    noted in the sweep list since 07-25. (2) setup.exe's registration burst starving the
    test's 50 ms races, proven per-thread by `[FMUTEX-RAN]`. Field manual: the setup
    paragraph under "A kmtest count drift on a UP guest is the boot-time ladder".
  - **kmtest `SeTokenFiltering` (all arches), i386 `RtlSplayTreeKM`, amd64 `RtlException`
    quarantined since 07-11/12 — ROOT-CAUSED/FIXED 2026-10-08, four bugs.**
    (1) SeTokenFiltering (TIMEOUT on x86, INCOMPLETE on arm64): the group-disable loop in
    `SepPerformTokenFiltering` never advanced past a group it had disabled, so it spun forever.
    The C has the same `GroupsInToken--` but never matches, because its `RtlEqualSid` compares
    the pointers' addresses. Now 11/0 on every arch.
    (2) RtlSplayTreeKM, i386 0x19: generictable sized nodes with the 20-byte sum of the link
    structs, but writes the data at the 8-aligned `UserData` offset, 24. Every insert overran
    its pool block by 4 bytes. Now 139/0. This also covers the i386 user-mode twin `RtlSplayTree`
    (banked NO-END), which uses the same crate in ntdll.
    (3) amd64 RtlException exit 128: ntdll's nested dispatch frames (RtlpUnwindInternal 0xa88
    with a duplicate CONTEXT temporary, RtlVirtualUnwind 0x508 from an inlined CONTEXT copy)
    overran the 0x1c40-byte STACK_OVERFLOW handler budget. Now 34/0.
    (4) arm64 RtlException 33/1: the data-abort handler raised AV for every refused
    MmAccessFault, including STACK_OVERFLOW. Now 34/0.
    i386 RtlException STAYS quarantined: clang's x86-32 WinEH places the try-level stores only
    around calls, so the call-free overflow loop runs at try-level -1. That is a toolchain
    limit, and the kernel raises the right code.
  - **kmtest `MmReservedMapping` / `MmMapLockedPagesSpecifyCache` quarantined since 07-10 —
    ROOT-CAUSED/FIXED 2026-10-08, four translation bugs, all arches.** (1) 0xDA/0x101:
    `MmAllocateMappingAddress` stored the size PTE as a raw value while the map/unmap path decoded
    `u.List.NextEntry` (bit 32 amd64 / 28 arm64 / 12 i386), reading 0. A private helper
    `mmpte_list_next_entry` also had the wrong shift on i386 and arm64; it is gone, and every
    site now uses `MMPTE::{set_,}list_next_entry`. (2) 0x1A/0x401: the `VadType` packing above.
    (3) `ExIsProcessorFeaturePresent` indexed `KUSER_SHARED_DATA` from its start rather than
    `ProcessorFeatures[]`, so every feature query returned clock bytes. `PF_PAE_ENABLED` read
    `InterruptTime`, and the i386 test walked PTEs as PAE into an unmapped page. pcix also
    calls it. (4) `MM_HIGHEST_VAD_ADDRESS` equalled `MM_HIGHEST_USER_ADDRESS` on all three
    arches, since 03-13; the C is 16 pages lower. PEB/TEB and other VADs could therefore land
    in the top band, and a request there got CONFLICTING_ADDRESSES instead of
    INVALID_ADDRESS. Both tests now in the sweep: MapLocked 16743/0 on every arch;
    MmReservedMapping 231/0 amd64, 84/0 arm64, and 187/44 on i386, where the 44 are the
    test's own `<< 32` expectation for a 32-bit PTE and upstream's C fails them too.
  - **Conformance BUGCHECK 0x1E inside `RtlRangeList` — ROOT-CAUSED/FIXED 2026-10-08,
    all three arches.** A use-after-free in the Rust `RtlDeleteOwnersRanges`
    (`rtl-rangelist`): it read `(*Entry).Flink` after `RtlpFreeMemory` had freed that entry.
    Upstream's C captures `Next` first; that fix arrived in #9248 alongside the test
    (`TestDeleteOwnersRanges`), after the June port. It faulted only when the freed block was
    reused before the read. arm64 FaultVA `0x11FFFFFA80004241` is a heap pointer read one byte
    off, plus 0x28. All 15 archived hits (10-06 to 10-08), resolved against their own
    `kernels_dir` index, land on the same list-walk load. The earlier "fsrtl oplock" reading
    was a symbolication error: the crash builds' addresses had been looked up in a LATER
    build's index. `addr2sym.sh` silently treated an unknown flag as an address and fell back
    to the live index; it now has `--index <tsv>` and refuses unknown options. A sweep for the
    same shape found two more: the same use-after-free in both of `FsRtlUninitializeOplock`'s
    walks (upstream oplock.c has it too), and a `CONTAINING_RECORD` of the wrong cursor in
    mountmgr's associated-device removal (also upstream). The 10-06 onset is unexplained; it
    is presumably pool-reuse timing. Verified by one green sweep per arch; the evidence is the
    code and the 15/15 hits, not that one sweep.
  - **`NpfsConnect` on arm64 — an UNDOCUMENTED intermittent, found 2026-09-13.** Did not recur
    in the 9-sweep soak, so it is rarer than the other two. `pass 679 -> 678, fail 0 -> 1` on
    `20260913-022245-fw6sw4_g-conformance-arm64`.
    **RECURRED 2026-09-23, and the second occurrence carries the lead the first could not:
    it looks LOAD-CORRELATED, not merely rare.** Identical signature, in
    `queue-batch-01790201087033273531/20260923-180447-8li01qbu-gate-i386+amd64+arm64`
    (`conf-arm64-a1/conformance.log`). It failed **3 of 3 gate attempts** while the gate was
    running 3 builds + 4 boots, *and* while a characterisation sweep was booting concurrently
    in another worktree — then passed **2 of 2** on the same tree on a quiet host, including
    the exact merge the gate tested. 3/3 under load vs 0/2 quiet is not the profile of a rare
    intermittent; it is the profile of a race that needs contention to lose. Next step is to
    reproduce it deliberately under load (`farm` alongside a full gate) rather than wait for
    another sweep to catch it.
    **Cost of NOT knowing this:** the conductor rejected an innocent 17-commit batch and
    concluded "the BASE is GREEN — the submission really is the culprit" from a **single**
    base sample against three lane samples, for a failure its own classifier had already
    named `CONFORMANCE_FLAKE`. That attribution is the same shape as the harness bugs this
    lane spent the day fixing: blame what was in flight rather than what was proven. `NpfsConnect` is **679/0 on all three
    floors with no `assert?` anywhere**, so this is exactly the case the ratchet quest warned
    about — an intermittent that never fired during the 15 seeding boots is indistinguishable
    from a regression on any single sweep.
    **DIAGNOSED 2026-09-13, from source, at zero machine cost — and it is a TIMING DEADLINE,
    not an npfs defect.** Now 2 hits in 8 arm64 rounds the same day (~25%, so not rare after
    all — the "did not recur in 9 sweeps" above was luck). Both hits are the identical
    identity, `assert NpfsConnect.c:109`, and that line is
    `ok_bool_true(Okay, "CheckConnectPipe returned")` for the SECOND client connect.
    `CheckConnectPipe(..., 100)` -> `TriggerWork` -> `WaitForWork` (`NpfsHelpers.c:692-707`)
    is a **relative 100 ms** `KeWaitForSingleObject`, and it returns FALSE *only* on
    `STATUS_TIMEOUT`. **The discriminator is the neighbour, and it is the ExPools lesson
    inverted:** `:110` (`ok_eq_hex(Status, STATUS_PIPE_NOT_AVAILABLE)`) PASSES on the same
    run, and `Status` held `STATUS_SUCCESS` going in from the `:97` connect — so the worker
    thread did signal, wrote the CORRECT status, and merely did it later than 100 ms. There an
    assertion that passed on garbage hid a defect; here an assertion that passed on good data
    proves the work was right. **Deliberately NOT baselined and NOT widened.** Widening a
    timeout is the classic weaken-the-test move, and baselining it would bury the one thing
    that might be real: 100 ms for a thread wake plus a pipe connect is generous even under
    TCG, so exceeding it may be genuine scheduler latency in our kernel rather than an
    over-tight suite deadline. **Those two are not separable by more sweeps** — the pass/fail
    bit saturates at "over 100 ms" either way. The discriminator is the ACTUAL delay, which
    needs an instrument (record the wait's elapsed time on the timeout path), not more boots.
    That is the next step whenever this is picked up; do not re-soak it.
    **INSTRUMENTED 2026-09-26 (`66668384be1`, diagnostic only) — and the first catch is a
    SCHEDULER STARVATION, not a slow pipe.** `[NPFS-LATE]` stamps trigger / worker-woke /
    work-done and prints when an item finishes past its caller's deadline. arm64 round 3 of
    3 at that commit regressed NpfsConnect harder than ever recorded (pass 679 -> 606, fail
    0 -> 73) and printed `work done 149890 ms after trigger (deadline 100 ms): woke +149890
    ms, work 0 ms`, followed immediately by `[CENSUS] wait profile: 29 thread(s) parked
    >20s`. Two artifact readings were checked and ruled out: it was the FIRST late item of
    the test on a fresh worker (so not a previous diagnostic print still running), and the
    round ran `KeStartAllProcessors: 1 processor(s) online` (so not cross-CPU clock skew,
    and not the CPUs-2/3 bug). A ready kernel thread did not run for ~150 s on ONE CPU.
    Evidence: `/tmp/vibeos-cli/20260926-175208-lvwp5qhv-conformance-arm64/` (preserved to
    `~/vibeos-flake-farm/fails/auto/`).
    **ROOT-CAUSED 2026-09-26: arm64 had no preemption, and the zero-page thread held the
    CPU.** Host-stamped serial (conformance now stamps every round) showed the stall in
    EVERY arm64 round, not only the failing one: ~95 s inside NpfsConnect with the guest
    clock ticking and nothing scheduled. The 150 s round just had a worker item straddling
    it. vCPU samples taken during the quiet (`silence-samples.txt`) sat in
    `MmZeroPageThread` -> byte-wise `memset`. arm64's DISPATCH softint parked readied threads
    in `Prcb->NextThread` and never switched to them, so the priority-0 thread ran until the
    free list was empty. Fixed on `conformance-ratchet` (arm64 `KiDispatchPreemptArm64` from
    `KfLowerIrql`, DAIF restored on resume, `KeZeroPages` via `dc zva`). arm64 conformance
    rounds went from 175-255 s to 72-107 s, with zero silences, zero kmtest AWAIT timeouts,
    smoke 3/3 and the ratchet holding. **Owed:** the arm64-only ReadySummary recheck in
    `ke/wait.rs` and `ke/thrdschd.rs` (×2) existed because there was no preemption.
    Instrument it for dead, then remove (archive/arm64-interrupts-quest.md). Preemption at
    IRQ exit for a spinner that never crosses DISPATCH: **FIXED 2026-09-30 for EL0**
    (`KiEL0IrqPreempt`, run from `KiEL0IrqEntry`: unmask, then raise to DISPATCH and lower
    back to PASSIVE). Found by the `tpprobe` payload, where an NT threadpool worker spun on
    one CPU for a condvar lock held by the thread it had preempted, and the guest froze. A
    spinner at EL1 below DISPATCH is still unpreempted: that IRQ exit runs in exception
    context, which is the §9.19 hazard.
    **Known noise in the instrument:** it cannot tell a MISSED deadline from an item the
    test EXPECTS to block (a listen with no client yet), so clean sweeps print ~38 lines of
    `woke +0 ms, work 109 ms` (x86) / `work 200 ms` (arm64). The `woke` field is the signal;
    a large `work` on a clean run is by design.
    **Scope, so this table is not misread:** the 3-in-9 is the rate for a **conformance sweep**
    (`conformance:<arch>`), not for a gate. Since `9f73d184fea1` an arm64 gate ASKS for the
    WoW64 ladder (`gate_argv=['--ladder']`, previously silently empty), so `LADDER_FAIL` is a
    fourth possible source of arm64 gate redness that is **not** one of these intermittents and
    not a new defect — a real check newly switched on, whose salient lines name the guest.
    **But it does not run on default media, and the measured cost is zero there.** Verified on
    a full 3-arch gate with `9f73d184fea1` in HEAD: all three arches SKIPPED at 0.0s —
    `ladder:arm64` and `ladder:i386` for *"no WoW64 CPU layer on this arch's media"*, and
    `ladder:amd64` for *"no staged syswow64/ guest in this arch's media manifest"*. arm64's
    WoW64 layer is the `VIBEOS_FEX=1` opt-in, so a default arm64 gate declines the ladder and
    pays nothing. The `ladder drain: 84.7s` figure is from a tree built WITH that opt-in — real,
    and not the default case. So expect the fourth red surface only on a FEX-staged tree; on
    default media the stage is a skip with a reason string.
    **Why it matters more than one more flaky row: arm64 conformance intermittents COMPOSE,
    and the retry budget is sized for one.** Gate `20260913-021807-fbitjxpy` burned all three
    arm64 attempts on TWO different bugs — `ExPools` (a1), `NpfsConnect` (r1, clean on
    ExPools), `ExPools` (r2). The retry does not need the same test to fail three times, only
    SOME regression each time, so independent intermittents multiply the all-attempts-fail
    probability well past what a 3-attempt budget was designed to absorb. Nothing in the final
    verdict shows that the three attempts disagreed, which is the information that would
    distinguish this from a real regression: **a lane's diff reproduces the SAME regression
    every attempt; independent intermittents produce a different one each time.** That
    distinction is computable from the per-attempt `salient` lines the gate already captures,
    and is the discriminator `CONFORMANCE_FLAKE` currently throws away — `gate.py:319` assigns
    that classification as a CONSTANT to every ratchet failure, so a regression reproducing
    3/3 carries the same label as a coin flip, and `queue.py`'s `INCONCLUSIVE` set (which does
    not contain it) therefore rejects the lane and blames its diff either way. Open gating-policy
    question for the owner; do not "fix" it by adding `CONFORMANCE_FLAKE` to `INCONCLUSIVE`,
    which would make every genuine conformance regression halt the drain as infrastructure and
    leave the ratchet unenforceable through the queue.
  - **`ZwAllocateVirtualMemory` 843 → 839 — a real UP-vs-MP DIFFERENCE, not a regression, and
    its baseline is a 1-in-101 sample.** Correlating pass count against `smp` over every banked
    i386 run dir: **smp1 scores 843 in 4/4 runs; smp2 scores 839 in 100 runs and 843 in exactly
    one.** That one is `20260726-005733-conformance-i386` — the same day `b957fb2229d` re-seeded
    the i386 baselines. So the smp2 baseline captured the rare outcome and the MP kernel has
    been losing these 4 assertions all along; nothing got worse over time. (An earlier revision
    of this entry called it "the only genuine one" and framed it as a regression since
    2026-07-26. That was wrong, and it was wrong because the first comparison used one smp1 run
    against one smp2 run — **always correlate against `smp` before calling an i386 delta a
    regression.**) The SHAPE is still the interesting part: pass drops by 4 while fail stays at
    2, so 4 assertions stop EXECUTING rather than start failing. Counts alone do not say
    why: the arm64 `KeEvent` 132-pass drop below comes from an explicit MP test exclusion.

  **ONE BOOT SEEDED TWO OF THESE ROWS.** `20260726-005733-conformance-i386` is the only smp2
  run in the whole corpus that produced the rare side of `FsRtlLegal` (2504) *and* the rare
  side of `ZwAllocateVirtualMemory` (843), and it is the run behind `b957fb2229d`'s re-seed on
  2026-07-26. Two rows, one lucky boot, and both have read as regressions in every sweep since.
  (The two rare outcomes co-occur — `FsRtlLegal`=2504 never appears without `ZwAlloc`=843 — so
  whatever varies boot-to-boot moves both, which is itself a lead worth pulling.)

  **The meta-finding, and it is the actionable one: every row in these baselines is a SINGLE
  SAMPLE of a nondeterministic quantity, and the ratchet treats it as a floor.** All three
  entries above reduce to that. `FsRtlLegal`'s smp2 row, both `IoDeviceObject` rows and
  `ZwAllocateVirtualMemory`'s smp2 row were each seeded from one boot of a test that does not
  return the same number every boot — twice from the lucky side, once from the unlucky one.
  `--write-baseline` cannot see this because it runs the sweep once. Until a baseline can be
  seeded from N rounds and record a *distribution* (or the underlying nondeterminism is fixed),
  re-seeding is not a fix for any of these — it just re-rolls the dice.
  - amd64 also showed `MmMdl: OK -> NO-END` once in 16 (a hang, not a fail) — worth watching,
    single occurrence, not yet a claim. **Second sighting 2026-12-18:** gate
    `/tmp/vibeos-cli/20261218-093743-B6uF9L-gate-i386+amd64+arm64`, conf-amd64 first attempt:
    `MmMdl: OK -> TIMEOUT`, and every kmtest after it (MmSection, MmReservedMapping*, Npfs*,
    61 in all) went NO-END, i.e. the guest hung inside MmMdl. The retry passed. The branch
    changed only user-mode msi/rpcrt4, and the host was under heavy multi-lane build load.
    **2026-12-21, suspected cause:** the balancer blocked on an address space lock whose holder was
    waiting for the balancer. Page-out now skips such pages; kmtest MmMdl's
    `TestTrimWithLockedProcess` fails without that and passes with it.
    **Later that day, two more causes, from live dumps of i386 hangs in MmMdl:** the balancer waited
    for its timer AND a request, and a pass woke one waiter (`20261221-201639-et0dcN`); and it waited for
    its own pass (`20261221-203708-P6iHCk`). With all three fixed, i386 MmMdl ran 60 of 60 clean over
    three boots. The two amd64 hangs above left no stack, so the link to them is unproven.
    **2026-12-22:** i386 hung in MmMdl in batch 495's gate too, without these fixes
    (`20261222-015102-eGRxff`); no stack, cause not determined.
    **With them landed** (`ff273d029f3` and `534daaabd78`), `MmMdl` passed every time in long loops:
    i386 166 runs over 14 boots, amd64 132 over 12. No hang, no ASSERT.
    eGRxff's cause stays unknown; another `MmMdl` hang would mean a fourth cause.
  Deterministic-vs-flaky is only separable because rounds are repeated on one frozen media and
  recorded per-round; a single sweep reports all five of these identically.
- **`mscms-rust` — being integrated on the `integration` lane, NOT a bug.** Surfaced
  2026-07-25 when `scan_orphan_modules` learned to see ROOTLESS crates: 6 files / 4,782 lines
  with no `Cargo.toml` and no `lib.rs`, which every source gate had been skipping silently
  (`crate_root_of` walks up to the nearest Cargo.toml — for a crate with none that is the
  *workspace* manifest, and the "unparseable crate → fail open" branch swallowed the lot).
  Baselined in `tools/lint-baseline/scan_orphan_modules.txt`, and **the ROOTLESS finding
  deliberately carries no line count** so their in-flight edits don't read as NEW findings.
  The 6 baseline entries expire on their own the moment a `lib.rs` lands — delete them then.
  Another lane owns these files; don't edit them from here.
  **Owner:** none. **Plan:** this entry. **Next:** delete the 6 ROOTLESS lines for `mscms-rust`
  from `tools/lint-baseline/scan_orphan_modules.txt`; the crate is integrated since d80446f1239.
  **Done when:** those lines are gone and the lint passes.
- **`BUILD_INCOMPLETE` — OPEN, recurring ~5×/day, halts the merge-queue train; NOT arm64-only
  and NOT one bug** (2026-07-25; **triaged + instrumented same day**, task #21). `artifact-check`
  fails after ninja exited 0. Three archived occurrences are **three different oracles**:
  - `20260725-021909-build-arm64` — *"libkernel32_rust.a is newer than the built binary"*:
    `cohab_staleness_reasons` check B (artifact mtime vs the **copied** staticlib).
  - `20260725-022237-build-i386` — *"shell32-rust/…/shldataobject.rs newer than the
    cargo-linked binary"* ×4, for **lsass/services/smss/userinit**: `cargo_link_staleness_reasons`
    compares every cargo-linked artifact against a **global newest-workspace-`.rs` watermark**
    (`_newest_ws_src`). That `.rs` belongs to another lane and to a crate none of those four
    exes link — so one lane's new file marks another lane's untouched binaries stale.
  - `20260725-053107-build-arm64` — *"build source changed since build"*: `build_src_hash`
    differs from a stamp written **milliseconds earlier in the same function**.

  **Hypotheses tested and KILLED — do not re-run:** (a) *git calls hit the 120s timeout under
  load* — `git diff HEAD` is 10 ms and `git status --porcelain` 60 ms over 37,587 tracked files;
  (b) *`index.lock` contention fails the git calls* — held the lock and ran all three, every one
  returned rc=0; (c) the **previously recorded leading hypothesis** (*cargo re-emits the `.a` and
  bumps its mtime even when content is unchanged*) is aimed at the **wrong file** — check B
  compares against the **copied** staticlib, which cmake `copy_if_different` only touches when
  the bytes actually changed.

  **Real defect found and FIXED regardless of trigger:** `provenance._run` swallowed *both*
  failure modes — it caught `OSError`/`SubprocessError` returning `""` **and never checked
  `returncode`**. All three git calls behind `git_fingerprint` went through it, as did the
  `git grep` behind `cargo_module_rels`. So a degraded git call either shifted the fingerprint
  (false RED = this bug) or emptied the cargo-cell list (false GREEN = the staleness net
  silently off) — and logged nothing either way, which is why 5 occurrences a day left no
  evidence. Now raises `ProvenanceError` naming command + rc + stderr; `check_staleness`
  reports that as *"provenance oracle FAILED (verdict unknown, not stale)"* instead of
  laundering it into a confident "source changed". `git grep`'s rc=1 "no matches" is declared
  via `ok_codes`.

  **The next occurrence self-diagnoses.** The stamp now records `head_sha`, so a HEAD move
  under the build is named as such; the bare "source changed" reason now appends *what*
  changed, and says **"suspect the oracle, not the tree"** when the fingerprint moved while
  HEAD held still and nothing is modified. Both mtime verdicts now print the gap: **under ~2 s
  = same-run ordering (a race, i.e. a false positive), minutes = a genuinely missed rebuild** —
  the discriminator these messages never carried. Stays in `queue.INCONCLUSIVE` (halts the
  train rather than rejecting an innocent lane) until an instrumented occurrence names the
  cause. Artifacts: `/tmp/vibeos-cli/queue-batch-*/2026*-build-*/summary.json`.
  **Owner:** none. **Plan:** this entry. **Next:** the merge-queue train is gone and several
  oracle fixes landed since (fc521de555b, 25c93202f33, 8c84ee034d4), so count `BUILD_INCOMPLETE`
  in recent gate summaries. **Done when:** no unexplained `BUILD_INCOMPLETE` over an agreed
  period, or a fresh one names its cause.
- **Tree-wide bindgen callback-slot normalization — SCOPED, OWED** (task #14). The tool exists
  and is proven end-to-end on buslogic: `tools/rustconv/normalize_island_abi.py` spells callback
  slots `extern "system"` across a crate's three islands, projecting from the i386 island (the
  only one that still records which callbacks are stdcall). Applying it repo-wide would touch
  **17,612 slots across 37 crates** and surfaces **86 E0308s in ntoskrnl alone** — every one a
  real convention-spelling mismatch that is currently invisible, so it is a batch of its own,
  not a rider. The payoff is measured: on buslogic it let 6 `transmute(f as usize)` callback
  installs become plain `Some(f)`, and reverting a definition to `extern "C"` now fails to
  compile instead of leaking 8 bytes per SRB. Remaining exposure is ~500 transmute-shaped
  installs — dxg-rust 92, win32k `ntddraw_dxeng` 42, cdfs `cdinit` 33, winsrv console frontends
  ~90, hal `bussupp`/`dma` 42, cdrom 20, scsiport 15. Full writeup: field manual, "A `transmute`
  at a callback-install site erases the CALLING CONVENTION".

  **Generation is now wired (2026-07-26).** `gen_driver_types.sh` calls the pass
  unconditionally after all three `run_arch` calls — placement is forced, since i386 is the
  witness and a per-arch hook cannot see it — scoped by a new `--stem` so a run normalizes only
  the islands it wrote (netapi32 carries `types`, `types_browser`, `types_rpc`; the old glob
  would have rewritten all three). `CALLBACK_SYSTEM=1` is documented as superseded but NOT
  removed: the projection keys on `Option<...>` aliases and struct fields, while the old sed is
  a blanket rewrite that may be carrying fn-pointer shapes the projection does not match, so
  dropping it could reintroduce E0308 in the seven crates that opt in. They compose safely (the
  sed leaves no `stdcall` on i386, so the projection no-ops there). Retiring it means
  regenerating those seven and fixing the fallout — still owed.

  **The bug yield is measured, and it is small (2026-07-26).** The alarming part of this task
  was never the 17,612 slots, it was not knowing how many hid a real convention bug. Audited
  statically — no build needed, which matters because the E0308s were only ever a *detection
  mechanism* for something checkable directly: **884 transmute-shaped installs plus 129 `cb!`
  installs across the four crates that still define that macro (usbaudio, ks, usbhub, usbport),
  yielding exactly ONE real bug.** `ApphelpShimCacheCompareRoutine` (ps-rust) was defined
  `extern "C"` against four agreeing authorities — `NTAPI` in `ntoskrnl/ps/apphelp.c`, `NTAPI`
  on `RTL_AVL_COMPARE_ROUTINE` in `ndk/rtltypes.h`, `extern "stdcall"` in bindgen's i386
  transcript, and the two sibling routines passed to the *same* `RtlInitializeGenericTableAvl`
  call. On i386 the AVL code expects the callee to pop 12 bytes; ours popped none, once per node
  visited on every shim-cache lookup. Fixed.

  The other seven candidates were false positives, and both classes are worth knowing because
  they are what a careless mechanical pass would have corrupted: storahci's `PHW_DPC_ROUTINE`
  and `PAHCI_COMPLETION_ROUTINE` are **genuinely cdecl** (undecorated in `storport.h` and the
  driver's private header; bindgen's i386 island independently says `extern "C"`), and ks-rust's
  four clock routines are a correct per-arch `fastcall`/`C` cfg split of a C `FASTCALL`. Both
  vindicate the projection's rule that i386-says-`C` stays `C` — and both are exactly what
  `CALLBACK_SYSTEM`'s blanket sed would have broken.

  **The sweep was under-counting by 10% (2026-07-26).** The pass looked for a hardcoded stem
  list, `("types", "bindgen")`, but `gen_driver_types.sh` names islands from a per-crate
  `TYPES_STEM` — so three stems were skipped in silence while the tool still printed a grand
  total: `hal_bindgen` (ntkrnl-sys, 642), `island` (shell32-rust, 342 — landed the same day) and
  `win_sys` (oleaut32-rust, 831). Stems are now discovered from the filenames, which also
  removed a latent soundness bug: one witness set was pooled across every island in a crate, so
  a `stdcall` entry in one could promote a same-named cdecl entry in another, projecting across
  a boundary where the key means different things. Per-stem grouping lowered no crate's count.
  **Tree-wide total: 17,717 → 19,532 slots / 39 crates.** The pass was also write-capable, wired
  into generation, and had **zero tests**; it now has eight, each validated by breaking the tool
  and confirming the intended control fires. Field manual, "An oracle needs an oracle".
  **Owner:** none. **Plan:** this entry. **Next:** remove `CALLBACK_SYSTEM=1` from one crate in
  `tools/rustconv/gen_driver_types.sh`, regenerate it and fix the fallout; the slots themselves
  were normalized in acc3248d2d7 and are gated by `island_abi_normalized.rs`. **Done when:** no
  crate sets `CALLBACK_SYSTEM` and the sed is deleted.
- **8 `scan_cc_mismatch` entries in `ntkrnl-sys/src/bindgen_i386.rs` — benign, baselined**
  (`Ke386SanitizeFlags`, `Ke386SanitizeSeg`, `Ke{Query,Register}InterruptHandler`,
  `KiFillTrapFrameDebug`, `KiGetThreadNpxArea`, `KiSetTebBase`, `KiUserTrap`). The island
  declares them `extern "C"` (faithful — the C headers make them `FORCEINLINE` and
  undecorated, i.e. cdecl); our out-of-line definitions and all **19** hand-written callers
  across the i386 trap/interrupt/thread-init path consistently say `extern "system"`. Nothing
  calls through the island decl, so the Rust side is self-consistent and safe. Flipping the 8
  definitions to `"C"` was tried and reverted — it makes 19 call sites disagree in order to
  match a declaration with no callers. Resolves naturally when task #14 normalizes bindgen
  conventions.
  *The native i386 kernel went in batch 527 (`cf86ca76914`), but `bindgen_i386.rs` and these 8 rows are still in the tree (left over, `x64-primary-plan.md` step 6).*
  **Owner:** none. **Plan:**
  [x64-primary-plan.md](../engineering/active-lanes/x64-primary-plan.md). **Next:** delete
  `ntkrnl-sys`'s i386 files with the other cut leftovers; all 8 rows are still in the baseline.
  **Done when:** the 8 rows leave the baseline.

- **WoW64 probe guests are NOT staged on arm64 by default** (2026-07-25, noted while closing
  #64). `dll/win32/wow64cpu/CMakeLists.txt` (the amd64 livecd path) is entirely
  `if(ARCH STREQUAL "amd64")`; arm64 stages from `qemu/mkramdisk.sh` and only under an opt-in
  `VIBEOS_FEX=1`. So a default `./vibeos-cli build --arch arm64` carries a minimal, possibly
  weeks-stale syswow64 set and the arm64 gate exercises almost no WoW64. Use
  `VIBEOS_FEX=1 ./vibeos-cli build --arch arm64` when the WoW64 ladder matters.
  **Owner:** none. **Plan:** [wow64-guest-set-plan.md](../engineering/wow64-guest-set-plan.md)
  (stage 2). **Next:** stage the probe guests on arm64 from the shared guest set; the CPU layer is
  already staged by default, the guests still need `VIBEOS_FEX=1`. **Done when:** a default arm64
  build carries a current syswow64 set, or staging on request is recorded as the decision.

- **All 1962 Rust-kernel `debug_assert!` are compiled OUT, while the C `ASSERT` they were
  translated from is LIVE — IN PROGRESS: `ntoskrnl-rust` ARMED 2026-10-16** (2026-07-25, task
  #72, §9.135). The arm64 blocker (`ke/time.rs` KSYSTEM_TIME store) is fixed, see below. On the
  first armed boot two translation bugs fired at once on all three arches, both invisible
  while the checks compiled to nothing: `MiResolveDemandZeroFault` asserted `PrototypePte != 0`
  where the C says `== 0`, and `MiCheckVirtualAddress` compared `VadType` against invented
  numbers (2 for VadDevicePhysicalMemory, 0 for VadImageMap). The same invention was LIVE in
  `NtQueryVirtualMemory`, which reported every image view as `MEM_PRIVATE` and device-physical
  memory as `MEM_IMAGE`; all now use the `_MI_VAD_TYPE_*` names. Armed, all three arches then
  booted green UP and `-smp 2` (amd64 with the ladder), and kmtest conformance held on all
  three. **ex-rust and hal-rust ARMED 2026-10-17**, finding: `NtGlobalFlag`'s DBG bits invented
  (0x20, heap free-checking in every process, for the C's close-exception/symbol-load bits);
  HAL writes through pointers into the pack(4) resource descriptor (now unaligned writes);
  `ExRaiseHardError`/`ExInitializeResourceLite` must fault on NULL like the C (kmtest); and i386
  interrupt frames at odd addresses from LLVM's leaf frames, so i386 kernel code builds with
  `-Zub-checks=no`. Field manual: "Arming `debug-assertions` also arms rustc's UB checks".

  **Owner:** none. **Plan:** this entry. **Next:** translate `KiReportCpuFeatures` in
  `ke/amd64/kiinit.rs` and `ke/i386/kiinit.rs`; arming the crates is finished
  (`sdk/lib/rust/Cargo.toml` comment). **Done when:** both arches report the CPU features as the C
  does.

  **ob-rust, ps-rust, se-rust, iomgr-rust, config-rust and cc-rust ARMED 2026-10-17** (their 28
  never-compiled `cfg(debug_assertions)` blocks included): green first boot, UP and `-smp 2`, and
  kmtest conformance on all three arches. **The 89 asserts `scan_dropped_asserts` baselined are
  RESTORED 2026-10-17** (baseline empty), finding: `MiConvertSharedWorkingSetLockToExclusive`
  used one flag for every working-set kind; i386 page faults called an empty
  `MiSynchronizeSystemPde` stub; and on arm64 `-smp 2` the preemption-bypass blocks (KiSwapThread,
  NtYieldExecution, KiExitDispatcher) requeued the Standby NextThread through KxQueueReadyThread,
  which releases the PRCB lock, then switched unlocked: the ready-list tear behind a 0x96 at site
  0x22 (`KiRequeueStandbyThreadLocked`). Two restored asserts fire under kmtest only (both print
  and continue; conformance stays 107/104/104). (b) FIXED same day: `KiComputeNewPriority` saw
  realtime threads carrying a decrement because balmgr's `THREAD_BOOST_PRIORITY` was an invented
  23 (C: `LOW_REALTIME_PRIORITY - 1`), so the starvation scan boosted dynamic threads INTO the
  realtime range, where they never decay; a per-writer tripwire named it (pri=23 base=8 dec=15).
  (a) FIXED 2026-11-01: i386 `MI_WRITE_VALID_PTE` over a valid PDE x4 at `i386/init.rs`
  (PDEs c0300fbc/fe8/fec/ff0 = VA 0xFBC00000, 0xFE800000-0xFF3FFFFF), 2 GiB UEFI guest only.
  The earlier inference (KSEG0-mapped firmware regions) was WRONG: a probe showed all four old
  tables held **0 valid PTEs**. freeldr's `MempAllocatePTE` allocated the KSEG0 twin table for
  every identity PDE, so OVMF's identity-only regions near the top of 2 GiB left valid EMPTY
  kernel PDEs inside the nonpaged-system range. `winldr_i386.rs` now allocates the kernel table
  only when a KernelMapping region needs it (divergence from the C, commented). 2 GiB boot: 0
  asserts, desktop (`20261101-133844-znu7bcj0-smoke-i386`). **fastfat, cdfs, storahci, cmlib and
  afd ARMED 2026-11-01**, after `nt_assert!` stopped panicking (it reports through RtlAssert and
  continues, as the C's DBG ASSERT). Found: classpnp `ClassReadDriveCapacity`, classpnp
  `ClasspPersistentReserve` and usbaudio `PinRenderProcess` lowered an overlapping
  `RtlMoveMemory` to `copy_nonoverlapping` (new rule `scan_move_vs_nonoverlapping`; its 78-entry
  baseline was cleared 2026-11-05 by lowering all 112 C moves to `core::ptr::copy`); cdfs/fastfat stored 8-aligned dir-info structs into a 4-aligned
  WoW64 user buffer; fastfat's LFN copy was WCHAR-typed on a packed record, `FatNoOpAcquire`
  set top-level IRP 1 for `FSRTL_CACHE_TOP_LEVEL_IRP`, and an empty `DbgDoit!` dropped a DBG
  increment; and a workspace `[profile]` edit never rebuilt `rust_crate_sources` edges.
  **classpnp, disk and cdrom ARMED 2026-11-01** once device extensions were cache-aligned
  (on 64-bit `COMMON_DEVICE_EXTENSION` holds a `LOOKASIDE_ALIGN` lookaside). The extension stays
  at `DeviceObject + 1` -- KMDF's fxdevice.cpp asserts that arithmetic, so padding it away broke
  a de-facto ABI -- and `ObpAllocateObject` places device objects so that address is on a cache
  line (`ExpAllocatePoolWithTagAlignedAt`); the pool also honours the `*CacheAligned` pool types
  now, which the C ignores. Found on the way: six classpnp sites cast the DEVICE_OBJECT itself to
  the FDO extension (release-queue lock and flags written into the device object), and
  `FREE_POOL` was a fn that freed without nulling its argument (121 sites in cdrom/classpnp/disk;
  cdrom's Gesn.Buffer dangled after a failed GESN probe). Then freeldr-rust (19 never-compiled `cfg(debug_assertions)` blocks),
  win32k-rust (**ARMED 2026-11-05**: its DC_PREPARED and per-type lock-count blocks compile; the no-op
  `ASSERT_DC_PREPARED` fns, `ASSERT_REFS_CO` and rtl_text's panicking `debug_assert!`s now report through
  `nt_assert!`; the UB checks turned a COPY_RECTS walk out of a stack array into an arm64 spin, fixed)
  and the remaining drivers: **43 driver crates ARMED 2026-11-05** (fs_rec's packed BPB read; the
  integrator fixed usb's SystemTime reads forward), then **63 more** -- the ntoskrnl-linked
  subsystems and the driver tail (SystemTime in ksecdd, classpnp's zeroed `SharedSystemTime`
  global, uniata CDB reads, tdihelpers/netstack EA-packed transport addresses; new lint
  `scan_shared_system_time`). Still unarmed: freeldr and what it links (cmboot, va-slots,
  ntkrnl-sys) for its size budget. **rtl-* ARMED 2026-11-05** (18 crates behind rtl-rust, kernel and
  ntdll alike; clean on smoke x3 and conformance amd64/arm64), except rtl-diag and rtl-strings, which
  freeldr links through blrtl. Two armed-fastfat asserts printed twice per amd64-bios boot
  (`20261101-183850-m41czity`). `cachesup.rs:182` FIXED 2026-11-01: fastfat mounting the BIOS
  machine's EMPTY floppy got STATUS_NO_MEDIA_IN_DEVICE from MmMakeDataSectionResident, which
  cc-rust's `CcRosEnsureVacbResident` turned into FALSE (a stale "DUMMY_PSEH: return FALSE
  instead of raising" stand-in, 11 sites) -- "would block" to a WAIT caller, so fastfat raised
  STATUS_CANT_WAIT. cc-rust now raises as the C does, releasing its BCB/VACB first.
  `read.rs:590` FIXED 2026-11-02: not a verify problem at all -- a probe showed
  STATUS_NO_MEDIA_IN_DEVICE on an empty CD drive with no VerifyThread set. The translation had
  wrapped the C's `NT_ASSERT(cur != Vcb->VerifyThread || Status != STATUS_VERIFY_REQUIRED)` in
  `!( )` at all three FatCommonRead sites, so it fired on every legitimate I/O failure. New rule
  `scan_assert_negated_vs_c`; it needed the C-twin index to stop losing every function after
  one whose braces balance only per `#if` arm (read.c lost all of FatCommonRead onward). With
  that, amd64-bios boots with no assert at all (`20261102-003650-2roxoi97`). `debug_assert!` is gated on
  `cfg(debug_assertions)`; `sdk/lib/rust/Cargo.toml`'s `[profile.release]` never sets it, so
  cargo's release default (off) applies and every kernel crate builds `--release`. Meanwhile
  `CMakeLists.txt:233` sets `-DDBG=1`, so the C original calls `RtlAssert`. **The mirror of
  §9.120** — there asserts were lowered to something *stronger* than C (UB / an invented
  BUGCHECK), here to something *weaker* (nothing). Proof by execution, not inference:
  `ke/amd64/usercall.rs:96` asserts `(SegCs & MODE_MASK) != 0` and a boot printed
  `[KI-APC] ... SegCs=0x0` — a forbidden value walked straight past it, and had it fired it
  would have caught #67/#71 at the source rather than as a bugcheck in another function.
  Fix is `debug-assertions = true` **plus an explicit `overflow-checks = false`** (it defaults
  to follow debug-assertions, and kernel-wide overflow panics are a separate, riskier change C
  never had) — but MEASURE FIRST: 1962 assertions going live at once needs a triage batch.

  **MEASURED 2026-07-28, and "measure first" was right for a reason nobody had named.**
  The count that matters is not the assertions. `debug_assert!(x)` expands to
  `if cfg!(debug_assertions) { assert!(x) }` — the `cfg!` **macro** — so its expression is
  type-checked on every build already, and turning the flag on cannot break it. The risk is
  entirely in the **attribute** form: enabling the flag compiles, for the first time in the
  life of this tree, **108 `#[cfg(debug_assertions)]` blocks** — and deletes **14
  `#[cfg(not(debug_assertions))]` blocks**, which is how a `not()`-only stub definition turns
  into an undefined symbol. Those 108 regions have never had a type check, a borrow check, a
  lint, or an execution. Three were broken on the first attempt:
  - `freeldr-rust/src/heap.rs` — `FrLdrHeapCleanupAll`'s statistics block deref'd the `PVOID`
    heap handle with no `as PHEAP`: **14 x E0609**. FIXED.
  - `ex-rust/src/init.rs` — `KeServiceDescriptorTable[0] = core::mem::zeroed()` (and the same
    for the shadow table), **invented by the translation**: `ntoskrnl/ex/init.c:1415` assigns
    only `.Count`, and `ke/krnlinit.c:104-108` fills `Base`/`Limit`/`Number` earlier. It
    compiles clean and would have wiped **the syscall dispatch table** at Phase 0, every
    system call after that dispatching through a zeroed descriptor. FIXED. This is the one to
    remember: not a compile error — a boot-fatal runtime bug sitting in the kernel's
    most-read init file, invisible because the compiler had never been asked to look.
  - `ke/{amd64,i386}/kiinit.rs` — called `KiReportCpuFeatures`, which is **not translated**
    (`ke/*/cpu.rs` carries only its signature as a comment) and whose C is cohab-dead, so the
    symbol exists in no artifact: `LINK_FAIL` on both x86 arches. Call sites disabled with a
    note; translating it is owed.

  **And there is a SECOND half, which is why this is still not enabled.** On pinned stable,
  `debug-assertions` does not only enable `debug_assert!` — it also enables rustc's **UB
  checks**, which share the same cfg (splitting them needs nightly `-Zub-checks`). Scoped to
  four kernel-core crates and booted, they found real **alignment UB in 2 of the 2 crates
  exercised, one per arch, on the first boot of each**:
  - amd64 — `hal-rust/src/x86/halacpi.rs:864`, an 8-byte read of an ACPI structure that is
    only 4-byte aligned (`misaligned pointer dereference: address must be a multiple of 0x8
    but is 0xfffff8000010232c`). **FIXED** with `addr_of!` + `read_unaligned`, which is the
    correct way to read a field out of a packed firmware structure, and is right regardless
    of whether the checks are on.
  - arm64 — `ntoskrnl-rust/src/ke/time.rs:56`, `write_volatile` of a `u64` through a
    `*mut KSYSTEM_TIME`. `KSYSTEM_TIME` is `{ULONG, LONG, LONG}` — 4-aligned, and
    `SystemTime` sits at offset **0x14** of `KUSER_SHARED_DATA`, so the pointer genuinely is
    not 8-aligned. **NOT fixed, deliberately:** the misalignment also means that store was
    never atomic, so the torn-read guard the surrounding comment documents (`High1Time` /
    `LowPart` / `High2Time` ordering) does not actually hold on 64-bit. Repairing it means
    reworking the KSYSTEM_TIME write protocol against the C, not silencing a checker.

  **So: staged, commented-out, NOT enabled.** Two of two crates tried had a UB site, on top of
  the 108 never-compiled blocks — that is a migration, and it must go one crate at a time with
  a boot per crate, not a flag flip. **Owed:** `ke/time.rs`'s KSYSTEM_TIME protocol; the other
  79 blocks (se-rust 11, win32k dclife 8, cc-rust view 7, fastfat 12, cdrom 9, config-rust 6,
  classpnp 6, the freeldr tail, …); translating `KiReportCpuFeatures`.

  Two behaviour changes ride along with the four armed crates and are expected, not bugs:
  `ex-rust`'s `NtBuildNumber` gains the `0xC0000000` checked-build bits (which makes it AGREE
  with the `PRCB_BUILD_DEBUG` the kernel already published unconditionally on all three
  arches), and `ke/spinlock.rs` starts stamping the owning thread into the lock word under
  DBG. Watch the conformance ratchet for kmtest tests that branch on checked-build.
- **OUT `PHANDLE` flat thunks: `NtOpenProcessTokenEx`/`NtOpenThreadTokenEx` — MARSHALLED
  2026-07-25** (task #63/E12). 12 calls per amd64 boot, failing two ways at once: the kernel's
  `probe_write_handle` is `probe_write_user::<PVOID>` (8-byte alignment) while a guest `HANDLE`
  is 4-aligned, so a cell at ≡4 (mod 8) was rejected with a spurious
  `STATUS_DATATYPE_MISALIGNMENT` and one at ≡0 passed and wrote 8 bytes over a 4-byte cell.
  Verified in a boot log: `NtOpenThreadTokenEx` used to appear twice per logical open (first
  `=> 80000002`), now once, `[manual]`, 1:1 with `NtOpenProcessTokenEx => 00000000`.
  **Triage lesson worth more than the fix:** intersecting the audit baseline with the syscalls
  a real boot dispatches collapses the queue — of 195 divergent syscalls only **4** are called
  in a full boot, and of 41 out-scalar-widen findings only **2**. Burning the baseline down in
  file order would have spent most of the effort on cold entries. The remaining 39 in this
  class are real but unreached; they matter for arbitrary apps, as a tail not a queue.
  **Owner:** none. **Plan:** [wow64-plan.md](../engineering/active-lanes/wow64-plan.md). **Next:**
  pick the out-scalar entry an app actually calls first from the marshalgen baseline. **Done
  when:** no out-scalar-widen entry is left in the marshalgen baseline.
- **arm64 warm build can end with a STALE cohab DLL — OPEN, not reproduced** (2026-07-25,
  task #70). A gate's arm64 build shipped `kernel32.dll` linked 331ms *before* its own
  `libkernel32_rust.a`; `artifact-check` caught it and a plain warm rebuild fixed it with no
  source change, so it was real staleness, not a flaky checker. Two hypotheses eliminated
  (sccache stop-on-entry — already replaced by pinned per-worktree ports; and port collision
  — all 11 worktrees hash distinct). Condition present at failure and absent from the repro:
  concurrent sibling-lane builds. The ninja graph is correct, so it is an ordering violation,
  not a missing edge.
  **Owner:** none. **Plan:** this entry. **Next:** watch for a new `artifact-check` report of a
  DLL linked before its own staticlib, and keep that build's ninja log. **Done when:** the
  ordering violation is found and fixed, or the entry is closed as not reproducing.
- **winlogon 0xC000021A→0x4C init race — PREMISE REFUTED + NOT REPRODUCING** (2026-07-14,
  §9.82). The "owed publish-last ordering fix" is already in the tree at three nested levels
  (csrsrv step-ordering, CsrLoadServerDll, basesrv SharedSection-last), and the tripwire
  evidence (identical kernel VA across hits) never fit a race. 20/20 arm64 boots clean with
  the detector proven visible; zero hits in 1254 retained run dirs. Re-open ONLY on a fresh
  `[kernel32] BASE_STATIC_SERVER_DATA CORRUPT` print, starting from its printed fields.
  **Owner:** none. **Plan:** this entry. **Next:** nothing until the `CORRUPT` print appears; a
  person can decide to close it now. **Done when:** closed as not reproducing, or root-caused from
  a fresh print.
- **win32k `DialogBoxParamW` dialog-creation race — NOT REPRODUCING, tripwire armed**
  (2026-07-17, §9.12 addendum). 0 hits / 20 boots across three regimes (contended-parallel
  TCG / sequential TCG / native KVM) with the path proven exercised in all 20. The old
  mitigation had NO working detector (its `ERR!` was compiled dark behind Wine debug
  channels) — replaced by a permanent unconditional pair in msgina `gui.rs`:
  `[MSGINA] status dialog up` each boot + `[MSGINA] 9.12-TRIPWIRE … worker tid=N` on a hit.
  A hit leaves the worker wedged in win32k with the tid printed — dump its kernel stack
  (`inspect.sh dump-thread`) for the exact blocking site. Re-open only on a tripwire line.
  **Owner:** none. **Plan:** this entry. **Next:** nothing until a `9.12-TRIPWIRE` line appears; a
  person can decide to close it now. **Done when:** closed as not reproducing, or root-caused from
  a worker stack.
- **amd64 CLIENTINFO-on-Ctrl+Esc** (§9.41) — NOT reproducing since the §9.40 DesktopHeapReAlloc
  fix (4/4 start-menu opens; `test_start_menu_opens` gates it). Watch item only.
  **Owner:** none. **Plan:** this entry. **Next:** nothing until a recurrence;
  `test_start_menu_opens` gates it. **Done when:** closed as not reproducing, or root-caused from
  a fresh failure.
- **arm64 BUGCHECK 0x3 — IT IS `RESOURCE_NOT_OWNED`, NOT `INVALID_AFFINITY_SET`** (renamed
  2026-07-25, field manual §9.124). Proved by enumeration, not inference: across the ENTIRE
  pre-`d3ca121cb09` Rust kernel exactly **two** sites could raise stop code 3, both in
  `ex-rust/src/resource.rs` — `ExReleaseResourceForThreadLite` and `ExSetResourceOwnerPointer`,
  whose `RESOURCE_NOT_OWNED` (0xE3) the LLM had invented as `0x03` (§9.113). The only C raiser,
  `KeBugCheck(INVALID_AFFINITY_SET)`, passes **all-zero** parameters. Every historical hit
  carried FOUR non-zero ones, e.g. `0x3 (0xfffffa0006343870, 0xfffffa0006221c00, 0, 3)` —
  which is `(Resource, Thread, Resource->OwnerTable, 3)` exactly, down to the literal trailing
  `3`, with two plausible arm64 pool pointers and **OwnerTable == NULL**. So: a thread released
  (or reassigned ownership of) an ERESOURCE it does not own, on a resource with no owner table.
  The Rust is a faithful translation of the C here (the C's `ASSERT(Owner != NULL)` is a retail
  no-op), so this is a real ownership bug, not a translation bug. **The `[AFFPROBE]`
  instrumentation in `ke/thrdobj.rs` is aimed at the wrong subsystem and its silence is not
  evidence** — comment updated in place. Hunt from the ERESOURCE side now. NOTE the search space
  cuts both ways: from `d3ca121cb09` on, `KiSetAffinityThread` raises a real 0x3 again, so a
  FRESH hit with all-zero params is a genuine affinity bug and a different animal.
  **Owner:** none. **Plan:** this entry. **Next:** remove the `[AFFPROBE]` probe from
  `ke/thrdobj.rs`, then check whether the fix for #43 (2026-09-24) covers this ownership bug.
  **Done when:** the thread that releases the resource is identified and fixed, or the link to #43
  is proven.
- **KD continuation** (windbg handoff) — amd64 same-CPL `int 2Dh` resumed-context corruption;
  attach itself works. Low priority; also in the Check-back ledger.
  **Owner:** none. **Plan:** this entry and the roadmap's Check-back ledger. **Next:** reproduce
  the `int 2Dh` resume on amd64 with a debugger attached and compare the resumed context. **Done
  when:** a debugger can break in and continue on amd64 without corrupting the resumed context.

## Priority Order (2026-12-11)

1. **Phase 0 remainder:** the i386 retirement (§9; done: kernel in batch 527, SSE2 user mode with
   cut step 7) → Rust 1.100 → the Wine/DirectX
   translation tail (Tier 3, §7b; translated by 2026-12-19, so what is left is grading and Wine
   syncs). Upstream tracking (§7a) runs throughout; Tier 4 debt is
   burned opportunistically.
2. **Phase 1, in order:** safe by construction (Phase A vocabulary done; Phase B
   adoption started, running alongside the Phase 0 tail) → replace vendored C with Rust crates →
   re-architect the kernel along Rust seams → real hardware as a daily driver, then
   self-hosting → GPU acceleration → untrusted-data parsing (audit in parallel, early) →
   finish the Windows 11 retarget → Miri (done for `kernel-safety`; the wider plan remains) →
   retire the C from the tree (item 9, decided 2026-12-18).
3. **Unranked backlog:** §4a/§4c, §5a, §11's tail, the rest of §12.

Dropped: SQLite registry (§1), boot-trace catalog (§5c), lock-free and futex primitives (§6b, §6c),
Linux-origin refresh (§7c). Overtaken: translation-pipeline evolution (§2).
