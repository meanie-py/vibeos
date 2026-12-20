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

- **De-brand the desktop (user ask 2026-11-29, for the 12-05 weekend).** The taskbar Start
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

### Tier 2 — Systemic Rust-native fixes (above Wine-DLL translation)

- **⭐ Exported-symbol trampoline refactor** *(new; Size: M, mechanical)* — split every exported symbol into a snake_case **native `nt_foo()`** (plain Rust ABI, holds the logic) + a generated **`NtFoo` trampoline** that is the *only* place `extern "system"/"fastcall"/stdcall` lives. Done mechanically in Python across all ~1,700+ monolith exports (thousands fleet-wide). **This is the capstone of the ghost-tax "two copies of the truth" program**: internal callers hit the native fn, so there is no hand-written `extern` decl left to drift — it kills the ABI-mismatch bug class the crate-split flushes cross-crate, `scan_cc_mismatch` catches same-crate (316 baseline), and `verify_ffi` guards (161). Also the natural substrate for idiomation (§3) and for **generating** crate-split's cross-crate decls instead of hand-writing them — so do it *aware of* the crate-split. **Re-scoped 2026-07-25 — Size is L-XL, not M: the real surface is 24,823 `#[no_mangle]` exports fleet-wide** (the ~1,700 figure was ntoskrnl-only, and is accurate for it; win32k alone is 3,788). It also cannot be an edit campaign over the decls that exist — it must GENERATE them from one authority and retype call sites in the same pass. Two shortcuts were probed and closed as dead ends (decl-follows-def bakes in wrong ABIs; `verify_ffi`'s 6 ABI findings are correctly baselined local shims, not bugs) — see the warnings-burndown lane plan, 2026-07-25, before restarting.
- **msvcrt / ucrtbase from pieces** *(Size: M-L; msvcrt DONE; ucrtbase DONE 2026-10-03 -- no Microsoft source or headers left)* — the CRT floor is still ~581 `.c`. Rather than translate it from scratch, **assemble** the Rust CRT from what already exists — `cnt-rust` (libcntpr kernel CRT subset) + the 39-crate `rtl-rust` umbrella — and NT-ify the gaps. Displaces the last big userland C floor. **ucrtbase now links Rust**: its shared TUs live in `crt-shared-rust` and it links `crt-shared-cargo`, deliberately NOT msvcrt's archive — those two collide with ucrtbase.spec on 891 names of which only 35 are ours, so the obvious wiring would have silently shadowed 856 genuine Microsoft UCRT bodies under `--allow-multiple-definition`. the `verify_ucrtbase_cohab` lint gates it; see rust-port-status.md's CRT row.
- **ntoskrnl crate-split continuation** *(Size: M; moved to Phase 1 item 3, 2026-12-11: less pressing since the slow builds were fixed by other means)* — debug + land **ex** (x86 hang, branch `ex-crate-split-x86-hang`), then split **ke** and **mm/ARM3**; then **win32k** (flat 257K single crate, textbook USER/GDI seam, `freetype` a free leaf — one coordinated pass in a quiet window). Detail + recipe: the crate-split plan.

### Tier 3 — Resume translation (the through-line)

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

**Microsoft DDK storage class drivers — 3 drivers, ~90.5K LOC (added to the queue 2026-08-08).** `classpnp` (43.7K), `cdrom` (34.1K), `disk` (12.7K). Foreign-copyright but **ours**, and recorded as such in `vendor.yaml`'s `ours:` half — MS-PL grants derivative works, ReactOS has already diverged them (13 of classpnp's 24 files carry local edits), and unlike WDF next door they expose no ABI that third-party binaries bind to, so there is no compatibility contract that would make owning them a liability. They were in no count before the classification sweep found them (task #62). Pointer-heavy IRP dispatch on the boot path for every disk, so they rank with the native queue rather than below it.

**Already translated (frontier boundary):** kernel/win32k, kernel32, ntdll, user32, gdi32, advapi32, secur32, shell32's complete activatable COM surface (its procedural C++ tail remains), msafd, mlang, mscms, version, cabinet + the boot/server spine (winsrv, smss-csrss, lsasrv, samsrv, msgina, services, winlogon, userinit, explorer) + the driver fleet.

### Tier 4 — Debt burndown (gated at the door; burn opportunistically)

Every class below is already **0-NEW-gated** by `vibeos-cli check`; the *stock* is owed, none of it is urgent. Framework: [`../engineering/archive/ghost-tax-diagnosis-and-program.md`](../engineering/archive/ghost-tax-diagnosis-and-program.md).

- **`scan_silent_failures` (2086)** — bare `loop{}` spins, `unwrap`/`expect`, swallowed `Err` in kernel/driver code.
- **`scan_cc_mismatch` (316)** + **`verify_ffi` (161)** — ABI-decl drift; **largely retired for free by the Tier-2 trampoline refactor.**
- **`lint_kernel` (1473 `write_volatile`)** — **likely mostly obsolete**: the captures(none) miscompile it defends against is toolchain-fixed on LLVM ≥ 21 (rustc 1.92 / LLVM 21.1.3). Decision owed: retire-and-revert the defensive laundering vs keep as belt-and-suspenders (`tools/scan_captures.py` is the post-toolchain-bump tripwire).
- **Duplicate-symbol cleanup after the link guard (2026-10-04)** — in this order:
  (1) ~~the ~160 kernel probe sites~~ DONE (bug registry, "Kernel user-pointer probes");
  (2) ~~delete the per-module `--allow-multiple-definition` copies~~ DONE (35 removed;
  browseui's upstream LTCG-only one stays); (3) **one Rust crate graph per binary**, so the Rust
  panic runtime stops being an allowed duplicate. Scope, inventory and tiers:
  [`../engineering/one-rust-graph-plan.md`](../engineering/one-rust-graph-plan.md).
- **IRQL/spinlock RAII (130 candidates)** — 0 leaks today; adopt hand-verified as files are touched (block-scope discipline — the "trivial" labels are ~50% wrong).

---

## Phase 1 — after the remainder (decided 2026-12-11)

**Order (user, 2026-12-11).** Everything above Phase 1 finishes first: the i386 kernel
retirement (§9), then the Rust 1.100 bump, which it unblocks ([`rust-1.100-bump-plan.md`](../engineering/rust-1.100-bump-plan.md): most of its blockers are fixable now, on 1.92), and the Wine/DirectX
translation tail (Tier 3, §7b). Upstream tracking (§7a) runs alongside all of it. After
that, these eight items in this order:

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
   - **Implement `MmSecureVirtualMemory` / `MmUnsecureVirtualMemory` (size S to M).**
     Both are exported, but the first returns its argument and the second does nothing,
     as in the C. Start with one secured range in one private region; the first user is
     the attribute sections GDI shares with user mode. It changes VAD code, so it follows
     the MM pilot rules above. [Design](../engineering/mm-secure-virtual-memory-plan.md).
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
   - **Phase B, adoption: next.** On 2026-12-16, adoption was about 1%: 1,423 manual
     `ObDereferenceObject` against 6 `ObRef`, 2,970 `ExFreePool*` against 3 owned
     allocations, and 541 raw spin-lock acquires against 16 scoped uses. Frontier models
     design the idioms; then (1) a deterministic codemod in `tools/vibeos-codegen` rewrites
     the local pairs, (2) Luna/Haiku fanouts take the non-local tail, (3) a lint rejects new
     `unsafe` outside the library in migration batches, and (4) a frontier model reviews a
     5–10% sample of each fanout batch before it lands (that review is what caught the
     closure wave). Put the manual-versus-typed table on the progress dashboard.
2. **Replace the vendored C with Rust crates.** Scoping: [`vendored-c-to-rust-crates-plan.md`](../engineering/vendored-c-to-rust-crates-plan.md). The 38 trees in `vendor.yaml` hold about
   1.5M lines of `.c`/`.cpp` on disk (2026-12-11; not all of it is built). The translation %
   does not count any of it. Use mature crates where they exist: zlib → zlib-rs, libpng →
   `png`, libjpeg → `zune-jpeg`/`jpeg-decoder`, FreeType → fontations (skrifa), mbedTLS →
   rustls, libxml2/libxslt → a Rust XML stack. Translate where none exists: ACPICA, WDF,
   vkd3d, symcrypt. FEX stays vendored: it is an emulator we drive, not OS code.
3. **Re-architect the kernel along Rust seams.** Scoping: [`kernel-rust-seams-design.md`](../engineering/kernel-rust-seams-design.md). The ntoskrnl crate split (Tier 2) belongs
   here. It still helps compile times, artifact reuse and seams, but the slow builds were
   fixed by other means, so it waits for this pass. Also here: the exported-symbol trampoline
   refactor (Tier 2, scoped, not started; 24,823 exports), the core data-structure work (§6),
   and safe-Rust ownership of IRPs, MDLs and object references.
4. **Real hardware as a daily driver, then self-hosting.** Scoping: [`daily-driver-self-hosting-plan.md`](../engineering/daily-driver-self-hosting-plan.md). Install to disk on the OptiPlex
   9020, with NVMe, USB, networking and audio, and use it. Then build VibeOS on VibeOS.
   Absorbs §10 (kill the VM-only shortcuts).
5. **GPU acceleration.** Scoping: [`gpu-acceleration-design.md`](../engineering/gpu-acceleration-design.md). In VMs first: virtio-gpu with a Vulkan path (Mesa venus, then DXVK
   for Direct3D). Real GPUs are §12c.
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
7. **Finish the Windows 11 retarget.** The NT 10.0 build 22631 flip landed 2026-10-31
   (`558865d4c44`). What remains is the API surface in
   [`../engineering/modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md),
   measured against the Windows 11 reference VM ([`../engineering/winref.md`](../engineering/winref.md)).
   Owner: the research lane ([`research-win11.md`](../engineering/active-lanes/research-win11.md)).
8. **Miri: DONE for `kernel-safety` (2026-12-15).** Both aliasing models run in
   `check-tooling` on a pinned checking-only nightly (`.rust-miri`), alongside Kani and Loom
   for the same crate. Remaining: [the wider plan](../engineering/miri-plan.md), which covers
   host-built Rust (the difftest and unit-test targets).
9. **Retire the C from the tree: bindings, oracles, build tools (decided 2026-12-18).** Core
   Plan: [`retire-c-plan.md`](../engineering/retire-c-plan.md) (deletion conditions, order, pilot).
   reached 99% on 2026-12-18 (17,172 live C lines on master `4764afc837f`), so what keeps C in
   the tree is no longer translation work. Five things keep it, each with its own exit:
   - **Type bindings (bindgen).** Rust can't read C headers, so every struct, constant and
     signature shared with the rest of Windows needs a Rust definition with the exact C layout
     per arch. Today that is `ntkrnl-sys` (about 82K generated lines per arch, guarded by
     about 1,500 size and 9,500 offset assertions) plus about 1,600 per-module `types_*`
     islands, which duplicate the same types hundreds of times, drift from their generator
     (framedyn's SSE fix, 2026-12-17) and allow shadowing (the win32k `DIB_FUNCTIONS` stride
     bug, 2026-12-18; the 72 grandfathered `scan_struct_vs_clang` rows). Exit: consolidate into a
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
   - **C oracles.** difftest, modrun and `c_oracle` grade Rust against the C it replaced. Exit:
     build oracles from a pinned "C baseline" commit instead of the live tree, then delete a
     module's translated C once its own tests stand alone. Deleting translated C changes the
     cohab convention and is the user's call, stage by stage.
   - **Upstream sync.** Tag a final C baseline (the ReactOS upstream commit it matches, plus the
     Wine version per Wine-derived DLL), then sync by porting diffs: the tool clones upstream into
     a temp dir for the full change, maps changed C files to Rust modules, and the port is graded.
     ReactOS and Wine are separate streams with separate cursors. Owner: upstream-sync
     (`active-lanes/upstream-sync-plan.md`).
   - **C-era build tools.** spec2def, pefixup, `.mc`, widl, `.rc`, then the media tools.
     Inventory and order: `active-lanes/tooling-rust-plan.md`, "Next lane: C-era build tools".
     Owner: lint-rs, after its broker work. Together with the bindings, this is what lets the
     build become a cargo workspace that emits PE files (clippy, rust-analyzer and LTO across
     the OS; cargo-fuzz for the untrusted-data parsers of item 6; llvm-cov over the gates).
   - **C-variadic trampolines.** Defining a C-variadic function is stable in Rust 1.100; the bump
     waits on retiring the i386 kernel (§9). Vendored C is item 2.

Unranked backlog (kept, no slot yet): testing infrastructure (§4a, §4c), runtime invariant
checks (§5a), boot-trace catalog (§5c), Linux-origin refresh (§7c), MSVC tail (§11), and the
rest of the final bosses (§12).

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

---

## 4. Testing Infrastructure Modernization

> **Re-scoped 2026-12-12 → [`backlog-scoping.md`](../engineering/backlog-scoping.md).** §4c is done in another form (the kmtest/apitest conformance ratchet runs in every gate); the "28 QEMU kernel tests" / `test_kernel.py` harness below is stubs behind a dead hook. §4a becomes "run the 709 host `#[test]`s (51 crates) in the gate"; §4b (Kani, 24 proofs, no runner) folds into Phase 1 item 8 ([`miri-plan.md`](../engineering/miri-plan.md)). The text below is the original 2026-07 framing.

> **Inline-asm safety — design → [`../engineering/asm-safety-design.md`](../engineering/kernel-rust-idioms-design.md#inline-asm-safety-companion-design)** (2026-07-16, Size: M). ~850 asm blocks split into two regimes: **pure** (barriers/atomics/portio — already Kani/loom-tested in `slist`) and **privileged** (CR/MSR/cli-sti/context-switch — `#GP` in ring 3, untestable in userspace). Three moves: (1) an **asm-constraint linter** (the `verify_ffi` of asm — cross-check instructions vs declared `options`/clobbers; catches the CMPXCHG16B-`rbx` under-declared-clobber class that cost a multi-hour 0x50); (2) **one-wrapper-per-instruction** consolidation (~850 sites → ~40 primitives) + prefer `core::arch` intrinsics; (3) test the privileged half by **shrinking the asm to its irreducible instruction** (test the pure logic, the trampoline lever) + the existing **QEMU ring-0 harness** (`test_kernel.py`) + extending the **`verify_sacred_primitives` "survived optimization"** gate.

Current testing: QEMU smoke tests (boot to desktop) + Rust host tests (unit + Kani + Loom). This is necessary but insufficient.

### 4a. Extract-and-Test Kernel Algorithms — Size: M

Many kernel subsystems are "just algorithms + data structures" wrapped in pointer manipulation. The logic can be extracted and tested in isolation:
- MM page table management (algorithmic core extractable)
- VAD tree operations (AVL tree, pure logic)
- Pool allocator free list management
- Object manager handle table (hash table + reference counting)
- PnP device node state machine

**Approach:** Create `#[cfg(test)]` modules that can run the algorithm layer without kernel context. Use the existing Kani/Loom pattern from SList as the template. AI can generate these tests in bulk — matching current behavior (including bugs) matters more than finding bugs at this stage.

### 4b. Property-Based Testing with Kani — Size: M

Expand beyond SList. Good candidates for exhaustive verification:
- Pool allocator: allocation/free roundtrips, coalescing, alignment
- Object reference counting: no double-free, no use-after-free
- Handle table: insert/lookup/delete consistency
- Spinlock state machine: acquire/release pairing

### 4c. Structured Kernel Test Framework — Size: M

The existing 28 QEMU kernel tests use a serial dispatch loop. Expand:
- More subsystem coverage (MM, IO, PS tests)
- Automated test generation from C test suites
- Per-commit regression gate (CI-like, even if manual)

---

## 5. Semantic Plateau Mitigation

> **Re-scoped 2026-12-12 → [`backlog-scoping.md`](../engineering/backlog-scoping.md).** §5a: IRQL asserts, pool-tag checks on free and object-type checks already exist; only lock-order (ABBA) checking is missing, as a `LOCKDEP=1` tripwire. §5c is DROPPED: both boot-trace catalogs were stale since 2026-03 and put false `CRASHED BEFORE` lines into smoke triage, so they were deleted (2026-12-12).

The "semantic plateau" is approaching: compile success stops correlating with runtime correctness. The constant-fix work (154 wrong values!) is a preview — code compiled fine but used wrong values at runtime.

### 5a. Runtime Invariant Checking — Size: M

Add lightweight runtime checks that catch semantic bugs:
- IRQL assertions at function entry/exit
- Pool tag validation on free
- Object type checks on handle dereference
- Lock ordering validation (detect ABBA deadlocks)

### 5b. Differential Testing (C vs Rust) — Size: L

**Done in another form:** `rustconv difftest-contract` grades shipping Rust against the genuine
C on the host, and modrun runs a module against its own C in the guest (AGENTS.md, steps 5-6).
The shadow-C plan below is superseded.

For subsystems with both C and Rust versions available:
- Run both, compare outputs at function boundary
- Log divergences for investigation
- Use `--allow-multiple-definition` to keep C as shadow implementation

### 5c. Boot Trace Catalog Expansion — Size: S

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

### 6b. Lock-Free / Wait-Free Structures — Size: L

Replace selected spinlock-protected structures with lock-free alternatives:
- MFN (page frame number) database: lock-free per-page state transitions
- Pool allocator lookaside lists: already interlocked SList (done!)
- PFN free lists: could use lock-free queues

**Caution:** NT spinlocks are deeply tied to IRQL semantics. Cannot casually introduce blocking primitives where IRQL raise was the synchronization model. Each replacement must preserve IRQL contracts.

### 6c. Futex-Style Primitives — Size: XL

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

Current queue (65 unmerged, `merge-base..upstream/master`): 13 ORACLE, 26 HEADER, 8 MERGE,
5 TESTS, 13 OTHER. Ported so far: `091855fc4f9` (i386 NPX ownership flush). The live one
worth doing next is `396019984c9` (`CmpRemoveFromHiveFileList` ordering + a cached
`CMHIVE::HiveRootPath`), which is also the owed `CmUnloadKey` item — it touches
`cmapi.rs`, `cmhvlist.rs`, `cminit.rs` AND changes `CMHIVE` layout in `sdk/lib/cmlib/cmlib.h`,
so it is a header-layout change as well as a logic port. Then the two HIDCLASS fixes, then
`[MSAFD][AFD] AcceptEx` and the HALX86 Legacy PC Arbiter as features, and the four
Wine-10.0 syncs that land on DLLs we have translated (large, and each needs its own read).

### 7b. Wine DLL Re-implementation in Rust — Size: XXL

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

**Size: XL** — Thunk generation is a few weeks (AI-automatable, mechanical). FEX integration is a few weeks more. TCG is months but deferred. Total for MVP: probably 1-2 months.

---

## 9. x86 (i386) Deprecation — Size: L

**Direction set 2026-09-13; reconfirmed and made NEXT 2026-12-10 (user), ahead of the
`unsafe` reduction work.** The plan of record is
`docs/engineering/active-lanes/x64-primary-plan.md` (what retires: the i386 kernel, HAL and
boot path; what stays: the i386 user-mode DLLs WoW64 runs). The blocker below is met: WoW64 has run stock i386 binaries on both
hosts since 2026-07-26 (`docs/engineering/active-lanes/wow64-plan.md`). Two things now
make it urgent rather than tidy:
- **It blocks every Rust bump.** Rust 1.100 hard-errors on `-C target-feature=-sse,-sse2`
  on the builtin `i686-pc-windows-gnu` triple ("target feature `sse2` must be enabled to
  ensure that the ABI of the current target can be implemented correctly"). Our i386
  kernel-ish bodies (win32k body, freeldr, cmlib, libcntpr, pci/hidparse/swenum/processr/
  classpnp/usbd) build exactly that way, because the i386 kernel does not save XMM across
  traps. Gate evidence: `rust-1.100` branch, 2026-12-10, CARGO_CHECK_FAIL on all arches (only i386 on `-sse,-sse2`; amd64/arm64 failed on cargo 1.100's new build-dir layout, fixable now; see [`rust-1.100-bump-plan.md`](../engineering/rust-1.100-bump-plan.md)).
  The bump is what retires the varargs C trampoline (C-variadic definitions are stable
  in 1.100).
- **It is the last nightly user.** The i386 kernel cells are the only `-Z build-std` /
  `.rust-nightly` consumers; retiring them makes the toolchain stable-only.

What we give up, accepted: native boot on 32-bit-only hardware (netbooks, P4-era retro
boxes), and 32-bit kernel drivers (as on x64 Windows). Check before cutting: whether
NTVDM (built i386-only today, but it carries its own Fast486 emulator rather than V86)
runs under WoW64. i386 *user-mode* DLLs stay: WoW64 needs them, and they can drop
`-sse,-sse2` once no kernel body shares their triple.

After WoW64/WoWARM64 thunking is working:
- Stop maintaining native i386 kernel builds
- x86 apps run via WoW64 on amd64 or WoWARM64 on ARM64
- Remove i386-specific assembly, calling convention hacks, 2-level paging code
- Simplify the entire codebase (no more `#[cfg(target_arch = "x86")]` special cases)

**Blocked by:** WoW64/WoWARM64 (item 8) being functional enough to run existing x86 test suites.

**Size: L** — The removal itself is straightforward once thunking works. The risk is discovering implicit i386 dependencies scattered across win32ss, user-mode DLLs, etc.

---

## 10. Real-Hardware Device Path — kill the VM-only shortcuts — Size: L

**Part of Phase 1 item 4 (daily driver, then self-hosting) since 2026-12-11.**

Today the port leans on **paravirtual, VM-only devices** and dev shortcuts that won't
survive real hardware: virtio-input/blk/net, an arm64 **RAM disk** (the whole OS in
memory), and (until 10c landed 2026-07-05) **polling instead of interrupts** on arm64 (`HalGetInterruptVector` is now a real implementation, `hal-rust/src/arm64/halstubs.rs:560`). The unifying insight: **USB is the one bus that carries input, storage (and
more) on real machines across every arch**, and the entire USB+HID+mass-storage stack is
*already translated to Rust* — possibly never exercised. So the work is a shared beachhead
(does the Rust USB host stack enumerate a QEMU device?) that unlocks input **and** storage
together, plus a foundational arm64-interrupts effort that ends the polling class.

| # | Quest | Doc | Size | Status (2026-07-10) |
|---|-------|-----|------|-----------|
| 10a | **USB HID input** — beachhead ✅ **COMPLETE** (USB kbd/mouse enumerate + deliver keystrokes on ALL arches; both walls closed); the **unification migration is owed**: USB HID as the default smoke input transport, retire `arm64input`+`i8042prt`, xHCI gap | [`../engineering/archive/input-architecture-and-unification.md`](../engineering/archive/input-architecture-and-unification.md) | M (migration) | migration in the Check-back ledger |
| 10b | **USB mass storage / real storage** (kill the arm64 RAM disk) — sticks read and write from the desktop on QEMU xHCI and the Pi 4; **x86 BOOTS from a USB stick** under SeaBIOS (xHCI and EHCI) and UEFI (2026-10-05), and the `smoke:amd64-bios` gate lane boots that way. Owed: the arm64 boot volume off the RAM disk, and Intel xHCI port routing (`XUSB2PR`) for real 8-series boards | [`../engineering/archive/usb-mass-storage-real-storage-quest.md`](../engineering/archive/usb-mass-storage-real-storage-quest.md), [`../engineering/bios-boot.md`](../engineering/bios-boot.md) | M | **x86 boots from USB.** **Pi 4 storage reads and writes** (USB stick 2026-09-27; SD card slot 2026-10-05, `sdhc.sys`, ~10.7 MB/s polled; writable 2026-10-06: stortest's write+flush+readback passes on the boot card and the UEFI firmware reads the file back). **Pi 5 SD reads** (2026-10-06: the same `sdhc.sys` on the BCM2712's SDC0, ~11 MB/s; writes enabled but untested, its card holds the bench stager). **Pi 5 USB mass storage reads and writes** (2026-10-07, over RP1's xHCI: the Pico's served FAT image reads as F:; a 1.4 MB copy to a Ventoy stick's FAT partition reads back byte-identical from Linux on the same board, SHA-256 checked). Next: boot from the card instead of the RAM disk. **Gate parity (2026-10-09)** is the same goal on the QEMU side: arm64 is the only arch whose gate boot never touches its storage stack (firmware reads `boot.img` over NVMe, freeldr copies a 361 MB `ramdisk.img` into RAM, `ramdisk.sys` + fastfat serve it), and the only one with a second media step (`qemu/mkramdisk.sh`) that can drift from what ninja built. Content and kernel flavor already match (same `livecd.<config>.lst`; all three default to the MP pair). Rungs, each checkable on its own: (1) `boot/boot_images.cmake:198` makes arm64's `livecd` emit `livecd.iso` like x86 (generic mkisofs + UEFI El Torito; `BOOTAA64.EFI` is already defined); (2) QEMU_EFI loads uefildr from that ISO on a virtio-scsi or xHCI `usb-storage` CD; (3) the kernel reaches the desktop with the CD as system volume (cdfs builds for arm64; the USB-storage boot path is already proven on x86 by `smoke:amd64-bios`); (4) the arm64 gate lane boots the ISO and `mkramdisk.sh` leaves the gate, kept only as the Pi delivery format until the card boot lands |
| 10c | **arm64 GIC interrupts** — ✅ **LANDED 2026-07-05** (real vectoring, GIC SPI routing, hardware IRQL via GICC_PMR, arm64input → ISR+DPC; shared vectors chain since 2026-10-07, for the Pi 5's two RP1 xHCIs on one SPI) | [`../engineering/archive/arm64-interrupts-quest.md`](../engineering/archive/arm64-interrupts-quest.md) | — | done |
| 10d | **Real NIC** (replace virtio-net; interrupt-driven miniport → netstack). First target: the Pi 4's GENET (BCM2711). Next: the Pi 5's Cadence GEM (behind RP1) and the OptiPlex's Intel I217-LM (e1000e class; `e1000` covers only 8254x) | [`../engineering/archive/real-nic-networking-quest.md`](../engineering/archive/real-nic-networking-quest.md) | M–L | **Pi 4 GENET works** (2026-10-05: DHCP, ping, TCP on the LAN; polled). **Pi 5 GEM works** (2026-10-08: the HAL synthesizes `VIBEOS\RP1GEM` because the firmware's ACPI omits it; netstack's `gem.rs`, polled; 1 Gb/s link, DHCP, ping, 1 MiB TCP echo intact at 60 KiB/s, the same as GENET). Its MAC is the board's own, from the VideoCore mailbox. **GEM interrupt-driven** (2026-10-08): RP1 signals legacy INTA under this UEFI, so enabling `MSIX_CFG(6)` puts the GEM on INTID 261 beside the xHCIs; ping RTT 0.29 ms (polled GENET: 4.7 ms), 300/300; TCP echo 3.7-6.2 MB/s, 8 MiB intact (polled: 60 KiB/s). **GENET interrupt-driven** (2026-10-09): RX-done on INTRL2_0, masked in the ISR and unmasked after the worker's pass (as Linux does around NAPI); ping RTT 0.56 ms, 300/300 (polled: 4.7-9.9 ms); 1 MiB TCP echo intact at 1.6 MB/s (polled: 60 KiB/s). An 8 MiB echo stalls on both, polled and interrupt (bug registry). **QEMU NICs interrupt-driven everywhere** (2026-10-09): virtio-net's INTx on arm64 too (GIC INTID from the board's GPEX routing; was x86-only), and e1000 (QEMU's default x86 NIC, so every x86 smoke) on its INTx. Next: I217 |
| 10e | **Verified network boot in freeldr** — freeldr fetches the kernel/ramdisk itself over HTTP through UEFI's HTTP/TCP protocols, and **refuses to boot any payload whose SHA-256 does not match** a signed/pinned manifest (treat it as prod: a netboot that trusts whatever answers on the LAN is a remote-code-execution path). Motivation: on the Pi 4 the 140 MB ramdisk costs ~17 min per kernel iteration, and the network is not the limit (iPXE pulls it in 19 s): it is writing it to and reading it from the SD card through the firmware (`docs/engineering/pi4-bench.md`). Fetching into RAM skips the card entirely. Interim: iPXE `sanboot` of the boot image | — | M | proposed 2026-09-26 |
| 10f | **Maybe: bring legacy BIOS boot back (loader only)** for i386 and amd64. The BIOS prune (`85102c111a3`..`5ca4d482d32`, 2026-05-29) assumed BIOS no longer mattered. That holds for amd64 PCs from about 2012 on, but almost every real 32-bit PC is BIOS-only, so without it i386 boots on no physical hardware; SeaBIOS is also the default in plain QEMU and Proxmox, and on coreboot/Libreboot machines such as the owner's OptiPlex 9020 (a candidate x64 bench: COM1, NVMe boot through SeaBIOS). **Scope: the loader, not the emulator.** The PC-AT machine layer survives in `freeldr-rust` (`machpc`, `pcmem`, `pcdisk`, `pcvesa`, `pchw`, `pxe`); restore the real-mode entry (`arch/realmode/*`) and `pcat.cmake` from git, wire `freeldr.sys` into the cargo-driven loader link (`ab763550984`), and repair four months of drift in the BIOS-only paths. The loader hands the kernel a VESA framebuffer like UEFI's GOP one, so fast486, HAL x86bios and videoprt INT10 stay retired. **Add a SeaBIOS smoke cell for i386 and amd64**, or it rots again. Quick experiment first: OpenCore's OpenDuet (UEFI loaded from disk by a legacy BIOS) runs today's `uefildr.efi` with no OS change. | — | M | **amd64 half LANDED 2026-10-05** (`75286adca6a`: freeldr.sys back, all-Rust, gated as `smoke:amd64-bios`; `31eb1adf63d` really-SeaBIOS). The i386 half is not pursued and is moot once the native i386 kernel is removed. |
| 10g | **RDP server for headless boards** (Pi 4, Pi 5, Graviton): serve the desktop to `mstsc` with **IronRDP** as the protocol engine. Tier 0 is a memory-backed display for boards with no GOP; tier 1 a service that shadows the console (capture, bitmap encode, `SendInput`, a SAS path for Ctrl+Alt+Del). First step: Rust `std` (tokio) in guest user mode, which `ironrdp-server` needs; the sans-IO crates plus schannel are the fallback. Multi-session Terminal Services is a separate, later tier | [`../engineering/rdp-server-design.md`](../engineering/rdp-server-design.md) | L | proposed 2026-10-08 |
| 10h | **sysfb as a PnP display driver**: bind the PCI display controller (BasicDisplay's lowest-rank class match), claim it only if the firmware framebuffer lies in its BARs, allocate `\Device\VideoN`, STOP/REMOVE hand-off so a vendor GPU driver can take over, refuse S3/S4 while active; a root-enumerated instance keeps ramfb/DT/headless working. Small fixes first: colour bits from the pixel masks, honour `FrameBufferOffset`. | [`../engineering/sysfb-pnp-design.md`](../engineering/sysfb-pnp-design.md) | M | proposed |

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
  upstream ships them: `.github/workflows/build.yml` (its `build-msvc` jobs),
  `CMakePresets.json` (`base-msvc`/`clang-cl` presets) and `configure.cmd`. We run none of
  them; editing them buys only merge conflicts.
- **`_MSC_VER` in ~589 non-vendored sources**: retire opportunistically in files we own or
  have translated. Many are portability guards that also select the clang path, so read
  each one; do not delete by regex.

---

## 12. Final bosses: Windows 10 drivers, real GPUs, latest Chrome — Size: XXL

> **Status 2026-12-12 ([`backlog-scoping.md`](../engineering/backlog-scoping.md)):** the "proposed" column below is stale. 12a's census tool exists (`tools/win10_surface.py`); 12b has NVMe, NDIS 6 and Wi-Fi working; 12d's Chrome rungs 1–3 pass and rung 4 (the sandbox) is an active quest. amd64 boots on the bench to `shell ready` (2026-10-10), so "Blocked by" below is stale. 12c (real GPU) is the true backlog: see [`gpu-acceleration-design.md`](../engineering/gpu-acceleration-design.md).

The point where vibeos runs **today's Windows binaries unchanged** on real hardware.
Full plan, oracles and safety rules:
[`../engineering/modern-windows-compat-roadmap.md`](../engineering/modern-windows-compat-roadmap.md)
(owner discussion, 2026-10-05). Test bench: the homelab OptiPlex 9020 (NVMe, Libreboot; `optiplex-bench.md`).

| # | Boss | First rung | Size | Status (2026-10-05) |
|---|------|-----------|------|--------|
| 12a | **Windows 10 kernel export surface**, shared by everything below | An import-gap census tool: missing exports across real Windows 10 drivers and apps, ranked | L | proposed |
| 12b | **Modern hardware drivers**: KMDF (built, 1.17) on real drivers, NVMe (`nvme.sys` works on all three arches on MSI-X interrupts, 63 commands deep with direct DMA, 2026-10-07), NDIS 6 (miniport core in ndis.sys 2026-10-14: Intel's stock Win7 e1g6 driver carries netstack's DHCP/DNS in QEMU; and Realtek's stock Win10 RTL8153 driver, NDIS 6.40 on KMDF, runs the OptiPlex's traffic over USB), Vista audio stack, Wi-Fi (the OptiPlex's RTL8821CU stick has only a WDI driver on Windows 10/11: ndis.sys's own WDI upper edge runs Realtek's stock driver: scan, association, a WPA2-Personal supplicant of our own, and netstack's DHCP/DNS over a WPA2 network, 2026-10-15), HID-over-I²C | NVMe StorPort miniport on the 7010 | XL | proposed |
| 12c | **Real GPU**: XP x64 driver (XDDM), then WDDM 1.1, then WDDM 2.x (dxgkrnl + a CDD-style adapter so win32k keeps its interface) | Radeon HD 5450 on AMD's XP x64 driver | XXL | proposed |
| 12d | **Latest Google Chrome**: Windows 10 user-mode surface (mostly Wine), then the sandbox's four kernel primitives (syscall filter, integrity levels, job limits, namespace isolation) plus Windows-exact ntdll stubs | `chrome --headless --no-sandbox --dump-dom` as a smoke ladder rung | XL | proposed |

**Blocked by:** §10. (amd64 on real hardware is done: the OptiPlex 9020 boots to the desktop on
firmware graphics, sysfbprobe PASS at 1920x1080 on 2026-12-13.) Chrome rungs 1–3 are not blocked by any of the kernel work.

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

### Owed work (moved from closed docs)
- [ ] **SMP leftovers** *(archive/smp-bringup-quest, closed 2026-12-05)*: arm64
  install-smoke needs a two-disk virtio/NVMe layout; arm64 AP-local vtimer arming (the M5c
  tail); `KiSwapProcess` does a full-TLB flush (ASIDs would localize it). None is a bug.
- [ ] **Input unification migration** *(input-architecture, roadmap §10a)*: USB HID as the
  default smoke input transport ×3 arches; retire `arm64input` + `i8042prt` (or demote to
  explicit fallback). The usbxhci gap is closed: USB HID is the Pi 4's keyboard and mouse
  (2026-09-26, `docs/engineering/usbxhci-design.md`), and arm64input now yields
  `KeyboardClass0`/`PointerClass0` to kbdclass/mouclass wherever it finds no virtio-input.
- [ ] **Warm-build driver-relink infra bug** *(input lane)*: warm `vibeos-cli build` doesn't
  relink driver `.sys` after an `ntkrnl-sys` edit — false-fresh family; cost 3 debug rounds.
- [ ] **KD continuation** *(windbg handoff)*: amd64 same-CPL `int 2Dh` machine-frame
  reconstruction corrupts the resumed context. Low priority; repro recipe in the archived doc.
- [ ] **Ghost-tax Tier-2 residue** *(ghost-tax §3T2)*: panic→serial on arm64 (PL011 silent
  today); cold-cadence policy (needs user decision); verify_abi internal-symbol coverage
  (the #1 ABI blind spot, R6/R7 class); boot-duration trending; STALE_MEDIA auto-heal
  (`smoke --rebuild-if-stale`); net-stage cost fix (`--skip-clean-build` in folded net suite).
- [ ] **Ghost-tax Tier-3 workstreams** *(ghost-tax §3T3)*: toolchain-UB kill program
  (split-debuginfo bootable kernel, arm64 trap-unreachable, xchg-width scanner); XLAT lint
  pack (`lint_xlat.py` from the field-manual §4 greps).
- [ ] **Deferred lint stock** *(ghost-tax landing)*: 136 SILENT_LOOP driver panic-prints;
  lint_kernel 1473 write_volatile stock; 6 RtlFill/MoveMemory macro-decls;
  verify_signatures `#[cfg]` FP; ~150 benign dead-decl deletions.
- [ ] **Tooling-consolidation residue** *(tooling plan T0/T1/T2/LT)*: `.responses/` GC policy
  (paid-artifact-safe); gdb-helpers `list-threads.py` archive-and-rewire; verify_constants +
  scan_inline_flag_literals merge; 4 cache-reassemblers → one `rustconv reassemble`;
  one-arch-source-of-truth (archcfg feeds scanners + run.sh); committed_drift `.res` check
  must run inside the canon mount (currently SKIPs); long-term: unify the FFI cluster on
  verify_signatures.
- [ ] **Driver-local enum const verification** *(input lane, task #14)*: extend
  verify_constants to driver-local enums (enum-drift class).
- [ ] **cdfs FSCTL / classpnp bind-all nests** *(input lane, task #9)*: 185
  unreachable-pattern warnings, orthogonal cleanup.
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
- [ ] **msctfime has no runtime check** *(cpp-cluster, 2026-12-04)*: no oracle or modrun
  probe reaches CicBridge or CFnDocFeed, the two classes whose vptr fix is grafted. msctf's
  CLangBarMgr is covered (modrun suite `msctf`, Rust = C on all three arches). msctfime
  needs a `msctfime_c` oracle and a probe through its exports (CtfImeCreateThreadMgr /
  ImeInquire), or a CUAS IME session in the guest.
- [ ] **Reproducible builds — final gate wiring** *(deterministic-builds-plan)*: rungs 1–5 are
  essentially DONE (canonical path, PE-timestamp, SOURCE_DATE_EPOCH, build-id, gauge all ✅);
  only loose ends remain — rungs 2a/2b are *gate-pending* (implemented, not yet enforced), an
  optional cross-worktree `diff-dirs`/`diffoscope` proof, and the C `trim-paths` add. Hardlink-
  dedup is BANNED (fleet-isolation law). Gauge: `vibeos-cli repro`.
- [ ] **Payload-harness follow-ons** *(payload-harness-design)*: Workstream A (delete the
  winlogon spawn hack → fixed `ProcessStartupItems`); Workstream B (vibeagent guest-exec
  channel — highest-value); PuTTY payload (pure-YAML generalization exam).
- [ ] **Payload build options stick, and `check` buries why** *(cpp-cluster, 2026-12-04)*:
  `--apitests`/`--rostests` (and `--winetests` values) persist in a build dir's CMake cache
  after a payload build. The next plain `check` then fails `generated_manifests_fresh`, but
  it reports all 170 scanners as "SCANNER_ERROR: did not complete" and leaves the one FATAL
  that names the cause in full.log. The reset is a hand-typed recipe (`cmake
  -DENABLE_ROSTESTS=OFF -DENABLE_ROSTESTS_APITESTS=OFF .` at the canon mount, then rebuild)
  with no CLI behind it. Owed: a `build` flag that turns the payload options back off, and
  `check` surfacing a scanner FATAL as the verdict line.
- [ ] **arm64 harness waits sweep**: boot_timeout right-sized (540→180); net-suite/snapshot/
  per-milestone waits likely still oversized.
- [ ] **cswitchdep follow-ons** *(cswitchdep lane closed 2026-07-11, `cswitchdep-design.md`)*:
  (a) per-check subset arming `CSWITCH=irql,parity` — deliberately not built (would add a
  runtime-mask branch to every hot-path tap for a single-digit-% overhead the cost model
  already accepts); cheap to add if a measured soak overhead ever justifies it. (b) The
  overnight cswitch/lockdep farm soak — run `vibeos-cli farm ... ` when the host is quiet and
  read the new `farm-report` "tripwire hits" section (clusters green-boot violations).
- [x] **Stable-everything toolchain program** — **DONE 2026-07-12** (lane `stable-toolchain`;
  writeup `../engineering/stable-toolchain-plan.md`). All 4 nightly deps killed:
  (1) `link_llvm_intrinsics` → `code_addr!()`. (2) `-Z build-std` + the custom JSON targets →
  amd64/arm64 now build the **builtin triples on pinned stable**; 80 target JSONs deleted;
  `abi-return-struct-as-int` audit discharged (proven inert off 32-bit x86); ntoskrnl `.text`
  measured **+0.4% amd64 / −2.9% arm64** (the feared ~2.4× never materialised). (3) `c_variadic`
  → C `va_start` shims + a `varargs-rust` wrapper; zero of the 184 call sites changed.
  (4) `linkage` → the `hal-cargo` use was vestigial, just deleted. Toolchain now pinned
  (`rust-toolchain.toml` + `.rust-nightly`). **i386 kernel is the sole remaining nightly cell**,
  hard-blocked upstream on `rustc-abi=x86-softfloat` — it RETIRES with the wow64 lane, not fixed.
- [ ] **30 pre-existing infinite self-jump functions** *(found by the new
  `tools/scan_self_recursive.py`; baselined in `tools/lint-baseline/scan_self_recursive.txt`,
  gate fails on NEW ones)*: functions whose first instruction jumps to their own entry — the CPU
  spins forever with **no bugcheck and no serial output**. 23× a C `exp2()` that LLVM folded into
  a call to itself (same idiom-recursion trap as field manual §9.65, in C — needs
  `-fno-builtin-exp2` on those TUs); classpnp's local `KeRaiseIrql`/`KeLowerIrql` stubs (hang if
  ever called); `ftfd.dll`'s `rust_begin_unwind` written as `loop {}` (a panic that hangs
  silently — should adopt `panic-common`); `cdrom.sys: abort`. Tracked and owed, not accepted.
- [ ] **Rust warnings tail, from the retired `warnings-burndown` lane** (added 2026-11-29):
  clashing_extern: the ntoskrnl-side crates were cleared to 0 on 2026-11-29 (`1e0ecf68de5`, `e7ff0d78974`, `50ed118f1e7`, plus classpnp/disk/mountmgr/freeldr earlier); only win32k remains (209 at 2026-11-29, not re-measured) -- mostly harmless spellings,
  unused_assignments/unreachable_code (C-faithful so far), NOISE ~2100. Re-measure with
  `tools/codegen warning-census build-* --recheck-store-hits` before starting (native since
  2026-12-08); its ranker is native too (`tools/codegen rank-unused-assignments`). *(archive/warnings-burndown-plan.md, HANDOFF)*
- [ ] **Build scripts and proc-macros inside the artifact-store sandbox** *(LOW priority;
  user, 2026-12-04: "adjust the build sandboxing later in a broader caching pass")*: the four
  registry crates the store still cannot cache (libm 0.2.16 and smoltcp 0.13.1 have `build.rs`;
  libz-rs-sys pulls `libc`'s `build.rs`; virtio-drivers needs the `thiserror`/`enumn`
  proc-macros) are blocked on EXECUTING compile-time code in the sandbox, not on registry
  fetching. That is a trust-model change (a script can read whatever the sandbox exposes and
  emit cfgs that choose sources), so design it with the broader caching pass, not alone.
  Payoff today is small: four small crates. *(research lane; `immutable-build-artifacts`
  "Still owed", 686507a6c5a)*
- [ ] **KeGetPcr x18 cohab dedup** *(cswitchdep arm64 first-light, task #2)*: the x18
  `ddk::KeGetPcr` copies are unsafe in switch context — dedup to the single TPIDR-backed path.

#### From the 2026-12-10 docs audit

Each bullet: idea, source, evidence it is still owed (checked against origin/master `f60e33f41c4` on 2026-12-10 unless noted).

- [ ] **Make cswitchdep per-CPU**: `cpu: CpuState` becomes `cpus: [CpuState; MAX_CPU]` indexed by `Prcb->Number` (~15 tap sites, ~1-2 h); one global `VIBEOS_CSWITCHDEP.cpu` shared by both CPUs gives SWAP_IRQL / held-count false positives at `-smp 2`. *Source:* `archive/smp-bringup-quest.md:678` ("OWED in-lane"). *Evidence:* `ntoskrnl-rust/src/ke/cswitchdep.rs:385,388,409` still use `VIBEOS_CSWITCHDEP.cpu`; no `cpus` array; the cswitchdep follow-ons ledger bullet omits it.
- [ ] **Render-completeness smoke markers**: emit and assert `[EXPLORER] start button painted` / `clock painted` / `[NOTEPAD] painted` so a half-painted shell cannot go green (the smoke screenshot is taken before the taskbar renders). *Source:* `archive/ui-render-completeness-investigation.md:263`. *Evidence:* `git grep 'start button painted\|clock painted'` over tests/tools/sdk/base = 0 hits.
- [ ] **Lock `unreachable_patterns` at deny** (swallowed-`match`-arm class; drove the LCMapString bug; residual 3 benign per `archive/warnings-burndown-plan.md:1667`). *Source:* `archive/ui-render-completeness-investigation.md:259`, `archive/performance-investigation.md:219`. *Evidence:* no `unreachable_patterns` in any `*.toml`; not confirmed whether individual crates set it via `#![deny]` (no build run). Add to the `rust_ub_deny` ratchet or a sibling.
- [ ] **Tag/enum constant finders as a 0-baseline gate**: `--enums` finder, TAG_ byte-order check, untagged-literal call-arg pass (207 real constant bugs found by this family; "both tools now report 0"). *Source:* `archive/sync-instrumentation-design.md:311-320`. *Evidence:* low-med confidence: vibeos-lint has `inline_flag_literals`, `info_class_literals`, `const_vs_*` but no tag/enum-finder rule (not verified exhaustively).
- [ ] **Shadow-struct redeclaration lint** (fantasy-offset copies of bindgen types, e.g. `_KUSER_SHARED_DATA` in 5 files, found only by a TCG hardware watchpoint). *Source:* `archive/smp-bringup-quest.md:524`. *Evidence:* no rule by that name in `tools/vibeos-lint/src/rules/`; `struct_vs_clang`, `export_shadows`, `shadowed_c_define` may partly cover it (coverage not checked).
- [ ] **arm64 `MI_MAKE_ACCESSED_PAGE` sibling guard and the unanswered "why only the MP kernel"**: the transition-PTE resolve path (`pagfault.rs:1122`) ORs the same protection table and is "owed a guard"; the `[NOACCESSPTE]` guard (`ntkrnl-sys/src/mm.rs:936`) covers the primary path only, and the MP-only trigger is not in the registry. *Source:* `archive/smp-bringup-quest.md:2426-2440`.
- [ ] **Probe fix for a kernel return with a user-VA Pc, and the arm64 frame-based target-mode test** (deferred because editing .rs aborted a running soak; re-soak is the only way to tell cause from corruption). *Source:* `archive/smp-bringup-quest.md:2324,2359`. *Evidence:* low-med; `[KSTKW]` exists, the `PreviousMode`-vs-frame follow-up is in no live doc.
- [ ] **ata-stack-port leftovers**: busintrf/pmeintf/pdo half of upstream `81f04b39ba4` and the upstream arbiter rewrite `023d8af5566` (old `ArbInitializeArbiterInstance` name still exported); real-hardware PCIe/PME. *Source:* `active-lanes/upstream-sync-merge-decisions.md:893-894` (buried in a 69 KB doc). *Evidence:* branch `ata-stack-port` last commit 2026-10-10; atapi-rust/pciidex-rust landed.
- [ ] **Notepad (and other GUI apps) still arm64-only in winlogon** because of the amd64/i386 `pDeskInfo` desktop-heap AV. *Source:* `archive/ui-render-completeness-investigation.md:246`. *Evidence:* `winlogon-rust/src/winlogon.rs:495` still `#[cfg(target_arch = "aarch64")]` ("only the arm64 notepad gate"); x86 appstorm runs 52 apps including notepad, so probably stale: confirm with one x86 smoke screenshot, then delete the cfg.
- [ ] **Tray top-edge 3 px never painted (ghost doubled version string)**: WM_NCPAINT reaches explorer's static proc `0x00402E70` but never CTrayWindow's ATL map. *Source:* `archive/ui-render-completeness-investigation.md:274-310`. *Evidence:* low; may be moot after the 2026-12-04/09 de-brand and `DisplayBootBitmap` work. Re-screenshot first; if present, fold into the "Desktop and applet cosmetics" registry entry.
- [ ] **Boot media strip follow-ups**: bootcd/regtest `.lst` and `reactos.cab` are not DWARF-stripped (installer path, now relevant to install-smoke); arm64 ramdisk staging could take the same pass. *Source:* `archive/performance-investigation.md:252`. *Evidence:* low; not re-checked on master.
- [ ] **`--allow-multiple-definition` still in explorer/advapi32/kernel32 CMakeLists**: step 3 is owned by `one-rust-graph-plan.md`; confirm it is tracked there (branch `kill-allow-multiple-def`, 2026-07-10, parked). *Source:* `archive/allow-multiple-definition-ratchet.md` header.
- [ ] **Frozen "proposed" items that are not done**: network boot (10e), IronRDP server (10g; `rdp-server-design.md` exists, no code), Win10 import-gap census (12a, appears only in `modern-windows-compat-roadmap.md`); and the 2026-03 ideas SQLite registry (§1), Kani expansion (§4b), lock-free MFN/PFN (§6b), futex primitives (§6c), none started (`git grep -il sqlitereg` = 0). Schedule or drop the latter four. *Source:* this roadmap.
- [ ] **shell32 C++ tail is STALLED, not dead**: header "ACTIVE (2026-07-18)", last commit 2026-08-04, no live branch; `rust-port-status.md` points at it; banked translations in `~/vibeos-rust-staging/shell32-cpp-tail/`. *Source:* `active-lanes/shell32-cpp-tail-plan.md`.
- [ ] **rustconv-speedrun items its plan still lists as owed** (archived 2026-12-10): quality measurement (errors/function after the deterministic pipeline, escalate vs always-on, remaining 11 TUs), arm64 `KxFreezeExecution` empty stub, `KeSetTimeIncrement` amd64-only SharedUserData zeroing, `seh-truncation-suspects.json`. *Source:* `archive/rustconv-speedrun-plan.md` (search "Owed"). Review before treating the lane as closed.
- [ ] **Unresolved CONFIRMED findings in the archived upstream-sync sweeps**: the 14 sweep/verified-findings/flipped-tu-review/win32k-sweep/diff-shape docs were archived 2026-12-10 on the stated basis that merge-decisions and the phase4 queue harvested them; that harvest was not re-verified per finding. *Source:* `archive/upstream-sync-*.md`.
- *(merged from `lost-ideas-eng.md`, engineering-docs audit; evidence as stated by that audit, not re-verified here)*
- [ ] `vibeos-cli check-host` preflight that probes the host-dependency table and names what to install — source docs/engineering/host-setup.md:78 (was host-dependencies.md "This should be a command") — `git grep check-host` finds only the doc; no code, roadmap or lane
- [ ] qemu-launch remaining work: move `gdbengine.py` detached `debug start` media staging out of the launch lock; record/replay trace transformation still runs under the lock; prompt fatal-serial detection (120 s silent wait after BUGCHECK 0x1E before KNOWN_FLAKE) — source docs/engineering/qemu-execution-layer.md:113 ("Remaining work", was qemu-launch-concurrency.md:102) — not in docs/product or active-lanes (qemu-perf-plan covers WHPX only)
- [ ] RDP NLA/CredSSP "owed, not skipped" — source docs/engineering/rdp-server-design.md:82 — roadmap row 10g exists but no NLA tracking
- [ ] Latent `KDDEBUG` compile break in kdcom-serial-rust / kdgdb-rust; sweep for C constants mistranslated as `extern static` (maybe a lint rule) — source docs/engineering/stable-toolchain-plan.md:112-131 — no KDDEBUG hit in roadmap/lanes
- [ ] Shared-build binary scanning was deferred — source docs/engineering/disk-optimization.md:242 — no tracking found
- [ ] dns-resolver-plan: guest lookup through netstack via slirp `dnsq` + smoke x3 after cutover — source docs/engineering/active-lanes/dns-resolver-plan.md (was dns-resolver-plan.md:149) — cutover documented 2026-12-04, verification not confirmed
- [ ] usbxhci limits: no hub topology / SuperSpeed root hub / isochronous / suspend-resume; no physical Pi validation — source docs/engineering/usbxhci-design.md "Review findings and limits" (was usbxhci-review.md) — roadmap only says "usbxhci gap closed" for HID
- [ ] Pi 4 step-5 sysfb-pnp and Pi 4 hardware validation owed until bench gear returns; OptiPlex step 5 done 2026-12-13 (sysfbprobe PASS at 1920x1080 on the 9020, daily-driver plan D0) — source docs/engineering/sysfb-pnp-design.md:4, pi4-bench.md
- [ ] fleet-verification "still owed before enforcement": mixed-fleet shadow observations, disk byte budgets/retention (merge train retired 2026-11-08 so admission items likely moot; disk-retention items survive) — source docs/engineering/build-system.md#fleet-verification-migration:159,237

## Known bugs & flakes (live registry)

> **Closed entries (FIXED / RESOLVED / DONE / RETRACTED) live in [`known-bugs-closed.md`](known-bugs-closed.md)** (moved verbatim 2026-12-10). This section holds open, owed, partly-fixed and unproven entries only; when one closes, move it there.

- **Measuring text in a bitmap font hangs the thread (fix on `font-charmap-lock`, not yet landed;
  filed 2026-12-20, owner: upstream-sync).** Symptom: a thread that called GetCharWidth or
  GetCharABCWidths never returns from its next call on the same font; the census shows one
  GateWait on a push lock, "no signal ever". Cause: `NtGdiGetCharWidthW` and
  `NtGdiGetCharABCWidthsW` returned with the font still locked when no charmap of the face had an
  encoding, and FreeType gives a non-Mac .fon face none. Upstream now picks the charmap when it
  loads the font, so its width calls have no such return. Probably exposed by
  6bfc6fcd0bf (2026-12-05), which ships "MS Sans Serif" as a .fon. Found by `fontgrade` (amd64
  `20261220-084113-UFAmZ9`, gdi32_winetest `font`).
- **What Wine's `registry` and `time` suites report on amd64 (OPEN, filed 2026-12-20, owner:
  upstream-sync).** First run of both here, so there is no earlier baseline: payload `timezone`,
  `20261220-101009-zo2qJ0`. advapi32 `registry`: 1021 failures, of which 420 were the dynamic time
  zone test (fixed since). Most of the rest is three gaps: queries on HKEY_PERFORMANCE_DATA, _TEXT
  and _NLSTEXT (registry.c:4259-4562, ERROR_INVALID_PARAMETER), RegNotifyChangeKeyValue,
  which returns ERROR_INVALID_FUNCTION
  because the kernel's NtNotifyChangeMultipleKeys is a stub (4100-4229), and the 32/64-bit views of `Software\Classes` and `Wow6432Node` (2861-3413).
  kernel32 `time`: 210 failures, 207 of them GetCalendarInfoW (time.c:760), two the default zone
  (fixed since), and one a precise-time step over 1 ms.
- **Prerequisites for arm64 kernel preemption (OPEN, latent, filed 2026-12-18 by smp-bringup).**
  arm64 never switches threads inside kernel code (`KiIrqEntry` returns with no switch point), so
  per-CPU reads that take two loads (`mrs tpidr_el1`, then the field) are safe today and become
  races the day it does. The worst are the HAL's IRQL (`halp_irql_slot`, so `KfRaiseIrql` could set
  another CPU's IRQL) and the software-interrupt paths that keep `halp_cpu_state()` across a lower.
  The full list is the `PCR_FETCH_ARM64` rows in `tools/lint-baseline/scan_prcb_unpinned.txt`;
  clear it first. `pinned_prcb()` already checks its callers on arm64.
- **amd64 win32k BUGCHECK 0x1E in ftGdiGetTextCharsetInfo under 32-bit wordpad (OPEN, found
  2026-12-18 by fex, 1 of 12 appstorm32 boots at `--smp 2`; unowned).** Run 6 of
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
- **q35: a device install never finishes on the installed system (OPEN, found 2026-12-19 by
  crashpad-nopool, 1 run).** With boot 2 fixed, `install-smoke --arch amd64-bios --target sata`
  now reaches stage 3, where sysfbprobe's `CMP_WaitNoPendingInstallEvents` times out after 300 s
  (`[SYSFBPROBE] FAIL device installs still pending`). umpnpmgr's first install of the q35's
  e1000e (`PCI\VEN_8086&DEV_10D3`, no driver) fails with newdev error 259; its second attempt
  starts a rundll32 that never returns, and `UserRequest` waiters climb 9 -> 26 -> 48 with a
  `WrFreePage` wait appearing. i440fx has no such device and passes. The 9020's I217-LM
  (8086:153A) is another driverless-at-setup NIC, so watch for it on the board. Run:
  `/tmp/vibeos-cli/20261219-093936-LYVFxO-install-smoke-amd64-bios`. Until fixed, run the sata
  variant with `VIBEOS_INSTALL_PERSIST=0` (stages 1-2 green:
  `20261219-100621-TZZ6NK`).
- **q35: the installed disk's second boot stalls starting the AHCI disk (FIXED 2026-12-19 on
  crashpad-nopool, verified by `20261219-100621-TZZ6NK`; found 2026-12-14, 3 of 3 runs).** `install-smoke --arch amd64-bios
  --target sata`: boot 2 after GUI setup parked in the AHCI disk's START. GUI setup followed
  hdc.inf, which binds IDE/SATA controllers to pciide (upstream's new ATA stack), while our
  default boot storage is uniata: on boot 2 pciide owned the PCI function and uniata
  legacy-probed the same registers (field manual, "The installed system's second boot hangs
  starting an AHCI disk"). Legacy IDE on i440fx survived the same double ownership. Fix: hdc.inf
  installs uniata unless `VIBEOS_ATA_STACK`; install-smoke's `_check_one_storage_owner` guards it.
  Runs: `/tmp/vibeos-cli/20261214-014857-Hw4xZy-…`, `20261213-235212-Wry5UW-…`,
  `20261218-195112-SLi4h2-…`.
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
- **schannel has no live TLS handshake test (OPEN, filed 2026-12-17 by rustconv-speedrun).**
  Smoke and `schannel-tls-difftest` never set up a TLS session, so `mbedtls_ssl_set_bio` /
  `mbedtls_ssl_conf_rng` / `mbedtls_ssl_handshake` have no runtime coverage. Batch 420 showed
  the cost: the prelude declared those callbacks as `Option<Option<fn>>` (two words where the
  C passes one pointer). Every argument after the first callback would have been mis-passed on
  the first TLS session; only `rust_ub_deny`'s improper_ctypes caught it (fixed in
  e0a5098f559). Owed: a modrun suite (or a host difftest over a loopback BIO) that completes a
  client/server handshake and one encrypted round trip through InitializeSecurityContext /
  AcceptSecurityContext, C oracle against Rust.
- **framedyn's committed bindgen island has drifted from its generator (OPEN, filed 2026-12-17
  by rustconv-speedrun).** A fresh `tools/rustconv/gen_driver_types.sh framedyn` adds
  `CHString` / `Provider` / `CHStringData` / `CHeap_Exception` layouts and drops other items
  relative to the committed `types_{i386,amd64,arm64}.rs`. 89d5239abd2 therefore removed only
  the SSE/MMX intrinsic prototypes by hand instead of taking the regen. Owed: reconcile as a
  reviewed change. Diff a regen into `OUT_CRATE_DIR`, and check the C++ class layouts against
  the crate's own CHString/Provider before replacing the island.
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
- **Two Rust structs disagree with the C layout, and master's `check` can't see them (OPEN,
  found 2026-12-14 by conformance; version → conformance, shell32 → CRT, the blind check →
  lint-rs).** version-rust's TEB (`src/lib.rs:518`) is 200 bytes against C's 4096 on i386 (a
  partial stub: any field read past byte 200, or a sizeof, is wrong); shell32-rust
  IApplicationDestinationsImpl / IApplicationDocumentListsImpl (`src/wine/shellpath.rs:3013`,
  `:3020`) are 16 vs 12 bytes on amd64/arm64. On master, scan_struct_vs_clang marks both C TUs
  "unevaluable: its C TU has errors of its own under the command"
  (`/tmp/vibeos-cli/20261213-223108-8gff9n-check-all`), so they go unjudged; in the winedlls11
  tree the same TUs compile and the rule fires
  (`/tmp/vibeos-cli/20261214-001640-LLKGxp-check-all`). The blind spot is the real bug: find
  why those TUs fail under master's command, and make "unevaluable" count against a ratchet
  rather than pass silently.
- **pyright sometimes can't resolve rustconv's sibling imports under load (OPEN, unproven
  cause, seen twice 2026-12-13/14 by conformance).** `cpp_cohort`'s `from host_provenance
  import` / `from macro_contract import` give 5 errors in check-tooling
  (`/tmp/vibeos-cli/20261213-231558-4WLgbq-check-tooling-all`,
  `/tmp/vibeos-cli/20261214-004931-bRGXZi-check-tooling-all`); the same command re-run alone
  gives 0. A gate that hits it: re-run, don't bounce, and add the run dir here.
- **amd64 appstorm32: the launcher wedges in CreateProcess, its 32-bit FS base pointing past
  its TEB (ROOT-CAUSED by fex, fix `e9d08277659` on `wow64-syswow64-exes`, not yet on master
  2026-12-18; found the same day by smp-bringup; fex owns).** 7 of 24 boots
  of amd64 `--smp 2` appstorm32 hit `PAYLOAD_FAIL` after the suite's 2h timeout: 2 of 12 on
  `67d73577b78` (`~/vibeos-flake-farm/fails/20261218-022528-amd64-PAYLOAD_FAIL`,
  `20261218-034223-…`) and 5 of 12 on `3b3cd1a7a6c` (`20261218-065836-…`, `072311-…`,
  `092242-…`, `092421-…`, `112530-…`). All seven preserve serial + hang-cpustate. The difference
  between the two rates is not significant (Fisher p ≈ 0.37), and the signature is identical.
  - **Shape, identical in all seven:** an app finishes (msconfig crashing with 0xc0000005, or
    mmc_new, mplay32, cpl-desk, drwtsn32 exiting normally, so this is not crash-exit handling).
    The launcher opens the next image, the kernel builds its PEB32, and then the launcher's own
    CreateProcess faults: `[FEX-WOW64C] guest fault c0000005 eip=7c567e76`, AV read at
    `0x7ffeX018` (X differs per run). `7c567e76` = `kernel32!BasePushProcessParameters+0xa6`.
    The 32-bit SEH dispatch then faults on the same address in
    `ntdll!RtlEnterCriticalSection+0x8` (`7e0400c8`), and the log stops. Both CPUs then sit in
    the idle HLT (same RIP 5 s apart): every thread blocked, nothing spins.
  - **Root cause (fex, `e9d08277659`):** `+0x18` is `TEB->Self`, read through `fs:`.
    `KiSwapContextResume` asked `ApcState.Process` (the ATTACHED process) whether the incoming
    thread is WoW64. CreateProcess attaches the parent's thread to the child before the child's
    `Wow64Process` is set, so a switch-in inside that window skipped the CMTEB descriptor rewrite
    and the thread ran on the previous thread's TEB32 base. The fix keys it on the owning process.
  - **Discriminator:** the `eip=7c567e76` fault appears in exactly the hung boots, and in none of
    the 17 clean ones across both farms.
  - **To close:** once the fix is on master, re-farm appstorm32 (the command in the next entry)
    and expect no `eip=7c567e76`. The same commit fails a stalled appstorm32 after 300 s, not 2 h.
  - **0 of 12 with the fix, before it landed (2026-12-20, smp-bringup):** farm
    `/tmp/vibeos-cli/20261220-102531-Qdpd3A-farm-all` on the test tree `686250dd585`, against 7 of
    24 without it (one-sided Fisher p = 0.04). No serial log has `eip=7c567e76`.
- **amd64 appstorm32: cmd, msconfig, drwtsn32 and iexplore never show a window (OPEN, 51 of 55
  pass; compared 2026-12-20 by smp-bringup).** The same four fail the same way in all 29 boots that
  finished the suite: 10 on `67d73577b78`, 7 on `3b3cd1a7a6c`, 12 on `686250dd585`. Each has
  `windows=0 hung=0 errbox=0`. The order of work is in `x64-primary-plan.md`.
  - **msconfig, iexplore:** exit `0xc0000005`.
  - **cmd, drwtsn32:** exit 0 with no window seen. Cause not looked into.
  - The farm calls these boots `ok`: the payload gates on a list of items that must pass, so read
    the `[APPSTORM] app … FAIL` lines, not the farm's verdict.
- **amd64 pool corruption in process teardown: BUGCHECK 0x1E and 0x19 (NOT REPRODUCED since
  2026-12-18, no longer chased; recorded as "TLB or iomgr race, unattributed"; found 2026-12-13 by fex; smp-bringup owns).** **2 of 6 boots** that ran the appstorm32 payload
  hit it; the 16 vdmprobe-only boots were all clean (22 payload-workload serial logs in all:
  in a `--repeat` run, boot and payload stages are separate QEMU sessions). Both hits were
  without a tripwire; none of the 4 clean appstorm32 boots caught anything, 1 under
  `SPECIALPOOL=MRGN` and 2 under `SPECIALPOOL=*`, so special pool has not caught it yet.
  Both are in MM's section teardown as a process exits. Symbolize with **ntkrnlmp.exe** (the
  smoke boots `-smp 2`; `ntoskrnl.exe` gives wrong names at the same offsets):
  - **Not reproduced on `67d73577b78`: 0 of 12 (2026-12-18, smp-bringup), likely fixed by
    batch 410** (the proto-PTE demand-zero OOM path; the bisect note below predicted exactly this
    if they shared a root). Farm `/tmp/vibeos-cli/20261218-000911-ZJQpTV-farm-all` (amd64
    `--smp 2`, appstorm32, no tripwire). At fex's 2-of-6 rate, 0 of 12 is ~0.8% likely by chance.
    Also 0 of 12 with the INDELETE fix below (`20261218-044526-OtjGFc-farm-all`, `3b3cd1a7a6c`).
    Re-farm it as the regression check for any MM batch (needs build-i386 from the same tree):
    `VIBEOS_PAYLOAD=appstorm32 ./vibeos-cli build --arch amd64 && ./vibeos-cli farm --arches amd64 --smp 2 --workers 2 --boots 12 --payload appstorm32`.
    Expect the launcher FS/TEB hang (its own entry, ~29% of boots) among the failures until it is
    fixed; count only bugchecks for this entry.
  - **A related SMP race, fixed regardless (2026-12-18):** `MmGetSegmentRmap` had the C's
    `MM_SEGMENT_INDELETE` check stubbed to `false`, so page-out on another CPU
    (`MmPageOutPhysicalAddress` → `MmGetSectionAssociation`) could take the refcount 0 → 1 on a
    segment `MmDereferenceSegmentWithLock` was freeing. vibeos-lint `scan_stubbed_condition` now
    rejects that shape. Why special pool can't see an rmap use-after-free: `MrMp` entries recycle
    through an NPAGED lookaside (depth 50) and never reach ExFreePool, so arming `pMrM` needs a
    lookaside bypass first (as IoAllocateIrp has for `Irp `).
  - **Another candidate cause, not shown to be this one (2026-12-18):** the amd64 and i386 TLB
    shootdowns could skip a CPU. `KeInvalidateTlbEntry` / `KeFlushProcessTb` flush locally, then
    call the shootdown at the caller's IRQL; a thread that migrated in between never flushed the
    CPU it was now on (and amd64, reading its CPU mask before raising, could skip the one it
    left). Fix: branch `prcb-pin`, `780e28e1111`.
  - **Second candidate cause, also not shown to be this one (2026-12-18):** iomgr's I/O counters
    (`IopUpdateOperationCount` / `IopUpdateTransferCount`, every read, write and ioctl) walked
    PCR → PRCB → thread → process in separate loads, so on amd64 and i386 a thread migrated partway
    added to the counters of another process, possibly one being freed. Fixed with the
    `pinned_prcb()` conversion.
  - **Investigation stopped (2026-12-20):** 0 of 12 on `686250dd585`, which has both race fixes
    above but not the unmap flush below (`/tmp/vibeos-cli/20261220-102531-Qdpd3A-farm-all`; no
    bugcheck and no `PFN_LIST_CORRUPT` in any serial log). Recorded as **"TLB or iomgr race,
    unattributed"**. It proves neither: the corruption had already stopped reproducing before
    those fixes (0 of 12 twice, above), so batch 410 stays a candidate too. Reopen on any
    bugcheck in section teardown, or a `PFN_LIST_CORRUPT` with P1 `'PFNv'` (mm/freelist.rs).
  - **Third candidate cause, also not shown to be this one (2026-12-19, found by the analyst lane):**
    `MiRosUnmapViewOfSection` took and released the file lock without the C's `MmFlushSegment`
    between, so a file mapping's dirty pages stayed unwritten after the last view went, until the
    final segment dereference wrote them (later still if the cache held the segment). Flush ported;
    kmtest `MmUnmapFlush`. The 2026-12-19 `teardown-soak` farm runs WITHOUT this fix.
  - `0x1E` (`/tmp/vibeos-cli/20261213-085903-xTfllu-smoke-amd64`, vdmprobe+appstorm32,
    as vdmprobe.exe exited): `MmCleanProcessAddressSpace` → `MiRosCleanupMemoryArea` →
    `MiRosUnmapViewOfSection` → `MmUnmapViewOfSegment` → `ExFreePoolWithTag(TAG_MM_REGION)`
    faulted (expool.rs) freeing an MM_REGION off the area's region list.
  - `0x19` BAD_POOL_HEADER (`/tmp/vibeos-cli/20261213-112825-f35sPZ-smoke-amd64`,
    appstorm32, after a 32-bit rundll32 exited): `MmFreeSectionPage` → `MmDeleteRmap`
    (rmap.rs:609) → `ExFreePoolWithTag` → `exp_check_pool_blocks`. The bad header at
    `…bd50` holds a kernel pointer in its first 8 bytes (`tag=fffffa80`): a stale
    LIST_ENTRY-style store, landing exactly at the end of a 0x30-byte `MrMp` (rmap)
    block. The neighbours are `MRGN` (region), `Mrea` (memory area) and `MrMp` blocks, and
    the last 16 frees in the `[POOL]` dump are all MrMp/MRGN/Mrea. The rmap struct is 32
    bytes, so this is not its own overflow: suspect a use-after-free of a region or rmap
    list entry during teardown.
  - Clean, same workload: `20261213-071932-3Y1zKu` (none), `20261213-093810-lQJ0U1` (MRGN),
    `20261213-123810-NvoClS` and `20261213-141359-iE418P` (`*`, the latter two with
    the HWND/process-info thunk fixes). vdmprobe only: `20261213-090528-VJ7hFh` (none, ×4),
    `20261213-091448-CgWY07` (MRGN, ×4).
  - Bisect marker: batch 402 (master `61e3b92c4b2`, Codex kernel-dispatch-memory-io,
    2026-12-16) rewrote MM section paging I/O (`ntoskrnl-rust/src/mm/section.rs`, a page_io
    MDL guard) and the PTE inlines (`ntkrnl-sys` `inline/mm.rs`, typed PTE words). Its gate
    was clean (`20261216-115149-krqdCE`), but the hits above predate it; if the signature
    changes after 2026-12-16, bisect across it first.
  - Bisect marker: batch 412 (master `67477bfc6e0`, Codex kernel-token-entries,
    2026-12-17) threads the caller's RunToken through `MiWritePage` and
    `MmMakeSegmentResident` (`ntoskrnl-rust/src/mm/section.rs`); no logic change intended.
    Gate clean (`20261217-042610-ONTcMP`). Batch 410 (`cce323e5b6c`) changed the
    proto-PTE demand-zero OOM path (`ARM3/pagfault.rs`), the MmMdl 0xBE fix in
    known-bugs-closed.md: if this entry shared that root, its hits should stop after 410.
  - Not a cause: wow64-syswow64-exes changes no MM code; appstorm32 on amd64 is a new and
    heavy workload (55 32-bit apps, ~26 min). The fleet's other 0x1E family (i386
    conformance) faults in kmtest_drv.sys.
  - Repro (needs build-i386 from the same tree): `./vibeos-cli build --arch i386`, then
    `VIBEOS_PAYLOAD=appstorm32 ./vibeos-cli build --arch amd64`, then
    `./vibeos-cli smoke --arch amd64 --payload appstorm32 [--tripwire "SPECIALPOOL=pMrM"]`.
    Try `pMrM` (TAG_RMAP, C `'MrMp'`: the block the 0x19 store landed past) and `aerM`
    (C `'Mrea'`) next. SPECIALPOOL takes a tag as the pool dump displays it, the C
    literal's bytes reversed (`MRGN` is TAG_MM_REGION `'NGRM'`). The Rust tags rmap and
    memory-area blocks differently from C's tag.h (`ntkrnl-sys` TAG_RMAP `'MrMp'` vs C
    `'PAMR'`; `marea.rs` TAG_MAREA `'Mrea'` vs C `'ERAM'`), so arm the tags the dump shows,
    not tag.h's.
- **w32ksvc64.h gives `NtGdiMakeObjectUnXferable` 0 arguments; the function takes 1 (OPEN,
  found 2026-12-12 by msvcrt-homebrew).** Upstream table data, not a port bug: win32k-rust's
  generated napi.rs reproduces it on purpose (it must be byte-identical to the C table), and
  the user-mode syscall stubs are generated from the same header, so a caller's argument is
  never copied to the kernel. Fix the header row and regenerate both halves together; the
  scan_extern_arity baseline entry on napi.rs for this name goes with it.
- **A successful build can exit 1 with "native operation after its run was finalized" (OPEN,
  found 2026-12-12 by rustconv-speedrun; research owns).** `cli_controller.rs:106`
  (`Bindings::run()` after the `finalize` op took the run). Every stage exit 0, livecd.iso
  written, CLI rc=1: `/tmp/vibeos-cli/20261212-043529-b3MZCe-build-amd64`. First seen ~04:35
  12-12. Until fixed, judge such builds by their artifacts.
- **A host package upgrade relinks every cargo cell, and can fail a build in flight (OPEN,
  found 2026-12-12 by fex and msvcrt-homebrew; lint-rs owns the code half).**
  unattended-upgrades updated libgcc-s1/libstdc++6 at 06:06 12-12. The artifact supervisor's
  toolchain key digests host libs in `ldd` of cargo/rustc, and that key sat in every cargo
  link's command line, so every worktree relinked all ~704 cells on its next build; builds
  spanning the upgrade died with "provisioned executable/runtime changed:
  /lib/x86_64-linux-gnu/libgcc_s.so.1". Code fix (key off the link command line, cells watch
  a toolchain stamp without host libs): branch artifact-watch-identity, in proof. Host half
  (disable unattended-upgrades or hold the gcc runtimes) awaits the user.
- **`test_artifact_store.py::test_killed_producer_publishes_nothing_and_gc_does_not_wait`
  flakes under load (OPEN, unproven cause, seen once 2026-12-11 by lint-rs).** After the
  producer is killed, `store.gc(apply=True, grace_seconds=0)` found 0 staging dirs and 0 stale
  leases instead of 1 each (`tools/test_artifact_store.py:219`). Seen in a check-tooling run
  concurrent with another worktree's check; it passed 3/3 alone and on that branch's re-run.
  Suspect: GC deciding a lease's holder is alive (pid reuse, or the kill not yet reaped) at a
  grace of 0. A gate that hits it: re-run, don't bounce, and add the run dir here.
- **wininet urlcache reads garbage entry fields, Rust AND pre-flip C (OPEN, found 2026-12-10).**
  Wine's urlcache subtest fails urlcache.c:405/409/433 (and sometimes 438) on both halves of
  the wininet pair, with values that change run to run on the SAME binary. The C half reported
  type 0x08, then 0x02; ExemptDelta 3, then 7143533; headers size 1246056. So it is an
  uninitialised read in logic both share, not a translation bug. The C is
  `dll/win32/wininet/urlcache.c`; the Rust is wininet-rust urlcache.rs. Runs (amd64):
  `20261210-183407-lj1n4y` and `20261212-000805-tasrUs` (C), `20261210-182322-MlK6zh`
  (Rust). Start from how the test's entry is created (CommitUrlCacheEntry) and which fields
  the cache file never writes.
- **Idle stealing on i386 loses completion APCs: dead-frame completions (PARKED by
  decision 2026-12-12, smp-bringup; found 2026-12-10).** `usb-starve` (KiIdleSchedule: an
  idle CPU takes threads stranded on a busy peer's ready queue) bounced from batch 334 on
  i386 conformance (gate `20261210-171212-RIVGpb`). It landed in 358 with idle stealing
  ON for amd64/arm64 and OFF for i386 (documented in i386 `KiIdleLoop`; i386 retires per
  x64-primary-plan.md).
  - **What the crashes are.** 0x19 P1=3, 0x1E in `KiDeliverApc`, 0xA in `KiUnwaitThread`
    at 0x450, and 0x109 are one mechanism. A driver returns a final status, but the
    completion APC it queued to the caller (IopCompleteRequest) is not delivered before
    IoCallDriver returns. It runs later, at an unrelated guarded-mutex release
    (`ExFreePoolWithTag` → `KeReleaseGuardedMutex` → `KiDeliverApc` →
    `IopCompleteRequest` → `KeSetEvent`). There it sets a UserEvent in the caller's dead
    frame (`20261212-123952-PQ7B48`), or writes into a freed or reused block (0x19).
    Field manual: dead-frame completion.
  - **Evidence.** i386 conformance `--smp 2`, steal re-enabled (throwaway
    `uaf-i386-repro`), five ×6 runs, diagnostics from `apc-uaf`. `[IO-STRANDED]` (own
    completion APC still pending after a final status) shows in EVERY crashing round, 1-16
    reports each. Steal off, it shows 0 times. So does amd64 `--smp 4` ×10 with
    `SPECIALPOOL=Irp` (`20261212-065928-JZkSWY`), and arm64 `--smp 2` ×3 with steal on
    (`20261212-142013-6hHyrz`). All 80 stranded APCs were LOCAL inserts on cpu 0 into their
    own Running thread, with `HalRequestSoftwareInterrupt(APC_LEVEL)` issued. At report
    time: soft IRQL 0, lazy TPR latch 0, IF=1, the thread unchanged across the call, and
    KernelApcPending still 1. So no KiDeliverApc ran: the APC self-IPI on cpu 0 (the BSP,
    which takes the device interrupts) was consumed or lost.
  - **Checked and faithful to the C:** KiSwapContextExit's APC re-check; every
    KiSwapContext caller; KiSetThreadSwapBusy at every C site; the steal (locks,
    NextProcessor); HalpApcInterruptHandler; HalBeginSystemInterrupt's lazy re-queue;
    ApicRequestSelfInterrupt (DSH_Self); KiDeliverApc. Also fixed on the way: i386
    `KiSwapContextEntry` read NpxState before the SwapBusy spin, and the steal now skips
    SwapBusy threads (both in 358).
  - **Scope.** The self-IPI request (`HalRequestSoftwareInterrupt` →
    `apic_request_self_interrupt`) is shared by i386 and amd64. The lazy-IRQL path (soft
    IRQL in `Pcr->Irql`, TPR latched in `Pcr->IRR`, HalBeginSystemInterrupt's re-queue)
    is i386-only; amd64 keeps IRQL in CR8 and delivers APCs through its own apictrap.S
    path. arm64's HAL is separate (GIC). So: not reproduced on amd64 `--smp 4` ×10 or arm64
    `--smp 2` ×3 with steal on. This is not the shared iomgr/ob close path the first triage
    suspected.
  - **Next suspect (resume point).** An interrupt on cpu 0 arriving between the APC
    self-IPI request and its delivery, where the lazy-IRQL spurious path
    (`HalBeginSystemInterrupt` returning FALSE: EOI, then re-request) or an EOI ordering eats
    the APC vector. Start from the 0x02000001 data: a local insert with the request issued.
  - **Tools this left** (`apc-uaf`): `[IO-STRANDED]` with thread/cpu/IF, soft and latched
    IRQL, and the IRP's IRPTRACE history; `[IO-FREED-QUEUED]` (IoFreeIrp with the APC still
    queued); `[THREAD-IDENTITY]` across IofCallDriver (IRPTRACE armed); IRPTRACE records the
    CPU; `SPECIALPOOL=Irp` reaches lookaside IRPs. Under `SPECIALPOOL=Irp` kmtest IoIrp
    drops 22 → 19 by design (it checks the lookaside allocation flags). Do not put a
    breadcrumb in `KAPC.SpareLong0`: it is `KTHREAD.KernelTime` through the
    SuspendApc/SchedulerApc unions.
  A measurement trap from this hunt: by-hand `vibeos-cli conformance` booted ONE vCPU until
  `conformance-smp` (356), so the first 9 "clean" rounds and a special-pool "no fire" were
  void.
- **BIOS freeldr links all of `core` whatever it uses (OPEN, owed, found 2026-12-10).** The
  amd64 BIOS image (`MAX_FREELDR_PE_SIZE` 0x7f000) reached 0x7fa00 and bug-checked every
  `smoke:amd64-bios` boot. Fixed for now: the `rust_lib` siblings build at `-C opt-level=z`,
  giving 0x7d200, and `freeldr_size` fails the build. That leaves 7.5K of headroom. The
  cause is structural: the builtin triple has no function sections, so the precompiled
  `core` (~197K) links as one object. The real fix is LTO or build-std for the loader;
  cnt-rust-lib's `-C no-prepopulate-passes` miscompile guard complicates LTO. Field manual:
  "The BIOS freeldr outgrew MAX_FREELDR_PE_SIZE".
- **wbemprox's Win32_Processor was EMPTY under QEMU's SMBIOS 2.8 tables (FIXED 2026-12-10 by
  fsaudit-2, in the Rust only; seen on i386/amd64, arm64's 3.0 tables were unaffected).**
  `fill_processor` skipped any type-4 entry shorter than the 48-byte SMBIOS 3.0
  `struct smbios_processor`; QEMU's x86 entry is 2.8's 0x2A bytes, so no row. The C still does
  this (`dll/win32/wbemprox/builtin.c:4020`; Wine synthesizes 3.0 tables on Linux and never
  meets a 2.x entry). The Rust now accepts any entry reaching `characteristics` (0x28) and reads
  `core_count2`/`thread_count2` only when the entry carries them, else the 2.x bytes; that also
  fixes `get_physical_processor_count`, which read `thread_count2` from the 2.8 entry's string
  set. Graded by the dxdiagn modrun `tree` case, C dxdiagn over each wbemprox: 580 identical
  lines on amd64 (`20261210-102248-p4UERG-smoke-amd64`) and i386
  (`20261210-125228-7iafiw-smoke-i386`), `szProcessorEnglish` "pc-i440fx-11.1(1 CPUs)". The
  C wbemprox is not graded on these boots (cohab: the system wbemprox is the Rust).
- **kernel32 `GetStringTypeW(CT_CTYPE3)` is a semi-stub (OPEN, inherited from the C;
  found 2026-12-09 by the ucrt Tier 2 `_ismbc*` sweep).** ReactOS/Wine derive type 3 from
  type 1 instead of reading a CT_CTYPE3 table (`dll/win32/kernel32/winnls/string/locale.c:3137`,
  copied in `kernel32-rust/src/string/locale.rs:27318`). Every C1_SPACE character comes back
  C3_SYMBOL (TAB..CR, space), so msvcrt's `_ismbcsymbol` calls whitespace a symbol. Fix it in
  kernel32 with a real table, not in msvcrt; then the ucrt Tier 2 `_ismbcsymbol` rows lose
  that part of their DIFF.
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

- **amd64 kernel bugchecks AFTER an advpack winetest run, under both the Rust and the C build
  (OPEN, found 2026-12-09 by winedlls4; owner: unassigned, mm/kernel).** 2 of 6 amd64 advpack
  payload boots crashed after the tests had finished: `0xA` in `MmMapViewOfSection`
  (`20261209-183323-DLRwf9`) and `0x19` bad pool header (`20261209-191703-62o2bi`), one under
  each build, so not advpack's port. Three special-pool runs and one plain re-run were clean, and
  `flake-report` has no matching signature. Serial excerpts:
  `~/vibeos-rust-staging/winedlls4-grades/amd64-bugcheck-*.txt`. Next: a `farm` soak of the
  advpack payload on amd64 with `--tripwire "SPECIALPOOL=*"`.
- **dbghelp StackWalk64 on arm64 stops after frame 0, in the C and the Rust alike (OPEN,
  found 2026-12-08 by winedlls3; owner: unassigned).** modrun dbghelp.logic on arm64
  (`20261208-003306-NBzOCd`) prints `frame 0 <probe>` then "stack frames 1 (depth 3)" under
  both variants, so it is not a translation diff. i386 walks 6 frames and amd64 (Rust, since
  211a4e1f7c3) walks 10. Owed: trace cpu_arm64's unwinder (.pdata/.xdata) on the probe's
  do_walk to see why it finds no caller. The case's expected frame shape can tighten once
  that walk is right.
- **modrun certutil.hashfile fails in both variants: hash extraction returns 234 (OPEN, found
  2026-12-08 by winedlls3; owner: unassigned, certutil's lane).** The case expects "no
  context" because, per `suites/certutil.yaml`, the live CD registers no CSP, so
  CryptAcquireContext fails first. On amd64 (`20261208-113250-T04luj`) the C and the Rust
  both print "CertUtil: -hashfile command failed to extract hash: 234" (ERROR_MORE_DATA)
  instead, identically, so it is not a translation diff. Either a CSP is now available and the
  hash path runs into a short buffer, or the suite's premise is stale. Owed: find which, then
  fix the buffer handling or update the case's expectation.
- **CreateFileMappingW of a freshly written file fails 87 on amd64 and i386 (OPEN, found
  2026-12-08 by winedlls3; owner: MM/section, unassigned).** The modrun dbghelp probe writes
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
- **i386 + amd64 URL cache: CreateUrlCacheEntry/CommitUrlCacheEntry fail ERROR_ACCESS_DENIED
  (OPEN, found 2026-12-08 by ieflip).** In `wininet_winetest urlcache` on i386, urlcache.c:419 `CommitUrlCacheEntry
  failed with error 5`, then GetUrlCacheEntryInfo (:423/:427) fails 5 too. Every later check
  reads a buffer the failed calls never filled, and the test process access-violates
  formatting a garbage `lpszFileExtension` (:449) or later (:74). Identical with Rust wininet
  (`20261208-151801-BK7tKk-smoke-i386`) and the genuine C wininet oracle
  (`20261208-131843-s9egCl-smoke-i386`), so it is not the port. arm64 OK: Rust urlcache
  389/0/0. amd64 fails too, from the FIRST call (urlcache.c:380 `CreateUrlCacheEntry failed with
  error 5`), identically under Rust (`20261208-203641-v8sm9D-smoke-amd64`) and C
  (`20261208-210504-uucoZD-smoke-amd64`); the C urlmon there also logs "Could not get cache file"
  and fails url.c:1937 and protocol.c:3237 `CreateUrlCacheEntryA failed: 5`. Downstream: urlmon's i386 `url` subtest logs "Could not get cache file" and its
  ProtocolStream_Seek returns E_FAIL (url.c:1937/1938/1943,
  `20261208-141350-CQym83-smoke-i386`). Hypothesis, UNVERIFIED and WEAKENED: the `http` subtest,
  which runs just before and is TIMEOUT-killed on i386 (not on arm64), leaves index.dat or the
  cache mutex/mapping held. On amd64 `http` ends by itself (NO-END, not killed) and the cache
  still fails, so a kill is not required; the arch split (arm64 works, x86 both fail) points
  at something x86-specific under the cache's file/mapping/mutex calls. Cheap discriminator: run the `urlcache` subtest alone, without
  `http` before it. If it passes, chase handle cleanup on process termination; if it still
  fails 5, chase the cache's CreateFile/CreateFileMapping/mutex calls on i386.
- **A WoW64 process cannot start a native 64-bit one: CreateProcessW fails 998 (OPEN, found
  2026-12-07 by fex; owner: fex).** From a 32-bit guest on amd64, kernel32's
  CreateProcessInternalW opens and maps the x64 image, then fails ERROR_NOACCESS before any
  child exists (sptiprobe's first shape, run `20261207-201231-ceFr84`). ReactOS builds the
  child's PEB and process parameters by hand from the parent, at the PARENT's (32-bit)
  width; a 64-bit child needs the 64-bit layout, which Windows gets from
  NtCreateUserProcess doing the work kernel-side. The reverse direction (x86-64 guest
  starting `syswow64\hello32.exe`) works (wow64-x64-guest-design.md, spawn64 rung 9).
  sptiprobe now starts its native control from StartUp instead. Owed: a WoW64 arm in
  CreateProcessInternalW (or wow64's thunk of the process-creation calls) that builds the
  64-bit PEB/parameters, plus a spawn32 rung launching a native exe.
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
- **ramdisk: removing the bus device with a disk present hangs (OPEN, latent, inherited from
  the C; found 2026-12-05 by `scan_loop_invariant_cond`; owner: whoever takes ramdisk).**
  RamdiskRemoveBusDevice (ramdisk.c:1577, and the Rust beside it) loops
  `while (NextEntry != ListHead)` without advancing NextEntry. It relies on
  RamdiskDeleteDiskDevice to unlink the drive and release DiskListLock, but that is an
  `UNIMPLEMENTED_DBGBREAK` stub in both: it debug-breaks, then the loop re-acquires a fast
  mutex it already holds. Owed: a real RamdiskDeleteDiskDevice, after which the loop
  re-reads `ListHead->Flink`. The rule's baseline line is the only other record.
- **Mandatory integrity: processes and threads carry no label of their own (OWED, graviton
  lane, 2026-12-05).** Since e2970400dee the access check enforces an object's label
  (`se-rust/src/integrity.rs`), but Windows labels a process or thread object with its token's
  level plus NO_WRITE_UP|NO_READ_UP, and ours carry none, so they read as an unlabelled object:
  Medium, NO_WRITE_UP. What already holds: a Low process cannot open a Medium process for
  VM_WRITE / CREATE_THREAD / SET_CONTEXT. The gaps: (1) no NO_READ_UP, so a Low process can open
  a Medium process for VM_READ and read its memory; (2) levels above Medium are invisible, so a
  High or System process reads as Medium and a Medium caller is granted write to it. Fix: stamp
  the token's label (with NO_READ_UP) into the SACL of a new process/thread object at create.
- **x86 payload screenshots show a window that no longer exists (OPEN, found 2026-12-04 by
  research, `fontsel` payload).** On amd64 and i386, every `[X] shot` capture after first
  boot shows the "Please wait... Installing devices" box and its taskbar button, with only
  the tray clock redrawing. Yet `EnumWindows` on WinSta0\Default finds no such window, and the
  probe's own dialog is visible and foreground at the moment of the shot (amd64
  `20261204-225733-0rUki3`, i386 `20261204-234809-WyqMXz`). arm64 captures are live. Either
  the box's region is never invalidated or redrawn after it is destroyed, or the x86
  capture path reads a stale surface. Owed: tell those apart by painting on the screen DC,
  as the fontsel probe now does, on x86.
- **A visible topmost dialog from a Startup-launched process never reaches the screen (OPEN,
  found 2026-12-05 by research, `fontsel` on arm64).** `CreateDialogIndirectParamW`, then
  `SetWindowPos(HWND_TOPMOST)`, `ShowWindow` twice and `SetForegroundWindow`: the dialog
  reports visible, not iconic, at (232,200)-(568,371), and was foreground at first. But the
  screenshot shows Notepad, inactive, drawn over it, and by the shot the foreground had moved
  to another window (`20261205-001759-JHRnRp`). Owed: z-order and foreground handling in
  win32k for TOPMOST popups.
- **`WM_PRINT` with PRF_NONCLIENT|PRF_CHILDREN draws only a blank client background (OPEN,
  found 2026-12-05 by research).** Printing that dialog into a bitmap gave a grey client
  area: no caption, no frame and no controls (arm64 `20261205-003124-x0tc6p`, top-left of
  the shot). Owed: `DefWindowProc`/`DefDlgProc` WM_PRINT, and the PRF_CHILDREN walk.
- **widl outputs did not depend on the headers their IDL includes (PARTLY FIXED 2026-12-05,
  research).** Editing windns.h never regenerated dnsrslvr's RPC stubs on a warm build, so
  names crossed the wire under the old layout (gates build warm too). widl and wpp now take
  `--depfile` (`__REACTOS__`), and `add_rpc_files`, `add_rpc_file` and `add_rpcproxy_files`
  hand it to Ninja. Owed: the same for `add_idl_headers`, `add_typelib`,
  `generate_idl_iids` and `add_idl_reg_objects`. Their stale outputs show up as compile
  errors or a stale typelib rather than silent wire corruption. Converting them changes
  every widl command line, so every lane pays one regeneration, which is why it waited.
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
- **amd64 `--payload chrome`: BUGCHECK 0x19 BAD_POOL_HEADER, P1=5, an `RMAP` (`pMrM`, Mm's
  reverse map) block overrunning the next header (OPEN, seen once 2026-12-05, graviton-spike;
  owner: Mm).** `*** BUGCHECK: 0x19 (5, ..d50, 0xeb, ..d20)`: the 0x30-byte RMAP block at
  `..d20` is followed by a header reading `prev=18 bs=7c type=75 tag=fffff880`, i.e. a kernel
  pointer written over it. Stack scan (noisy) names `MiDeletePte`, `MmMakeSegmentResident` and
  `MiRosStandbyDrainRepurposed`. Tree: master 327c98ac33d plus a user-mode probe (`handsnap`).
  NOT the batch-211 Chrome 0x19 (a `Toke` overrun). Run `20261205-081606-1NnkyB-smoke-amd64`
  (`payload/amd64-uefi_serial.log:180680`). One `SPECIALPOOL=pMrM` boot of the same payload,
  routing verified, did not recur (`20261205-095657-YU6kXG`); re-arm it whenever Chrome boots.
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
- **amd64 `--payload chrome`: sandboxed Chrome (`chrome-s`) times out, its children dying with
  0xc0000008 in chrome.dll's DLL_THREAD_ATTACH (OPEN, master regression, graviton-spike bisecting,
  2026-12-06/07).** Renderers never connect ("Terminating current process after 120 seconds with no
  connection"). Not integrity: it fails with zero integrity code on master. Every probe carries
  the kernel32 version fix (so the crashpad hang above is out of the way); evidence is
  `image=chrome.exe exit_status=0xc0000008` count in the payload serial. GOOD: 4e4bb602b23 (4 boots),
  master first-parent merge #9 f7d90dbd1f0 (`20261206-110144-MC36ZY`). BAD: merge #18
  4f71450160d (`20261206-110809-CnT9oo`, 16 exits), 81c0eca2526, 72fad6aba27
  (`20261206-085500-NuBcws`), 914b9ffe434 (`20261206-094516-NdcZX3`). So it landed in master merges
  #10-#18 (first-parent, counted from 972c03e8de3). Round 2: #12 ea43eec0a96 GOOD
  (`20261207-224538-O3c5fj`, 0 exits), #14 bdc8c683163 BAD (`20261207-225309-GJfU2u`, 24),
  #16 b97d15cf823 BAD (`20261207-224848-Rqipos`, 8). So merge #13 (hive_inf/dnsapi) or #14
  (0cf7675ff68, ksecdd's ChaCha20 DRBG behind RtlGenRandom). #14 is the suspect: advapi32 now
  caches a \Device\KsecDD handle, which Chrome's sandbox closes in its renderers, so the next
  RtlGenRandom uses a stale handle under strict handle checks. Fix under test: rtlgenrandom-inproc.

- **gdi32 winetest `font`, VDMX table not honoured (OPEN, unowned; 2026-12-05).** With
  wine_vdmx now loading cleanly, `font.c:1934-1937` still fail ~20 times per run
  (`wine_vdmx(15): tm.tmHeight 15 != 13`, ascent/descent/internal leading): heights for
  positive `lfHeight` are computed from the OS/2 metrics, never from the font's VDMX table.
  Pre-existing on 2.10.4 and 2.14.3 alike, so it is ours (win32k-rust `freetype.rs`,
  `IntRequestFontSize`), not FreeType's.
- **arm64 CRT: the apitests run there now; open items (OPEN, CRT lane; 2026-12-05).** crtgrade
  arm64 vs amd64 on one tree (`~/vibeos-rust-staging/crt-arm64-grade/`):
  - **Default-NaN sign, ~30 assertions:** an invalid operation (`acos(inf)`, `sqrt(-inf)`,
    `_y0(-1)`, ...) gives arm64's default NaN `0x7FF8...` where the tests expect x86's
    indefinite `0xFFF8...`. Not changed on either side: it needs a Windows-on-arm64 reference
    for what the real CRT returns. `_j1(DBL_MAX)` is the same shape (the test has x86 and x64
    rows only).
  - **CommandLine:** `C:\cmdline.dat` not found on arm64 (8 failures); test data staging.
  - **ucrtbase setjmp.c:97:** an exception escapes the longjmp-through-`__finally` test.
  - **acosf(0):** 1 ulp low (`0x3fc90fda` for `0x3fc90fdb`).
  - **Owed:** an arm64 `setjmp_helper.s` so the register-image test runs, and FPCR rows for
    `fpcontrol`. ucrtbase `ceil` keeps sNaN unquieted on BOTH arches (4 each).
- **The apitest corpus BUILD is ungated on i386 and arm64 (UNOWNED gap; 2026-12-04, found
  by the CRT lane).** The gate's conformance on those arches is kmtest-only, and apitest grading
  (`tools/conformance-baseline/amd64/apitest.txt`) is amd64-only. So `--apitests` had rotted on
  both and nobody saw it. i386's `rtl_unittest` failed to link (a stub missing for the Rust
  dispatcher), and arm64's `kernel32_apitest` failed to compile (the SSE test). Both are fixed.
  On arm64, `ninja -k 0` over the corpus then found 11 more failures in four suites that had
  never built there. The two still failing are left out on arm64 in
  `modules/rostests/apitests/CMakeLists.txt` (each is owed):
  - ~~msvcrt, ucrtbase~~: build and run on arm64 since 64ac7e4f3bf (CRT lane); results in the
    "arm64 CRT" entry.
  - **ntdll:** `NtContinue` (`CONTEXT_SEGMENTS`), `NtCreateThread` (`CONTEXT_ALL`), `RtlFls`
    (`FlsBadCallback` is defined under an x86 guard but used outside it), `RtlInitializeContext`
    (its non-x86 branch calls `_WARN`, a `debug.h` pragma macro the test never includes),
    `UserModeException` (`__cpuid`).
  - **umkm:** `SystemCall.c` ("Unsupported architecture", `__rdtsc`), `XStateConfig.cpp`.
  Also owed is the gate side, so it cannot rot again: at least build the corpus on every arch,
  and ideally baseline the i386 and arm64 apitest runs as amd64 does.
  *i386-retirement: drop the i386 half once the native i386 kernel is removed (arm64 half stays).*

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

- **vibeos-test: `publication::tests::warm_cache_hit_does_not_invoke_the_copy_path` overflows
  its stack under `cargo test --release` only (OPEN, unowned; 2026-11-29).** Reproduced on
  clean master b3ac4ce2ab8: `cargo test --lib <that test>` passes, and the same with
  `--release` aborts "has overflowed its stack" (ulimit -s 8192, RUST_MIN_STACK unset). The
  abort kills the whole crate's test run, so nothing after it reports. NOT yet checked: which
  profile check-tooling's rust:vibeos-test stage uses (so whether the gate can hit it), and
  whether the shipped release binary takes the same path on its 8 MiB main thread. Test
  threads get 2 MiB, so it may be a test-thread-only overflow, but that is a hypothesis.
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

- **i386: 0x1E with EIP in no module during CD-ROM arrival (open, seen once 2026-11-08,
  upstream-sync lane; owner unassigned, storage).** `BUGCHECK 0x1E (0xc0000005, 0x00210292, ...)`
  with Ebp=8, right after `[MNTMGR] arrival` of the QEMU DVD-ROM and a scsiport "unknown ioctl
  0x560038"; the stack words that are code point into `cdrom.sys` (+0x75A78, +0x16575) and
  ntoskrnl+0x2F18D4. Early boot, before any user-mode process, on a k32winetest payload boot
  (`/tmp/vibeos-cli/20261108-152013-CUO16H-smoke-i386/payload/i386-uefi_serial.log`); the
  identical media booted clean straight after. A jump through a garbage pointer (EIP 0x210292,
  Ebp 8), so a corrupt completion routine or dispatch pointer in the cdrom/classpnp path is the
  first thing to look at. Not investigated.
  *i386-retirement: moot once the native i386 kernel is removed (kernel-side CD-ROM arrival path).*

- **amd64: magenta L-shaped block over the "My Computer" icon (open, every UEFI amd64 gate
  since at least 2026-11-07 00:22, the oldest kept).** It is identical in every amd64 gate
  screenshot (1984 magenta sampled pixels at the top left), and i386 and arm64 never show it.
  Magenta is the usual transparency key colour in icon bitmaps, so icon or imagelist
  transparency failing on amd64 is the leading guess. That is a hypothesis, not yet checked.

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

- **llvm-mingw i686 console exe dies in WOW64 start-up (open, intermittent?, found 2026-11-07,
  graviton lane).** A console-subsystem build of `gdiprobe.c` died before main: 64-bit ntdll's
  activation context (`rtl-actctx` `add_entity` -> `RtlReAllocateHeap` for 0x2d0 bytes) raised
  STATUS_NO_MEMORY, exit 128. The GUI-subsystem builds (`gdiprobe32.exe` and the four
  `tools/payloads/chrome/w32start.c` variants, no CRT through gdi32) have started in every boot
  since, and the console build has not been re-run. Next: stage the console build beside them
  to tell "console only" from "gone".

- **amd64 Chrome payload: a Chrome thread sits Ready for 5-20 s without running (EXPLAINED
  2026-11-21, graviton lane: CPU saturation on the smoke's one vCPU, not a scheduler bug).**
  Seen as the sweep's hang sampler (`tools/payloads/stackdump.h`) stalling in
  `GetThreadContext` on a Chrome thread; probes have a 20 s deadline and resume a target they
  left suspended (`108be580165`), so it no longer hangs the payload. The smoke boots ONE vCPU
  unless `--smp N` is passed, so the November "Ready on CPU 0" evidence was the only CPU. A
  `[STARVE]` print at every balance-set starvation boost (TEMP branch `graviton-diag-ctxwait`
  @ `a09f763602a`; run 20261121-180654-HgHYdp, 3/3 payloads pass) shows 200-270 boosts per
  boot: priority 6-7 Chrome threads Ready for 304-363 ticks while the CPU runs priority 8-13
  threads of the boot's companion apps (`gui64.exe`/`win64.exe` x64 guests, `osk.exe`,
  `magnify.exe`, `taskmgr.exe` under WOW64), then rescued by the 300-tick boost as on Windows.
  The probe's own helper thread starves the same way, which is why a probe could time out
  after the kernel's context wait had already completed. Measured since by the sweep's
  end-of-run CPU table: osk.exe 27% of the boot (two thirds kernel), magnify.exe 19% (all
  kernel), idle ~2%; the stalled boots' CPU sat in win32k.sys `DIB_DoRop` (resolved from the
  new `[MODBASE]` lines). On that load 3 of 8 Chrome boots missed the sweep's deadline. The
  Chrome payload now boots QUIET (`quiet: true`; winlogon skips its test ladder): 3/3 pass,
  40 min against 93-98, no starvation boosts (run 20261122-044146-4XMySS). Why osk and
  magnify are that busy (`idlewatch` payload, untouched desktop): both are timer-driven by
  design. osk's dialog thread wakes 37/s at ~4 ms a wake (x86 frames: blocked in
  `NtUserGetMessage` under `DialogBoxParamW` in 7 of 8 samples), magnify's 55/s at 3-4 ms of
  kernel blitting; software GDI under TCG makes each tick cost milliseconds. Not a
  correctness bug. Part of osk's load was a WOW64 gap, fixed 2026-11-22: every guest
  `WM_COPYDATA` send failed ("divergent lParam payload ... no marshaller", 61 in two idle
  minutes, taskmgr's 2 s refresh); with the send-path marshaller osk's CPU fell from 144 s to
  89 s over a comparable boot and idle rose from 276 s to 364 s. Separately,
  multi-process Chrome trips the §9.56 `[RQ5A]` drain-insert guard a few times per boot, always
  a `KiSetPriorityThread` Ready-branch requeue (stamp 9002) at priority 14 (the ERESOURCE owner
  boost) whose stale links form a short ring reaching no PRCB list head (2026-11-21: 2 hits in 1 of
  3 one-vCPU boots, 0 in 3 four-vCPU boots). SETTLED 2026-12-04, a false positive: a requeue writes
  the deferred SLIST's Next into the same union as `WaitListEntry.Flink`, so the leftover links of a
  thread that left its ready list by RemoveEntryList can pass "neighbours point back". The guard now
  walks Flink for a PRCB `DispatcherReadyListHead` and reports a stale ring separately; only a real
  link prints ALREADY-LINKED and arms 0x5A. Chrome x3 one-vCPU (20261204-121214-ESLdOw): 2 hits in 2
  boots, both stale rings at pri 14 deferred by a requeue, no corruption fingerprint after. Under `--smp 4` the payload wedged on a different bug, fixed below.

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

- **`SetupDiGetClassDevs(NULL, NULL, NULL, DIGCF_ALLCLASSES | DIGCF_PRESENT)` failed with
  error 31 (NOT REPRODUCED with PlugPlay up, 2026-11-22; found 2026-11-07, amd64).** It was
  seen once, from the Startup folder, before the PlugPlay service was running. sysfbprobe now
  makes the call after waiting for the service and gets 40 present devices
  (`20261122-125149-qUYyoT-smoke-amd64`). Whether Windows also fails the call before its
  PnP service is up is unchecked.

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
- **amd64-bios: demand-zero fault on an already-valid PTE (FIX LANDING 2026-11-01, smp-bringup;
  root cause by code reading, the race has not been reproduced on demand).** Cause: the 64-bit
  self-map branch of `MmArmAccessFault` (a kernel fault on a page-table VA) built user
  PXE/PPE/PDEs with an unlocked check-then-create, while every other user page-table writer holds
  the process working-set lock, and `MiMakePdeExistAndMakeValid` -> `MiMakeSystemAddressValid`
  RELEASES that lock before touching the table, so every ROS `page.rs` mapping (image views) went
  through the unlocked branch. WoW64 is where 32-bit views and ARM3 private memory share page
  tables below 4G. Fixed by taking the WS lock there for a user VA at <= APC_LEVEL when the thread
  holds none; x86/amd64 `page.rs` and `rmap.rs` now log the per-VA ledger the not-in-list guard
  dumps. Original report: A kernel Rust panic after the boot marker, while
  a WoW64 32-bit app was starting (`[FEX-WOW64C]` lines, then winsxs manifest opens):
  `assertion failed: ((*PointerPte).valid() as usize) == 0` at
  `ntoskrnl-rust/src/ARM3/pagfault.rs:2292` (the `ASSERT` at the top of `MiResolveDemandZeroFault`,
  inlined into the `MmArmAccessFault` call). BUGCHECK `0xE0525354`, P4 = 0x8F4, `-smp 2`. Seen in
  the batch-66 gate `20261101-162640-4a__9dav` (`smoke-amd64-bios-a1/`, preserved in
  `~/vibeos-flake-farm/fails/auto/20261101-170141-h3n7guz0-smoke-amd64-bios-BUGCHECK`). That
  batch touched no MM code, and the same media then passed 3/3 boots at `-smp 1` and 4/4 at `-smp 2`.
  The shape is a second CPU resolving the same PTE between the fault's validity check and the
  demand-zero call, so look for a path that releases the working-set lock in between.
  Repro: `farm --arches amd64-bios` with `--smp 2`.
  **Second occurrence, a different signature, in the very next gate** (`20261101-171955-l2klm01v`,
  same batch plus batch 67): `0x1A` from `[MMGUARD] rmap.MmDeleteRmap mapping-not-in-list`
  (Page `0x55c4`, Address `0x7c3b7000`, inside a WoW64 process right after `gui32.exe` exited),
  preserved at `~/vibeos-flake-farm/fails/auto/20261101-180225-j0r39m3x-smoke-amd64-bios-BUGCHECK`.
  Today's earlier gates passed amd64-bios 5/5 with the same WoW64 workload, so either batch 66
  raised the rate or this was bad luck. The WoW64 thunk generator lint-rs moved to Rust emits
  byte-identical tables (NT 303 and win32k 740 syscalls, checked against master's Python), so
  it is not the thunks.
- **ntdll's `RtlDosSearchPath_Ustr` never applies SxS redirection (open, found 2026-11-05,
  rtl).** Same cause as the vectored-handler bug above: the branch (`sdk/lib/rtl/path.c`, `if
  (Flags & 1)`) is `#ifndef _NTOSKRNL_`, and the one librtl both ntoskrnl and ntdll link is
  built with `-D_NTOSKRNL_`, so ntdll ships without it. It cannot take the VEH fix (a
  `RtlpGetMode()` check), because `RtlDosApplyFileIsolationRedirection_Ustr` is ntdll-only and
  the kernel link would fail; it needs an indirection the kernel resolves to a stub, or ntdll
  building its own copy of the function. Not yet seen in the guest: no caller with flag 1 has
  been graded.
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
- **arm64 Pi 4: `services.exe` calls a null function pointer at boot, so no device installs
  (open, found 2026-11-01, graviton; 1 of 5 Pi 4 boots of master `b2564f11c37`+bwfm).** The kill
  record: `C0000005`, PC=0, LR=0, second chance, `Proc= services.exe`; the boot reaches the desktop
  but umpnpmgr (inside services.exe) never installs `VIBEOS\CYW43455`, so the Wi-Fi driver never
  loads. An earlier first-chance write to NULL in the same boot was at `0x7FFB7001488` (a DLL, not
  yet named). Serial: `serial-20261101-153827` (bench `D:\home\vibeos-rpi4-setup`), second boot.
  QEMU arm64 smoke does not show it.
- **arm64 Pi 4: a real user-mode FAULTLOOP on a stack page (open, found 2026-11-01, graviton;
  1 of 5 boots).** `[FAULTLOOP] VA=0x13BFFA PC=0x7FFB70376E0 ESR=0x92000047 DFSC=0x07`, the pager
  reporting success 64 times with identical registers (the detector that fires only on a true
  loop since 2026-10-04); X0=0x13AFF0, so a write just above the stack pointer region, in the same
  `0x7FFB7...` DLL as the null write above. PTE `0x00C0000034BB0743` is valid when reported. Same
  serial capture, third boot.

- **fastfat/cdfs translation audit (line-by-line read DONE 2026-11-01, research).** Two rounds
  of Sonnet agents compared the early DeepSeek translations against the in-tree C, function by
  function, across both drivers; every confirmed finding is fixed (win11-flip, fsaudit-2). The
  second round found: CDFS refused every device IOCTL on a volume handle (`TypeOfOpen != 0`
  for `!= UserVolumeOpen`), never tore down a not-mounted volume from the close queue
  (`VcbMounted` read as 0), and gave the PnP swap VPB `VPB_MOUNTED` instead of
  `VPB_REMOVE_PENDING` (a boolean `FlagOn`); fastfat truncated `FatLookupLastMcbEntry`'s LBO
  to 32 bits, tested the wrong BPB field in `IsBpbFat32`, asked for Windows 8 NX pool types in
  `FatVerifyVolume`, and counted no create/read/disk statistics (empty C stand-ins, now
  `stats.rs`). Findings the agents raised that are NOT bugs here: open-coded asserts and
  `DbgBreakPoint`s that mirror `NT_ASSERT` -- this build is `DBG=1`, so the C's asserts are
  live too. The two open decisions were settled 2026-11-21: cdfs now refuses
  `FILE_OPEN_REQUIRING_OPLOCK` with STATUS_INVALID_PARAMETER, as Windows 11's CDFS does while
  FAT32 and NTFS open the file (fsquery `oplockopen`, winref `20261121-173426-fIMkD3`), and
  fastfat's `FatCommonCreateCallout` has the C's try/except (still unreachable below
  WINTHRESHOLD). Known left as-is: fastfat's oplock stand-ins (`FsRtlOplockBreakH`
  SUCCESS, `FsRtlCheckOplockEx` ignoring Flags: ntoskrnl stubs them at 0xA00+),
  and the lost file/line in
  `FatBugCheck`/`CdBugCheck` parameter 1. Fixed 2026-11-22: `rust_cohab_fat.c`'s
  `KeAcquireSpinLockRaiseToDpc` stand-in took no lock, and on amd64 and arm64 the DDK's
  KeAcquireSpinLock macro routed every fastfat spinlock through it, so none excluded another
  CPU. It is now i386-only and calls the HAL's `KfAcquireSpinLock`. Fixed 2026-11-29: cdfs's `FsRtlIsLeadDbcsCharacter` stand-in
  (always FALSE) and fastfat's `RtlOemStringToCountedUnicodeSize` (Length*2) now follow the
  DDK macros, so DBCS OEM code pages (932/936/949/950) split and size names correctly.
  (cdfs's caller is `CdGenerate8dot3Name`, not CdIsLegalName as first written.) Checked
  2026-12-04 by disassembly of amd64 cdfs.sys: one load through `__imp_NlsMbOemCodePageTag`
  for the flag and one through `__imp_NlsOemLeadByteInfo` for the table pointer, indexed only
  when the flag is set, which is ntifs.h's macro. Still untested at run time: nothing can boot
  the guest on a DBCS OEM code page yet (`hivesys.inf` fixes OEMCP 437, and payloads can add
  files but not hive values), although `c_932.nls` and friends are on the media. Owed: a
  payload key that contributes a hive `.inf`, then a short-name probe on 932.
- **amd64 STATUS_NONEXISTENT_SECTOR in-page error, 0x1E during the boot WoW64 self-tests
  (open flake, seen once 2026-11-01, research).** hostapps `20261101-123017-7ue7skcb`:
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
- **Shared cargo link dir lost an uplifted `.d` (open flake, seen once 2026-10-18,
  integration).** Cold gate `20261018-182602-3__g5z_l` failed i386 at winlogon.exe:
  `cargo-depfile: No such file ... cell-link-v1-i386-15/.../release/winlogon.d`. cargo had
  just built it (`deps/winlogon-<hash>.d` present, but 357 bytes listing only `main.rs`), and
  the uplifted `release/winlogon.d` was absent. The warm rebuild was green with a 15 KB `.d`.
  Suspect: the shared `cell-link-v1-<arch>-<n>` shard dirs (`baa4ba3795a`/`fd9c0f4d64e`). The
  shard is not locked across the `cargo build` → `retarget_cargo_depfile.py` chain, so another
  cell's cargo in the same shard can run in that window. UNVERIFIED; this is the first sighting
  in any `/tmp/vibeos-cli` log.
- **syssetup trails upstream's C (owed, smp-bringup).** The island was regenerated on 2026-11-06,
  replacing the 11 hand-corrected ids; the crate then needed `34bf566dd91` (Server Core install type)
  and the Gecko removal ported, both done. Our bootcd unattend.inf now says `InstallationType = 1`
  (Workstation, what `ProductOption = 1` meant) and `RappsDownload = no`. The remaining upstream
  syssetup commits are listed under `syssetup-rust` in
  `docs/engineering/active-lanes/upstream-sync-phase4-review-queue.md`.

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

- **`SHFileOperationW(FO_COPY)` with progress UI crashes on i386 (open, found 2026-10-17,
  cpp-cluster).** mydocs' drop handler copies the dropped files with `FOF_ALLOWUNDO |
  FOF_FILESONLY | FOF_MULTIDESTFILES | FOF_NOCONFIRMMKDIR`, so no `FOF_SILENT`, and that makes
  shell32 create `CLSID_ProgressDialog`. In the i386 modrun guest the pre-flip C and the Rust
  crash identically, jumping to EIP `0x7f` just after winmm loads its wave/midi drivers (no
  frames). amd64 and arm64 copy both files. Not mydocs: the same probe drives sendmail's drop
  (no SHFileOperation) to a pass on every arch. `tools/payloads/modrun/suites/mydocs.yaml`
  carries it as the `drop-copyui` xfail on i386, which turns into a failure once fixed. (An
  arm64 hang seen first was the probe's: its redirect named a C: that arm64's media cannot
  write, so shell32 raised its error box.)
  Same session: modrun used to start before syssetup's LiveCD COM registration finished (first
  case of a boot saw `CLSID_ProgressDialog` as REGDB_E_CLASSNOTREG); syssetup now sets
  `HKLM\SYSTEM\Setup\VibeosRegistrationDone` and modrun waits for it (FIXED).

- **MM: finding free user address space is linear in the VAD count (open, found 2026-10-12).**
  `MiFindEmptyAddressRangeInTree` (`ARM3/vadnode.rs`, as ReactOS's C) walks every VAD in
  order, so N reservations cost O(N²). Upstream's x64 stress in kmtest ZwAllocateVirtualMemory
  (262144 x 1 MB) reached ~28000 in 133 s under TCG and the sweep killed it at 180 s, taking
  the 25 tests after it down with it. The test is capped at 4096 chunks until the search keeps
  per-subtree largest-gap data (or a free-range hint), as Windows does.
- **MM: reserving charges no commit for page tables (open, found 2026-10-12).** Windows x64
  ends an unbounded MEM_RESERVE loop with STATUS_COMMITMENT_LIMIT; ours never exhausts, which
  is the banked ZwAllocateVirtualMemory failure at line 613 on amd64 and arm64.

- **arm64 netprobe: wininet's HTTP fetches stall on a TDI timeout (REGRESSION, open,
  found 2026-10-11).** netprobe passed on all three arches on 2026-10-04 (c3344edcee7). On
  master 02f758b050b, arm64 gets through DNS, TCP connect, the root store and the ISRG chain
  (`error=0x0`), then `[NETSTACK] TDI op timed out - IRP still pending` and `TDI server: LISTEN
  did not complete 0xc00000b5`, and `[NETPROBE] done` never prints
  (`/tmp/vibeos-cli/20261011-201305-fesp_tnx-smoke-arm64`). With the 64-commit upstream merge
  on top it reaches `https ... status 200` and stalls in the 2.4 MB body read, twice in two
  runs; amd64 and i386 PASS on the same tree. Suspects in the window: arm64 virtio-net going
  interrupt-driven (4ee0d6a84b3, 10-09) and the SMMU domains for netstack (19c127935ee).
  Repro: `VIBEOS_PAYLOAD=netprobe ./vibeos-cli build --arch arm64 && ./vibeos-cli smoke
  --arch arm64 --payload netprobe`.

- **Windows-host QEMU launch fails all three attempts: conformance `L:no-guest-serial`, smoke
  `LAUNCH_FAIL` (FLAKE, host side, partly fixed 2026-10-11).** About 4% of conformance rounds
  over 10-10/11 (10 artifacts under `~/vibeos-flake-farm/fails/auto/*L_no-guest-serial`, every
  one `handshake_seconds` 15.00x with `UtilAcceptVsock: accept4 failed 110`). The guest never
  ran: WSL interop did not start `qemu-system-*.exe`. Fixed: retries shared a staging dir
  (attempt 2 died on attempt 1's still-open files), and an unconfirmed kill dropped the VM's
  lock, which leaked nine qemu.exe processes (about four cores, some for eight days; killed
  with the new `kill --stale`). OPEN: why one round's three attempts all fail while other
  launches in the same minute succeed. Field manual: "`L:no-guest-serial`: the guest never ran".

- **`flake-report` lists `ATA_ASSERT` as DETERMINISTIC on all three arches** (FIXED 2026-10-09,
  `e78e91ff2de`; nothing to chase). All six failures are ONE upstream-sync gate at
  `3382968ddd0` (10-09 23:43, `fails/auto/20261009-234330-*-ATA_ASSERT`):
  `ASSERT(LastUsedSlot < MAX_SLOTS)` in `atapi-rust/src/atapi/scsi.rs`, live since the ASSERTs
  were restored at 22:34, fired because atapi's prelude borrowed usbxhci's `MAX_SLOTS = 16`
  over the island's 32. Not seen since; it ages out of the 14-day window on 10-23.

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

- **ntkrnl-sys `PCI_COMMON_CONFIG` has no header fields (OPEN, owed).** bindgen dropped the
  `PCI_COMMON_HEADER DUMMYSTRUCTNAME;` member, leaving a 192-byte `{ DeviceSpecific }` and a
  `size_of == 192` assertion that checks the wrong layout. Every user works around it
  (pci-rust's own struct, hal-rust's alias, e1000-rust reads the header type, atapi-legacy,
  acpi). The fix is running `bindgen_ms_anon_members.py` in ntkrnl-sys's own generation and
  deleting the workarounds.

- **NDIS through a real miniport (`--payload ndisprobe`)** (PASSING x3 2026-10-09, first on
  the C ndis.sys, then on the **Rust ndis.sys** after the flip the same day). The baseline for
  translating ndis: nothing else on our media reaches NDIS
  (netstack drives virtio and e1000 100E/100F itself). The payload boots QEMU's e1000
  82544GC and, through ndisuio, binds, queries the MAC and link, sets the packet filter, sends
  an ARP who-has to slirp's gateway and reads the reply. Getting it green fixed ndisuio's read
  and write (no `DO_BUFFERED_IO`) and the arm64 HAL's missing scatter/gather DMA ops.
  **Found with an rtl8139 on arm64:** (1) FIXED 2026-11-29: `MiniportInitialize` failed. The
  port BAR was untranslated (fixed by the HAL's I/O-window translation, entry above), and the
  firmware gave it bus port 0, which the driver took to mean "no port". It now tests the
  length. ndisprobe with `-nic user,model=rtl8139` PASSes on arm64 and on amd64. Both arches
  also logged ~7,700 `Receive failed: 0x0` (an empty ring header while the chip says not
  empty). FIXED 2026-12-04 (graviton-spike): QEMU's model resets the receive ring on every
  RCR write, and `NICApplyPacketFilter` rewrites RCR when ndisuio sets a filter mid-run; the
  driver kept its own offset (chip at 0x48 with CAPR 0xFFF0, driver at 0x6E8) and walked the
  ring. It now reloads its offset from CAPR after the write. 7,743 -> 0 on amd64. (2) FIXED 2026-11-29: ndis published an adapter
  whose MiniportInitialize failed, or was still running, to protocols. ndisuio bound one named
  `\`, and its first OID bugchecked 0xA. NdisIPnPStartDevice puts the adapter on the global
  list before MiniportInitialize, and the C does the same. `MiniLocateDevice` (the "has it
  started" check every bind path goes through) now finds only an adapter in
  `NdisPnPDeviceStarted`. Repro: rtl8139 with its init deliberately failing gave no binding
  and no bugcheck; before the fix it bugchecked 0xA. The payload stays on the e1000. Verifying that also caught a
  shipping e1000 panic: `NICUpdateMulticastList` read a byte-aligned `MacAddress` as `*ULONG`
  (Rust's misaligned-pointer check), now an unaligned read.

- **x86 conformance never runs the kmtests that write a file** (FIXED 2026-10-10, amd64 and
  i386; conformance lane). The plain livecd puts `\SystemRoot` on read-only CDFS, so every
  kmtest that creates a file there failed setup with `0xc0000022` and bailed (ZwCreateSection
  ran 9 of 330 assertions). `tools/conformance/mk_writable_livecd.py` derives `livecd-rw.iso`
  (the livecd's tree in a FAT32 `ramdisk.img`, entries pointed at `ramdisk(0)`) and
  conformance boots it on both x86 arches (`WRITABLE_ROOT_ARCHES`). Both now match arm64 on
  the section tests; IoFilesystem went 162/142 -> 358/3. Getting there fixed iomgr's i386
  `RAMDISK_CREATE_INPUT` layout (0xF8 on every x86 ramdisk boot), two i386 loader bugs (any
  i386 UEFI boot with >= 1G RAM reserved session space as boot image; the ramdisk pushed the
  boot drivers above it), fastfat's flush (a stdcall view of a cdecl helper returned
  `FatCommonFlushBuffers`' finally into its own stack at the first `NtFlushBuffersFile`, the
  "corruption" that died in a different place each run), and `ExReturnPoolQuota` on special
  pool. Field manual: "x86 UEFI boot bring-up" item 4, "The i386 driver-fleet ud2-bomb class",
  "A dropped validation check fails OPEN".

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
  ~10 min, not a gate stage). arm64 needs a non-IDE disk layout first.
  **amd64-uefi has slowed to 44-50 min (2026-10-15, from 11m45s on 10-09); OPEN.** It
  still passes. The setup stage's file copy shows ~245 cdrom `[GAP]` lines (a CD read
  waiting ~6 s, with as many MCN polls in between) where smoke boots show none. Not the
  cargo-drive wave 11 driver cells: the same run with cmake's builds of all 36 of them
  took 49m35s with 247 gaps (`/tmp/vibeos-cli/20261015-112517-etjkvvuq-install-smoke-amd64-uefi`,
  cargo cells `.../20261015-104049-cwraqy32-...`). Host load during both runs not ruled
  out; first step is a run on an idle host, then bisect master since 10-09.

- **27 constants defined with two values inside ONE crate, parked in a lint baseline**
  (TRIAGED 2026-10-09). `scan_const_contradictions` had reported userenv's
  `IDS_PROFILEPATH` as 0 vs 1 all along, from inside its baseline ("the triage queue"), and it
  blocked GUI setup on every install. Each pair was checked against its header, and the wrong
  copies fixed: se-rust `TOKEN_HAS_ADMIN_GROUP`, cabinet-rust's FCI/FDI error codes, hal
  `IDT_INTERNAL`, fastfat `OPLOCK_FLAG_PARENT_OBJECT`, cdrom `SRB_STATUS_MASK`, freeldr
  `COLOR_WHITE`, user32 SPY_*, afd trace levels, inbv OWNED/DISABLED. The 10 rows left are
  per-file meanings, and `scan_const_contradictions --within-crate` now gates the class
  against exactly those (`scan_const_within_crate`), so the next one cannot park.

- **LogonUserW never succeeds: the right password fails with 1312** (FIXED 2026-10-08). se-rust's
  SRM command server matched `RM_API_NUMBER` as 0/1/2 where srmp.h numbers it from 1, so each
  lsass RmCreateLogonSession ran the delete handler. modrun's logon suite `accepts` case now
  runs without its xfail.
- **amd64: one BUGCHECK 0x1E (c0000006) creating a process** (FIX LANDED, NOT YET REPRODUCED,
  2026-10-08; seen once in eight `modrun` boots, `/tmp/vibeos-cli/20261007-225948-ecqnwhgp-smoke-amd64`).
  Symbolicated against the kernel that booted (flake-farm `kernels/2d34ef08c870`), the fault is
  `PspCreateProcess -> MmCreatePeb -> RtlImageNtHeader`, an in-page error on the new image's
  header; the earlier "MiAllocatePagesForMdl" came from symbolicating a later build. The
  translated `MmNotPresentFaultSectionView` turned a page-in's STATUS_NO_MEMORY (which
  MmAccessFault retries) into STATUS_IN_PAGE_ERROR, and MmCreatePeb had dropped the C's SEH
  around the header read; both fixed. A recurrence now prints `[MM] Failed to page data in!
  st=...` with the real status instead of bugchecking.

- **Pi 4: the UEFI firmware faulted at every boot** (FIXED 2026-10-09: factory variable
  store). `Synchronous Exception at 0x0000000039BE1228`, twice, right after the `ESC
  (setup), F1 (shell), ENTER (boot)` prompt, on every boot from 2026-10-08 19:46 until the
  store was reset, so in the boot manager before any VibeOS code. Ruled out first, each by
  a boot that still faulted or a direct read: the Pico, the LAN, the card's FAT and the
  firmware code (`RPI_EFI.fd` byte-identical to the v1.53 release outside the variable
  store, which parsed cleanly). Writing the stock `RPI_EFI.fd` (factory variables; the bench
  needs no non-default setting) fixed it at the first boot. Which variable the firmware
  chokes on is not known; both faulting copies are at
  `<PI4_BENCH>/fw-backup/RPI_EFI.fd.crashing-2026100{8,9}` if it recurs.
- **Pi 4: an 8 MiB TCP echo stalls a few KiB short, and the echo listener then stops
  accepting** (OPEN, 2026-10-09). Polled GENET and interrupt-driven GENET both fail it
  (1 MiB passes on both); the GEM on the Pi 5 passes 8 MiB. After the stall pings still
  answer, but a new connection to :7777 times out. Not the interrupt path, then: suspect
  GENET RX drops under a 1 Gb/s burst (256-entry ring, no drop counter read yet) plus the
  echo socket not re-listening after an aborted connection (netstack engine.rs).
- **Pi 5: ping lost 10-30% while ~100 phantom PCI devices were installed** (FIXED
  2026-10-08). The arm64 HAL fell back to probing QEMU virt's fixed ECAM addresses whenever it
  found no MCFG, and took any first word other than 0xFFFF as a host bridge. On the Pi 5
  the MCFG (OEM RPIFDN, 92 bytes) has its signature zeroed somewhere between freeldr's read and
  the HAL's (nothing in our tree writes it; the firmware at ExitBootServices is the suspect),
  so the board has "no MCFG" by the time the HAL looks. Then 0x3F00_0000 (RAM; the old HAL) or 0x40_1000_0000 (`ecam.rs`, landed from
  the pcie lane the same day) answered. pci.sys, bound to the hive's `Root\*PNP0A03`,
  enumerated those bytes as ~100 devices (`VEN_706F` = "op", `SUBSYS_72656666` = "reff"),
  writing command registers and BAR probes into whatever was there, and umpnpmgr spawned
  `rundll32 newdev` once per phantom, each with full `[PS]` tracing, which held the UART at
  ~10.6 KB/s. `ecam.rs` now probes only when the XSDT is QEMU's (OEM "BOCHS "). Settled desktop
  after the fix: serial 370 B/s, 0 install requests, ping 118/120. Found by restoring
  umpnpmgr's `Installing: %S` print. The double install was fixed (see below). The one device
  whose install still failed on amd64 was the CPU, `ACPI\AuthenticAMD_-_AMD64_Family_0_Model_0`
  (newdev error 31): the kernel misread CPUID's bitfields, so every amd64 boot reported family
  and model 0 and `KeProcessorLevel` 0 -- fixed 2026-10-09. Error 259 is newdev's unattended
  "no driver found" (`SW_HIDE` skips the wizard), upstream behaviour, not a bug.
- **Pi 5: ping still lost ~8% for minutes after boot, and the serial console never went
  quiet** (FIXED 2026-10-08, after the phantom-PCI fix). Three causes, each measured:
  - **EEE.** The BCM54213PE advertised Energy Efficient Ethernet (MMD 7.60 = 0x6) and the
    GEM driver does nothing about LPI. Lost requests came one every 2.5 s in bursts every
    ~14 s; a capture on a second LAN host showed every one on the wire, and a per-sequence
    trace showed none reached the driver, with the GEM counting no FCS, buffer or overrun
    error. `gem.rs` now clears the advertisement: 360/360 from two hosts at once.
  - **Self-tests aimed at QEMU's slirp.** `settest` programmed a default route via
    10.0.2.2, so the board ARPed for it every second, and smoltcp rate-limits neighbor
    discovery for the whole interface; the ICMP, DNS and TDI datagram self-tests and the
    engine's boot ping targeted 10.0.2.x too and failed on every Pi 5 boot. They now use the
    lease's gateway and DNS server (`netcfg::gateway`, `dns0`), which are the same addresses
    under slirp; the TCP connects that need the harness's 10.0.2.100 listener run only on
    slirp (`netcfg::on_slirp`). QEMU arm64-net suite: 15 passed, 1 skipped.
  - **Console chatter.** Per-thread and per-process breadcrumbs (`[PS]`, `[MM] InitProcAS`,
    `[IRQL-CHK]`, `[APC]`) now print only under the `PROCTRACE` boot option; classpnp's
    `TracePrint` limits each repeating warning (the Pico's empty disk polled every second)
    to its first 8 occurrences, then every 1000th. Settled desktop: 0 B/s.
  Follow-ups, 2026-10-08 evening:
  - **GEM interrupts: DONE.** The transmitter still goes idle after most frames, but the
    TXUBR/TCOMP interrupt now wakes the worker to restart it at once (RTT 0.29 ms, TCP echo
    ~100x faster; quest 10d).
  - **stortest: FIXED.** It started whenever `Enum\USBSTOR` existed, which on the bench is
    every boot (the Pico's disk), hunted for two minutes and wrote to the Pi 4's boot card.
    Now opt-in: `/STORTEST` in the loader options (`pi4-bench.md`).
  - **Devices without a driver installed twice: FIXED.** umpnpmgr's boot pass tried every
    device, then the install events the kernel queued during boot tried the same devices
    again with the same non-interactive result. Those duplicates are now dropped (18 on the
    Pi 4, 31 on the Pi 5); each device installs once per boot. The same function walked a
    null or freed device list when listing failed (two C labels folded into one `break`).
  - **EEE on the Pi 4: measured, unchanged.** The same BCM54213PE, but 360/360 pings with
    no periodic loss, polled and interrupt-driven.

- **FAT file dates showed as 01/01/1601 in `dir`** (FIXED 2026-10-08). fastfat's directory
  query passed only the time half of the FAT stamp to its time converter, so the date read as
  zero. `test_xhci.py::test_usb_stick_dir_dates` covers it. Owed from the same hunt: the crate
  re-declares its own functions in `extern` blocks hundreds of times (13,141 across 104 crates),
  which hides type mismatches from rustc; converting them to `crate::` imports, as was done here
  for timesup, is the fix. Field manual, "An `extern` declaration for a symbol YOUR OWN CRATE
  defines". Also owed: a file VibeOS wrote from the **Pi 4** (`REDIR.TXT` on the bench stick)
  carries the date 08/05/2097. The same write path stamps the right year in QEMU, so suspect
  the Pi 4's clock (no RTC; whatever UEFI hands over) before fastfat. **Root cause (FIXED
  2026-10-18):** the arm64 HAL read QEMU's PL031 address (0x09010000) as the clock on every
  board, so on the Pis it read whatever sits there: 2097 on the Pi 4, 0 (1970, an all-zero FAT
  date) on the Pi 5. The HAL now reads it only on QEMU and otherwise boots at 2025-01-01, and
  netstack sets the time by SNTP once it has a lease (DHCP option 42, else `pool.ntp.org`).
  Pi 5 run `20261018-133122-fds63jk5`: `sntp: time set from 172.233.157.223: 2026-10-18
  17:33:20 UTC`, seconds from the host's clock. Files written before the sync still carry the
  fallback date.
  **Second cause (FIXED 2026-11-01): the time SNTP set did not stay set.** After 13 days up,
  the Pi 4 read 1:25 AM, 2025-01-01. `NtSetSystemTime` ends in `ExpSetTimeZoneInformation`,
  which (as in the C) sets the system time back from `HalQueryRealTimeClock`, trusting that
  `HalSetRealTimeClock` just wrote the RTC. The arm64 HAL's set was a no-op and its query
  returned the fixed fallback, so every sync put the clock back to 2025-01-01 00:00. Each
  6-hourly sync's "clock was N s off" was the time since the previous sync. The HAL now keeps
  the time it is given as an offset from the generic timer (and writes QEMU's PL031 load
  register), so the clock runs on from each set.

- **arm64: keystrokes sent through QMP to the default virtio keyboard do not reach the
  desktop's windows** (OPEN, 2026-10-06, seen while gating nvme.sys). On a quiet arm64 boot,
  Win+R opened no Run dialog and typed text never appeared in the focused Notepad, while
  `[ARM64INPUT] KBD-DELIVERED` (a one-shot oracle, so it proves only the first key) and
  `[WIN32K] RIT first keyboard input` both fired. The same keystrokes through the xHCI rig's
  USB keyboard (`VIBEOS_QEMU_XHCI=1`, which drops the virtio devices) work, so
  `tests/qemu/test_nvme.py` types that way on arm64. Not yet narrowed: whether keys after
  the first leave arm64input at all. Row 10a's migration to USB HID input would retire the
  path; until then a person typing into an arm64 QEMU window likely hits the same wall.

- **x86-64 guests under FEX on arm64: the owed WoW64 features landed** (2026-10-06, wowx64
  lane). User-mode APCs into guest code, per-thread CPU-layer cleanup on thread exit, an
  `NtCreateThreadEx` build guard, and an x86-64 guest spawning a 32-bit child all work and are
  graded by the new x86-64-only `apc64.exe` (APCs + thread cleanup) and `spawn64` rung 9 (the
  32-bit child). Fixing chained APCs turned up a real **kernel** bug, now fixed: arm64
  `NtContinue(TestAlert=TRUE)` exited through `KiExceptionExit` without delivering a user APC
  that `KeTestAlertThread` had just marked pending, so an alertable wait drained only one APC
  (field manual, "A user thread returns to a small integer" → sibling note). Since then (spawn64
  rungs 10-12): CreateRemoteThread from a guest into a running native or 32-bit process works
  (the CONTEXT is translated to the target's native shape; a WoW64 target's loader hands a
  32-bit start to wow64.dll — which also fixes a NATIVE 64-bit creator's remote thread into a
  WoW64 process), and no native kernel32/msvcrt loads in a guest any more (ntdll's own `_errno`
  in a reserved TLS slot). That last fix exposed a latent WoW64 bug, also fixed: its fixed TLS
  slots were never reserved, so the first `TlsAlloc` could take slot 1, the CPU area. Then
  (spawn64 rungs 13-14, 2026-10-07): a NATIVE process's CreateRemoteThread/RtlCreateUserThread
  into a running guest works (the guest's native loader hands the thread to wowx64), a guest
  can start a native arm64 child (system32 hides only foreign DLLs from it now, as Windows on
  ARM hides nothing), and TerminateProcess ends a spinning guest of either width. Nothing in
  the thread/process matrix is owed; see `../engineering/wow64-x64-guest-design.md`.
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
  - copy-on-write image pages, PEB/TEB and pool are not yet charged;
  - the rest of the cnt CRT (`wcslen`, `strlen`) is still byte loops;
  - win32k callbacks cost ~2x native under FEX;
  - the land gate never boots FEX guests: the ladder runs only on `VIBEOS_FEX=1` arm64 media,
    so run it by hand after touching wow64, wowx64, FEX or Mm.

  See `../engineering/wow64-x64-guest-design.md`. Two arm64 kernel
  paging bugs it found are fixed: Access-Flag livelock, and written pages paged out as clean.
- **arm64: synchronous IRP completions ran late, into dead stack frames** (FIXED 2026-10-06).
  The HAL drained APCs under a per-CPU flag that stayed set across a thread switch inside a
  normal kernel APC, so other threads' `IopCompleteRequest` APCs waited for a later IRQL drop
  and wrote into frames their callers had left. Found when the Pi 4 SD card went writable
  (0x1E with a DISK_GEOMETRY in FP, 0x109 from WAITDEP). `[IO-STRANDED]` now reports any
  recurrence. Field manual: "A kernel return address holds a DISK_GEOMETRY". It may account
  for other arm64 dispatcher flakes in this registry; re-check them against it.
- **Pi 5: BUGCHECK 0x80 at the kernel's first `_enable`, every boot** (FIXED 2026-10-06,
  `e4622a4597b` regression). The loader's new arm64 PCI detection read the MCFG's ECAM
  window, and the Pi 5's MCFG names the Broadcom controller's registers, not ECAM: the
  first read of 00:00.0 returned 0xDEADDEAD and left an SError pending. `_enable` is
  `daifclr #0xF`, the first unmask of SError, so it surfaced there, long after the read.
  The loader now has an MCFG quirk list (`RPIFDN`). **Still owed:** the arm64 HAL's
  `ecam_bus0_va` (`hal-rust/src/arm64/halstubs.rs`) probes QEMU's two fixed ECAM bases
  on any board, and on a Pi the low one (0x3F00_0000) is RAM, which it would accept as
  ECAM. Nothing on the Pi reaches it while the loader reports no PCI bus, but the HAL
  should take the base from the loader's MCFG instead of guessing.
- **Interactive `cmd` died on its first redirection** (FIXED 2026-10-06). `echo hi > F:\x.txt`
  typed at a cmd prompt killed cmd with a Rust panic in ntdll's
  `CsrAllocateMessagePointer` (`smss-csrss-rust/src/csrlib/capture.rs`): it indexed the
  capture buffer's `PointerOffsetsArray`, a C `[ANYSIZE_ARRAY]` that bindgen makes `[_; 1]`,
  so every CSR call capturing two or more pointers panicked on the second. The console
  window lives in csrss, so it stayed up and looked like a hang. Not arm64-specific and
  not storage: `cmd /c` takes a path that never makes such a call, and `copy` works. This
  was first logged as "the SD card's first write blocks" (`9208546a69b0`), then as a CSR
  wait; both were wrong, and the serial log had the panic all along. Regression:
  `test_xhci.py::test_usb_stick_cmd_redirection`. **Still owed:**
  `tools/scan_flex_array_panic.py` would have caught this, but it reports ~100 crates
  "NOT BUILT", among them smss-csrss-rust, ntoskrnl, win32k and hal. Cargo-linked
  modules build in `sdk/lib/rust/target/<crate>-<arch>-cargo-link/`, which it never read.
  **Closed 2026-10-08:** the gated reader now reads every cargo-linked image the build
  graph declares, and its first pass found ten more of this class on the boot path (see
  the flexible-array entry below).
- **Explorer crashed on Enter in a Start menu with nothing selected** (FIXED 2026-10-06,
  an upstream ReactOS defect). Ctrl+Esc opens the menu with no hot item, and
  `CMenuBand::_MenuItemSelect(MPOS_EXECUTE)` calls through a NULL `m_hotBar`; the Rust now
  ignores that Enter, as Windows does. **Still a gap:** letter mnemonics (R for Run…) do
  nothing in the Start menu. The C++ never handled them either.
- **xHCI rig: the stick behind the hub "never became a volume"** (FIXED 2026-10-06, a
  test bug). It was C: all along. A MININT boot puts the ramdisk at X:, and fstub gives C:
  to the first hard disk, but `test_usb_stick_read_and_write` assumed the ramdisk was C:
  and copied only on D: and E:. The stick tests now try C:, D: and E:.
- **Pi 4 (real hardware): a loopback UDP `sendto()` never returned** (FIXED 2026-10-04,
  `e0674df2c66`). With no NIC netstack drives, the engine worker exited while TDI kept pending
  IRPs into its dead inbox. They now fail fast with STATUS_NETWORK_UNREACHABLE. QEMU never showed
  it because every smoke boot has QEMU's default NIC. **Still owed:** loopback with no NIC fails
  rather than WORKS (Windows always has a loopback interface). That wants a smoltcp loopback
  device in the engine, worth doing alongside the Pi's GENET driver.
- **amd64 RAM above 4 GiB** (FIXED 2026-10-10; was "the kernel cannot use it yet"). The loader
  now describes all RAM on amd64, as on arm64. Raising the cap exposed four bugs, each fixed in
  place: MM counted firmware-reserved ranges as RAM (`MiIsMemoryTypeInvisible`), uniata's
  32-bit bounce overran and zeroed buffers, uniata gave a 64-bit AHCI HBA a data page as its
  command table (the q35 hang), and the HAL's AP identity map stayed in System's user half
  (BIOS MEMORY_MANAGEMENT). Verified: QEMU BIOS 4/12/32 GiB, UEFI `mem` and `q35,mem`, and the
  OptiPlex at 32 GB (`[MM] physical memory: 32686 MiB`). Field manual: "RAM above 4 GiB".
- **amd64: a user-mode debug print with a bad buffer bugchecked the kernel** (FIXED 2026-10-06;
  was "a user-mode Rust panic report can bugcheck the kernel"). Not `KdIoPrintf`, as first
  logged: against the run's own kernel the PC is `KdpStub` (kd64-rust `kdtrap.rs`). With no
  debugger attached, KdpStub echoes `BREAKPOINT_PRINT` to the console UART, an addition the C
  does not have, and it read the caller's buffer in place. It now captures the buffer the way
  `KdpPrint` does and fails the print with STATUS_ACCESS_VIOLATION. `sehtest`'s
  `bad-print-buffer` probe (amd64) prints from a kernel address on every boot. Before the fix it
  bugchecked 0x50 in KdpStub; after it, it prints PASS.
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
- **rostests i386 build: 5 targets fail under llvm-mingw** (OPEN, 2026-10-04). After the
  shell32/shlwapi/ole32 export fixes (`--rostests`, `ninja -k 0`): `dllimport_test.dll`
  (lld: framedyn `CHString` "should not refer to special section 0"), `menuaccels.rc` (llvm-rc
  rejects its ACCELERATORS statement), `interop_unittest` LocaleTests.cpp (libc++ `<__locale>`
  `enum result { ok, ... }` collides with the test `ok` macro), `wine.combase.test.dll`
  (`-llibcombase` not found), `user32_winetest` monitor.c (`ddk/d3dkmthk.h` not on its include
  path; it lives in sdk/include/wine/ddk).
- **i386 smoke QEMU mis-executes SAHF after a logic op** (FIXED 2026-10-18 by QEMU 11.1.0;
  host tooling, not vibeos). The backend now runs the released 11.1.0 from `C:\qemu-11.1.0`:
  atodbl passes on it exactly as on real Windows, and smoke refuses the 11.0.50 snapshot as
  `QEMU_KNOWN_BAD` (`tests/qemu/backend.py` `KNOWN_BAD_WINDOWS_QEMU`). Also seen as jscript
  integers reaching COM as `VT_R8` (jsproxy winetest 168-169). History: The windows-host backend's QEMU is 11.0.50, a development snapshot
  (`v11.0.0-12631-g54e84cdc7a`, installed 2026-05-01). After `or`/`xor`/`test`/`mov`, `sahf`
  sets CF wrong, so `fucom; fnstsw; sahf; jcc` -- every x87 float compare `-march=pentium`
  emits -- can branch the wrong way in i386 guests. Seen as Wine msvcrt `string.c:3522`'s 5,535
  failures (`_atodbl` is right in all of them). `tools/payloads/atodbl` checks it and goes
  green on a fixed emulator. Owed: a released QEMU for the windows-host backend, then rerun
  i386 float-heavy tests. Field manual: "i386 guest float compares go the wrong way".
- **fastfat bugchecks on rename and on a run of creates (arm64)** (FIXED 2026-10-03; was
  "bugchecks in `FsRtlCheckOplock`"). Two bugs, both 0x23 via `FatBugCheckExceptionFilter`:
  - rename: `FatSetRenameInfo` read the shim's 4-byte `MAX_LFN_CHARACTERS` as `usize`, so every
    name buffer carved from `UnicodeBuffer` had a garbage high half and the first
    `RtlCopyUnicodeString` faulted. Not arm64-only: amd64 bugchecks the same way once the
    rename is on a writable FAT volume (its `%TEMP%` is the read-only CD; run
    `20261003-125533-far1ln8_`, `tools/payloads/fsprobe`). Gated by `scan_extern_static_width`.
  - creates/deletes: the translation ran fastfat's `NTDDI >= WIN8` blocks on a pre-WIN8 layout,
    so parent-directory oplock checks read the DCB's free-dirent bitmap as an oplock pointer
    (and DCB init/teardown wrote into it). Those blocks sit behind `cfg(ntddi_ge_ntddi_win8)`
    now; the field manual's "version block translated UNGATED" entry has the audit.
  - a third, found by `tools/payloads/fsprobe` on amd64's scratch FAT16 disk: `UCHAR
    FatIndexBitSize()` declared `-> u32`; the undefined register bits became the divisor in
    `ClustersDescribableByFat`, the 64 MB volume mounted with 14 clusters, and the 29th file in
    a directory failed `ERROR_DISK_FULL`. Gated by `scan_extern_decl_drift`'s return widths.
  `tools/payloads/fatprobe` (rename, 64 create/delete, rename with a second handle open)
  passes on arm64; `fsprobe` (renames of each kind, 52 live long names) on arm64 and amd64.
  `UCRTDIFF_FASTFAT_OPLOCK_BUGCHECKS` is now 0: rename/_wrename/_mktemp/_wmktemp/_mktemp_s/
  _wmktemp_s all grade MATCH. The plain arm64 ucrtdiff build stops at pecheck
  (`__doserrno`/`_open_osfhandle` graded but not imported); they were graded through
  `ucrt_tier2_sweep.py --takeover-from d888eadd919^`, narrowed with `UCRTDIFF_ONLY=`. That
  flag was removed 2026-12-10 (it rewrote CMakeLists and pre-built Microsoft's C into the
  real build dir). Re-grade on the host with `sdk/lib/rust/ucrt-difftest`, which extracts
  the genuine UCRT from git at its `REFERENCE_REV`.
  **Owed, if ever needed: an in-guest ucrt re-grade** goes through `python -m
  rustconv.c_oracle` plus a `tools/payloads/modrun` suite. That builds the C as a separate
  `<target>_c` beside the Rust, with no build-dir rewrite. There is no in-guest Microsoft-C
  reference until then.
- **fastfat's `NTDDI >= WIN7` blocks are still translated ungated — OPEN (audit owed)**
  (2026-10-03). The WIN8 audit above does not cover them. Ten are oplock calls on FILE FCBs
  (valid storage, so no corruption; a behaviour divergence: key checks, `FsRtlOplockBreakH`,
  atomic create-with-oplock in `FatOpenExistingFcb`/`FatOpenExistingFile`/`FatCreateNewFile`/
  `FatSetRenameInfo`); fsctrl.c has 12 more. Owner: fastfat lane.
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
  fmod now carry Wine's errno/`_matherr` contract in both CRTs (`__cnt_math_error`). Still
  owed: the rest of cnt-rust's C89 set (trig, sqrt, ldexp, _logb, ...) onto libm with the
  same contract, and the ieee754 Bessel C onto libm. Still `-stub`: the `_d*`/`_fd*` internal helpers
  (`_dexp`, `_dnorm`, `_dpoly`, ...). `_except1` is real since 2026-10-15 (Nmap imports it):
  Wine's ladder in `ucrt-rust/src/fenv/except1.rs`, host-tested. Owner: ucrt-rust.
- **spec2def's generated `*_stubs.c` were the last C in the CRT DLLs** (FIXED 2026-10-06).
  spec2def now emits `*_stubs.rs` for every spec module (515, about 190 with stub bodies), each
  compiled by a single `rustc --emit=obj`; build-system.md, "spec2def stubs". Each arch's Rust
  objects define exactly the symbols the C ones did (checked object by object). `sehtest`'s
  `spec-stub` probe calls msvcrt's `_CrtCheckMemory` and checks the EXCEPTION_WINE_STUB record
  on every amd64/arm64 boot.
- **The delay-import data directory was empty** (FIXED 2026-10-06; logged 2026-10-04 as "delay-loaded
  imports are not delay-loaded", which was a misdiagnosis). Delay loading always worked. No
  `add_delay_importlibs` DLL appears in any module's regular import table (shell32's 16, on
  i386/amd64/arm64): the calls go through gen-delaylib's thunks to `__delayLoadHelper2`. What was
  missing is data directory 13, which lld fills only for its own `/delayload`. gen-delaylib now
  brackets each module's descriptors in `.CRT$VBDLYIMPA/B/C`; lld's MinGW mode sorts only `.CRT$`
  and `.tls$` groups, and `.rdata$` came out unsorted. `pefixup --delayimport` then sets the
  directory after every link that delay-imports. `llvm-readobj --coff-imports` now lists
  shell32's 14 linked delay DLLs. With the directory present, sdk's delayimp_nohook apitest
  finally runs instead of skipping: 18 tests, 0 failures, i386 (`tools/payloads/delayimp`;
  the sweep now streams a single-test binary's output instead of only its first line).
- **delayimp apitests: the hook variants died with exit 128** (FIXED 2026-10-06, i386). Two
  causes, neither in the delay-load runtime. (1) kernel32's `IsBad*Ptr` family never probed:
  the C's probe was a non-volatile self-copy that LLVM deleted, and its `_SEH2_EXCEPT` was
  commented out, so every non-NULL pointer was "good". The test's `UnProtect` therefore
  skipped `VirtualProtect` before rewriting an import name in `.rdata`, and the write was a
  second-chance AV (csrss ends such a process with 0x80). They now walk `VirtualQuery`
  regions; `sehtest`'s `bad-ptr-probes` covers them on all three arches. (2) The test
  recovers from the helper's `VcppException` in an `_SEH2_EXCEPT` filter, which is dead
  under `_USE_DUMMY_PSEH`. The three test binaries now build with real SEH the kmtests'
  way (`_USE_NATIVE_SEH` + the `-windows-msvc` retarget). All three pass: nohook 18,
  globalhook 396, runtimehook 396, 0 failures (`tools/payloads/delayimp`).
- **i386/amd64: an unhandled continuable exception RETURNED from `RtlRaiseException`**
  (FIXED, 2026-10-07). Both arches' `except_asm` carried a `_USE_DUMMY_PSEH` "safety net"
  that resumed the caller when no handler took a non-NONCONTINUABLE software exception
  (i386: every code; amd64: codes below 0xC0000000) instead of raising it second-chance.
  It hid real failures: the delayimp test's unhandled `0xC06D007F` came back as the
  helper returning NULL, and the process died at eip 0 several frames later. arm64's Rust
  `RtlRaiseException` never had one, which is what showed it was not load-bearing; both
  nets are gone, and smoke ×3 plus `appstorm` on i386 and amd64 (43/43 each) show no
  second-chance deaths. An unhandled `RaiseException` now ends the process at the raise,
  as on Windows: read the `[KI-EXC] ... second chance` line. Its sibling net in
  `KiUserExceptionDispatcher` (`dll/ntdll/dispatch/{i386,amd64,arm64}/dispatch.S`), which
  resumed kernel-delivered continuable exceptions below 0xC0000000 (chiefly a user-mode
  `int3` with no debugger, which Windows kills), is gone too (2026-10-08); smoke on all
  three arches logs no second-chance exception.
- **Wine's ucrtbase conformance suite + ucrtbase apitest** (FIXED, 2026-10-08; i386 -- the
  rostests corpus builds on i386 only). `tools/payloads/ucrtwine` runs both in the guest:
  **26 subtests, 0 failures** (`misc` 198,593 checks, `string` 787,359). `ucrtwineab` runs
  them against Microsoft's C ucrtbase (`24089de2c88`), which failed the same rows ours did --
  so every last one was the OS or the harness, not the Rust CRT. The fixes, oldest first:
  `log10(INFINITY)` hang and `pow`/`fmod` (cnt-rust ported upstream's placeholder C; now the
  `libm` crate, x87 asm on no-SSE i386); math-errno reporting at Wine's `math_error` points;
  `_EM_AMBIGUOUS` in the i386 `_control87`; kernel32 `FindResourceA` asking for
  LANG_CHINESE (every ANSI resource lookup failed 1815) and %TEMP% on the read-only image
  (`thread`); `_invoke_watson`'s CONTEXT order; the slist `cmpxchg8b`/ebx alias (`cpp` hung;
  `tools/scan_xchg_ebx_deref.py` gates the class); `__unDName`'s `_UCRT` ref-qualifier arms;
  `clock()` -- the APIC HAL calibrated the TSC from four RTC interrupts, which TCG latency
  inflated up to 1.5x, now a polled 50 ms PIT one-shot (`[HAL] TSC ... kHz`); the apitest
  building against msvcrt's headers and startup (0xC0000008 at its first call); `round(-0.0)`;
  `setjmp`'s stored `Esp`; no top-level SEH frame on any Win32 thread (kernel32 now runs the
  start routine under `RtlSehTryExcept` + `UnhandledExceptionFilter`; `sehtest` covers it);
  i386 `exp(NaN)` canonicalising when the high word has no payload, as Windows does (fit to
  exp.c's ten `_M_IX86` rows, `exp` only); `setjmp.c`'s clang `skip()` falling through into the
  next `case`, and its `__finally` compiled dead (that TU now builds with real SEH); then
  `_seh_longjmp_unwind` handing scope handlers the jmp_buf's Ebp rather than
  `registration + 0x10` -- the same address in an MSVC frame, not in a clang-realigned one
  (field manual); kernel32 `IsValidLocale` calling LOCALE_NEUTRAL/USER_DEFAULT/SYSTEM_DEFAULT
  valid, which made ucrtbase's downlevel `IsValidLocaleName` accept every name, so
  `en_US.UTF-8` came out ANSI 1252; ucrtbase's `__acrt_MultiByteToWideChar`/
  `__acrt_WideCharToMultiByte` passing MB_PRECOMPOSED etc. through for CP_UTF8 (Windows
  rejects them; UCRT's own wrapper masks them), which left LC_CTYPE at "C"; and the apitest
  sweep runner starting children with stdin = INVALID_HANDLE_VALUE, which pins fd 0 so
  `fclose(stdin)` cannot free it (`file` 91/97/170/175).
  Expected skips, not failures: `file`'s seven `.utf8` locales and `setjmp`'s two clang
  skips. A bare ".utf8" with no language is refused on this NT 5.2 build because UCRT's
  downlevel path (no `CompareStringEx`) parses no UTF-8 code page; Microsoft's UCRT does the
  same downlevel, and a language-tagged `en_US.UTF-8` works.
  Owner: ucrt-rust lane.
- **arm64 ucrtbase forwards `_clearfp`/`_control87`/`_controlfp`/`_statusfp` to msvcrt.dll**
  (FIXED 2026-10-03: ucrt-rust `fpctrl_arm64.rs`, graded by `tools/payloads/fpctrl` against
  msvcrt.dll's bodies -- 671 cases, 0 diffs; the allowlist entry is gone. Was OPEN, 2026-09-28). No arm64 body exists in this tree (`sdk/lib/crt` builds the
  control-word family for i386/amd64 only), so the link resolves all four through the msvcrt
  import library and ucrtbase ships a forward into msvcrt.dll. Found by
  `verify_ucrtbase_cohab.py`'s export/import check, which allowlists these four as OWED
  (`EXPORT_IMPORT_ALLOWED`); remove them there when an arm64 FPCR-backed port lands.
  Owner: ucrt-rust lane.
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
    - **OWED: hand-declared user-mode FFI structs have no layout gate.** `verify_offsets.py`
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
    `MiReserveAlignedSystemPtes` ~9%. **Partly fixed:** single-VA flushes of USER addresses now
    go only to the current process's `ActiveProcessors` (`ki_tb_scope`, amd64); the starved
    boot went 711-760 s -> 480 s and teardown's share fell to ~14%, 8/8 green at a core per
    vCPU. **Still owed:** the kernel-VA broadcasts (system-PTE reserve ~25%, zero-space wrap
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
- **Posted messages to other threads' windows were dropped** (FIXED 2026-09-27). The
  win32k-sys regeneration (c53b7807aad) turned THRDESKHEAD's `[u64; 3]` padding into
  `[u8; 24]`; user32 read `head.pti` as `__bindgen_padding_0[2]`, so IntCallMessageProc saw a
  thread mismatch on every window and dropped every posted message it dispatched. No app
  closed on WM_CLOSE on any arch; every gate stayed green because appstorm scored a close
  timeout as PASS (it fails now). `scan_bindgen_padding_index` gates the class.
- **Hand-written constants vs the bindgen islands** (DONE 2026-09-27). All 89
  `scan_const_vs_island` entries triaged: 28 real bugs fixed (among them winsrv's
  IsConsoleMode calling NtUserCreateMenu, amd64 MAX_SYSCALL_PARAM_SIZE, smss's RESERVE_1MB
  setting NX, fastfat/cdfs MDL flags, TOKEN_HAS_ADMIN_GROUP), the legitimate ones (freeldr's
  ARC codes, driver-local ERROR levels) carry a `nolint` with their reason. The baseline is
  empty: any new disagreement fails `vibeos-cli check`. (The sweep's last owed item, fastfat's
  `KeExpandKernelStackAndCalloutEx` `StackSize: u32`, is fixed: the extern takes SIZE_T.)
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
- **Pre-seal translations lost statements: `rustconv body-audit` leads — OPEN** (2026-09-26,
  updated 2026-09-27). Crates translated before call sealing (fastfat, cdrom and the other
  early DeepSeek lanes) were never checked for dropped calls. `rustconv body-audit --all`
  (about a minute, $0) pairs every flipped-out C function with its Rust: 130 modules, 46
  clean, **9 silent stubs**, 249 `high` (state-changing callee missing), 988 `medium`, 110
  `low`. Leads, not verdicts: read each against the C. FIXED from the audit so far:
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

- **App sweep findings, 2026-09-25 (`tools/payloads/appstorm`). OPEN.** 38 stock apps and
  applets launched, checked and screenshotted per arch. Fixed on the way: an i386 0x1E in
  `ExAcquirePushLockShared` from `CmpQueryKeyName` (a local lock helper skipped the KCB hash);
  `GetClassNameW/A` dropping the terminator; user-mode `DbgPrint` returning failure; Toolhelp
  snapshots with their counts overwritten; every kernel-built file-object name two characters
  short (`IopQueryNameInternal` used 8 for `FIELD_OFFSET(FILE_NAME_INFORMATION, FileName)`, so
  process names read `svchost.e`). The kmtest sweep now waits for setup's PnP device-install
  burst (~25-35s, measured) before its first test: started inside it, the load-sensitive tests
  failed on every attempt. Still open:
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
- **amd64 payload gate misses a launch marker that IS in its own serial log. UNOWNED**
  (2026-09-23). `smoke --arch amd64 --payload regdiff` failed twice with "'[REGDIFF] done'
  never appeared" after draining its full budget, while `payload/amd64-uefi_serial.log` from
  the SAME run holds that line (line 1820, after the last `shell ready` at 1285). So the
  bytes reached the log file but not `vm.serial_output()`, which the test reads; i386 and
  arm64 see the same payload's marker fine. The log also carries three `shell ready` lines —
  check whether the fixture rebooted and the reader stayed attached to a dead stream.
  Evidence: `/tmp/vibeos-cli/*-smoke-amd64/payload/{pytest.log,amd64-uefi_serial.log}`.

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

- **`advapi32_apitest RtlEncryptMemory` crash-loops `services.exe`. OPEN** (2026-09-21).
  Serial shows `[EXIT-THR] image=SERVICES.EXE` and `eventlog.exe` repeating and the guest
  never advances. Subtest-level skip in the apitest quarantine.

- **`opengl32_apitest` wedges the guest during subtest enumeration. OPEN** (2026-09-21).
  It never reaches the `Valid test names:` output, so the whole suite is quarantined rather
  than one subtest.

- **Process SPAWN and CRT TEARDOWN can wedge the whole guest. OPEN, and it probably subsumes
  several existing apitest quarantine entries** (2026-09-23). Nine quarantined subtests across
  three suites cluster on one theme rather than nine defects: `msvcrt_apitest` `system` /
  `_wsystem` (which spawn `cmd.exe`), `atexit` / `static_construct` (CRT teardown at process
  exit), and `cmd_apitest` `attrib` / `exit` / `pushd` (`cmd.exe` spawning children).
  **The discriminator that makes this a GUEST bug and not a harness one:** the sweep's own
  120-second per-subtest timeout never fires at these wedges — verified in four separate
  rounds. The sweep is an ordinary user-mode process, so if it cannot even time out and
  terminate its child, it is not running either; the box is dead, not the harness waiting.
  A few `services.exe` restarts follow the wedge and then the serial goes silent for good, and
  the wedged child emits no test output at all. Unlike the `kernel32_apitest` cluster, the
  PREDECESSOR differs every time (`_wcsupr`, `atan`, `sqrt`, `strtoul`), so this is not the
  blame-the-next-one artifact. Worth chasing as ONE investigation into process
  creation/teardown rather than as per-subtest quarantine entries — note `msvcrt` is fully
  translated, so our Rust CRT is in the frame alongside the kernel's process paths.

- **`cmd_apitest` wedges the guest — three of its six subtests, reproducibly. OPEN**
  (2026-09-23). `attrib`, `exit` and `pushd` each stop the apitest sweep dead; one boot sat
  silent for 77 minutes after `[APITEST-SWEEP] launch cmd_apitest.exe attrib` with QEMU alive
  and the serial not growing. For `pushd` the sweep's own 120s per-subtest timeout DID fire and
  terminated the child (`[EXIT-THR] image=CMD_APITEST.EXE exit_status=0xdead`, which is
  sweep.c's `TerminateProcess(.., 0xDEAD)`), and then the sweep still never printed its
  `TIMEOUT`/`exit` line — so at least that one wedges the sweep PARENT, not only the child.
  Plausible shared cause with the two quarantined `iphlpapi GetOwnerModuleFrom*Entry` stalls:
  a grandchild inheriting the pipe's write end, so the pump never sees EOF (`cmd_apitest`
  spawns `cmd.exe`; the iphlpapi tests talk to services). That is an inference from the shape,
  not observed. All five are quarantined at subtest granularity so the other ~60 suites can be
  characterised.

- **`msvcrt log10(0.0)` returns a large finite negative instead of `-Inf`. OPEN**
  (2026-09-23, found by the apitest verification sweep). Exact values, from the test's
  own output: `log10(0.0)` and `log10(-0.0)` both return `0xffe1ccf385ebc8a0`
  (approximately `-1.0e308`) where the expected bit pattern is `0xfff0000000000000`.
  Both signed zeros give the identical wrong answer, so the zero case is not being
  special-cased to infinity at all -- it looks like a finite stand-in for `-HUGE_VAL`
  rather than a sign or rounding problem. `log10.c:49` in the apitest is the assertion.
  Separate from, and simpler than, the wedge that follows it (below).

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

- **`umkm_apitest SystemCall` BUGCHECKs 0x1E at PC=0 — the user-mode callback
  dispatch jumps through a NULL pointer. ROOT-CAUSE LOCATED, fix pending**
  (2026-09-23, round 2 of the verification sweep).
  **Observed:** `BUGCHECK 0x0000001E (0xffffffffc0000005, 0x0000000000000000,
  0xfffff88004613a50, 0x0)`. By this tree's convention the second argument is the
  faulting PC, so the PC is **zero** — a jump/call through a NULL pointer, not a data
  access. It fires immediately after the subtest's DLL init, with no output from the
  test itself. The third argument is a win32k address.
  **What the test does** (`modules/rostests/apitests/umkm/SystemCall.c`): on amd64 it
  issues win32k syscall `0x1000` *deliberately without user32.dll loaded*, having
  installed a vectored exception handler, and expects the resulting
  `KiUserCallbackDispatcher` attempt to raise an exception in USER mode that the VEH
  catches (`ok_eq_ulong(g_HandlerCalled, 1UL)`). So an exception here is the test's
  intent; taking it in KERNEL mode is ours.
  **The guard that should have caught it, and its hole:**
  `ntoskrnl-rust/src/ke/amd64/usercall.rs` already has a check added for precisely this
  scenario, whose comment reads "If user32.dll hasn't loaded yet,
  PEB->KernelCallbackTable is NULL and KiUserCallbackDispatcher will ACCESS_VIOLATION
  trying to call through it." It returns `STATUS_UNSUCCESSFUL` when
  `PEB->KernelCallbackTable` is NULL — but it is wrapped in `if !teb.is_null()`, so a
  NULL TEB **skips the guard entirely** and proceeds to dispatch. Separately, the
  pointer actually loaded into the trap frame is a different one:
  `CallbackTrapFrame.Rip = KeUserCallbackDispatcher`, and that symbol is defined as
  `static mut KeUserCallbackDispatcher: PVOID = null_mut()`
  (`ntoskrnl-rust/src/ke/procobj.rs:177`), populated later during init. Nothing checks
  it before it becomes `Rip`.
  **Inferred, not yet measured:** which of the two holes fires here. The discriminating
  measurement is cheap — print `KeUserCallbackDispatcher` and the TEB pointer at that
  call site on this boot. Do that before fixing, because "check the other pointer too"
  and "the guard is being skipped" have different fixes and only one of them is real.
  **Why it matters beyond this test:** a NULL `Rip` handed to `KiUserCallbackExit` is
  unrecoverable under `USE_DUMMY_PSEH`, and any win32k callback raced against user32
  load takes the same path.

- **`msvcrt_apitest log10` HANGS (120s child timeout) but does not stop the sweep.**
  On the verification sweep it was launched, hit the sweep's 120s cap, was terminated,
  and the sweep carried on to 229 completed subtests. So it is a hang plus the wrong
  `log10(0)` result above, not a crasher.

- **THE SELECTION CRITERION FOR THE 0x1E UN-QUARANTINE BATCH WAS TOO COARSE**
  (2026-09-23). Commit 25c0c884afa6 un-quarantined 13 entries on the grounds that they
  were recorded as `BUGCHECK 0x0000001E`, which is what the probe-then-raw-access class
  produces. Round 1 of the verification sweep re-crashed at `powrprof_apitest.exe`
  with `0x0000001E (0xffffffffc0000047, ...)` -- stop code 0x1E, but exception code
  **0xC0000047, not 0xC0000005**. The probe-then-deref class is *always* an access
  violation (0xC0000005); 0x1E is merely KMODE_EXCEPTION_NOT_HANDLED and says nothing
  about which exception. So `powrprof` was never a candidate for that fix, and the
  quarantine file's habit of recording "BUGCHECK 0x0000001E" without the argument list
  is what made the batch look homogeneous when it is not.
  **Fix the record, not just this entry:** quarantine comments should carry the full
  bugcheck argument tuple, because the first argument is the discriminator and the stop
  code alone is a category containing everything.

- **`user32_apitest GetUserObjectInformation` triggers BUGCHECK 0xF4
  (CRITICAL_OBJECT_TERMINATION). OPEN** (2026-09-23). `P4 = ntoskrnl.exe+0x198FF0`. A
  critical process died; distinct from the ScrollDC crash above in both bugcheck class and
  faulting module, so `user32_apitest`'s failures are genuinely independent bugs rather than
  one suite-wide cause — which is why it is quarantined per-subtest and NOT as a suite.

- **The probe-then-raw-access class in win32k is CLOSED except two sites:
  `scan_probe_then_deref.py` reports 2 leads, both the same defect** (2026-09-26, measured on
  the merged tree). Two lanes worked this class in parallel and their counts have to be read
  together: 108 syntactic-`*p` leads were cleared across 31 files on 2026-09-23; fixing the
  scanner's blind spots then opened the bulk-copy and interprocedural half (165 leads, a
  further 26 files); the auto-fixer took its share down to 69 refusals and the hand sweep took
  the rest to 0 on its own scanner. Re-running the merged scanner over the merged tree gives
  the real number: **2**, and they are the ime atomics below. Earlier "0 leads" and
  "69 remaining" in this registry were each true of one lane's tree and are superseded by that
  measurement. All three arches build and boot to the desktop (`_tWinMain entered` +
  `shell ready`).

  **The last two, the ime atomics, are FIXED (2026-09-26).** ime's `nCntInIMEProc`
  `InterlockedIncrement`/`Decrement` on a user counter had a `_SEH2_TRY` per access in the C,
  and no protected primitive could express them: an atomic RMW routed through
  `KmProtectedCopyMemory` stops being atomic. `KmProtectedInterlockedAdd` now sits beside it —
  native SEH in `ntoskrnl/kmsafecopy.c` on amd64/arm64, and on i386 a second extable key (the
  `lock xadd`) in `ke/i386/safecopy.rs`. Its self-test twin prints
  `[KMSAFECOPY] fault-tolerant interlocked add: valid=1 landed=1 invalid_caught=1 (PASS)` on
  all three arches, and `scan_probe_then_deref` reports 0 leads.

  Two of the scanner's own numbers along the way were wrong in the direction that reads as more
  work, not less, and both are pinned by tests now: `RtlCopyMemory` was reported by both the
  direct and the interprocedural rule (281 rows for 165 defects, and 281 got quoted as the
  workload), and the `addr_of_mut!` skip ran before the taint-end check, so sites fixed with the
  standard `p = addr_of_mut!(local)` idiom kept reporting — including an already-correct
  `NtUserClipCursor`. Details and the batching hazard (`RtlCopyMemory` is safe to rewrite
  mechanically, `copy_nonoverlapping` is NOT — reversed arguments and element counts) are in the
  field manual under the probe-then-raw entry.

  Three sites were double fetches rather than merely unprotected, and are the part worth
  re-reading: `NtGdiCreateDIBSection` validated user memory with a length obtained by WALKING
  that same user memory (`DIB_BitmapInfoSize`); `NtGdiSetDIBitsToDeviceInternal` handed raw
  pixel bits to `IntGdiCreateMaskFromRLE`, which walks an RLE stream; and
  `NtGdiCreateDIBitmapInternal` forwarded a raw `pbmi` to a callee that dereferences it outside
  the probe — a hole **upstream has too**, so not a translation divergence.

  This class got worked down by TWO lanes independently, in the same week, without either
  knowing: upstream-sync's `21b349ccb63` ("70 more probe-then-raw-copy sites") and the other
  lane's `66fa9466bbc` (62 sites) overlapped heavily and collided as a merge conflict in
  `message.rs`/`stretchblt.rs`/`winpos.rs`, where both had written the same `capture_from_user`
  call with different line wrapping. Resolved in master's favour at every conflicting site,
  then re-scanned to prove nothing unique was dropped. **The duplicated effort is the lesson,
  not the merge:** a scanner that prints a lead list is an invitation for two lanes to work
  it at once, and nothing in the list says who holds it. The three BUGCHECKs above were NOT
  duplicated -- `NtUserFlashWindowEx`, `NtUserGetKeyboardLayoutName` and the two
  `NtUserCallOneParam` aliases were untouched on master -- which is the useful signal: the
  reproducer-driven sites and the list-driven sites barely intersect.
  The mechanization (`tools/fix_probe_then_deref.py`):
  `tools/fix_probe_then_deref.py` is the counterpart to the scanner. It never invents an
  error path -- it replays the probe's OWN failure block, which is the only reason a rewrite
  of 62 kernel syscall entry points is safe to automate at all: no new semantics are
  introduced anywhere. What it REFUSES is the part worth reading, and each guard is a wrong
  rewrite it emitted first (three of the four BUILD CLEANLY and are silently wrong on the
  error path):
  the positive form `if NT_SUCCESS(s) { <copy> }` has no failure block -- its body IS the
  copy; a failure block belonging to an EARLIER probe is the wrong error path, not a smaller
  one; a block whose transfer predates work the site now depends on (the tell is a reassigned
  status or an acquired resource, NOT line distance -- distance refused one out-parameter of
  `NtUserGetLayeredWindowAttributes` while fixing the two above it); and a multi-line probe
  inside the condition, where the brace scan scoops the probe's arguments up as the error
  body. Pinned in `tools/test_fix_probe_then_deref.py`, one test per wrong rewrite.
  Leads the fixer refuses are listed rather than silently dropped; each needs a human to
  decide what its cleanup does, and at most of them the answer is
  `Status = STATUS_ACCESS_VIOLATION` plus fall-through.

- **winlogon stops dead after a guest exits, and a 60-SECOND WaitForSingleObject timeout
  never fires. OPEN, and it invalidates the amd64 `--ladder` verdict** (2026-09-21).
  Signature: the kernel prints `[EXIT-THR] image=marshal32.exe exit_status=0x600d` — the
  guest PASSED — but winlogon's own `[WINLOGON] marshal32.exe exit = 0x600d` never
  appears, no later guest is launched, and `ladder.check` then reports the eight
  remaining guests as "never reported a verdict". Measured over a 956-second boot: the
  machine stays ALIVE the whole time (the netstack self-tests keep running and logging
  afterwards), so this is winlogon wedged, not the VM dead or starved.
  **The load-bearing detail is the timeout.** `TryStartWow64Marshal` waits
  `WaitForSingleObject(Pi.hProcess, 60_000)`; more than 500 seconds elapsed after the
  guest exited and it never returned, so the anomaly is not "the process did not signal"
  — it is a bounded wait that does not time out. Alongside it, something sends
  `WM_ENTERIDLE` to a thread `IsThreadSuspended` calls suspended, about 2.4 times a
  second forever (1202 sends in the tail); if that thread is winlogon's, "suspended" is
  the truth and the question becomes who suspended it.
  Same predicate as the console hang above, which is either a coincidence or the link.
  Diagnosis notes so the next attempt does not re-walk this: it is NOT host starvation
  (three earlier boots were misread that way — by rate all boots run 27-39 serial
  lines/s, and doubling the drain from 470s to 956s bought 670 more lines, not more
  progress), and it is NOT a tight spin (1202 sends in ~500s is idle, not CPU-bound).
  A boot at 2026-09-21 00:45 ran the same guests 11/11, so it is recent; the amd64 media
  changed only by winlogon.exe between the two, which is suspicious but unproven —
  nothing in that diff runs before marshal32.
  **Rate (2026-10-04):** 1 miss in 25 queue-batch gates (04:11-15:09, `smoke-amd64-a1`
  serial, `[WINLOGON] marshal32.exe exit =` present or not). The miss (gate
  `20261004-145947-0qwjkolk`) held master as LADDER_FAIL beside a real DIFFTEST_FAIL; a
  lone LADDER_FAIL with this signature is this entry, not the batch under test.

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

- **A winetest's child processes each hang for 30s on bare i386. OPEN** (2026-09-21).
  `class.c:1252` spawns `<exe> class <classname>` fifteen times with
  `bInheritHandles=FALSE` and waits; every wait times out
  (`winetest_wait_child_process`, 30s each) and is scored as one failure. Reached only by
  the NATIVE half of the winetest A/B, so it is not a WoW64 bug. Note the child gets no
  console and no inherited std handles, and winlogon launches the parent
  `DETACHED_PROCESS` — so before blaming CreateProcess, re-run the native control WITHOUT
  DETACHED_PROCESS (a console is legal there; it is only the WoW64 guest that cannot
  create one). That is a one-line experiment and it also A/Bs the console bug below.
  *i386-retirement: moot once the native i386 kernel is removed (the native-i386 half only; the WoW64 half is not affected).*

- **`ExPools` on arm64 intermittently drops one assertion under load, and it can eat a
  whole merge-queue submission. UNOWNED** (2026-09-20). Signature:
  `ExPools: pass 14 -> 13 (dropped)`, the extra failure being `assert ExPools.c:181` —
  the check that a `ExAllocatePoolWithQuotaTag(PagedPool|...)` allocation comes back
  `PagedPool` rather than promoted to `NonPagedPoolMustSucceed`. The test's own comment
  says "Vista+ promotes the memory allocation", i.e. **the assertion is memory-pressure
  sensitive by construction**, and the conductor runs three arches building and booting
  at once. Frequency across saved artifacts: **8 runs at pass=13 vs 101 at pass=14** (~7%).
  It is NOT new and NOT caused by whatever lane it rejects — the same signature appears in
  four earlier batches (2026-09-19 11:57, 12:06, 19:20 and 2026-09-20 00:29) that all
  **landed green**, having been retried away.
  **THE HEURISTIC IN THE ENTRY ABOVE HAS A FAILURE MODE, and this is it.** That entry says
  a failure whose signature is IDENTICAL across attempts is by definition not a flake.
  Here all three retries produced byte-identical `pass=13 fail=5`, which reads as
  deterministic — but the load condition *persisted across the whole batch*, so the retries
  never sampled a different environment. Retry-vs-retry cannot discriminate a
  load-sensitive assertion. **The discriminators that do work** are cheap and were what
  settled it: re-run the identical merged tree somewhere quiet (gave pass=14, ratchet
  holds), and grep the artifact history for the same signature
  (`grep -rl '^ExPools OK pass=13' /tmp/vibeos-cli/*/kmtest-results.txt`) to see whether it
  predates the change. Do both before either resubmitting *or* believing a lane is at
  fault.
  RESOLVED 2026-09-20 — and it was never pool promotion. The test reads the pool header
  through its own `POOL_HEADER` in `kmtests/include/kmt_test_kernel.h`, which gated the
  64-bit layout on `_M_AMD64` while ntoskrnl's own copy (`mm/ARM3/miarm.h`) gates on
  `_WIN64`. **On ARM64 the kernel wrote the 64-bit header and the test read the 32-bit
  one** — wrong field widths, wrong offsets, wrong union member — so
  `KmtGetPoolTag`/`KmtGetPoolType` returned garbage that moved with heap layout (`PoolType`
  was 2 on a quiet box and 0x54 under load; neither is a valid POOL_TYPE). Fixed by gating
  on `_WIN64` to match the kernel. ExPools went **14/4 -> 17/1** on arm64, now identical to
  the amd64 baseline, and IoDeviceObject 180/9 -> 184/5 and ExCallback 12/1 -> 13/0 came
  with it — those three are exactly the kmtests that call the pool helpers. Baseline
  hand-edited for those three rows only; a `--write-baseline` reseed was tried first and
  REVERTED because it deletes this file's provenance comments and banks unrelated bistable
  rows from one sweep, which the baseline's own header warns about.

- **Two more load-sensitive tests that impersonate lane failures. UNOWNED** (2026-09-20).
  Same class as the entry above, logged so the next person does not re-diagnose them.
  `tests/qemu/cli/test_cli_units.py::test_hostlock_announce_pair_on_queued_acquire` drives a
  real `threading.Timer(0.8, ...)` release mid-wait and asserts WAIT+ACQUIRED both print; run
  inside a gate that is itself saturating the host, the announce never happens and it fails.
  Seen in 3 gate runs (2026-09-19 11:22, 2026-09-20 01:23 and 12:32), i.e. it predates any
  one lane. `tests/qemu/cli/test_recordreplay.py::test_trace_position_finds_the_process_reading_the_trace`
  is the other: ~4 minutes of process scanning, fine standalone, times out under parallel
  load. **Both pass standalone**, which is the cheap discriminator — run the single test
  before believing a lane broke it.

- **Stale vendored trees: Mbed TLS and FreeType DONE; libtirpc RETIRED; adns being retired.
  UNOWNED** (2026-09-20, re-verified against the tree 2026-12-04). Read
  `tools/vendored.py --emit`'s BEHIND UPSTREAM section, not this line: it is generated
  from `vendor.yaml`, and this entry went stale the day it was written.
  ~~Mbed TLS 2.16.11 (EOL 2021) behind bcrypt and schannel~~: BUMPED to **3.6.7 LTS on
  2026-09-20**, a pure upstream drop (`modified: no`); `vendor.yaml`'s review has the
  three phases. Re-checked 2026-12-04: `build_info.h` says 3.6.7, the schannel glue
  uses no `*_ret` or `*_internal.h` API, and `schannel-tls-difftest` (a real TLS 1.2
  handshake through the genuine backend) passes 5/5.
  ~~FreeType 2.10.4 -> 2.14.3~~: BUMPED 2026-12-04 by the CRT lane (d82b724a354): a re-derived
  port of the fifteen `__REACTOS__` files, graded before and after on all three arches by smoke
  plus the fontgrade payload (gdi32/uxtheme apitests and winetests, 101 subtests) against a
  measured noise floor, with no change outside it, and no glyph change in the screenshots.
  `docs/engineering/archive/freetype-2.14-plan.md` has the account.
  **adns is being RETIRED, not bumped** (user decision 2026-12-04): every adns with the 2017
  parser fixes (1.5.2+) is GPLv3+, and dnsapi links it statically, so dnsapi gets a Rust stub
  resolver instead (OWNED by research, `docs/engineering/active-lanes/dns-resolver-plan.md`). Until it
  lands, 1.0 stays live; its `adns_writev` leak of uninitialized stack onto every TCP query
  is fixed in place (`d82d4703d15`). ~~libtirpc 0.2.1 -> 1.3.8~~: RETIRED with its only consumer, the
  ms-nfs41-client stack (`cad8926996c`, upstream-sync). libxml2 is one minor line behind by policy (needs
  kernel32's import lib at `VERSION 600`); Mesa 2.6 is frozen on purpose.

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

- **The hang-capture symbolicator resolves against the WRONG IMAGE — a TOOL path, not just
  the hand path. UNOWNED** (2026-09-19). The kernel-symbol entry below says the helper fix
  "does not close the hand path". It does not close this tool path either. An i386
  conformance hang wrote, into `summary.json` itself:

        CPU#0 0x80211b45 -> 0014bb45    XHF_NOEXECUTE+310085    -

  An offset of 310,085 bytes past a symbol is not a resolution, and `XHF_NOEXECUTE` is not a
  kernel symbol — yet it is presented in the same field, same format, as a real answer. This
  is the entry below's own warning ("the wrong answer is PLAUSIBLE, not empty") arriving
  through a tool rather than a person, which is worse: a human reading `summary.json` has no
  cue to distrust it. Found by the lane that owned the hang, after being warned off the hand
  version of the same trap. **Anything that symbolicates a guest PC must resolve against
  `ntkrnlmp.exe`** — the booted image — and the conformance hang capture evidently does not.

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

- **Dropped `_SEH2_EXCEPT` in LPC — FIXED 2026-09-20 across all six files; a partial
  second pass remains.** Every `ProbeFor*` + capture site in `lpc-rust` whose C handler
  was plainly `return _SEH2_GetExceptionCode()` now goes through the validate-first
  substrate: `port.rs`, `reply.rs` (R1/R3/R4/R5/R8), `create.rs`, `complete.rs`,
  `connect.rs`, `send.rs`. Both arches boot 11/11 on the WoW64 ladder, which is a real
  test of this code rather than an adjacent one — every CSR call in the system goes
  through `NtRequestWaitReplyPort` and `NtSecureConnectPort`.

  **`tools/scan_dropped_seh_pairs.py` now gates the class at ZERO**, with a control in
  `test_scanner_controls.py`. It is the cohab-flip half that `scan_dropped_probes`
  structurally cannot see: that one reads the commented-out C rustconv leaves inline in
  the same `.rs`, and a cohab flip puts the two sides in different files. It caught its
  author's own omission — `connect.rs` was audited and then never converted, and the
  scanner is what noticed.

  **STILL OWED (second pass): the sites whose C handler does CLEANUP or falls through.**
  `reply.rs` R2/R6/R7/R9, `create.rs` C5, `connect.rs` #8/#9/#10, `complete.rs`'s copy and
  write-back, `send.rs` :522/:843/:1000. These are not mechanical: `reply.c:644`'s handler
  assigns `Status` and falls through to a pool-free and an `LpcpLock` release, so a naive
  `return Err` leaks the message AND leaves the lock held. Also owed:
  `LpcpVerifyMessageDataInfo` walks past the probed region and is documented in-place as
  unprotected, with a note on why blanket-probing `TotalLength` is the wrong fix.

  *Original filing, kept because it is why the entry existed:* **UNOWNED, VERIFIED**
  (2026-09-19). Found by generalising the research
  lane's `MiDoPoolCopy` discovery (below) into a tree sweep. `ntoskrnl/lpc/*.c` is
  commented out in `ntos.cmake:211-217`, `lpc-rust` is linked into `kernel-rust`, so the
  Rust IS the shipping LPC. Side-by-side at the same site:

        C   reply.c:205   if (PreviousMode != KernelMode) {
                            _SEH2_TRY { ProbeForRead(...); Captured = *(volatile ...)ReplyMessage; }
                            _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
                              { _SEH2_YIELD(return _SEH2_GetExceptionCode()); } }
        Rust reply.rs:249 if previous_mode != 0i8 {
                            ProbeForRead(...);
                            captured_reply_message = *(ReplyMessage as *const PORT_MESSAGE); }

  `NtReplyPort` (`reply.rs:236`) is `#[no_mangle] extern "system"` — a syscall entry point.
  The C returns the exception code to the caller; the Rust lets `ProbeForRead` raise into
  nothing. **Any unprivileged user process passing a bad `ReplyMessage` crashes the
  kernel.** Far wider reach than the MM case, which needs a cross-process write. (The
  `volatile` on the capture read was also dropped — separate and minor, but same site.)
  **Verified: `reply.rs` only.** Five more LPC files show the same shape and are NOT
  individually confirmed: `send.rs`, `connect.rs`, `complete.rs`, `create.rs`, `port.rs`.
  Nothing in the whole `lpc-rust` crate matches any catch idiom (`probe::`,
  `Result<_, NTSTATUS>`, `catch_unwind`, `_SEH2`).
  Fix is the same validate-first `probe.rs` idiom `dummy-pseh-verdict.md` prescribes.

  **On the sweep, because the method matters more than this one bug.** The research lane
  proposed the tell "an unreachable error path is the fingerprint of a deleted handler"
  (`_FailedInProbe` set, reset, then tested) and hoped it would find the rest of the class.
  Implemented, it finds **only `virtual.rs`** — and the reason is worth keeping: that
  fingerprint exists only where the C happened to use a *flag*. A dropped handler that
  guarded a plain `return` leaves no trace at all, which is exactly the LPC shape. A naive
  version of the flag sweep also produced 8 false positives, because `X = 1` in an `if`
  arm and `X = 0` in the `else` arm looks identical to set-then-reset unless you reject any
  brace between them (fastfat `RecursiveClose` is the clean example).
  What DOES generalise: **pair each C file containing `_SEH2_EXCEPT` with its translated
  `.rs`, and flag the ones whose Rust can raise (`ProbeForRead`/`ProbeForWrite`/
  `ExRaiseStatus`/`ExRaiseAccessViolation`) with no catch idiom.** 19 hits, of which the
  same-subsystem ones are the real leads; basename matching mis-pairs the rest
  (`fastfat/create.c` to `lpc-rust/create.rs`), so read the pairs before believing them.
  Still to triage from that list: `mm/section.rs`, `cc-rust/copy.rs`, `win32k-rust`
  {`class`,`hook`,`desktop`}`.rs`. **This wants to become a real scanner** — it is a
  source-only check that needs no boot, and it is currently a shell one-liner in a commit
  message, which is the definition of a rule that will be forgotten.

- **`NtWriteVirtualMemory`/`NtReadVirtualMemory` BUGCHECK instead of returning
  STATUS_ACCESS_VIOLATION — a dropped `_SEH2_EXCEPT` in the Rust MM translation**
  (found 2026-09-19 by `research`, via the new `spawn32` WoW64 guest). `virtual.c:876`
  wraps both probes in `_SEH2_TRY { … } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) { Status =
  _SEH2_GetExceptionCode(); }`. The Rust port kept the body and **dropped the handler**, at
  four probe sites across `MiDoMappedCopy` and `MiDoPoolCopy`
  (`ntoskrnl-rust/src/ARM3/virtual.rs`, around lines 842/869 and 961/986). `ProbeForWrite`
  raises via `ExRaiseAccessViolation()`, nothing catches it, and the machine takes
  **BUGCHECK 0x1E (`c0000005`)** — KMODE_EXCEPTION_NOT_HANDLED — where the contract is to
  return a status.
  **Reproduced on amd64**, deterministic: `ProbeForWrite` (`ex-rust/src/exintrin.rs:267`)
  called from `MiDoPoolCopy` (`virtual.rs:987`). Repro is
  `VIBEOS_WOW64_SPAWN=1 tools/fex/build-hello-compute.sh` then an amd64 `smoke --ladder` —
  the guest is opt-in precisely because it kills the boot.
  **NOT a WoW64 bug**, despite how it was found: any caller writing into another process
  with a bad target address and `PreviousMode != KernelMode` reaches the same sites. A
  32-bit guest's `CreateProcess` was simply the first thing in the tree to do it, and it
  gets there only AFTER `NtCreateProcessEx` has already succeeded.
  **The tell, for finding the rest of this class:** a recovery branch that nothing can
  reach any more. Here `_FailedInProbe` is set to 1, the probe runs, it is set back to 0,
  and a later `if Status < 0 && _FailedInProbe != 0` tests a state no line between them can
  now produce. **An unreachable error path is the fingerprint of a deleted handler**, and it
  is visible in the Rust alone without diffing the C.
  **PROBE HALF FIXED 2026-09-19 by `research`; the LOCK half is still open and is now what
  this entry tracks.** All four probe sites moved to validate-first
  `ntkrnl_sys::probe::probe_user_buffer` (`Result<NTSTATUS>`), which also makes the
  `if _FailedInProbe != 0` branch reachable again — setting `Status` is exactly what the
  deleted handler did, so the C's discriminator between "probe failed" (return the code)
  and "copy faulted" (`STATUS_PARTIAL_COPY`) works once more.
  **The copy needed fixing too, and the tree PROVED it rather than my predicting it.** With
  only the probes converted, the same BUGCHECK 0x1E came back one frame along, now inside
  `memcpy` — because the C's TRY also wrapped `RtlCopyMemory`, and a range check proves
  where a buffer IS, never that it stays mapped. All three copies now go through
  `ntkrnl_sys::probe::safe_copy_raw` (`KmProtectedCopyMemory`, genuinely fault-protected on
  x86_64/aarch64/x86). Leaving `_FailedInProbe` at 0 on that path is what selects the C's
  copy-faulted arm over its probe-failed one.
  **Verified end to end on amd64:** zero bugchecks, and the third `NtWriteVirtualMemory`
  into a child process now returns **`8000000d` (STATUS_PARTIAL_COPY)** — exactly the C's
  `MiGetExceptionInfo`/`HaveBadAddress` arm, the branch that had been unreachable. A
  syscall that killed the machine now returns a status.
  **And restoring that path immediately exposed a SECOND bug in the same three lines:**
  they returned `0xC000009B`, which is `STATUS_DFS_EXIT_PATH_FOUND`, not
  `STATUS_PARTIAL_COPY` (`0x8000000D`) — the numeric neighbour of
  `STATUS_INSUFFICIENT_RESOURCES` (`0xC000009A`) used a few lines above. It was invisible
  while the path was dead code, and while it was live it made a caller report
  `ERROR_PATH_NOT_FOUND` for a memory fault. `ntkrnl-sys::base` now has a named
  `STATUS_PARTIAL_COPY`; the guest reports `ERROR_PARTIAL_COPY` (299). `vibeos-cli check`
  passes both before and after, so `scan_invented_constants` does not catch a wrong bare
  hex in an `as NTSTATUS` cast.
  **FIXED 2026-09-25:** `MiDoMappedCopy` now calls `MiProbeAndLockPagesStatus`, the
  status-returning body of `MmProbeAndLockPages` (the export still raises). Its page touch is
  fault-protected (it had been a bare, non-volatile read), and two `MmAccessFault` failure
  paths no longer release the PFN/working-set lock a second time. appstorm's stack dumper
  bugchecked amd64 through this; `tools/payloads/rpmprobe` pins it on amd64 and i386.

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

- **54 i386 crates build on an SSE/ABI combination rustc is phasing out — OPEN, latent,
  TRIPWIRE-GUARDED** (2026-09-13, research lane; tripwire 2026-10-08). They pass `-C target-feature=-sse,-sse2` while targeting the
  BUILTIN `i686-pc-windows-gnu`, whose spec declares `rustc-abi: x86-sse2`. Both the pinned
  stable (1.92.0) and the pinned nightly (2025-12-14) emit: *"target feature `sse2` must be
  enabled to ensure that the ABI of the current target can be implemented correctly … this was
  previously accepted by the compiler but is being phased out; **it will become a hard error in
  a future release**"* (rust-lang#116344). **Not broken today and not urgent — the trigger is a
  toolchain bump**, which is exactly when it will fire, and the pin exists so bumps are
  deliberate. Verified: 55 CMakeLists carry the flag and **all 55** use the builtin triple, none
  the custom `i686-kernel.json`. The fix already exists in-tree: that json sets
  `rustc-abi: x86-softfloat`, which is the sanctioned way to disable SSE on i386, and the kernel
  `*-cargo` cells are on it. **Answered 2026-09-13 by reading the link graph, which kills the
  obvious remedy:** at least 52 of the 55 genuinely need SSE off, so "split by KIND and let
  user-mode drop the flag" buys almost nothing. 42 are plainly kernel-side
  (`drivers/`, `hal/`, `ntoskrnl/`, `win32ss/drivers|reactx`). Ten more are `sdk/lib/*` STATIC
  LIBRARIES whose kind is decided by their consumers, not their path — `ntoskrnl/CMakeLists.txt:89`
  links `csq arbiter cmlib ntlsalib rtl`, so those land inside the kernel image and must be
  no-SSE however user-ish `sdk/lib/rtl` looks. **Classifying these by directory is the wrong
  oracle**; the question is link-graph reachability into a kernel PE. Only `concfg`, `msvcrt`
  and `ucrtbase` are candidates for simply dropping the flag (no kernel-side consumer found);
  ucrtbase DID drop it (2026-10-03, for the `libm` crate -- see its CMakeLists).
  So the fix for the other 52 is the softfloat ABI the kernel json already carries, not a KIND
  split.
  **Re-derived from the live tree 2026-10-08 (research lane):** still latent, now with a
  tripwire. The one-command check was run — `rustc 1.92.0 --target i686-pc-windows-gnu
  -C target-feature=-sse,-sse2` on a trivial crate still **warns and exits 0**, so nothing is
  broken. The count is now **54** CMakeLists (ucrtbase dropped out as noted); all 54 verified to
  pair the flag with the builtin triple and none with a json. The feasibility of the "move to
  the softfloat json" remedy was pinned as fact, not inferred: a custom json needs cargo to
  rebuild `core`, i.e. `-Z build-std` = **nightly** (`gcc.cmake:789`,
  `ntoskrnl-cargo/build-and-test.sh:43`). The 54 build on **stable** via
  `cargo build --target i686-pc-windows-gnu` + `RUSTFLAGS` (per-CMakeLists `add_custom_command`,
  not `add_cargo_module`), so the migration is: convert each into a build-std cargo cell on a
  softfloat json — the model the i386 `*-cargo` cells already use. That is a large,
  nightly-widening change for no live bug, hence **deferred by design** until the warning
  becomes an error. A 54-crate migration is NOT warranted while rustc only warns.
  **Tripwire landed** so the bump cannot break i386 silently: `tools/scan_i386_sse_abi.py` +
  `tools/test_scan_i386_sse_abi.py`, wired into `check-tooling`. It compiles the exact doomed
  combo and, the moment the pinned rustc turns rust-lang#116344 into a hard error, fails the
  land preflight with ONE actionable message (the migration recipe + the full crate list)
  instead of 54 cryptic build errors. Run `python tools/scan_i386_sse_abi.py` any time for the
  current verdict (`OK_LATENT` / `TRIPPED_HARD_ERROR` / `ABI_CHANGED`) and `--list` for the 54.
  *i386-retirement: RE-SCOPE when the native i386 kernel is removed: drivers vanish, so only the user-mode i386 cells keep the `-sse,-sse2` combination.*

- **2026-10-06: x86-64 apps run on arm64 — the x64 ladder is at parity with the x86 one
  (BTCpu64 M2).** All ten 32-bit ladder sources, rebuilt for x86-64, plus `hello64`, exit
  `0x600D` under FEX on arm64 (`/tmp/vibeos-cli/20261006-020111-v3xu401s-smoke-arm64`, 24
  guests at 0x600D on one boot with the 32-bit ladder) AND natively on amd64, the oracle. They
  run on the guest's OWN amd64 ntdll, loader and system DLLs (staged into `sysamd64`), so this
  is real Win32: windows with callbacks and paint, GDI, files and overlapped I/O, IOCP, the
  registry's 64-bit view, sockets, guest SEH through `.pdata`, threads, runtime codegen, and
  process creation. Real bugs fell out on the way, none of them in FEX:
  rtl-heap's arm64 `HEAP_ENTRY` field order (never heap.h's; invisible until two ntdlls shared
  one process heap), `wow64-closure.py` choosing stripped twins by bare name (it shipped an
  i386 kernel32 into the amd64 set), and the x64 ladder launching on winlogon's desktop -- all
  fixed -- plus arm64 `RtlRaiseException` resuming inside itself when a handler continues,
  registered OPEN below (two fixes each tripped an smss SEH probe and were reverted). Graded where the media carries them (`STAGED_LADDER`).
  What is still owed is in the design doc's "Status" section (APCs into a guest thread,
  `NtCreateThreadEx`, thread exit cleanup).

- **2026-10-05: x86-64 code runs on arm64 (BTCpu64 M1).** `hello64.exe`, a plain amd64 PE,
  exits `0x600D` on arm64 under FEX in 64-bit mode
  (`/tmp/vibeos-cli/20261005-223205-ztl4mr2p-smoke-arm64`) AND natively on amd64
  (`/tmp/vibeos-cli/20261005-224925-gh3n_tri-smoke-amd64`), the same binary graded on a JIT
  host and a native one. It proves long mode, GS = the shared native TEB, the PEB, and a raw
  `syscall` (`NtClose(NULL)` -> `STATUS_INVALID_HANDLE`) forwarded to the arm64 kernel by
  register shuffle alone. This is Fork B of `docs/engineering/wow64-x64-guest-design.md`: ntdll
  diverts an amd64 main image to `wowx64.dll` (new, Rust), which drives `libwowx64fex.dll`
  (new, `tools/fex/wowx64fex`: FEXCore linked out of tree, `vendor/fex` untouched) through our
  own BTCpu64 contract (`sdk/include/reactos/wowx64/btcpu64.h`). `hello64` is in the graded
  ladder (`tests/qemu/cli/ladder.py`), so `pi4 --ladder` grades it on the A72 too. The 32-bit
  ladder stayed green on both arches. **Next (M2):** the guest's own amd64 ntdll and loader, so
  a guest with imports runs. Owed list: the design doc's "M1 status" section.

- **2026-10-04: x86 guests run under FEX on a real Raspberry Pi 4.** The FEX arm64 media
  (`VIBEOS_FEX=1`, MP kernel, Cortex-A72 x4) netbooted to the desktop and ran the whole ladder:
**13 of 14 x86 guests pass** plus `fexprobe` — including both stress guests, `lua32` and
  `sqlite32` — with no bugcheck. The one miss is `marshal32`, which hangs in a loopback
  `sendto()` that is a board-side networking bug, not FEX (registry: "Pi 4 (real hardware): a
  loopback UDP `sendto()` never returns"). Run `/tmp/vibeos-cli/20261004-202912-qddv97oj-pi4-boot-arm64`.
  - **FEX takes ~1,200 alignment faults per ladder boot, on the board AND in QEMU.** FEX emits
    `STLR`/`LDAR` for x86-TSO ordering; on ARMv8.0 (the A72 has no LSE2) an unaligned one takes
    an alignment fault (`ESR=0x92000061`, raised as `STATUS_DATATYPE_MISALIGNMENT`, e.g. opcode
    `0x889FFE9F` = `STLR wzr,[x20]`), and FEX recovers it. 1,229 on the Pi; 1,190 in a QEMU
    boot of the same tree (`20261004-204131-hsbqj3g1`), so TCG enforces it too. (This entry
    first said QEMU does not fault and the path "had never run" — an inference from the board
    log alone, refuted by counting the QEMU log.)
  - **What differs on the board is what each fault COSTS.** `ke/arm64/trap.rs`'s `[ALIGN]` decode
    and the `[UEXC]` dispatch dump wrote ~1 KB per fault byte-by-byte to the PL011 inside the
    trap: instant on QEMU's virtual UART, ~90 ms at 115200 baud (computed from the line rate,
    not measured). Now capped: those two codes print in full for their first 32, then as a
    count at each power of two; tripwire `UEXCVERBOSE` restores everything (`133142f2ff9`).
  - **Timed on the board (`pi4 boot --ladder`, `20261004-210344-k4a1c7i7-pi4-boot-arm64`):**
    every guest runs in **1–5 s** launch-to-verdict — `lua32` 2.6 s, `sqlite32` 2.6 s, `gui32`
    4.5 s — and the whole ladder takes 121.6 s, 67.6 s of which is winlogon waiting out the
    hung `marshal32`. Power-on to desktop was 347 s; most of it is sanbooting the 564 MB FEX
    image (a plain arm64 image reached the desktop in ~100 s on 2026-09-26), unmeasured split.
  - **Then 11/11 + all four non-parity guests, fully green, on the board** once netstack stopped
    pending TDI IRPs into a dead engine (`e0674df2c66`):
    `/tmp/vibeos-cli/20261004-221515-_d97sb6p-pi4-boot-arm64`, ladder drained in 61 s.
  - QEMU on the same tree: the ladder was red on `spawn32` (0xBAE4) — a lost-wakeup race in the
    guest itself (it closed the named DONE event before the child opened it), fixed in
    `509f9d7939f`; green UP and `-smp 4` after.

- **A 32-bit guest doing real file I/O BUGCHECKs the arm64 kernel — OPEN** (2026-09-13).
  Found on the first writable-volume run of `sqlite32.exe`, the third-party stress guest
  (`tools/stress/sqlite/build.sh`). Real SQLite creating and writing a database on arm64:

        *** BUGCHECK: 0x0000001E (0xffffffffc0000098, 0xfffff800421cbba4, ...)
        P1 = 0xC0000098 STATUS_FILE_INVALID
        P2 = ntkrnlmp.exe+0x3BBA4 = RtlRaiseStatus+0x44

  KMODE_EXCEPTION_NOT_HANDLED: a kernel path raised `STATUS_FILE_INVALID` with nothing to
  catch it. `NtCreateFile` had already returned SUCCESS on
  `\??\X:\reactos\syswow64\sqlite32.db`, so the file was created and the fault is in what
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

- **`WOW64_TEB32_OFFSET` is hand-rolled in FOUR places — OPEN cleanup** (2026-09-20).
  `ntoskrnl-rust/src/ARM3/procsup.rs:675` (the allocator that defines the layout),
  `ke/amd64/thrdini.rs:235`, `ke/amd64/traphandler.rs` (added by the GDI-batch fix) and
  `win32k-rust/src/wow64.rs`. Each is `const WOW64_TEB32_OFFSET: usize = 0x2000` plus its
  own `(p as *const u8).add(..)`, and each needs its own `// nolint: magic-offset`
  annotation to get past `scan_magic_offsets` — which is the smell: the scanner is being
  told four times that the same thing is fine. It wants ONE typed accessor in `ntkrnl-sys`
  (reachable from both crates) so the layout has a single definition and a single
  annotation. Noticed because the strict deferred lint rejected the fourth copy at
  land preflight; the annotation is the convention the other three already use, so this is
  consistency, not a new exception.

- **A WoW64 guest's thread stacks CANNOT GROW — the guard-page fault reaches the guest and
  kills it. ROOT-CAUSED, NOT FIXED** (2026-09-20). This is the "a random applet dies each
  boot" behaviour, and it was never several app bugs.

  Every applet death is `EXITED = 0x80`, and the fault before it is **`80000001` =
  STATUS_GUARD_PAGE_VIOLATION**, not an access violation:

        guest fault 80000001 eip=7e017b4c -> 32-bit SEH dispatch (esp=01d8ec38)

  A guard-page hit is how a thread stack GROWS: the kernel should commit the next page,
  move the guard down and resume, so the guest never sees it. Instead it is dispatched into
  guest SEH, nothing handles it, it reaches second chance, and csrss terminates the process.
  MEASURED: exactly **3 guard-page faults per ladder boot**, 1-2 dead applets, and a
  DIFFERENT victim each boot (eventvwr / taskmgr / wordpad) — whichever thread happened to
  need more stack. That rotation is why it looked like unrelated app bugs; the uniform 0x80
  was the tell that they all die the same way.

  Same class as the GDI batch bugs above, a THIRD time:
  `MiCheckForUserStackOverflow` (`ntoskrnl-rust/src/ARM3/pagfault.rs`) reads `Tcb.Teb` — the
  **64-bit** TEB — and tests the faulting address against its
  `NtTib.StackBase`/`DeallocationStack`, i.e. the HOST stack. A guest address is never in
  that range, so the test rejects it and returns `STATUS_GUARD_PAGE_VIOLATION`.

  **A direct fix was tried and REVERTED — but the measurement that condemned it was
  CONFOUNDED, and the revert should not be read as a verdict.** Pointing the bounds test at
  TEB32 gave **0 PASS / 16 EXITED** on both of its two boots, which I compared against a
  12-13 PASS baseline and called a severe regression. Three repeat boots on the *unmodified*
  media then produced 13 / 12 / **0 PASS 16 EXITED** — the total wipeout occurs on stock
  master roughly one boot in three, for an unrelated reason (see the CPU-layer entry below).
  Two wipeouts out of two is barely distinguishable from a 1-in-3 base rate; the change was
  reverted on evidence that could not support the conclusion. Re-measure before judging it.
  The reasoning below still stands on its own as a static defect, independently of that run.
  Cause: **nothing ever populates
  TEB32's `DeallocationStack`.** `Wow64pThreadInit` (`dll/win32/wow64/wow64.c`) writes only
  `NtTib.StackBase` (+0x04) and `NtTib.StackLimit` (+0x08); `grep -c DeallocationStack` over
  wow64.c and wow64_manual.c is **0**. The test degenerated to `Address < 0`, the lower
  bound vanished, and `(NextStackAddress - PAGE_SIZE) <= DeallocationStack(0)` never
  tripped — so the handler committed a fresh guard page below ANY guest guard-page fault,
  walking down the address space with no floor. Stashed as `research: BROKEN
  MiCheckForUserStackOverflow TEB32 attempt 2026-09-20`.

  **So this needs a complete TEB32 stack descriptor, not a kernel one-liner.**
  `Wow64pThreadInit` must publish `DeallocationStack`, and the guest stack wants a real
  reserve plus guard page rather than the fully-committed block the initial stack now gets,
  BEFORE the kernel can trust those bounds. Sequence it in that order.

- **An amd64 boot could lose EVERY 32-bit guest at one address, during 64-bit loader init.
  NOT REPRODUCIBLE since 2026-09-20 — 0 in 29 boots. Kept because the mechanism was never
  proven and it was the confounder behind several of this lane's verdicts**
  (2026-09-20). Symptom: `PASS=0 EXITED=16`, every ladder guest AND every stock applet
  exiting `0x80`, including ones that never otherwise fail (winmine) and the non-GUI parity
  guests (sqlite32). MEASURED 13 / 12 / 0 PASS across three boots of *identical* media
  (`/tmp/vibeos-cli/20260920-144018-b4b1xg22-smoke-amd64`).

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

- **`NtGdiGetCharABCWidthsW` BUGCHECKs 0x1E when called from a 32-bit guest — ROOT-CAUSED 2026-09-25**: it took `FontGDI` from the LFONT instead of `TextObj->Font` (see the SHObjectProperties entry); the guard below stays as defense. Original report:
  (2026-09-20). Found by the drain floor above: with the applet phase actually observed, a
  `--ladder` boot does not merely storm with first-chance faults, it **dies**.

        [WOW64>] NtGdiGetCharABCWidthsW(0x109f) enter arg0=4d010381 arg1=00000013 arg2=00000001
        *** BUGCHECK: 0x0000001E (0xffffffffc0000005, 0xfffff88004ea0204, ...)
        ***   P2 = win32k.sys+0x79204

  The syscall logs `enter` and never returns. `win32k.sys+0x79204` symbolicates to
  **`NtGdiGetCharABCWidthsW+0x1a4`**, which is the store in an inlined exclusive-unlock
  sequence:

        cmpw $0x0,0xc(%r12)
        movl $0x0,0x8(%r12)      ; <-- faults (write)
        lock xadd $-1,0x10(%r12)

  **REPRODUCED 2/2, and the second sample names the pointer.** The other boot died in the
  same function at `win32k.sys+0x79254` = `NtGdiGetCharABCWidthsW+0x1f4`:

        test %r15,%r15 / je      ; FontGDI null-checked, and it passes
        mov  0x50(%r15),%rax     ; rax = FontGDI->SharedFace   -- loads fine
        mov  (%rax),%r12         ; <-- faults: SharedFace->Face

  which is the source line `face = (*(*FontGDI).SharedFace).Face;`. So **`SharedFace` is
  invalid** — `FontGDI` itself is null-checked and survives, and nothing checks `SharedFace`
  (upstream does not either). That also explains the FIRST sample rather than competing with
  it: at `+0x1a4` the faulting store is an inlined exclusive unlock through `r12`, and `r12`
  is exactly what this instruction loads. One boot faults loading the bad `Face`, the other
  gets a garbage `Face` and dies later unlocking through it. Same root.

  *(Supersedes a lead recorded here earlier the same day. From sample 1 alone I argued the
  page must be readable-but-not-writable — the `cmpw` at `0xc(%r12)` completes and the
  `movl` at `0x8(%r12)` faults — and reasoned toward a user-side-view/delta mix-up. The
  read/write asymmetry is still a correct reading of sample 1, but a garbage `Face` explains
  both samples and needs no read-only mapping, so the delta theory is dropped. Note the
  BUGCHECK's P3/P4 cannot settle read-vs-write directly: P3 is a kernel address, not the
  0/1/8 an AV's ExceptionInformation[0] would carry.)*

  **The class is 24 more derefs, and the file is already inconsistent about it.** Surveyed
  by walking `freetype.rs` for `(*(*FontGDI).SharedFace)` / `(*SharedFace)` uses with no
  `SharedFace.is_null()` within the preceding 25 lines:

        guarded = 2   unguarded = 24

  One of the two guarded sites (`IntGetOutlineTextMetrics`, ~line 1013) predates this work,
  which is the point: somebody already knew `SharedFace` can be NULL and guarded exactly one
  place. The other 24 are the same latent BUGCHECK, reachable from guest GDI calls
  (`NtGdiGetGlyphIndicesW`, `NtGdiGetTextMetricsW`, the ExtTextOut paths, ...). Only the
  measured one is fixed — each needs its own unlock/free cleanup path, so this is a real
  batch of work rather than a sed. Worth a scanner before hand-editing 24 sites.

  **Do not record this as WoW64-specific either.** It was observed twice from 32-bit guests
  and not natively — but no native app in these boots calls `GetCharABCWidths` at all, so
  that is an absence of a trigger, not evidence of an arch split. `RealizeFontInit()`
  returning a TEXTOBJ whose FONTGDI has no realized `SharedFace` is the thing to check
  first, and it is not obviously a 32-bit question. Preceded by a long, healthy run of guest GDI text calls
  (`NtGdiGetOutlineTextMetricsInternalW`, `NtGdiGetGlyphIndicesW`) that all return correctly,
  so this is one syscall's unlock path, not general GDI breakage. Reproduce with
  `VIBEOS_LADDER_DRAIN_FLOOR=700 ./vibeos-cli smoke --arch amd64 --ladder`; it lands in the
  last applet launched (wordpad, PID 852 in that run), which is consistent with wordpad being
  the text-metrics-heaviest guest. **Not yet root-caused**, and the arch split is untested —
  do not record it as amd64-only, which is the mistake this registry has already made three
  times on WoW64 findings.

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

- **MP kernel promoted to the DEFAULT boot on all three arches — 2026-09-12, user's call.**
  `DefaultOS=` now selects `ntkrnlmp.exe` + `halmp.dll`; both UP entries still ship as the
  opt-out. The UP:=smp1 collapse criterion had been met on all three arches since July; what
  held the flip afterwards was boot reliability, and that number did not move in months of
  soaking. Rates over `conformance.jsonl` rows with `arch`, `smp == 1`, `mp_kernel` TRUE —
  **quote that filter**, since the file also holds 169 arm64 rounds predating the `mp_kernel`
  field whose kernel is unrecorded, and blending them in yields a meaningless 2.72% spanning
  two kernels: **amd64 0/203, i386 1/204 (0.49%), arm64 22/1375 (1.60%)**. The decision was
  explicitly to stop measuring and get more eyes on it: a thousand identical soak rounds
  sample one condition a thousand times, while fleet usage samples many for free. **Do not
  propose more soak rounds as a precondition for anything here.** Two narrow signatures in
  `triage.KNOWN_FLAKES` made the gate retry these once (~1-in-42 → ~1-in-3200 disruption;
  both retired 2026-09-25, below);
  across all 1375 MP rounds `0x1E` and `0xE3` are the only codes that have ever appeared, so
  the pair is exhaustive, not merely sufficient. **#43 (`0xE3`) FIXED 2026-09-24**: fastfat's
  C shim tested `IRP_CONTEXT_FLAG_DISABLE_DIRTY` (0x1) as the WAIT bit, so FCB acquires ran
  non-blocking and `FatCommonCleanup` released a page fault's FCB lock; field manual, "0xE3
  RESOURCE_NOT_OWNED (#43) was a fastfat shim". Measured with delay-load ON (which made it
  hit 4 in 5 kmtest boots): 10/10 clean after. **Re-measured 2026-09-25: 102 arm64 MP kmtest
  rounds at `e2928af9a3c`, ZERO bugchecks of any code**, against 0xE3 in 18/336 and 0x1E in
  10/336 in the same corpus before the fix. Chance of 0/102 at those rates: 0.4% (0xE3) and
  4.5% (0x1E). At #39's long-run fleet rate of 1.3% it is 26%, so #39 is UNREPRODUCED, not
  proven fixed. One capture's stack ran through `ExReleaseResourceForThreadLite` under
  `NtFlushKey`, which fits the same corruption. **Both KNOWN_FLAKES entries are RETIRED**
  (the 0xF4 precedent), so a recurrence now BLOCKS as a fresh `BUGCHECK 0x1E`/`0xE3` with its
  capture preserved. That is how the next lead arrives, and the signatures are kept in
  triage.py's retirement note for a re-add.

- **Every 32-bit guest is refused by CSR — the shared section can't map into a WoW64 process**
  (2026-09-11, wow64-amd64 lane, **CLOSED 2026-09-13**). Closed by `c277b0000d4` (M19 — CSR/LPC
  works and a 32-bit binary reaches PASS) and `a154628337b` (`BasepCreateThread` marshalled;
  **all nine WoW64 probe guests PASS on amd64**). The diagnosis below is kept because it is the
  reasoning that found the bug, and because the "fixing the downstream marshallers first would
  change nothing" sequencing argument is the reusable part. Read it as history, not as state. A trace probe on a passing `smoke:amd64` boot
  (`/tmp/vibeos-cli/20260911-234915-smoke-amd64/serial.log`) shows the real CSR/LPC blocker, and
  it is **not** a marshalling bug. Per 32-bit guest process, in order:
  `NtSecureConnectPort '\Windows\ApiPort' => c0000041` (PORT_CONNECTION_REFUSED, handle NULL),
  then `NtRegisterThreadTerminatePort => c0000008` (INVALID_HANDLE, because there is no handle).
  The server-side reason is already instrumented and names itself:
  `[CSRSRV] AttachSharedSection: map at fixed base 000007fffebf0000 FAILED st=c0000018`
  — **STATUS_CONFLICTING_ADDRESSES**, 12 times across **6 distinct pids**, with no successful
  attach in the whole boot. `CsrSrvAttachSharedSection` (`csrsrv/server.rs:403`) passes the
  GLOBAL `CsrSrvSharedSectionBase` as the *requested* base to `NtMapViewOfSection`, demanding
  that every client map the section at the same address csrss itself got. In a WoW64 process
  that address is occupied, so the attach fails, `AllowConnection` stays 0, and
  `NtAcceptConnectPort` is called with Accept=FALSE — which is the `c0000041` the guest sees.
  **What is NOT yet established:** what actually occupies that VA in a WoW64 process. That is
  the next measurement, not an assumption.
  **The predicted second blocker is now OBSERVED and FIXED (2026-09-12).** It was recorded here
  as derived-not-observed; once the double-attach fix let guests get further, wow64's own
  pre-existing diagnostic fired **25 times per boot**:
  `[WOW64] CSR connect: shared section ABOVE 4GB (base=7fffebf0000 …) — guest-invisible!`
  `CSR_API_CONNECTINFO.SharedSectionBase` is narrowed with a plain `(ULONG)` cast in
  `wow64_manual.c`, so `0x7fffebf0000` truncated to `0xfebf0000` and kernel32 dereferenced
  that. **Root cause was not wow64 but the kernel's based-section ceiling:** `SEC_BASED` means
  one system-wide address for every mapping, `MiFindEmptyAddressRangeDownBasedTree` searches
  downward from `MmHighSectionBase`, and `mminit.rs` set that to
  `MmHighestUserAddress - 0x800000` — ~2 GB on i386 but ~8 TB on a 64-bit kernel. Fix: cap the
  ceiling at the 32-bit user ceiling (`0x7F7EFFFF`), since a based address must be nameable by
  every client the section can reach. No-op on i386; csrss is the only `SEC_BASED` creator in
  the tree, so the address space given up is unused. Verified: ABOVE-4GB warnings 25 → 0,
  desktop still reached. NOTE this did **not** fix `hello32.exe`, which still exits
  `0xc0000005` exactly as it did before — that is a separate, still-unexplained fault, and the
  MM fix neither caused nor cured it.
  **Consequence for sequencing:** the `PORT_MESSAGE` 24→40 marshaller and the CSR payload work
  are real (`NtRequestWaitReplyPort => c000000d` fires 5x, exactly as the kernel's
  `DataLength + sizeof(PORT_MESSAGE) > TotalLength` check predicts) but they are DOWNSTREAM.
  Fixing them first would change nothing, because no guest ever gets a port handle. Note the
  kernel checks the header size BEFORE `ObReferenceObjectByHandle` (`lpc-rust/send.rs:407-420`),
  which is why a guest with no connection still reports `c000000d` and not `c0000008`.
  The desktop boots green throughout — this is confined to the 32-bit guest path.
- **ExResource waiter-count "race" — ROOT-CAUSED 2026-09-26: a 10 ms timing assumption in the
  test, not the ERESOURCE implementation.** Every recorded failure at the three moving sites
  (`ExResource.c:432`, `:469`, and `:570` in our own `TestSharedReleasePreemption`, 197 hits in
  the 2026-09-25 gates) read exactly `= 0, expected 1`. Each site starts a thread with a 10 ms
  timeout, takes `STATUS_TIMEOUT` as "it blocked", and asserts the waiter count at once. But
  ERESOURCE is RUST (`sdk/lib/rust/ex-rust/src/resource.rs`; `ntoskrnl/ex/resource.c` is
  commented out of `ntos.cmake` -- the entry below saying no port had taken it over is stale),
  and it increments `NumberOf{Exclusive,Shared}Waiters` under the resource lock BEFORE blocking,
  on a uniprocessor guest. So a 0 can only mean the new thread had not been SCHEDULED yet --
  which on TCG under host load (load average 22-27 that night) takes longer than 10 ms. It went
  from arm64-only to i386 as load rose, and it livelocked the land queue: each red batch
  started another 3-build/4-boot gate, re-creating the load. Fix: `WaitForWaiters()` waits
  (bounded, ~5 s) for the counts the test is about to assert, then asserts them UNCHANGED; an
  implementation that never counts a waiter still fails, one that over-counts fails at once.
  The two ExResource failures the baseline KEEPS (`:441`/`:488`, renumbered from 409/455 by the
  helper) are NT6 `ActiveCount` bookkeeping checked against the test's WS03 branch -- upstream
  semantics, accepted, not this race.
  **2026-11-29, batch 236's gate:** `conformance:amd64` (`--smp 2`) failed once on
  `ExResource.c:480` (`ExGetExclusiveWaiterCount(Res) = 0, expected 1`, 873/1) and went green on
  retry. In that same boot `ExResourceBounded` passed 874/0, so the settled copy proves ERESOURCE
  counts the waiter: this is the documented race, not an SMP bug. The ratchet had banked the
  unsettled copy strict 874/0 although its source marks the three sites EXPECTED FLAKE. All six
  native baselines now carry `assert? ExResource.c:480/:518/:620` with floor 870;
  `ExResourceBounded` stays strict, pinned by a conformance.rs test over the real baseline files.
- **`NpfsFileInfo.c:57` "bistable" — ROOT-CAUSED 2026-09-26: the conformance PARSER, not npfs.**
  npfs returns `Information = 158` (Windows: 154 -- it subtracts the padded
  `sizeof(FILE_NAME_INFORMATION)`, 8, where Windows uses `FIELD_OFFSET(.., FileName)`, 4; upstream
  C does the same) on EVERY boot, EVERY arch. But `:56`'s message prints a raw `0xFFFF` WCHAR that
  often eats its newline, gluing `:57` onto the end of the line, and `parse_kmtest_serial.py`
  matched identities only at the line start. So `:57` surfaced on some boots; the 596-round soak
  banked it `assert?` on amd64/arm64, and the i386 seeding never saw it at all -- until a quiet
  host flipped the byte and i386 went "NEW failing" in the gate. Parser now finds identities
  anywhere on a line; `:57` is a stable `assert` on all three arches. The 4-byte npfs divergence
  itself is real Windows-vs-ReactOS behaviour and still OWED.
- **`conformance:arm64` wedges on an ExResource waiter-count race — OPEN, NOT a code regression**
  (2026-09-06, found by the wow64-amd64 lane, NOT owned by it). Two independent arm64 runs on
  the same tree both failed the kmtest sweep, and the line number MOVED between them:
  `ExResource.c:432` in gate `20260906-221252`, `ExResource.c:469` in the standalone control
  run. Both sites are the identical construct — start a thread that must BLOCK acquiring an
  ERESOURCE, assert it times out, then assert a waiter count at that instant:
  `StartThread(&ThreadData…, &Timeout, TRUE, TRUE)` → `ok_eq_hex(Status, STATUS_TIMEOUT)` →
  `CheckResourceStatus(Res, …)`. A deterministic regression fails at the same line every time;
  a race wanders, which is what this does. Both runs dropped exactly one assertion (399 → 398),
  and i386/amd64 conformance PASSED in the same gate — only arm64 (TCG, the slowest target)
  fails, on a host that was saturated all evening.
  **Read the verdict carefully, because it overstates itself twice.** The headline is
  `RATCHET REGRESSIONS (63)`, but 55 of those are `in baseline (OK) but never launched` — the
  failing assertion wedges the sweep, so every test after ExResource in sweep order cascades.
  One real regression is reported as 63. The headline naming ExResource IS correct (it is the
  first thing that broke and it did produce results, 399 → 398); it is the *count* that
  misrepresents the blast radius, not the file. Separately the assertion text offers "media was
  not built with VIBEOS_PAYLOAD=kmtest" as the first explanation — that branch was checked and
  ELIMINATED: `opt:kmtest_all`, `mkramdisk` and `payloads` are all present in the gate's
  `build:arm64`.
  Eliminated as direct causes: no commit in the last 80 touches `ntoskrnl/ex/resource.c`, and
  no Rust port has taken ERESOURCE over (grepping `sdk/lib/rust` for
  `ExAcquireResourceExclusiveLite`/`ExfAcquireResourceExclusive` finds only consumers and
  bindgen types), so AGENTS.md's "check for a Rust port FIRST" does not redirect here. **That
  eliminates the obvious candidate, not the class:** a waiter count asserted at an instant moves
  if anything shifts timing — scheduler, timer resolution, KE wait paths, or an unrelated
  translation that changed a hot path's cost. Do NOT weaken or quarantine the assertion; it is
  asserting something true.
  **Update 2026-09-11 — a third and fourth site, and a GREEN run.** `conformance:arm64` on a
  quiet host (queue empty, no conductor) came back `launched=91 ok=88 bad=3 regressions=[]`,
  i.e. PASS, in 74.5s. ExResource itself reported `OK pass=399 fail=2`, failing at
  `ExResource.c:409` and `ExResource.c:455` — **two further line numbers**, so four distinct
  sites across four runs (432, 469, 409, 455), all the same block-then-assert-a-waiter-count
  construct. That settles the race question: a deterministic regression does not move four
  times. It also sharpens the mechanism — the baseline **already accepts two failing ExResource
  assertions**, so the ratchet does not trip on a failure here at all; it trips only when the
  *pass count* moves (399 → 398), which is what a wedge mid-sweep does. Under load a third
  assertion flips and the sweep stops producing. Still OPEN, still not owned by the wow64 lane,
  and still do not weaken the assertion.
  **Update 2026-09-26 — it reaches i386 now, and it LIVELOCKED the merge queue.** The
  2026-09-06 entry recorded "i386/amd64 conformance PASSED in the same gate — only arm64";
  that is no longer true. Four consecutive batches went red on `conf:i386` between 00:02
  and 00:30, and **nothing landed for the 45 minutes from 23:45:28 to 00:30:18** — from the
  green gate `20260925-234529-6v80rtj1` that landed `05c6ab03b3c1` to `46f777f0d5a`.
  **It then broke on its own, and the first version of this entry claimed otherwise.** That
  version said "nothing landed between 23:45 and at least 00:33"; it was written at 00:34:15,
  four minutes AFTER `46f777f0d5a` landed at 00:30:18. The error was checking whether MY
  submission had landed (it had not, and still had not) and generalising that to "nothing
  landed" without looking at master's tip for other lanes. The stall is therefore
  LOAD-CORRELATED AND SELF-LIMITING, not a true livelock: as lanes drained, load fell 27.3 →
  6.07 (1-min) and the queue started moving again without anyone touching the ratchet. That
  is a materially better conclusion than the one it replaces, and it changes the advice —
  wait it out rather than reaching for a lever. The i386 counts
  wander exactly as the mechanism above predicts, across four runs of essentially the same
  tree: `pass=879 fail=2` (the baseline-accepted state), then `878/3`, `876/5`, `878/3`.
  The reported "regressions" wander with them — `ExResource.c:432`, `:469`, `:570` and
  `NpfsFileInfo.c:57` in varying combinations, 1 to 4 per batch. A deterministic regression
  does not vary its own identity set between runs on the same tree.
  **The trigger is measured, not guessed: host load average 27.3 (15-min 22.5) with six
  lanes queued and a conductor gating.** That is the load-sensitivity the entry already
  names, arriving on the second-slowest target once the host is busy enough.
  **The queue shape makes it self-sustaining, which is the new part.** A red batch is
  bounced, the next conductor immediately starts another 3-build + 4-boot batch, that load
  re-trips the race, and so on — a batch every ~10 minutes, none landing. The retry logic is
  not wrong (it classifies correctly as `CONFORMANCE_FLAKE`) and the ratchet is not wrong
  (the assertion is asserting something true); they are simply both correct while the queue
  makes no progress.
  **What NOT to do: do not weaken the ratchet or quarantine the assertion to drain the
  queue.** The cheap correct lever is LOAD — an agent that stops adding builds and boots
  while the queue is stalled is doing more for it than one that keeps working — and the
  queue recovers by itself once load falls, so waiting is a real option.
  **Root-caused 2026-09-26 by the msvcrt-homebrew lane, and it is the TEST, not ERESOURCE:**
  each of `:432`, `:469`, `:570` starts a thread with a 10 ms timeout, treats
  `STATUS_TIMEOUT` as proof it blocked, and checks the waiter count immediately — on TCG at
  load 22-27 the new thread has not been scheduled yet, so the count is legitimately 0. Fix
  is a bounded `WaitForWaiters()` that waits for the asserted counts and then asserts them
  UNCHANGED, so never counting a waiter still fails. Assertions not weakened.
  Two corrections to this entry's older text, both verified independently here: ERESOURCE
  **is** Rust (`ex-rust/src/resource.rs`, 27 `#[no_mangle]`; `ntoskrnl/ex/resource.c` is
  commented out of `ntos.cmake`), so the line claiming "no Rust port has taken ERESOURCE
  over" was stale and pointed readers away from the live code. And `:409`/`:455` are NOT part
  of this race: they read `Res->ActiveCount = 1, expected 2`, fire 129 times each on all
  three arches, and are the baseline's two accepted failures — the test asks for the WS03
  bookkeeping model (`ActiveCount == 2`) while the implementation is NT6-style
  (`ActiveCount == 1`, `ActiveEntries++`) in BOTH the C (`resource.c:958-971`) and our Rust
  (`resource.rs:651-655`). An upstream version/semantics mismatch, not a translation bug, and
  the allowance is correct rather than masking something. I first attributed it to our
  translation and relayed that; the refutation was one `grep -a` away (see the field manual's
  binary-grep entry — plain grep prints NOTHING for `resource.c`).- **Fleet disk exhaustion interrupted landing — OPEN, admission slice implemented locally**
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

- **FIXED pending gate (2026-09-06): the LAST five varargs-discarding printf entry points, plus
  four format-string bugs the fix itself created.** Follow-on to the freeldr `DbgPrint2` work.
  Same defect: stable Rust cannot DEFINE a C-variadic, so each of these took a fixed parameter
  list and printed its format string LITERALLY, dropping every argument. Converted to the
  slot-capture technique: freeldr `TuiPrintf` (tui.c:39) and the `printf`/`TRACE_printf` aliases
  over it, `rosload_shims.rs`'s cross-importlib `printf`, ntoskrnl's `KdIoPrintf` (kdio.c:574),
  and classpnp/disk's `TracePrint`.
  **Ported ONCE into a new `va-slots-rust` crate** rather than a third and fourth copy — the
  VA_SLOTS/VA_STAGE bounds are only safe because they were MEASURED, so each copy is a chance to
  guess them. rlib, no dependencies, exports no `#[no_mangle]` symbol so `drvtrace-shim` keeps the
  LLVM-module isolation that is its whole reason to exist (§9.99).
  **The fix makes a second bug, and this is the transferable part:** while a printer emits its
  format verbatim, passing message TEXT as the format is harmless — a `%` comes out as a `%`. The
  moment formatting is real, those sites consume slots nobody pushed. Four were already in the
  tree, all of them divergences from the C (which uses `printf("%s\n", Text)` at every one):
  `directui.rs` `UiInfoBox`/`UiMessageBox`/`UiMessageBoxCritical`, and `rosload_shims.rs`'s `puts`,
  which handed an arbitrary string straight to `TuiPrintf` as its format. All four routed through
  `%s`. Also clamped `KdIoPrintf`'s truncation path: the C is `Length = (ULONG)_vsnprintf(...)`
  with no check, so a >512-byte format hands `KdIoPrintString` a length of 0xFFFFFFFF — tui.c:52
  clamps for the identical idiom, and a 4GB overread inside the debug printer is the last thing
  anyone would successfully debug.
  Validated on a two-TU i386 host harness (variadic caller, non-variadic callee — the real shape):
  11/11 including `%*s`, the 11-slot widest live format, NULL `%s`, the over-run-reads-zeros
  degradation, and the truncation clamp. Field manual entry extended with the grep that finds the
  data-as-format sites before you flip a verbatim printer.

The committed home for open bugs (was: agent MEMORY.md, which other agents never see).
Field-manual § pointers hold the full writeups. **Update on state change.**

- **msafd interprets a FAILED `AFD_SELECT` as success — upstream wart, OPEN but no longer
  reachable here** (2026-09-05, re-checked 2026-09-06). The `select()` = 5 on a single-socket
  `fd_set` is explained: `WSPSelect` never checks the IOCTL status before walking `PollInfo`, so
  a failed IOCTL leaves the guest's own REQUEST mask sitting in `Handles[].Events` and the loop
  reads it back as the RESULT, `FD_SET`ting sockets that were never ready. It returns the count
  rather than `SOCKET_ERROR`, though it does set `*lpErrno` — so a caller checking only for
  failure sees five ready sockets. Byte-faithful to the C, so this is upstream behaviour and is
  left alone. With the refusal above fixed the precondition is gone (the rung now returns 0 and
  passes), but the wart would resurface behind any future IOCTL failure.
- **EVERY CSR call from a WoW64 guest fails — `NtRequestWaitReplyPort => c000000d` — OPEN**
  (2026-09-05). Found while chasing the socket() bug above; it is NOT its cause (there is no
  LPC call inside the socket() window at all — that lead was wrong). It is unconditional and
  the arithmetic is exact: `PORT_MESSAGE` is **24 bytes on i386 and 40 on amd64** (the
  `ClientId` union is 2 pointers, and `ClientViewSize` is a `SIZE_T`), and the syscall has NO
  manual marshaller — the log line prints without `[manual]`, so it takes the flat
  pointer-widening auto thunk. The guest sets `TotalLength = DataLength + 24`; the kernel
  (`lpc-rust/src/send.rs`) checks `DataLength + sizeof(PORT_MESSAGE) > TotalLength`, i.e.
  `DataLength + 40 > DataLength + 24`, which is **always true**. Hence 100% failure, every
  call, deterministically. `NtConnectPort`/`NtSecureConnectPort` are already on the manual list
  and thunk `PORT_VIEW` + `CSR_API_CONNECTINFO`, so the connect succeeds and only the calls
  fail. There is already a workaround papering over one symptom — `WOW64: CreateThread
  continuing without CSRSS thread notify (0xc000000d)`. Fixing the header is mechanical
  (translate 24<->40, payload follows contiguously, rewrite TotalLength); the real work is the
  **payload**, a `CSR_API_MESSAGE` full of 32-bit guest pointers that 64-bit csrss would
  misread, so this needs per-API marshalling and is its own task, not a bolt-on. Same family:
  `NtReplyPort`, `NtReplyWaitReceivePort`, `NtRequestPort`, `NtReplyWaitReplyPort`.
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
- **FIXED pending validation (2026-09-06): `ks.sys`, `pcix.sys` and `ramdisk.sys` imported a
  nonexistent `ntoskrnl.dll`.** Found by the freeldr debug channel on its FIRST boot after being
  un-silenced — `PeLdrLoadImage('...\drivers\ntoskrnl.dll') failed` ->
  `PeLdrpLoadAndScanReferencedDll() failed` -> `PeLdrScanImportDescriptorTable() failed`, three
  times per boot, immediately after `ks.sys` and `ramdisk.sys` load. Cause:
  `#[link(name = "ntoskrnl", kind = "raw-dylib")]` appends `.dll` to the link name, so the
  descriptor names a file that does not exist. rustc appends it **unconditionally** unless
  `modifiers = "+verbatim"` is set, so `name = "ntoskrnl.exe"` alone is NOT the fix — it yields
  `ntoskrnl.exe.dll` (confirmed on the binaries and in a boot log before being corrected). The
  correct form, which the 15 working crates all use, is
  `name = "ntoskrnl.exe", kind = "raw-dylib", modifiers = "+verbatim"`. The bare form existed in
  exactly the 3 crates that carry
  raw-dylib kernel DATA imports (ramdisk's own comment, "the first cohab driver to import kernel
  data", explains the copy path). Confirmed against the binaries: those 3 `.sys` carry both
  `ntoskrnl.dll` and `ntoskrnl.exe` strings while healthy drivers carry only `.exe`. **Not
  cosmetic** — everything on that descriptor is a DATA import (`ExEventObjectType`,
  `ExSemaphoreObjectType`, `IoFileObjectType`, `KeLoaderBlock`), so its IAT slots are never
  filled and any path reading them gets an unresolved pointer; the boot stays green only because
  those paths are not exercised (ramdisk is not the boot device here). 9 sites in 8 files fixed.
  Field manual: "raw-dylib in a freeldr-loaded DLL hangs the boot". **Owed lint DELIVERED
  (2026-09-06): `tools/scan_rawdylib_linkname.py`**, wired into `vibeos-cli check` with an EMPTY
  baseline. It resolves each name the way rustc does and reports DOUBLE_EXT (`ntoskrnl.exe` with
  no `+verbatim` -> `ntoskrnl.exe.dll`), WRONG_EXT (bare `ntoskrnl` -> `ntoskrnl.dll`, the
  original bug) and NO_EXT. It deliberately does NOT demand `+verbatim` everywhere — bare `ntdll`
  -> `ntdll.dll` is correct, and a scanner flagging it would teach the next agent to write
  `ntdll.dll.dll`. Validated by replaying `2a89c05d763^` through it: flags all four sites naming
  `ntoskrnl.exe.dll`, and the pre-repair spelling naming `ntoskrnl.dll` — the two filenames that
  actually appeared in the boot log. Positive AND negative controls in
  `tools/test_scanner_controls.py`.
- **`Cannot open winsta` x229 per boot is winlogon thread teardown — ROOT-CAUSED, benign, OPEN**
  (2026-09-05). Instrumented boot: 228 of 229 come from PID 0x9c (winlogon), all with
  `hWinSta = NULL` and `STATUS_INVALID_HANDLE` (not an access denial), all from one call site —
  `UserCloseClipboard()`, reached from `ExitThreadCallback` (win32k `main.c:798`), which calls it
  **unconditionally for every exiting GUI thread**. Byte-identical in the C, so faithful. Two
  takeaways: the ERR is upstream false-alarm noise on a cleanup path (~10% of the boot log), and
  the number means **winlogon tears down 228 GUI threads during boot**, which is worth a look in
  its own right.
- **`Sending to Suspended Thread Msg 121` x333 per boot — benign, OPEN** (2026-09-05). `0x121` is
  `WM_ENTERIDLE`, which a modal loop sends purely to say it is idle; dropping it with
  `STATUS_UNSUCCESSFUL` costs nothing. `IsThreadSuspended` and both its accessors
  (`KTHREAD.SuspendCount`, `PsGetThreadFreezeCount`) were diffed against the C and are faithful.
  Noted because winsta.rs ties this exact message to the DUMMY_PSEH cursor path historically.
- **freeldr's `FREELDR_HEAP_VERIFIER` is DEAD in Rust — OPEN** (2026-09-04). `heap.c:25` defines
  it **unconditionally**, so the C always compiles the redzone allocation, the redzone writes
  and the three `FrLdrHeapVerify` checks. The translation turned it into
  `#[cfg(feature = "FREELDR_HEAP_VERIFIER")]` at five sites in `freeldr-rust/src/heap.rs`, and
  the feature is not declared in that crate's `Cargo.toml` (`default = []`, only `uefi` and
  `rosload` exist) — so all five are permanently off. It is self-consistent (alloc and free
  both skip the redzone), which is why nothing has failed, but freeldr has shipped with its
  heap verifier silently disabled. Fix is to declare the feature and enable it by default,
  which needs a boot behind it since it changes every freeldr allocation's layout.
- **A green smoke on amd64 can HIDE a freeldr assertion storm** (2026-09-05). `DbgBreakPoint`
  is a real `brk #0xF000` on arm64 and an EMPTY STUB on i386/amd64, so the same failing
  assertion wedges one arch and merely prints on another while the boot reaches the desktop
  marker and the verdict says PASS. amd64 printed the bad-tag assertion 38 times — once per
  file loaded — under a green smoke. When touching freeldr assertions, grep the serial log for
  `Assertion`, do not read the verdict. Field manual, "The same-named constant with a DIFFERENT
  value per driver".
- **`ASSERT!` is FATAL in the boot loader, print-and-continue in the kernel** (2026-09-04).
  `ntkrnl_sys::ASSERT!` calls `RtlAssert`, and there are two of them: the kernel's
  (`rtl-diag/src/assert.rs` — prints, capped at 20, returns) and freeldr's
  (`freeldr-rust/src/debug.rs` — prints, then `DbgBreakPoint()`). On arm64 that breakpoint is a
  real `brk #0xF000` (`arm64_debug.rs:48`) and wedges the boot; on i386/amd64 it is an empty
  stub (`frldr.rs:719`) so the same assert prints and sails on. So an assertion's severity
  depends on the LINK, not the crate — and `uefildr-cargo/build.rs` shows the loader link pulls
  in `freeldr-rust`, `cmlib-rust`, `cnt-rust-lib`, `cport-rust` and `hal-rust`, of which
  `hal-rust` is ALSO in the kernel link. Any future tool that makes assertions live must read
  that link set rather than filter by crate name.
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
- **Translations that ABANDONED a function mid-body — the shipping two are FIXED** (2026-09-06).
  Found by the invented-constant sweep, not by the sweep's own findings: a preamble of 22
  placeholder constants turned out to be marking a body the model had given up on. The class
  announces itself in English, in the tree, which makes it the cheapest defect there is to find.
  - `scsiport` `SpiParseDeviceInfo` — C `scsiport.c:2634-3014` is ~380 lines walking the
    device node's registry values; the Rust enumerated them and stopped, leaving the model's
    note *"Actually let's rewrite the whole block with explicit structure. I'll rebuild."* The
    loop still terminated (`ZwEnumerateValueKey` runs out), so it was a silent no-op parse, not
    a hang: **scsiport applied no registry tuning at all** — MaximumLogicalUnit,
    InitiatorTargetId, the four Disable* knobs, DriverParameters, MaximumSGList,
    NumberOfRequests, and the whole ResourceList/Configuration Data resource walk. Hand-
    translated; all 22 placeholders resolved to the crate's real substrate. Two constants were
    genuinely absent and are now in `glue.rs` beside their siblings: `CmResourceTypeDeviceSpecific`
    (cmtypes.h:14) and `REG_FULL_RESOURCE_DESCRIPTOR` (cmtypes.h:33) — the latter localized
    rather than imported because only `hal_bindgen_{i386,amd64}` carry it and **there is no
    `hal_bindgen_arm64`**, so the hal-island import that rustc suggests breaks arm64.
  - `classpnp` `ClasspPowerUpCompletion` — *"[Error handling block same as C, omitted for
    brevity but will be included]"*, ~55 C lines. START_UNIT failures were never interpreted
    and **never retried**: no `InterpretSenseInfoWithoutHistory`, no watchdog-aware timeout,
    no `RetryPowerRequest`. Two further defects fell out of writing it: the surviving guard
    compared the RAW `SrbStatus` instead of `SRB_STATUS()` (srb.h:149 masks off
    `AUTOSENSE_VALID|QUEUE_FROZEN`, so a success carrying sense data read as a failure), and
    the state machine had collapsed C's `goto ClasspPowerUpCompletionFailure` into a plain
    re-dispatch — the label sits *inside* `case PowerUpDeviceStarted`, past its error check,
    so the goto path was wrongly running that check. Now carried by an explicit flag.
  - **Two preserved C quirks, deliberately not "fixed":** `sizeof(REG_FULL_RESOURCE_DESCRIPTOR)`
    is `sizeof(9)` == 4, because the identifier is a macro and not a type; and
    `CM_RESOURCE_DMA_8` is **0**, so `Flags & CM_RESOURCE_DMA_8` is always false and the
    8-bit DMA branch is dead upstream too.
- **disk-rust: 4 hand-inlined asserts that HANG instead of RtlAssert — OPEN** (2026-09-06).
  `scan_ud2`'s arm64 driver sweep flags three branch-to-self spins in `DiskIoctlIsWritable`
  (`disk.rs:10780`). They are **not** the §9.99 CC/sig-mismatch fold the scanner files them
  under — reading the instruction before the trap, as the manual's triage table says to, gives
  `brk #0xf001` (the deliberate breakpoint), then `b .`. These are the PAGED_CODE / CHECK_IRQL
  expansions written out longhand as `DbgPrint` + `int 0x2C`/`brk #0xF001` + `loop {}`. That is
  the exact pattern the 2026-07-26 "kernel asserts that hung the box" pass replaced with
  `ntkrnl_sys::ASSERT!`/`NT_ASSERT!` → `RtlAssert` (loud, non-fatal, matching C under `-DDBG=1`);
  these 4 survived it because they are inlined macro expansions, not `assert!` calls, so the
  migration's grep never saw them. Only 4 sites, both files in `disk-rust`
  (`disk.rs`, `ddk_shims.rs`), and `disk-rust` uses `ASSERT!` zero times. Small and mechanical.
- **`scan_ud2`'s arm64 driver coverage is INCIDENTAL, not defined — OPEN** (2026-09-06).
  Found while chasing the above. arm64 has no `livecd` DAG; `archcfg.py:209` builds a
  hand-picked staged set plus a ramdisk, and `disk.sys` is in neither the required nor the
  optional target list. So the driver sweep grades **whatever binaries happen to be sitting in
  `build-arm64/`** — which in a fresh integration worktree is a handful of staged files, and in
  a long-lived lane worktree is however much someone once ran `ninja` for. Consequences both
  ways: the disk.sys bug above has never blocked a gate (the conductor's worktree does not
  build the file), and conversely a lane can eat a red arm64 `scan_ud2` for a driver it never
  touched. A verdict that depends on which artifacts a worktree happens to carry is the same
  shape as the AGENTS.md §7-8 fleet-isolation rule about resolving generated artifacts from
  siblings — the sweep should name its corpus, not discover it.
- **Bindgen flexible-array bounds checks in built objects — CLEAN and GATED on all three
  arches, staticlibs and the cargo-linked boot path** (2026-09-06; closed 2026-10-08).
  Found by generalising the cmlib fix above into `tools/scan_flex_array_panic.py`, which reads
  the i386 disassembly and keeps only `panic_bounds_check` sites whose pushed ARRAY LENGTH is 1
  — the bindgen `[T; 1]` shape — while leaving real fixed arrays alone. The method validated
  itself: run against the pre-fix artifact it independently found exactly the three
  `CmpSelectLeaf` sites that were fixed by reading. **49 sites across 20 modules**, including
  the kernel (`LpcpCopyRequestData`, `MiFillSystemPageDirectory`, `SePrivilegePolicyCheck`,
  `IopEnumerateDetectedDevices`, two NUMA `QSI_*` queries), `rtl-rust`, `oleaut32`'s
  `SafeArray{CopyData,GetLBound,GetUBound}`, `umpnpmgr`'s log-conf pair, and `usbaudio`'s
  topology builders.
  **Graded so far: 3 confirmed bugs, 3 confirmed false positives, 43 ungraded.** Confirmed and
  FIXED: `SePrivilegePolicyCheck` (`PRIVILEGE_SET.Privilege`, over-allocated as
  `size_of + (count-1)*size_of::<LUID_AND_ATTRIBUTES>`; `index` reaches 1 whenever a caller is
  granted both `WRITE_OWNER` and `ACCESS_SYSTEM_SECURITY`) and `LpcpCopyRequestData`
  (`LPCP_DATA_INFO.Entries[1]` guarded by `NumberOfEntries`, on the `NtReadRequestData` path
  CSRSS uses). Confirmed NOT a bug: `KeNodeBlock[Node]` in the two NUMA `QSI_*` queries — the C
  really is `PKNODE KeNodeBlock[1] = { &KiNode0 };`, a one-element array whose check merely
  survives because the guard is a runtime variable (the msvcrt `_setmaxstdio` face already in
  the manual), and `MmSystemPageDirectory[PPE_PER_PAGE]` in `MiFillSystemPageDirectory` for a
  sharper reason: that constant is 512 on amd64/arm64 and **1 on i386** (`mm.rs:1265`), so an
  arch-sized real array masquerades as a flexible one in a reader that only looks at i386.
  **That ratio is the point: the tool finds the SHAPE, not the bug.** Two discriminators, in
  order — does the C over-allocate, and is the declared length a LITERAL `1` or a named
  arch-dependent constant? Read the declaration before touching a site.
  **Status 2026-10-08.** Every staticlib site is graded: nine fixed by the
  `warnings-burndown` lane (two in kernel32, ks, lsasrv, msafd, msgina, msv1_0, shell32's
  `PathIsExeA`, plus the ninth the gate itself found, shell32's `SHTestTokenPrivilegeW`), and the genuine
  one-element tables recorded in `tools/flex_array_allowlist.txt`, which a stale entry fails.
  The reader is a `vibeos-cli build` stage, strict in the gate, on **all three arches**:
  amd64 passes the length in `edx` and arm64 in `w1`, and reading i386 alone had missed a
  whole crate -- `diskpart-rust` panicked on any disk with two partitions (20 sites, fixed).
  64-bit adds one false-positive shape, a BRANCH-DERIVED constant on a slice (`cmp $1, %len;
  je panic(1, 1)`), graded in the allowlist. **The cargo-linked images are read too** -- the
  boot path (ntoskrnl, win32k, winsrv, ntdll, freeldr, ...), linked PEs declared by
  `build.ninja`, whose &Location resolves by address. Their first read found TEN real sites,
  all fixed: win32k's `TTPOLYCURVE.apfx` in both glyph-outline paths and `GLYPHSET.ranges`
  in `ftGetFontUnicodeRanges` (KERNEL mode: any multi-point curve or multi-range font was a
  bugcheck), `IopEnumerateDetectedDevices`'s `PartialDescriptors[Count - 1]` (kernel, device
  enumeration), winsrv's `CONSOLE_STATE_INFO.ConsoleTitle` twice (csrss: starting a console
  from a shortcut, or opening its Properties), freeldr's `KeyList` (the boot loader, any
  key's second value), framebuf's `VIDEO_CLUT` (every palette), classpnp's
  `SrbExDataOffset` and `SlabAllocationBitMap`, and mlang's `GLYPHSET` read. The correct
  checks (`KeNodeBlock[1]`, kdbg's one-row table, vendored zlib-rs/smoltcp slices, ...) are
  graded in the allowlist.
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
- **`!x` translated as bitwise NOT — 8 sites, 5 of them live branches** (2026-07-26). C's `!` is
  logical; Rust's `!` on an integer is bitwise, so `!(flags & FLAG) != 0` is true for every value
  a flag test can produce — a constant condition that compiles clean and trips no rustc lint. The
  class was *already in the field manual* and still shipped: classpnp's `ADJUST_FUA_FLAG`
  collapsed to its first term (forcing Force Unit Access onto devices that had reported it
  unsupported), an always-true `||` arm disabled win32k's CJK line-break rule, kernel32's
  `DuplicateConsoleHandle` lost a validation arm, and scsiport kept only the null half of an
  assert. Now gated: `scan_bitwise_not_bool.py`, baseline EMPTY, with controls covering the two
  idioms it must never flag (`x & !MASK != 0`, and the macro bang in `offset_of!`) — a first
  draft that missed those reported 4710 sites.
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
- **OPEN: `NtUserGetMouseMovePointsEx` never fills its output buffer** (`win32k-rust/src/
  ntmouse.rs`, `GMMP_USE_DISPLAY_POINTS`) — it probes `lpptOut` and returns `nBufPoints`
  without writing a single point, so `GetMouseMovePointsEx` hands every caller an
  uninitialized array. Pre-existing and **not** WoW64-specific; found while scoping E22, which
  deliberately left the call unmarshalled rather than convert an honest failure into a
  success with garbage. It stays on the marshalgen-audit baseline until the kernel side is
  real (2 entries).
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

- **`gate` races `marshalgen_audit` against a half-built `build-amd64` → spurious LINT_FAIL.**
  Seen 2026-07-26 (`/tmp/vibeos-cli/20260726-021528-gate-*`): every build green, all four
  smokes green, and `lint:i386` FAILED with *"the BUILT thunk table disagrees with the
  checked-in sources … is STALE"*. It was not stale — `lint:i386` starts the moment
  **build:i386** lands (gate.py pipelines per-arch lanes on purpose), and `marshalgen_audit`
  reads `build-amd64`, whose build finished 19 minutes later. Re-running `check --arch i386`
  afterwards: OK, 31/31, *"built table agrees"*. So the lint is right to hard-fail on a stale
  artifact — the bug is that a lint reading ANOTHER arch's build dir is scheduled off THIS
  arch's build. Costs a full 35-minute gate each time it hits, and the merge-queue conductor
  runs the same suite. Fix is a scheduling one (run cross-arch lints after all builds, or gate
  `marshalgen_audit` to the arch whose build dir it reads — wow64 is amd64-only, so the second
  is also semantically right). Owner: whoever holds `tools/wow64gen/` + `tests/qemu/cli/`.

- **x86 `-smp 2` MP conformance deltas, separated into deterministic vs flaky — NEW, OPEN**
  (2026-07-29, 37 i386 + 16 amd64 recorded rounds against the `kmtest-smp2` baselines). These
  are MP-vs-MP-baseline regressions, i.e. the MP kernel got *worse* than its own recorded
  floor, so they gate the flip independently of the arm64 blocker.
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
  Deterministic-vs-flaky is only separable because rounds are repeated on one frozen media and
  recorded per-round; a single sweep reports all five of these identically.
- **arm64 sweep failures — SUPERSEDED by the `MmDeleteRmap` root cause below; kept only for the
  corpus statistics.** (2026-07-29, from the 85 banked arm64 smp1 rounds in
  `~/vibeos-flake-farm/conformance.jsonl`.) **The concentration on
  `ZwWaitForMultipleObjects` is NOT the bug**: `747d5a28559` moved that test from position 71 to
  position 2, it ran clean there, and a round still died right after `ZwMapViewOfSection` — so
  the victim is incidental and section teardown is the trigger. Anything below that reads as
  "the failures concentrate on one test" is an artifact of position, not a lead. Only 42/85
  rounds finish. The distribution:
  - 20 rounds stop at `launched=71`, 4 at 75, 2 at 73, 1 each at 80 and 90 — i.e. clustered at
    whatever test happens to follow the section work, which is the point above.
  - **13 rounds have `launched=0`** — the sweep never started at all. A separate face; do not
    pool it with the crashers.
  - Bugchecks across the cluster: `0x1E` ×10, `0x1A` ×8, `0x50`, `0xE3`.
  - **The faulting PCs say these are DETERMINISTIC fault sites, not memory corruption.**
    Reading P1/P2 off all 20 banked crash serials, with `[KRNLBASE] ntoskrnl runtime
    base=0xFFFFF80042190000` from the same logs:
    - `0x1E` / P1=`0xC0000005` (ACCESS_VIOLATION) at `ntoskrnl+0x84df8` (twice, byte-identical),
      `+0xc2b60`, `+0x7da74`, `+0x89184` — legitimate in-ntoskrnl addresses, and repeats.
    - `0x1E` / P1=`0xC000001D` (ILLEGAL_INSTRUCTION) at `0xd4dfd99b5dde7df2` — twice, the SAME
      non-canonical value, which reads as a specific poison pattern rather than arbitrary
      stack damage; plus three more at `0xffff8000043xxxxx`.
    - `0x1A` ×8 with all four parameters ZERO — that is the double-map probe, which passed no
      parameters before 2026-07-29.
    Repeated identical PCs are the point: random stack corruption does not land on the same
    address twice. **Do not chase this as a smashed return address** (I did, briefly, off a
    single `0xd4dfd99b...` sample before checking the rest — `0xfffff800…` is a perfectly
    normal kernel VA here and a naive "is this a kernel address" test mislabels it).
    **Symbolicate against the SMP LANE's build, not yours** — those offsets come from that
    lane's tree at its own commit, and `qemu/addr2sym.sh` against a different build answers
    confidently and wrongly (it returned `KTRAP_FRAME_LENGTH+543896`, the task #32 shape).
  - The `0x1A` face is `MmCreateVirtualMapping`'s double-map probe (`[PAGE] BUG: old PTE was
    non-zero!`). That probe printed one string and died, so all 8 taught us nothing; as of
    2026-07-29 it prints the VA, old/new PTE, old/new PFN with a SAME=YES/NO discriminator,
    process and thread, and dumps that VA's own map/unmap ledger from the flight recorder
    (whole-ring tail dumps are useless here — on the motivating crash the last 32 of 643,270
    events were 100% working-set lock churn).
  This is the §9.98 physical-page-reuse cluster, task #19/#23, **OWNED BY the smp-bringup lane
  — and CLOSED 2026-10-03.** The root cause was fixed on 2026-08-01 (`MiPurgeStaleUserPtes`,
  see "stale FreeLDR identity PTEs in recycled user page tables" below); what was still owed was
  evidence that the SYMPTOM had gone, because that fix proved only that the oracle went quiet and
  that `ZwMapViewOfSection` gained two passes.

  Measured now: **639 arm64 `-smp 1` kmtest rounds (2026-09-14 → 10-03) carry 0 `BUGCHECK 0x50`
  and 0 `0x1A`** — the cluster's two stop codes — **and 0 short sweeps out of the 582 with a
  known total**, against the pre-fix 42/85 that finished. One fresh sweep on probe-bearing media
  launched 93/93 with the ratchet holding and **0 hits on every armed MM site** (`MMGUARD`,
  `FREEMAPPED`, `PFNMISMATCH`, `KSTACK`) across 15,144 serial lines, with the probe's presence in
  `qemu/ramdisk.img` verified first — the July retraction is the reason that check is not
  optional.

  Two methodological notes from doing it, both of which cost time:
  - **The flake ledger cannot answer this by grep.** `conformance.jsonl` stores `launched`, `ok`,
    `bad`, `bugcheck` and `shape` plus a *pointer* to the serial log — no serial text. Grepping
    it for `C000001D`/`MMGUARD` returns 0 for every input and means nothing. Use `launched` vs
    `sweep_done total=`, and `bugcheck`.
  - **Still genuinely owed, and small:** `MmInsertRmap`'s two early returns (`mm/rmap.rs:453`,
    `:476`) still `return` where the C `KeBugCheck`s. They are loud now (`mm_guard_trip!`) and
    probed as never firing, so they are not this bug — but they remain silent degrades.
- **`KeEvent`'s 132-pass UP→smp1 drop is intentional test coverage, not an event failure**
  (corrected 2026-09-06). `modules/rostests/kmtests/ntos_ke/KeEvent.c:85` explicitly excludes
  its `Wait=TRUE` block when `KmtIsMultiProcessorBuild` is true: the test's manual cleanup
  would leave the MP dispatcher lock held. Each of its two operations runs nine assertions
  in `CheckEvent` plus two direct assertions, for **3 IRQLs × 2 event types × 2 operations
  × 11 assertions = 132**. This exactly explains `42733/0 → 42601/0`; it is not an early
  loop termination. Verified against `/tmp/vibeos-cli/20260906-211400-conformance-arm64/`
  and the committed UP baseline. Tests and baseline remain unchanged. The separate
  `ExPools` fluctuation remains tracked in its entry above.
  The same run's `IoInterrupt` delta is different: **156 assertions execute and fail** at
  `IoInterrupt.c:42`, expecting the held lock to equal `1`. The observed value is
  `0xfffffa000610d8d1`, the running kmtest thread `0xfffffa000610d8d0 | 1`, matching the
  checked-build owner stamp in both `ntkrnl-sys/src/inline/ke.rs` and C `spinlock.h`.
  Preserve this reported discrepancy; it is not evidence that the lock was left free.
- **`NtWriteVirtualMemory` reports `STATUS_SUCCESS` + a full byte count while writing NOTHING —
  OPEN** (2026-07-26, task #76, found by E17's `selfmod32.exe` rung 7). `MiDoPoolCopy`
  (`ARM3/virtual.rs`) translated the C's `_SEH2_TRY/_SEH2_EXCEPT` as straight-line code:
  `Status` is initialised to `STATUS_SUCCESS` and **never assigned anywhere in the function**,
  so both `if Status >= 0 { copy }` guards always pass and the tail unconditionally does
  `*ReturnSize = BufferSize`. Proven on arm64: a write to a page FEX had write-protected for
  SMC detection (`VirtualQuery` → `PAGE_EXECUTE_READ`) returned `0x00000000` with 6 bytes
  written and the target bytes unchanged. *Refusing* the write is correct — that is exactly why
  `WriteProcessMemory` wraps it in `NtProtectVirtualMemory` — reporting success is not.
  `MiDoMappedCopy` probably shares the shape. The real fix needs probe/copy faults to be
  observable in translated Rust (`docs/engineering/dummy-pseh-verdict.md`;
  `ntkrnl-sys/src/probe.rs` only range/alignment-checks today). `selfmod32` prints
  `rung7 BUG: …` on serial but deliberately does **not** gate on it, so the WoW64 ladder stays
  a WoW64 signal.
- **`mscms-rust` — being integrated on the `integration` lane, NOT a bug.** Surfaced
  2026-07-25 when `scan_orphan_modules` learned to see ROOTLESS crates: 6 files / 4,782 lines
  with no `Cargo.toml` and no `lib.rs`, which every source gate had been skipping silently
  (`crate_root_of` walks up to the nearest Cargo.toml — for a crate with none that is the
  *workspace* manifest, and the "unparseable crate → fail open" branch swallowed the lot).
  Baselined in `tools/lint-baseline/scan_orphan_modules.txt`, and **the ROOTLESS finding
  deliberately carries no line count** so their in-flight edits don't read as NEW findings.
  The 6 baseline entries expire on their own the moment a `lib.rs` lands — delete them then.
  Another lane owns these files; don't edit them from here.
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
  *i386-retirement: moot once the native i386 kernel is removed (`bindgen_i386.rs` goes with it).*

- **`ExHardError` 6 failures — OPEN, NOT SMP-related, NOT amd64-specific, regressed on master
  since 2026-07-17** (found 2026-07-24 by the UP:=smp1 conformance experiment; **arch scope
  widened 2026-07-25** — arm64 reports the identical **24/6** split once its BuildType bug is
  fixed and the test runs at all, so the same six subtests fail on both arches and the cause is
  in the shared `ex-rust`/`winsrv-rust` hard-error path, not in anything amd64-specific. That
  also kills the "it's an amd64 LPC-path change" framing below as the *whole* story.)
  `ExHardError.c:139-144`
  — the six `CheckHardError(0x40000009..0x4000000d, …)` cases that raise a hard error with an
  **out-of-range `ValidResponseOptions`** (9, 10, 11, 12, `MAXULONG/2+1`, `MAXULONG`) and expect
  `ResponseReturnToCaller` (0). We return **1 = `ResponseNotHandled`** (the test's sentinel is 27,
  so the kernel really writes the 1). **Control-proven not-MP:** the UP kernel on today's tree
  reports the identical `pass 30 -> 24 / fail 0 -> 6`, and BOTH the amd64 UP and `smp2` baselines
  (seeded 2026-07-17) record a clean `pass=30 fail=0`. Mechanism is visible but the *trigger*
  commit is not yet identified: `winsrv-rust/src/usersrv/harderror.rs:1108-1115` sets
  `Response = ResponseNotHandled` then **early-returns** for `ValidResponseOptions >
  OptionCancelTryContinue`, and the kernel accepts that verbatim (`ex-rust/src/harderr.rs:214-229`
  lists `ResponseNotHandled` as valid — faithful to `ntoskrnl/ex/harderr.c:262-276`, so NOT a
  translation bug).

  **TRANSLATION-BUG HYPOTHESIS RULED OUT ON BOTH HALVES, by source comparison (2026-07-25).**
  Read line-by-line against the C originals:
  - `winsrv-rust/src/usersrv/harderror.rs:1097-1115` is a faithful translation of
    `win32ss/user/winsrv/usersrv/harderror.c:1097-1110`: the C *also* sets
    `Response = ResponseNotHandled` and *also* returns early for
    `ValidResponseOptions > OptionCancelTryContinue`. Identical behaviour, not a divergence.
  - The kernel's `ValidResponseOptions` validation (`harderr.c:586` switch /
    `ex-rust/src/harderr.rs:377` match) sits inside `if (PreviousMode != KernelMode)` in BOTH
    languages. kmtest is a **driver**, so it is a kernel-mode caller and skips that validation
    entirely — out-of-range values are passed through to the port BY DESIGN, in C too.
  - No duplicate-symbol trap: `ntos.cmake:69` has the C `ex/harderr.c` commented out (cohab
    flipped) and the Rust owns `#[no_mangle] ExpDefaultErrorPort` — exactly one symbol.

  **THIRD HALF ALSO RULED OUT, and the "only one path yields 0" claim above was wrong
  (2026-07-26).** The `PortHandle` computation itself (`ex-rust/src/harderr.rs:145-167`) is
  byte-faithful to `ntoskrnl/ex/harderr.c:155-181` — same `DefaultHardErrorProcessing &
  SEM_FAILCRITICALERRORS || ErrorStatus & HARDERROR_OVERRIDE_ERRORMODE` gate, same
  ExceptionPort→ExpDefaultErrorPort fallback, same two `PortHandle = NULL` overrides. All three
  halves of the translation are now checked; none diverges.

  There are in fact **four** paths that write `ResponseReturnToCaller`, not one. **Cite the
  RUST line numbers when instrumenting** — `ntos.cmake:69` has `ex/harderr.c` commented out
  (noted above), so the C file is inert dead source and a probe added to it fires never. Earlier
  revisions of this entry listed only `harderr.c:210/:280/:284`, which is exactly the trap
  AGENTS.md warns about. Live sites, all in `sdk/lib/rust/ex-rust/src/harderr.rs`:
  1. `:171` — `PortHandle == NULL` — early return, no LPC at all.
  2. `:231` — `LpcRequestWaitReplyPort` **fails** — kernel writes 0, returns the failure status.
  3. `:226` — LPC succeeds but the reply's `Response` is **not one of the 11 accepted values**,
     so the kernel clamps it to 0 — i.e. the server never wrote `Response`.
  4. `:185` — `Process == ExpDefaultErrorPortProcess && ErrorStatus < 0`, which routes to
     `ExpSystemErrorHandler` and then answers 0. Not previously listed here; unlikely for a
     kmtest driver (the default error port process is csrss) but it is a real fourth writer, so
     an instrumented boot must distinguish it rather than assume three-way.

  **The failure COUNT discriminates.** `CheckHardError` asserts twice per case
  (`ok_eq_hex(Status, STATUS_SUCCESS)` *and* `ok_eq_ulong(Response, ...)`), and we see exactly
  **6 failures across 6 cases** — one assertion each. So `Status` is `STATUS_SUCCESS` and path 2
  is ruled out *today*; the 2026-07-17 baseline passed BOTH assertions, so path 2 is ruled out
  *then* as well. **A broken LPC was never the explanation in either direction.** The baseline's
  clean pass was path 1 or path 3, both of which mean the port round-trip was not delivering a
  valid server answer. Today winsrv writes `ResponseNotHandled` (1), which *is* in the accept
  list, so the kernel passes it through unclamped.

  **This reframes the entry: the six failures are the OS getting MORE correct, and #18 is NOT a
  flip blocker.** Current behaviour is exactly what both the C and the Rust winsrv specify. The
  residual divergence is upstream ReactOS vs Windows — the test is calibrated on Windows, whose
  csrss answers `ResponseReturnToCaller` for out-of-range `ValidResponseOptions` where ROS's
  `UserServerHardError` answers `ResponseNotHandled` — and it only became observable once our
  dispatch started delivering the reply. Trigger commit still unnamed; the 2026-07-17 winsrv
  harderror commit (`b8185deb011`) is mechanical `mut`/unused-import noise and is NOT it, and
  the 2026-07-16 LPC reply-lifetime fix (`ce89f8d6af1`) predates the clean baseline. The
  remaining suspects are the 07-18 calling-convention canon passes (`e33a810c9ad`,
  `992af657162` — 360 decl fixes + 38 shim-def bugs across 40 crates), which is precisely the
  change class that would repair a server reply that previously never landed.

  **The BASELINES have already absorbed this on two arches, and amd64's is the odd one out.**
  As of 2026-07-26 the UP baselines read: i386 `pass=24 fail=6`, arm64 `pass=24 fail=6`, amd64
  `pass=30 fail=0`. The i386 and arm64 rows are freshly measured and accepted; amd64's is the
  **untouched 2026-07-17 row** — `afc4aff8277` was an additive hand-edit (`amd64 | 1 +`, adding
  only `NtCreateSection`), not a `--write-baseline` regeneration, so nothing re-measured
  ExHardError there. (Do not read the file mtimes as evidence of a re-seed; they are checkout
  timestamps. Read the diff.) Consequence: **amd64 will keep reporting a phantom ExHardError
  regression until its UP baseline is re-seeded to 24/6** — the measured amd64 value has been
  24/6 since 2026-07-24. Also note `i386 never runs this test` elsewhere in this entry is now
  stale: the native-SEH quarantine clearance (i386 76 → 89) added it.

  One instrumented boot still settles path 1 vs path 3 definitively — log `PortHandle`, the
  `Status` from `LpcRequestWaitReplyPort`, and `Message.Response` immediately after the send.
  Note the six are the ONLY out-of-range cases outside the `InteractivePart1/2` guards (every
  case that would pop a message box is gated off on ROS), so they are the only ones whose answer
  the sweep sees. Repro: `./vibeos-cli conformance --arch amd64` (no `--smp`) — 110s after the
  build. i386 never runs this test (74-test list vs amd64's 87).

- **WoW64: 32-bit guests could not create THREADS — FIXED on amd64, PARTIAL on arm64,
  2026-07-25** (task #64, wow64-plan Phase E15). wow64.dll had no per-thread entry at all:
  `Wow64LdrpInitialize` fused process-init with first-thread-init and kept the per-thread CPU
  area (the guest register file) in function-local `static`s. The kernel side was already
  correct per-thread and needed no changes. Four PRE-EXISTING bugs each independently blocked
  it, all of the "can only exist while the capability is missing" kind:
  (1) `RtlpThrImageStackReserve` read the WoW64 process's **PE32** image at native width, so
  `SizeOfStackReserve` came back as `(commit<<32)|reserve` = **16 TB** and every
  `RtlCreateUserThread` failed `STATUS_INVALID_PARAMETER_4`;
  (2) `LdrpProcessInitialized` never left 1 because `LdrpInitializeProcess` never returns in a
  WoW64 process, so every later thread spun forever in the loader's wait — a thread that
  created and resumed cleanly and then printed nothing;
  (3) `CreateRemoteThread`'s csrss notify always failed (the guest runs CSR-less by design) and
  the cleanup path tore down a perfectly good thread;
  (4) `NtWaitForMultipleObjects` was a flat thunk whose handle ARRAY is 4-byte guest / 8-byte
  host — a *cold* audit-baseline entry that went live the instant threads existed (279 → 278).
  Verified by `thread32.exe`: 9 rungs incl. TLS and guest SEH on the new thread and 4
  concurrent threads. amd64 `0x600d`, all 8 probe guests green.

- **WoW64 probe guests are NOT staged on arm64 by default** (2026-07-25, noted while closing
  #64). `dll/win32/wow64cpu/CMakeLists.txt` (the amd64 livecd path) is entirely
  `if(ARCH STREQUAL "amd64")`; arm64 stages from `qemu/mkramdisk.sh` and only under an opt-in
  `VIBEOS_FEX=1`. So a default `./vibeos-cli build --arch arm64` carries a minimal, possibly
  weeks-stale syswow64 set and the arm64 gate exercises almost no WoW64. Use
  `VIBEOS_FEX=1 ./vibeos-cli build --arch arm64` when the WoW64 ladder matters.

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
- **`NtCreateThread` flat thunk returns SUCCESS with a zeroed thread context — REFUSED LOUDLY
  2026-07-25** (task #64, §9.134). Five divergent params incl. a `CONTEXT` whose field lists
  don't correspond across widths. Now returns `STATUS_NOT_IMPLEMENTED` instead of a silently
  corrupt thread; marshalling the structs alone would be *worse* (a more convincing corpse,
  still with no CPU-context setup — that needs the per-thread WoW64 entry #64 tracks). Blast
  radius measured: exactly one call in a full amd64 boot, from `osk.exe`.
- **`NtUserInitializeClientPfnArrays` would poison the GLOBAL win32k callback table —
  INTERCEPTED 2026-07-25** (task #63/E12). The one live divergence whose payload lands in
  *global* kernel state, not the guest: win32k copies the caller's `PFNCLIENT` arrays (function
  pointers, 4 bytes guest / 8 host) into `gpsi->apfnClient*`, shared by every process, so a
  32-bit guest reaching that body is read at host width and installs garbage callbacks for
  **native 64-bit processes too**. Never fired only because win32k early-outs on
  `ClientPfnInit != 0` and native user32 always initializes first — ordering, not a guarantee.
  Now returns SUCCESS from the thunk layer without calling the kernel (identical observable
  behaviour to the early-out, minus the dependency). 4 calls/boot, one per WoW64 GUI process.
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
- **`NtGetContextThread`/`NtSetContextThread` flat thunks overflow guest memory / load the
  native register file from i386 fields — MARSHALLED 2026-07-25** (task #63/E12). Same
  un-widenable `_CONTEXT` as `NtCreateThread`, but the disposition is the opposite one: the
  kernel could never answer these (it has no notion of guest registers), while the CPU layer
  already tracks them and `BTCpuGet/SetContext` speak exactly this i386 `CONTEXT` — so they got
  real marshallers, not a refusal. Get was writing a 1232-byte host `CONTEXT` into the guest's
  716-byte buffer. Self-thread only (cross-thread refused loudly — it would confidently return
  the *wrong* thread's registers); control/integer/segments only, with unsupported
  `ContextFlags` bits cleared in the reply rather than left looking answered.
  Verified by two new `fault32.exe` rungs — a canary behind the CONTEXT (the standing
  negative control for the overrun) and a Get→Set Eip redirect, with `0x600D` moved
  into the landing site so the exit code *only* means the redirect worked.
  **Owed: arm64 has ZERO functional coverage of this.** The probe guests are staged
  by `dll/win32/wow64cpu/CMakeLists.txt`, which is `if(ARCH STREQUAL "amd64")`, and
  fault32's launcher is `#[cfg(target_arch = "x86_64")]` because its rung 1 (hardware
  fault → guest SEH) is still owed on arm64. Rungs 4-5 are arch-neutral but trapped
  behind rung 1 in one binary, so closing this means a separate ctx32 guest **plus**
  an arm64 staging path. It matters because arm64's CPU layer is FEX, not
  `wow64cpu.S`: exactly the `#ifndef _M_ARM64` branches that go untested.
- **arm64 warm build can end with a STALE cohab DLL — OPEN, not reproduced** (2026-07-25,
  task #70). A gate's arm64 build shipped `kernel32.dll` linked 331ms *before* its own
  `libkernel32_rust.a`; `artifact-check` caught it and a plain warm rebuild fixed it with no
  source change, so it was real staleness, not a flaky checker. Two hypotheses eliminated
  (sccache stop-on-entry — already replaced by pinned per-worktree ports; and port collision
  — all 11 worktrees hash distinct). Condition present at failure and absent from the repro:
  concurrent sibling-lane builds. The ninja graph is correct, so it is an ordering violation,
  not a missing edge.
- **winlogon 0xC000021A→0x4C init race — PREMISE REFUTED + NOT REPRODUCING** (2026-07-14,
  §9.82). The "owed publish-last ordering fix" is already in the tree at three nested levels
  (csrsrv step-ordering, CsrLoadServerDll, basesrv SharedSection-last), and the tripwire
  evidence (identical kernel VA across hits) never fit a race. 20/20 arm64 boots clean with
  the detector proven visible; zero hits in 1254 retained run dirs. Re-open ONLY on a fresh
  `[kernel32] BASE_STATIC_SERVER_DATA CORRUPT` print, starting from its printed fields.
- **win32k `DialogBoxParamW` dialog-creation race — NOT REPRODUCING, tripwire armed**
  (2026-07-17, §9.12 addendum). 0 hits / 20 boots across three regimes (contended-parallel
  TCG / sequential TCG / native KVM) with the path proven exercised in all 20. The old
  mitigation had NO working detector (its `ERR!` was compiled dark behind Wine debug
  channels) — replaced by a permanent unconditional pair in msgina `gui.rs`:
  `[MSGINA] status dialog up` each boot + `[MSGINA] 9.12-TRIPWIRE … worker tid=N` on a hit.
  A hit leaves the worker wedged in win32k with the tid printed — dump its kernel stack
  (`inspect.sh dump-thread`) for the exact blocking site. Re-open only on a tripwire line.
- **arm64 kmtest-sweep late-run user-process corruption** (~2/4 sweeps since the §9.96
  un-quarantine of MmSection/ZwMapViewOfSection, 2026-07-17; deeply characterized 2026-07-18,
  §9.97) — a *later* kmtest_.exe launch (77+ deep) dies with `0xC000001D` (executing garbage
  bytes in its still-mapped image `.text` — `Instr=0x00B000B0` vs a totally different on-disk
  word) or `0xC0000005` at `ntdll RtlpCoalesceFreeBlocks/RemoveEntryList` during process-init
  heap-extend (page-aligned FAR); manifests as `IoReadWrite`/`NtSystemDebugControl`/
  `IoDeviceObject` NO-END/FAIL-EXIT ratchet noise. **PROVEN: a physical-page-reuse bug** — a
  frame backing a still-mapped user page is freed/re-handed-out (image face = remapped-and-
  overwritten; heap face = unmapped → not-present). Disproven: rtl_heap translation bug (heap
  is faithful/victim), and the §9.96 section path (that fix works correctly). Same PFN family
  as `ZwAllocateVirtualMemory` 0x4E + `MmMapLockedPagesSpecifyCache` (task #7) — and as of
  2026-07-25 that is no longer a guess, it is **the same check** (§9.124). Task #7's recorded
  "BUGCHECK 0x1000 (PFN_LIST_CORRUPT-class, P1=0x401) in the Rust MDL-map path" was poisoned by
  §9.113: `0x1000` was an INVENTED stop code appearing at exactly four sites in the whole pre-fix
  kernel, all in `ARM3/virtual.rs`, subcodes `0x61940/0x61940/0x400/0x401`. So `P1=0x401`
  uniquely identifies `MiDeletePte`'s PFN back-pointer check — a different file and subsystem
  from the note. That same check is `#ifdef`'d OUT on arm64 and replaced by a silent
  `Pfn1->PteAddress = PointerPte` repair, added during Milestone-11 bring-up with the comment
  "pages are reused across session/process boundaries and the PFN database doesn't track the new
  PTE correctly" — a verbatim description of this bug. **arm64 has been suppressing the one
  detector that fires AT the reuse.** 2026-07-25: the repair is kept (removing it turns a boot
  into a bugcheck) but is now LOUD — a `[PFNMISMATCH]` line prints the PTE, the stale
  back-pointer, the PTE value and the PFN index at the moment of divergence. Silence is also a
  result: it eliminates MiDeletePte as the reuse path. Owed next step: a "free-while-mapped" tripwire at the RosMM page-free site
  (assert `MmGetRmapListHeadPage(pfn)==NULL`) to catch the premature free. Section tests stay
  ACTIVE (the canary). Field manual §9.97 (method + full evidence); task #19.
  **2026-10-08: the `MmMapLockedPagesSpecifyCache` face was NOT this bug.** Its 0x401 had its
  own cause: `MiMapLockedPagesInUserSpace` hand-packed `VadType` at bit 0 (it is bit 52 on
  64-bit), so `MiUnmapLockedPagesInUserSpace` refused the VAD and never unmapped, and process
  teardown deleted PTEs it did not own. Fixed and un-quarantined (see below). The page-reuse
  hunt above stays open; drop the task #7 face from its evidence.

  **Tripwire site pinned down (2026-07-26), with the ordering trap that would have made it
  always-NULL.** The free site is `mm/freelist.rs:391 MmDereferencePage` — the
  `if rc - 1 == 0` branch, which ends in `MiInsertPageInFreeList(pfn)`. The check must go at the
  **TOP of that branch**: `MmGetRmapListHeadPage` returns NULL unless `awe_allocation()` is set
  (`freelist.rs:333`), and the branch clears `awe_allocation` two lines before the free — so a
  tripwire placed anywhere after that reads NULL on every page and silently proves nothing.
  Make it a LOUD PRINT, not an assert: `MmAllocPage` (`freelist.rs:428`) defensively clears
  `rmap_list_head` on *allocation*, which is itself evidence that stale non-NULL heads survive
  frees today, so a fatal assert would fire on benign leftovers as well as real
  free-while-mapped. Same call as the `[PFNMISMATCH]` precedent — made loud, deliberately not
  fatal.

  **It is not one suppressed detector — it is TWELVE, and eleven were still silent
  (2026-07-26).** The `[PFNMISMATCH]` note above treats `MiDeletePte`'s back-pointer check as
  *the* detector arm64 turned off. Enumerating the MM page-lifecycle paths mechanically says
  otherwise: **12 sites** hard-fail on x86 with `KeBugCheck(MEMORY_MANAGEMENT)` and have an
  arm64 arm that recovers silently instead (7 of them a bare `return STATUS_UNSUCCESSFUL`) —
  `mm/rmap.rs` ×3, `mm/pagefile.rs` ×6, `mm/balance.rs`, `ARM3/virtual.rs` ×2. So arm64 is not
  looking in twelve of the places x86 looks, all inside the subsystem this bug lives in, which
  is the structural reason the corruption only ever surfaces as a distant victim.

  All eleven remaining are now armed with `mm_guard_trip!` (`lib.rs`) — bounded prints, every
  recovery kept, `[MMGUARD] <site> hit#=N` plus operands. **Silence from an armed site is a
  result**: it eliminates that site.

  **QUALIFIED 2026-10-03 — only on arm64. `mm_guard_trip!` is `#[cfg(target_arch =
  "aarch64")]` and expands to NOTHING on i386/amd64**, because its printer
  `ARM64_UART_TRACE_HEX` is an arm64 header macro. Verified against the binaries, not the
  source: `strings build-<arch>/ntoskrnl/ntoskrnl.exe | grep -c MMGUARD` gives **arm64 43,
  amd64 0, i386 0**. So all 14 armed sites are blind on x86 and their silence there is
  uninterpretable — the same "probe whose silence has a hidden precondition" trap this entry
  already names, arriving from the direction nobody checked. Any reasoning of the form "x86
  shows nothing at these sites" is vacuous; I was one step from resting a kernel change on it.

  **Owed, with its risk stated so the deferral is not silent:** make the guard portable, then
  decide fatality. The obvious printer is `ntkrnl_sys::driver_ddk::DbgPrint` (used portably in
  `mm/section.rs`), but the arm64 path is a raw UART write that is safe at any IRQL and in
  early boot, and several of the 14 sites sit in PFN-lock/high-IRQL context — so a naive swap
  risks a deadlock in the subsystem these guards exist to watch. Needs a per-site context audit
  plus a 3-arch smoke, which is why it is not bundled with the #19 closure.

  **RESOLVED on every arch (2026-10-03/04).** `mm_guard_trip!` went portable (11 sites,
  `DbgPrint` on x86) on 10-03; the three spinlock-held sites use `mm_guard_trip_atomic!`, which
  now writes through `raw_trace_hex` -- the arm64 UART tracer, or on x86 a polled COM1 write
  that takes no lock and is safe at any IRQL. Verified on the binaries: `MMGUARD` strings in
  `ntkrnlmp.exe` are now **amd64 42, i386 42** (from 0 on 10-03). All 14 sites report on all
  three arches, so x86 silence at them now means something.

  Related and also owed: `MmInsertRmap`'s two early returns (`mm/rmap.rs:453`, `:476`) still
  `return` where the C `KeBugCheck(MEMORY_MANAGEMENT)`s (`ntoskrnl/mm/rmap.c:363`, `:380`), and
  the returns are **not** arch-gated even though their prints are. Restoring the bugcheck is
  correct on the contract and the arm64 evidence says they never fire (639 rounds + a
  probe-verified sweep, 0 hits) — but there is no x86 evidence at all, per the paragraph above,
  so instrument first and escalate second. The one to read first is
  **`rmap.MmDeleteRmap mapping-not-in-list`**: it means `MmDeleteRmap` walked the entire rmap
  list and did not find the `(Process, Address)` mapping it was told to delete, i.e. the
  caller believes the page is mapped there and the PFN database disagrees — *the* precondition
  for freeing a still-mapped frame, arrived at from the rmap side instead of the PFN side.

  **Also settled, and it redirects face C:** `ex-rust/src/pushlock.rs` was audited line-for-line
  against the original C (the file embeds it as comments) and is a **faithful translation** —
  `ExfWakePushLock`, `ExfReleasePushLock`, `ExfReleasePushLockExclusive` and the exclusive
  acquire all match, including an inherited upstream livelock (a failed CAS never refreshes
  `OldValue`) that does not fit face C anyway, since face C's thread is *parked*, not spinning.
  Two apparent bugs were checked and are not bugs: `debug_assert!(!x != 0)` is a bitwise-not
  that makes the assert always true (real, cosmetic, release-inert), and the spin loop's
  `EX_PUSH_LOCK_WAITING` where the C says `EX_PUSH_LOCK_FLAGS_WAIT` — **different names, both
  equal 2**. With the algorithm exonerated, HOLDER-STUCK points at a wait block made
  unreachable by memory corruption, which is where face A already pointed. Do not re-audit the
  pushlock; go to the `[MMGUARD]` output.

  **BOTH PROBES ARE NOW IMPLEMENTED AND IN THE SHIPPED KERNEL (2026-07-26).**
  - `[FREEMAPPED]` — `mm/freelist.rs` `MmDereferencePage`, at the TOP of the `rc - 1 == 0`
    branch exactly as pinned above, bounded at 32 prints plus a running total so it cannot
    bury the serial log it exists to inform.
  - `[KSTACK]` — `ke/arm64/stubs.rs`, inside the existing `[KEXC]` kernel-mode-unhandled block,
    so it costs nothing until the boot is already dying. Prints `SP`, `StackBase`, `StackLimit`,
    `InitialStack`, `FaultVA` and `Arm64DumpPte(FaultVA)` — the three-way discriminator below.

  Both were confirmed present with `strings ntoskrnl.exe | grep -c` **before** any boot
  (field manual §9.87). That check earned itself immediately: the first `[KSTACK]` attempt did
  not compile at all (`E0659` — `stubs.rs` glob-imports both `crate::ke::ke_defs` and
  `ntkrnl_sys::mm`, and both export a `KeGetCurrentThread`; take ke_defs', which returns
  PKTHREAD so the stack fields are reachable), and a soak would otherwise have run for hours
  against a kernel with no probe in it. **And then one did anyway** — the check was pointed at
  the built module while the soak booted a frozen `.iso` cut four hours earlier (see the
  retraction below). Checking the binary is necessary and not sufficient; check the media.

  > **RETRACTION (2026-07-26): the soak below was NOT instrumented — the probes were never in
  > the media.** The image was frozen at 22:42 for run-to-run comparability; `[FREEMAPPED]` and
  > `[KSTACK]` landed at 02:43, four hours later. `strings livecd-smp.iso | grep -c FREEMAPPED`
  > = **0**, same for `KSTACK`. The §9.87 check was run against
  > `build-arm64/ntoskrnl/ntoskrnl.exe` — the wrong artifact. What SURVIVES: the face taxonomy,
  > the frequencies, and the `0x50` operand reading, all of which come from bugcheck operands and
  > the census, and both of those *were* in that media. What is VACUOUS: every claim below
  > phrased as "under the probes", and any reading of the tripwires' silence — nothing was
  > listening. Re-run on freshly-cut media before treating a probe's silence as a result.

  **THE HEADLINE FROM 9 SOAK ROUNDS (2026-07-26): this is NOT one bug.** Two soaks
  on fixed media, `-smp 1`, same binary within each run:

  | face | n | signature |
  |---|---|---|
  | clean / ratchet-noise | 6 | `sweep=done`, 85–86 ok of 89, ~75–130s |
  | **A — memory/stack** | 1 | `BUGCHECK 0x50`, died 69/89 on `ZwWaitForMultipleObjects`, 77s |
  | **B — sweep no-launch** | 1 | desktop reached, `launched=0`, 87min, **no** `CENSUS STUCK` |
  | **C — holder-stuck** | 1 | `CENSUS … verdict=HOLDER-STUCK(no signal ever)`, 79/89, 12 bad, 78min |
  | **D — invisible hang** | 1 | 77/89, 10 bad, 78min, repeated 180s test timeouts, **census sees NOTHING** |

  ~33% of rounds fail, spread over **three mechanisms that are demonstrably different** (B vs C
  disproven below; A is a bugcheck while B and C never crash at all). **This reframes the flip
  blocker:** "fix the arm64 flake" is not one fix, and a conformance baseline cannot be seeded
  until each face is either fixed or the sweep is made robust to it. It also explains why the
  historical notes read inconsistently — `ZwWaitForMultipleObjects NO-END`, `0xC0000005`,
  `0x1E`, `0x50`, hangs — they were sightings of different bugs filed under one heading.
  Each face's evidence is below; the per-round data is in the soak ledgers, and the two
  reproducing serials are kept out of `/tmp` rotation.

  **FIRST REPRODUCTION (2026-07-26) — no probe fired (see the retraction: none were in the
  media), but the OPERANDS alone point hard at the STACK.**
  A 4-round `-smp 1` kmtest soak on fixed media reproduced once (rounds 1/3/4 clean or
  ratchet-noise; ~25%, in line with the prior base rate). Round 2 died at test **69 of 89, on
  `ZwWaitForMultipleObjects`** — immediately after the `ZwCreateSection` / `ZwMapViewOfSection`
  canaries, and the same test the earlier `-smp 2` run C failed with `0xC0000005`:

      *** BUGCHECK: 0x00000050 (0xffff8000050f4030, 0x2, 0xffff8000050f3e20, 0x0)

  Read the operands against the raise site (`ARM3/pagfault.rs`, the `P4=0` arm, which fires
  when `TempPte.soft_protection() == MM_ZERO_ACCESS`): **P3 is `TrapInformation`, a KTRAP_FRAME
  pointer — not a PC.** A trap frame lives ON the kernel stack, and the faulting address P1 is
  only **0x210 above it**, across the `...f4000` page boundary. Stacks grow down, so that is a
  reference to *already-used* stack — the interrupted frame's own data — whose page is no longer
  present, while the page holding the trap frame (`...f3000`) still is. A kernel stack is
  contiguous and fully mapped, so **a live kernel stack lost a backing page.** The immediately
  preceding serial is `PspUserThreadStartup: returning` for a `kmtest_.exe` thread.
  That is the same shape as the `0x1E` face (a store into the trap frame faulting on a
  kernel-stack VA), which makes stack-page loss the unifying explanation for both, and it is a
  near relative of the already-fixed §9.94 reaper bug (a stack freed without the SwapBusy spin).
  Fact vs inference: the operands and the raise arm are measured; "a live stack lost a page" is
  the reading of them, and the `[KSTACK]` dump added below is what turns it into a fact.

  **FACE A REPRODUCED ON PROBE-BEARING MEDIA (2026-07-29) — and `[KSTACK]` REFUTES the
  "live stack lost a page" reading.** Round 4 of the instrumented soak, ~15 minutes in,
  `-smp 1`, died at test **71** (the earlier reproduction died at 69 — same neighbourhood):

      [MMGUARD] rmap.MmDeleteRmap mapping-not-in-list hit#=0x1
      [MMGUARD]   Page=0x50  Process=0xFFFFFA000639AC20
      [MMGUARD]   Address=0x50000  listhead=0x0
      [PS] PspExitThread entered
      [KSTACK] SP=0xFFFF8000048C8FA0        TrapFrame=0xFFFF8000048C8E40
      [KSTACK] StackBase=0xFFFF8000048EF000 StackLimit=0xFFFF8000048DD000
      [KSTACK] InitialStack=0xFFFF8000048EEE00
      [KSTACK] FaultVA=0xFFFF8000048C9050
      *** BUGCHECK: 0x50 (0xffff8000048c9050, 0x2, 0xffff8000048c8e40, 0x0)

  **Apply this entry's own sanity check first:** `StackLimit < InitialStack < StackBase`
  holds, and `StackBase - StackLimit = 0x12000`, the forced large stack. So the bounds are
  self-consistent and this is **NOT** the mis-mapped-structure failure mode — the `KTHREAD` is
  being read correctly, and the numbers can be trusted.

  **Given that, the finding is that `SP` is 0x14060 (~80 KB) BELOW `StackLimit`.** `TrapFrame`
  and `FaultVA` are down there too, and `FaultVA` is again exactly **0x210 above the trap
  frame**, matching the earlier reproduction. The thread is not executing on the stack its own
  `KTHREAD` describes.
  - That **refutes "a live kernel stack lost a backing page"**: the stack it names is intact
    and correctly described; execution is happening ~80 KB outside it.
  - It is also not a plain overflow — running off the bottom faults at the guard page
    immediately below `StackLimit`, not 80 KB further down.
  - The reading it *does* fit: the thread is running on a **stale kernel stack** — a
    previously-allocated, since-freed one (kernel stacks come from adjacent system PTEs, so a
    prior stack plausibly lived at `0x…48C8000`). That puts it back in the §9.94 family (a
    stack freed while still in use) rather than the paging family, and the two lines
    immediately before it — a first-ever `MmDeleteRmap mapping-not-in-list` with a **NULL
    listhead**, then `PspExitThread` — are both on the thread-teardown path.

  **Fact vs inference, kept separate:** the register/bounds values, their mutual consistency,
  the 0x210 offset, and the MMGUARD hit are *measured*. "Running on a stale stack" is the
  reading of them, and "the MMGUARD rmap hit is causally upstream of the 0x50" is **not
  established** — it fired 68 serial lines earlier, with `PspExitThread` in between, and one
  co-occurrence is not a link. **Next:** dump `Arm64DumpPte(FaultVA)` (already in `[KSTACK]`'s
  repertoire) and, more decisively, record the thread's stack at *switch* time — if SP belongs
  to a stack that `MmDeleteKernelStack` already released, the reaper/SwapBusy path is the
  target, not paging.

  > ## CLOSED (2026-08-01): stale FreeLDR identity PTEs in recycled user page tables
  >
  > **Root cause.** FreeLDR's identity-mapped page-table *pages* get recycled as user-space page
  > tables while still holding FreeLDR's own entries (VA==PA, global, EL1-only), and on ARM64
  > TTBR0 **is** the user half. A freshly reserved user range therefore sits on valid-looking
  > descriptors, so (a) the fault that should demand-page it never fires, and (b) teardown
  > decodes the stale descriptor into a PFN that names no frame — VA `0x50000` → pte `0x50703`
  > → PFN `0x50`, far below QEMU virt's `0x40000000` DRAM base. `MmDeleteRmap` then reports
  > mapping-not-in-list, and `MmReleasePageMemoryConsumer(MC_USER, 0x50)` hands the allocator a
  > frame that was **never allocated** — the deterministic corruption behind all four stop codes.
  >
  > Why arm64 only: amd64 carries the equivalent guard in `ARM3/sysldr.rs`
  > (`#[cfg(target_arch = "x86_64")]`), whose comment describes this exact failure mode. 148 x86
  > sweep rounds could not reproduce it.
  >
  > **Fix.** `MiPurgeStaleUserPtes` (`arm64/page.rs`), called from `MmCreateMemoryArea` — the one
  > choke point every user VA reservation passes through, so VirtualAlloc and section views are
  > covered together instead of path by path. Skips 2MB at a time when the PDE is absent, so the
  > common case is not O(pages). Also restored the ARM64 block of `NtAllocateVirtualMemory` that
  > the port had skipped behind an expired premise (field manual, "A deferral note outlives the
  > premise that justified it") — correct on its own merits, though it does **not** cover the
  > section-view path that this bug took.
  >
  > **Evidence.** `[MMGUARD] rmap.MmDeleteRmap mapping-not-in-list` fired once per run on every
  > run across 3+ media builds; after the fix, **0 hits**, and `ZwMapViewOfSection` went
  > **pass=121 fail=13 → pass=123 fail=11**. The extra passes are the independent corroboration:
  > silencing a guard cannot make test assertions succeed. Ratchet holds, sweep 91/88 in 67s (no
  > boot slowdown from the purge).
  >
  > **What cracked it** (method worth reusing): the raw descriptor. `Page` alone was ambiguous
  > for days, and two intermediate readings were wrong — `balance.rs`'s `RMAP_IS_SEGMENT` bug was
  > real but not this, and `valid()` is only bit 0 so it cannot distinguish a hardware descriptor
  > from a software PTE. Logging `OldPte.Long` into the always-on flight recorder, keyed by VA,
  > settled it in one boot. A probe gated on `pfn < MmLowestPhysicalPage` fired zero times and was
  > **uninterpretable** — never use a probe whose silence has a hidden precondition.
  >
  > <details><summary>Original 2026-07-29 characterization (kept — the reasoning that got here)</summary>
  >
  > ## ROOT CAUSE CANDIDATE FOUND (2026-07-29): `MmDeleteRmap` loses the mapping, on EVERY run
  >
  > **The arm64 blocker's crash face is not a flake. The corruption is deterministic; only its
  > CONSEQUENCE is probabilistic.** Across 20 instrumented `-smp 1` rounds:
  >
  > | rounds | `MmDeleteRmap mapping-not-in-list` |
  > |---|---|
  > | 14 that ran the sweep and finished **clean** | **1 each** |
  > | 2 that stalled | **1 each** |
  > | 3 that BUGCHECKed (`0x50`, `0x1A`, `0x1E`) | **1 each** |
  > | 3 `B:no-launch` (never ran a test) | **0** |
  >
  > It fires **once per run, every run that maps a section** — and never when no test ran,
  > which is exactly the control. The operands are identical every time, across two different
  > media builds and three different stop codes:
  >
  >     [MMGUARD] rmap.MmDeleteRmap mapping-not-in-list hit#=0x1
  >     [MMGUARD]   Page=0x50   Process=0xFFFFFA000639AC20
  >     [MMGUARD]   Address=0x50000   listhead=0x0
  >
  > `listhead=0` — the PFN's rmap list is **empty** when the unmap tries to remove its entry.
  > So either the rmap was never inserted, or it was already removed. Downstream, a frame whose
  > reverse mapping was lost is a frame that can be freed and re-handed-out while still mapped,
  > which is precisely the "distant innocent victim" shape this whole entry has been chasing.
  >
  > **Why it looked like a flake:** the bookkeeping breaks on every run; whether the damaged
  > frame gets *reused* before the sweep ends is the coin flip. That single fact reconciles
  > face A's three different stop codes, the stalls, and the clean rounds — one cause, symptom
  > selected by timing.
  >
  > **This gives a DETERMINISTIC ORACLE, which changes the economics completely.** A candidate
  > fix no longer needs a soak: boot once, and ask whether `[MMGUARD] MmDeleteRmap
  > mapping-not-in-list` still appears. Seconds, not hours.
  >
  > **Note the probe that caught this** is one of the eleven arm64 MM invariant suppressions
  > armed on 2026-07-26 — it had never run on probe-bearing media until tonight.
  >
  > ### Hunt log — two hypotheses raised and KILLED by instrumenting instead of guessing
  >
  > **1. "`MmInsertRmap`'s silent returns skip the insert" — REFUTED.** `MmInsertRmap` has two
  > early returns commented *"defensive: skip instead of bugcheck"* where the C
  > (`mm/rmap.c`) calls `KeBugCheck(MEMORY_MANAGEMENT)`: on lookaside-allocation failure, and
  > on `MmGetPfnForProcess(Process, Address) != Page`. That is a textbook silent-degrade and
  > was the obvious suspect. Both were instrumented with `mm_guard_trip!` and **neither fires**
  > in a round where `MmDeleteRmap mapping-not-in-list` does. The insert path is not being
  > skipped. (The two silent returns are still wrong and should be restored to loud failures,
  > but they are not this bug.)
  >
  > **2. "The `MmFreeSectionPage` callback's parameters are swapped" — REFUTED.** The Rust
  > signature `(Context, MemoryArea, Address, Page, SwapEntry, Dirty)` matches
  > `ntoskrnl/mm/section.c:3533` argument for argument.
  >
  > ### The live lead: `Page` looks like it was derived from the VIRTUAL address
  >
  > The operands are `Address=0x50000`, `Page=0x50` — and **`0x50000 >> PAGE_SHIFT == 0x50`
  > exactly**, in every occurrence, across media builds. That is the signature of a physical
  > frame number computed from a *virtual* address. It would explain `listhead=0` perfectly:
  > nothing was ever inserted under that fabricated PFN, because the insert used the real one.
  > **Caveat, not yet excluded:** VA `0x50000` could legitimately be identity-mapped to PFN
  > `0x50`, which would make the relation a coincidence. Check that before building on it.
  >
  > **UPDATE — the `Page` fabrication theory is DEAD, and with it my own lead.**
  > `MmDeleteVirtualMapping` (`arm64/page.rs`) derives the out-param honestly:
  > `*Page = OldPte.page_frame_number()`, straight from the PTE it just exchanged out. So
  > `Page=0x50` is the **real** frame, VA `0x50000` → PFN `0x50` is simply an identity mapping,
  > and `Page == Address >> PAGE_SHIFT` was the coincidence the caveat warned about. Do not
  > spend time re-deriving this.
  >
  > **So the trail is now narrow and the question is sharp: was `MmInsertRmap` ever CALLED for
  > this page?** Four candidates eliminated by evidence, not opinion:
  > 1. `MmInsertRmap`'s two silent early-returns — probed, neither fires.
  > 2. `MmFreeSectionPage`'s callback signature — matches the C argument for argument.
  > 3. `MmFreeMemoryArea`'s page walk — zero-inits `Page` per iteration, fills it as an
  >    out-param from the unmap, never from the VA.
  > 4. `MmDeleteVirtualMapping`'s PFN derivation — reads the PTE (above).
  >
  > What is left is the **map** side, not the unmap side: find who should call `MmInsertRmap`
  > when a section view is mapped at a user VA, and prove it runs for this page. A missing or
  > mis-keyed insert (wrong `Process`, or an `Address` that was not `PAGE_ROUND_DOWN`ed the
  > same way on both sides — note `MmInsertRmap` rounds and `MmDeleteRmap` does **not**) fits
  > every observation including `listhead=0`. Probe `MmInsertRmap`'s SUCCESS path for this VA
  > and compare the key against what the delete looks up; the one-boot MMGUARD oracle makes
  > that a single cheap experiment.
  >
  > *(historical, superseded by the above)* **Next hop — the walk is EXONERATED.** `Page` reaches
  > `MmFreeSectionPage` as a parameter from `MmFreeMemoryArea`'s page walk (`mm/marea.rs`), and
  > that walk is correct: it zero-initialises `Page` per iteration and fills it as an **out
  > parameter** of `MmDeleteVirtualMapping` (or `MmDeletePhysicalMapping`), i.e. from the PTE,
  > never from the virtual address. So if `Page` really is `VA >> PAGE_SHIFT`, the fabrication
  > happens *inside* `MmDeleteVirtualMapping` — that is the next function to read, and the
  > alternative (the VA is genuinely identity-mapped and the relation is coincidence) has to be
  > excluded there too. The one-boot MMGUARD oracle makes each attempt cheap.
  >
  > Two things noticed in `marea.rs` while reading it, neither the bug but both worth an issue:
  > the callback parameter is *named* `_KWAIT_REASON_FreePage` (a bindgen constant name leaked
  > into a parameter name by the translator), and the phys-vs-virt unmap branch is selected by
  > `FreePage.is_none()`, with the function pointers laundered through `usize` + transmute to
  > stop LLVM folding them — check that indirection still matches the C's intent.
  >
  > </details>

  **THE TRIGGER IS LOCALISED (2026-07-29, 21 rounds in 44 min): the process teardown between
  `ZwMapViewOfSection` and `ZwWaitForMultipleObjects`.** Three failing arm64 rounds, three
  *different* symptoms, all at the identical point:

  | round | symptom | elapsed |
  |---|---|---|
  | 4 | `BUGCHECK 0x50` | 71.6s |
  | 8 | stall, `DID-NOT-FINISH` | 866.8s |
  | 15 | `BUGCHECK 0x1A` (MEMORY_MANAGEMENT) | 76.2s |

  Every one ends with `Finished test ZwMapViewOfSection` and **`ZwWaitForMultipleObjects`
  never starts**. In a clean round the order is 68 `ZwCreateSection` → 69 `ZwMapViewOfSection`
  → 70 `ZwWaitForMultipleObjects`. The sweep runs **one `kmtest_.exe` process per test**, so
  the failure window is the *gap between two tests*: the teardown of the process that just
  mapped sections, or the creation of the next one. That is precisely where the `[KSTACK]`
  round's other evidence sits — `[PS] PspExitThread entered`, and an `MmDeleteRmap`
  mapping-not-in-list for a **user** VA (`Address=0x50000`), which is what unmapping a view at
  process exit does.

  **This unifies face A with the stall**: same trigger point, symptom varying with timing
  (fault vs. wedge). It also matches the earlier reproduction, which the notes recorded as
  "died on `ZwWaitForMultipleObjects`, immediately after the `ZwCreateSection` /
  `ZwMapViewOfSection` canaries" — the same gap, described from the other side.

  **REORDER EXPERIMENT RUN, and the victim is incidental.** `ZwWaitForMultipleObjects` was
  moved from position 71 to position 2 (all 91 tests kept, so round time stayed ~63s). It then
  ran at position 2 **without incident**, and a round still died — `BUGCHECK 0x1E`
  (`P1=0xC000001D`, STATUS_ILLEGAL_INSTRUCTION) — with the serial's last event again
  `Finished test ZwMapViewOfSection` and the *new* next test (`RtlCaptureContextKM`) never
  starting. So the crash follows **`ZwMapViewOfSection`**, not the test that happens to be
  behind it: the victim is whatever runs next, which is why the stop code moves around.
  (A prior attempt to cut the list to 3 tests was abandoned — truncating it breaks the sweep's
  completion detection, so each round drained to the full timeout at 576s versus 63s for the
  whole 91-test list. Reordering, not truncating, is the right lever here.)

  **A FOURTH face — HOLDER-STUCK, and the kernel's own classifier names it.**
  Soak run 2 round 4: `launched=79 ok=66 bad=12`, **no bugcheck**, 4674s (round 3 swept the same
  media in 75s — 62× faster). The sweep degraded into repeated per-test `TIMEOUT … (180s) -
  terminating` (NtSystemDebugControl, PoIrp, …) until the drain budget ran out. The cause is on
  serial:

      [CENSUS] STUCK kmtest_.exe pid=816 tid=812 GateWait obj=ffff8000049044e0 parked=1 sat=0 sig=0
      [FLIGHTREC]   no events for obj=ffff8000049044e0 in the last 16384

  **Read the verdict field, not the symptom.** `census.rs` classifies `sig == 0` as
  `HOLDER-STUCK(no signal ever)` and reserves lost-wakeup for `signals >= parked` with the
  waiter still parked. All 97 census lines in this run say HOLDER-STUCK. `synctrace_signal()` is
  called at the TOP of `KeSignalGateBoostPriorityImpl`, before any lock, so it counts every
  signal *intent* — `sig=0` therefore means **nobody ever called the signal**, not that a signal
  was dropped. (An earlier revision of this entry called it a lost wakeup; that was the author
  overwriting the instrumentation's own conclusion with a guess, and it points the investigation
  in the opposite direction.)
  So the gate primitives are NOT implicated: look at whatever owns that gate and was supposed to
  complete. The `KeWaitForGate` / `KeSignalGateBoostPriority` pair in `ke/gate.rs` was read and
  both sides take the dispatcher-object lock, re-check `SignalState`, and pop under the thread
  lock — no window found. Only ONE thread is stuck, so the would-be signaller is not itself in
  GateWait. Note `obj=ffff8000049044e0` sits in the same `0xffff8000_04/05` VA family as the
  fault addresses, which is suggestive and nothing more.

  **A FIFTH face, D — a hang the instrumentation cannot see, which is itself the finding.**
  Round 8: `launched=77 ok=66 bad=10`, no bugcheck, 4652s, degrading into repeated
  `TIMEOUT … (180s) - terminating` (IoReadWrite, NtCreateSection, NtSystemDebugControl — the
  §9.97 quarantine family). Superficially identical to face C, but the serial carries exactly
  ONE census line: `[CENSUS] sync watchdog up (10s cadence, gate waits)` and **zero STUCK
  reports**. So no thread was parked in `GateWait` at all, and whatever the tests are blocked on
  is a primitive the watchdog does not observe — its own banner says *gate waits*.
  **Do not read C's absence as health here:** a silent census means "not a gate wait", not
  "nothing is stuck". That is the same not-looking-vs-looked-and-clean ambiguity §9.122 is about,
  and it currently splits one symptom (a stalled sweep) across two very different diagnoses.
  ~~**Owed:** widen the census to report ANY thread stuck >N seconds with its `State` and
  `WaitReason`, not only `GateWait`.~~ **DONE 2026-07-29** (`ke/census.rs`). The scan now keys
  on `(thread, object, State, WaitReason, WaitTime)` for every parked thread, not just
  `GateWait`:
  - `WaitTime` is in the key deliberately. It is written only at state transitions (the
    `KiSetWaitTime` inlines on park, `thrdschd.rs:479` on going Ready), never periodically, so
    it stays constant while a thread is genuinely parked — and it stops a thread that wakes and
    re-waits on the same object from reading as continuously stuck, which `(thread, object)`
    alone could not distinguish.
  - Threads on **kernel-internal lock/resource** wait reasons (`WrPushLock`, `WrFastMutex`,
    `WrGuardedMutex`, `WrResource`, `WrKeyedEvent`, `WrMutex`, `PageIn`, `PoolAllocation`, …)
    get a named per-thread `[CENSUS] STUCK … reason=WrFastMutex(34)` line, capped at 8/scan.
    NT's *generic* reasons (`Executive`, `WrQueue`, `WrLpcReceive`, `UserRequest`, …) are
    deliberately excluded from per-thread reporting — server and worker threads park on those
    forever by design and would drown the log.
  - Everything parked lands in a **wait-reason histogram** that prints only when the profile
    *shifts* (a bucket moving by ≥4, or a reason appearing at all), so a healthy system is
    silent and threads piling into one reason — face D's signature — prints once as they pile
    in. Capped at 200 prints/boot.
  - The startup banner now states the coverage (`gate waits + all parked waits w/ reason`),
    because the old banner's honest reading was *"nothing is stuck **in a gate wait**"* and it
    was being read as "nothing is stuck". That string doubles as a `--require-probe` literal so
    a silent census can never again be confused with an absent one.
  Verified live on a green 47s arm64 boot: banner present, `[EXP]`×6 + `[PHASE1]`×26, and zero
  STUCK/histogram output — silent when healthy, which is the design.

  **The histogram works, and here is the healthy baseline it produces** (amd64 `-smp 2`,
  clean round, kmtest sweep running):

      [CENSUS] wait profile: 65 thread(s) parked >20s (scan #3)
      [CENSUS]   Executive=7   UserRequest=43   WrQueue=8   WrLpcReceive=7

  That is precisely the picture face D never had: 65 parked threads, all in the benign
  population (message loops, worker pools, LPC servers). A stall to compare against this now
  has something to be different *from* — which is the whole point, since face D's evidence was
  previously the absence of output.

  **KNOWN FALSE POSITIVE in the first soak's data (2026-07-29).** The initial
  `is_kernel_lock_wait` set wrongly included NT's *generic* reasons `Executive`(0) and
  `WrExecutive`(7). Those are the default `KeWaitForSingleObject` reason, so `System` and
  `lsass.exe` service threads that park indefinitely by design report as STUCK — the very
  soak rounds show `[CENSUS] STUCK System pid=4 … reason=Executive(0)` ~4×/round. They are
  harmless and exactly identifiable, but **`census_stuck` in `conformance.jsonl` over-counts
  for that soak: filter `reason=Executive` before reading it as a wedge signal.** The two
  reasons are removed from per-thread reporting (they stay in the histogram, which is where a
  population of generic waiters belongs); the soak was deliberately NOT restarted for it.

  **Face C's next step is a two-line diagnostic, and it is already half-instrumented.** The only
  callers of `KeWaitForGate` in the tree are `ke/wait.rs:328` and **`ex-rust/src/pushlock.rs:487`
  and `:631`** — so a thread in `GateWait` is, in practice, blocked on a pushlock
  (`WrPushLock`), and the signaller that never ran is `pushlock.rs:198`'s
  `KeSignalGateBoostPriority(&WaitBlock->WakeGate)`. That means **HOLDER-STUCK here reads as: a
  pushlock holder never released, or released without waking.** Which pushlock is the question,
  and it is the one thing the report omits:
  - `gate.rs` accounts `synctrace_wait_park` under the **gate** address;
  - `pushlock.rs` accounts `synctrace_pl_park` under the **pushlock** address, deliberately —
    its own comment says "the wake gate is a per-wait stack object, useless as a key";
  - `census.rs:176` prints only the gate address, so the pushlock identity is *recorded and
    never surfaced*. The run's serial contains zero `WrPushLock` mentions for the stuck thread.

  **Do this next:** when a stuck `GateWait` thread's `WaitReason` is `WrPushLock`, have the
  census also print the pushlock address and *its* synctrace counters. That names the contended
  lock instead of a stack-allocated gate, and turns "something never signalled" into "this lock
  was held by that thread".

  **Suggestive, unproven:** because `WaitBlock` lives on the waiter's stack, `obj=ffff8000049044e0`
  IS a kernel-stack address — the same `0xffff8000_04/05` VA family as face A's fault addresses.
  That is consistent with A and C sharing a root cause (a stack whose backing goes away would
  also make a wake gate unreachable), and equally consistent with coincidence, since every kernel
  stack lives in that range. Do not merge the faces on this alone.

  **B is NOT C — tested, not assumed.** The obvious unifying story ("the launcher itself parked
  on a gate, hence `launched=0`") is **wrong**: the no-launch round has **zero** `CENSUS STUCK`
  lines, while the stalled round has them throughout. Two distinct faces.

  **FACE B IS NOT ARM64, AND NOT A KERNEL BUG — it is a harness/launcher race (2026-07-29).**
  The entry below asked for evidence before folding B in with the crash faces. Here it is,
  and it points the other way — *out* of the arm64 blocker entirely:
  - It reproduced **on amd64** (`-smp 2`, round 12, `launched=0`, 711s). Face B is therefore
    not arch-specific and cannot be part of an arm64-only blocker.
  - The two arm64 occurrences took **179.2s each — identical to the tenth of a second**. That
    is a fixed timeout expiring (the sweep's 180s launch budget), not a hang with random
    duration. A kernel wedge does not reproduce its wall-clock twice.
  - Both arm64 occurrences carry `census_stuck=0`: nothing parked, consistent with "the
    launcher never got going" rather than "the system is stuck".
  So B should be tracked as a **sweep-harness defect** (the launcher failing to start
  `kmtest_.exe` and timing out), not as a face of the kernel blocker. It still costs a soak
  round each time, so it is worth fixing, but it does not gate the MP flip.

  **A THIRD observable face — "sweep no-launch" (1 occurrence, cause unknown).** Soak run 2
  round 2: the guest **booted to desktop** (3 shell markers on serial) and then launched
  **zero** of the 89 tests, draining the full 87-minute budget with `sweep_rc=1`, no bugcheck
  and no probe hits. Serial ends mid-stream in netstack TDI teardown and `PspExitThread` churn.
  Host load was ~10 with a single QEMU running, so this is **not** simple starvation, and the
  same media had swept cleanly in round 1 and again in round 3. Recorded as an observable, not
  a diagnosis: it may be this bug wearing a hang instead of a crash, or an independent harness
  race. **Do not fold it into the crash faces without evidence** — and note the soak ledger
  renders it identically to a crash (`NO-VERDICT`), so read `summary.json`'s `launched`/`bugcheck`
  rather than the ledger line to tell them apart.

  **ELIMINATED (2026-07-26): a create/delete size mismatch on the kernel stack.** Worth writing
  down because the shape is suspicious and costs ~20 minutes to re-derive.
  `MmCreateKernelStack` (`ARM3/procsup.rs:280`) *forces* `GuiStack = 1` on arm64 and commits
  every page (`StackPages == StackPtes == BYTES_TO_PAGES(MmLargeStackSize)`), where x86 reserves
  large but commits only `KERNEL_LARGE_STACK_COMMIT`. `MmDeleteKernelStack` (`:210`), by
  contrast, takes `GuiStack` from its CALLER and sizes the unmap from it — so a caller passing 0
  would unmap `KERNEL_STACK_SIZE` pages of an `MmLargeStackSize` allocation and hand
  `MiReleaseSystemPtes` the wrong count. It would also take the dead-stack SList push, which on
  arm64 nothing ever drains (create's pop lives in the `GuiStack == 0` branch that arm64 never
  reaches). **All five call sites are nevertheless correct:** `thrdobj.rs:869/:895` and
  `kill.rs:341/:472` pass the thread's own `LargeStack`, which `thrdobj.rs:846` sets to 1 on
  arm64 next to the large `StackLimit`; and `win32.rs:103`'s hardcoded `MmDeleteKernelStack(old_stack, 0)`
  is inside `#[cfg(not(target_arch = "aarch64"))]` — arm64 skips the stack switch entirely
  because its stacks are already large. Both `kill.rs` sites also carry the §9.94 SwapBusy spin.
  So arm64 stacks are fully committed at creation and torn down at the right size: whatever
  removes the page, it is not this.

  **Reading the `[KSTACK]` numbers: implausible bounds may mean a MIS-MAPPED structure, not a
  corrupt stack.** The wow64-amd64 lane hit exactly that failure mode the same night
  (`335f2009cd6`): a WoW64 thread's TEB landed on top of `KUSER_SHARED_DATA`, so
  `Teb.StackBase = 0x000000000FD4BC00` / `Teb.StackLimit = 0x90A70AA000000000` read back as
  *the clock* — `InterruptTime.LowPart` and `High2Time | SystemTime.LowPart << 32`. Not corrupt
  bounds; the wrong page. That was a user TEB and `[KSTACK]` reads the kernel `KTHREAD`, so it
  is not the same bug — but the lesson transfers: if `StackBase`/`StackLimit` come back as
  nonsense, first ask whether the structure we are reading is where we think it is, and only
  then conclude the stack is damaged. Sanity check they bracket `InitialStack` and are
  `KERNEL_STACK_SIZE` (0xC000 on arm64) apart before drawing any conclusion from them.

  **Two probe-coverage lessons from that run, both now fixed.**
  1. `[KSTACK]` printed nothing, because it lives in `stubs.rs`'s `[KEXC]`
     kernel-mode-*unhandled-exception* path, which ends in `0x1E`. A `0x50` is raised straight
     out of `MmArmAccessFault` and never reaches it. The same dump is now called at all four
     live `PAGE_FAULT_IN_NONPAGED_AREA` sites (`arm64_dump_fault_stack`), so the next
     reproduction of *either* face reports StackBase/StackLimit.
  2. `[FREEMAPPED]` printed nothing, and **cannot** see this face by construction:
     `MmDereferencePage` is the rmap-tracked *user* page path, whereas kernel stacks come from
     `MmCreateKernelStack` via system PTEs and are released by a different route. Its silence
     is therefore not evidence about the stack face at all — only about the user-page face. If
     the `[KSTACK]` dump confirms a stack-page loss, the next tripwire belongs at the kernel
     stack free site, not at the page free site.

  **Earlier measurement — a HEALTHY arm64 UP boot to desktop (59s) fires NOTHING:**
  `FREEMAPPED 0`, `KSTACK 0`, `PFNMISMATCH 0`, `BUGCHECK 0`. That silence is a result, not a
  non-event: the worry that benign stale rmap heads would make `[FREEMAPPED]` chatty (the
  reason it is a print and not an assert) does **not** materialise on a normal boot, so the
  probe is precise and any future hit is signal rather than noise. It also means a clean boot
  cannot be used as evidence the probe works — only a run that reproduces the bug can.

  **First symbolicated kernel-side instance (2026-07-26) — and it points at the STACK, not at
  the page-reuse face.** `-smp 1` run F: `BUGCHECK 0x1E (0xC0000005, 0xfffff80042193788,
  0xffff8000048e8e50, 0)`, `P2 = ntoskrnl.exe+0x3788` = **`KiSynchronousExceptionEntry+4`**
  (`ntoskrnl/ke/arm64/trap.S:371`). `+0` is `sub sp, sp, #KTRAP_FRAME_LENGTH`; **`+4` is
  `stp x0, x1, [sp, #TfX0]` — the FIRST store into the freshly-allocated trap frame** — and P3,
  the faulting address, is `0xffff8000048e8e50`, a kernel-stack VA. So a synchronous exception
  arrived and the handler prolog could not write the stack underneath it.

  A stack-exhaustion suspect exists but is **NARROWER than it first looks — check the scope
  before chasing it.** `ke/arm64/kiinit.rs:63` has a file-local `KERNEL_STACK_SIZE = 0x6000`
  against `xdk/arm64/ke.h:49`'s `0xC000`, and the quest doc flags it. But it governs ONLY the
  two static P0 arrays it is declared next to — `KiP0BootStackData` and
  `KiP0DoubleFaultStackData`. **Per-thread kernel stacks are NOT half-size:**
  `ARM3/helpers.rs:400` defines arm64 `KERNEL_STACK_SIZE = 0xC000` and that is what
  `MmCreateKernelStack` (`ARM3/procsup.rs:200`) allocates from. So a kmtest thread taking an
  exception is on a correct 48KB stack, and the half-size const can only be implicated for a
  fault taken while running on **CPU0's boot/idle stack** — possible for an interrupt-time
  exception, but not the default explanation.

  Distinguishing test, in order: log `StackBase`/`StackLimit` of the current thread against P3
  at the 0x1E — that says in one boot whether the faulting SP was even inside a thread stack, an
  idle/P0 stack, or neither (the last would point back at the page-reuse face rather than
  exhaustion). Only if it lands in the P0 range is rebuilding with `0xC000` worth a sweep. Note
  this is a DIFFERENT face from the proven user-mode page-reuse corruption above
  (`0xC000001D` garbage `.text`, `0xC0000005` in ntdll heap init) — do not assume one fix
  closes both.

  **This is now the arm64 blocker for the MP-default flip** (2026-07-26): not because MP is
  implicated — it is not — but because a ratchet floor cannot be seeded from a
  non-deterministic sweep. Measured this session on arm64, all on the SAME media: `-smp 2` run
  A clean (86 ok / 3 bad), `-smp 2` run C `ZwWaitForMultipleObjects` NO-END `exit=0xC0000005`,
  `-smp 1` run B BUGCHECK `0x1E` at `FileAttributes` (71 in), `-smp 1` run D clean to the end
  (89 launched). Both CPU counts, different victims each time — the registered signature, not
  an SMP defect.
  **2026-07-25 — the `[PFNMISMATCH]` probe was RUN, and its silence is now a measured result.**
  A quarantine probe booted the arm64 candidates one list at a time (`tools/conformance_probe.py`).
  THREE of this family crashed with a recorded verdict, and the detector fired **zero** times
  across every boot: `NtCreateSection` → `0x50` PAGE_FAULT_IN_NONPAGED_AREA (read of
  `0xffff800004544040` from PC `0xffff8000048595e0`), `ZwAllocateVirtualMemory` → `0x4E`
  PFN_LIST_CORRUPT, `IoCreateFile` → `0x1E` (AV at `0xfffff800421c960c`, a driver-range PC).
  (An earlier revision said FOUR and named `MmMapLockedPagesSpecifyCache` on no evidence — the
  probe mis-attributed truncation and dropped it unrun, fixed in `fa0b294e3e4`.) **A round-2
  probe with the fixed tool has now settled every one of those:**
  `MmMapLockedPagesSpecifyCache` **CRASH** (own verdict — so the original claim was right, but
  only by luck, and only now evidenced), `IoFilesystem` **CRASH**, `MmReservedMapping` **CRASH**,
  `NpfsFileInfo` **CRASH**, `SeTokenFiltering` **INCOMPLETE** (it kills the VM outright — no
  bugcheck, QEMU exits, see the quest doc; 2026-10-08: NOT this family — an infinite loop in
  token filtering, fixed, see the entry above), and `ExFastMutex` **OK** — un-quarantined, it was
  arm64's last arch-specific entry. `[PFNMISMATCH]` still fired **zero** times across all of it.
  The probe strings are compiled into this exact kernel (verified present in
  `build-arm64/ntoskrnl/ntoskrnl.exe`, absent on i386/amd64), so this is genuine silence, not a
  missing probe — which **confirms the entry's own prediction** that `MiDeletePte` is not the
  reuse path. The `ZwAllocateVirtualMemory` crash is newly localised: `MiInsertStandbyListAtFrontImpl`
  (`ARM3/pfnlist.rs`) subcode `0xAD`, params `(pfn=0x40006, ref=0, frame=0x4259f)`; `ref==0` rules
  out the reference-count clause, so a page reaches the standby-list-front insert **without
  `PrototypePte` set**. That guard is a mistranslated `ASSERT` (C no-ops it in retail) but must
  NOT be silenced — `pfnlist.rs` is arch-generic and amd64 never trips it, so it is detecting the
  real arm64 divergence (§9.136). Blocked on offline symbolication of the `0x50` PC: the kernel
  runtime base is not printed on serial, so `addr2sym --reloc` cannot be used (task #33).
- **A lane-independent flaky STAGE costs one gate per lane, and the conductor cannot tell it
  from a bad lane** (observed 2026-08-09 on the net flake above; kept because it is a property
  of the queue, not of that bug). A red batch splits recursively to find the culprit, so a
  single flaky shared stage rejects each lane SEPARATELY and burns a full gate on each — in one
  drain all four queued lanes (`shell32-com` ×2, `smp-bringup`, `msvcrt-homebrew`, `research`)
  were rejected in succession and the queue emptied with nothing landed for ~100 minutes. Both
  cases look identical from the outside: a red gate against the same base. A lane whose diff
  cannot possibly affect the stage — docs, `tools/rustconv` Python, tests — still pays full
  freight. If this bites again: retry the flaky stage against a quiet host rather than
  mid-batch, raise the retry count for a stage already classified a known flake, or let a lane
  touching no build input skip it. One reason it stayed unowned for a day: `_net_once` labels
  the FIRST failure `NET_FLAKE` by construction, so the retries are the only thing separating a
  one-off from a permanent red — and the lane owner is told "flake" either way, before that
  distinction reaches them.
- **amd64 CLIENTINFO-on-Ctrl+Esc** (§9.41) — NOT reproducing since the §9.40 DesktopHeapReAlloc
  fix (4/4 start-menu opens; `test_start_menu_opens` gates it). Watch item only.
- **i386 "session-pool gate" `BAD gate Type=0x80`** (§9.24) — REFRAMED to pushlock-class (stack
  `_EX_PUSH_LOCK_WAIT_BLOCK.WakeGate`, not session pool); not reproducing, likely closed by the
  §9.13 WS-pushlock fixes. Re-open only on a live recurrence → GDB watchpoint on the WakeGate byte.
  *i386-retirement: moot once the native i386 kernel is removed.*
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
  *(Superseded entry, kept for its reasoning:)*
- **arm64 BUGCHECK 0x3 (INVALID_AFFINITY_SET) — rare non-deterministic** (long-standing;
  latest hit 2026-07-18 during an arm64 smoke, mid service-autostart, no WoW64 involvement:
  `0x3 (0xfffffa0006343870, 0xfffffa0006221c00, 0, 3)`). `KeSetSystemAffinityThread` carries
  an `[AFFPROBE]` caller-LR probe (ke/thrdobj.rs, "task#10") hunting the root caller that
  passes a mask excluding all active CPUs; the probe did NOT fire on the 07-18 hit, so the
  bad mask reaches the scheduler by another route. Not in the gate's auto-retry flake list —
  consider adding once the signature is pinned.
  **2026-07-24 — the search space CHANGED, re-read old evidence with care.** Until commit
  `d3ca121cb09`, `KiSetAffinityThread` (ke/thrdschd.rs) raised **0x48**, not 0x3 — the
  translation had invented the number (field manual §9.113). So every 0x3 observed BEFORE
  that commit provably came from somewhere *other* than that site, and any 0x48 seen in the
  old corpus was really this affinity check. From `d3ca121cb09` on, `KiSetAffinityThread` is
  a live 0x3 candidate again, so a fresh hit is NOT necessarily the same bug as the historical
  ones. Note the historical hits carry 4 non-zero parameters, which `KeBugCheck(code)` (all
  params 0) cannot produce — so the raiser is a `KeBugCheckEx` site and the hunt should start
  by enumerating those, not by re-reading the setter.
- **KD continuation** (windbg handoff) — amd64 same-CPL `int 2Dh` resumed-context corruption;
  attach itself works. Low priority; also in the Check-back ledger.

## Priority Order (2026-12-11)

1. **Phase 0 remainder:** retire the i386 kernel (§9) → Rust 1.100 → the Wine/DirectX
   translation tail (Tier 3, §7b). Upstream tracking (§7a) runs throughout; Tier 4 debt is
   burned opportunistically.
2. **Phase 1, in order:** safe by construction (Phase A vocabulary done; Phase B
   adoption next, running alongside the Phase 0 tail) → replace vendored C with Rust crates →
   re-architect the kernel along Rust seams → real hardware as a daily driver, then
   self-hosting → GPU acceleration → untrusted-data parsing (audit in parallel, early) →
   finish the Windows 11 retarget → Miri (done for `kernel-safety`; the wider plan remains).
3. **Unranked backlog:** §4a/§4c, §5a, §5c, §7c, §11's tail, the rest of §12.

Dropped: SQLite registry (§1). Overtaken: translation-pipeline evolution (§2).
