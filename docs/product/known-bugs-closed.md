# Known bugs & flakes — CLOSED (archive half of the registry)

The closed half of the "Known bugs & flakes (live registry)" in [`vibeos-roadmap.md`](vibeos-roadmap.md). Entries were moved here **verbatim** on 2026-12-10 (docs audit) when their headline said FIXED / RESOLVED / DONE / CLOSED / RETRACTED, in their original registry order (roughly newest first). Entries the audit found fixed-but-unmarked carry a trailing "Closed by <commit> (verified 2026-12-10)" line. Nothing here is a work item; if one regresses, re-open it by moving it back to the live registry. Line numbers and "entry below/above" references inside the text refer to the old combined file.

- **Stage budgets and pytest timeouts counted time queued in the host-jobs broker (FIXED
  2026-12-17, lint-rs; confirm under the next loaded gate).** Both re-measure the host once at
  expiry and extend by its oversubscription, but they read only the load average, and the
  broker caps what runs, so the host read about 1.0 while 50-120 tickets waited. Three builds
  that were making progress died at their stage budget on 2026-12-13 (an upstream-sync gate at
  3600 s; lint-rs's amd64 `--lockdep` build twice at ninja 390/430; a cold i386 build), and
  seven codegen pytest cases hit 300 s together in one gate
  (`/tmp/vibeos-cli/20261215-130531-9UL42O-gate-i386+amd64+arm64`). Now the factor is the larger
  of load per CPU and the broker's demand: CPU weight of running and waiting tickets per slot,
  from `host-jobs --status` (`broker_demand` in tools/vibeos-build/src/artifact_executor.rs, and
  its mirror in tools/pytest_plugins/host_budget.py). Live reading at the fix: 4.5-6.1 with
  the load average near 1. Still once, still capped at 4x, so a real hang still fails.
- **kmtest MmMdl: BUGCHECK 0xBE ATTEMPTED_WRITE_TO_READONLY_MEMORY (FIXED 2026-12-17 on
  `mm-protofault-oom`; found 2026-12-16 in batch 407's gate).** Not page-table corruption: P1
  (`fffff67f…`) is a system-space section view. While `MmMdl` held all physical memory, a
  kernel write faulted a fresh page of that view; `MiResolveDemandZeroFault` returned
  STATUS_NO_MEMORY with the PFN lock released, and `MiResolveProtoPteFault` (like upstream's C)
  only ASSERTed success, so `MiCompleteProtoPteFault` mapped the still-invalid prototype PTE and
  released the PFN lock again. It now propagates the status and MmArmAccessFault's kernel path
  rebalances and retries. kmtest `MmMdl` `TestProtoFaultOutOfMemory` reproduces it on demand
  (pre-fix arm64: the same 0xBE, 1/1; post-fix: the `[MM] prototype demand-zero fault out of
  pages` line plus a clean pass, 8/8 arm64 rounds and i386).
  Gates: the lane's `/tmp/vibeos-cli/20261217-010938-NyruZ3-gate-i386+amd64+arm64` and the
  integrator's batch 410. The integrator's earlier OPEN text named batch 402 as first suspect;
  that was wrong (402 is clear: P1 is a section view, not a page-table page).
- **test_cached_binary_findings_equal_uncached races the gate's own rebuild of
  `build-amd64/ntoskrnl.exe` (FIXED 2026-12-15 by the integrator, batch 395; found
  2026-12-15 in batch 391, hit again in 394; owner was lint-rs).** `tools/test_lint_findings_cache.py` runs scan_ud2 on the live `build-amd64`
  binary twice, cached then uncached, and asserts equal output. Inside `gate`, the tooling stage
  runs concurrently with the builds, so the two scans can see different `ntoskrnl.exe`s
  ("cached findings differ from uncached": the ud2 offsets moved). Run:
  `/tmp/vibeos-cli/20261215-124439-KSKldB-gate-i386+amd64+arm64` (all boots and conformance
  green; the re-run is the verdict). Fix: scan a snapshot copy taken once, or a committed
  fixture binary, never a build dir another stage may rewrite.
  Fixed in the test, not the rules: it now brackets the two cached passes with a second
  uncached pass. If the uncached passes disagree, the inputs moved mid-test and nothing was
  compared, so it retries (3 attempts) and then skips with a message naming the moved rules.
  Only a cached result that differs from a stable uncached one fails. A snapshot would need
  the whole build dir plus `sdk/lib/rust/target` (the rules read both), and nothing shows the
  rules racing in a real gate: the gate's lint stages run after its builds; only
  check-tooling's pytest overlaps them. The retry, skip and fail branches were checked
  against faked scanner output.
- **SHGetKnownFolderPath: every Vista-only FOLDERID is ERROR_FILE_NOT_FOUND (FIXED 2026-12-12,
  msvcrt-homebrew, 99cd24e0b3b, landed in batch 355 / master 1f45c0f6341; found 2026-12-10).**
  `FOLDERID_Downloads`, SavedGames, Links, Contacts, SavedSearches, LocalAppDataLow, Public, PublicDownloads and UserProfiles all return 80070002
  on amd64 (`20261210-053416-iwAwZy-smoke-amd64`, modrun suite `shell32`, probes/knownfolders.c);
  the classic CSIDLs are right. User-visible: browsers and installers ask for Downloads. Cause is
  upstream drift, not the port: the C's SHGetKnownFolderPath is `csidl_from_id()` over
  shellpath.c's CSIDL_Data, whose rows 0x3f.. were `#ifndef __REACTOS__` until upstream's
  Wine-11.16 sync (fe98aaf5443, in the 2026-09-20 merge) compiled all 118 in and rewrote the
  default-path algorithm (parent chains, %PUBLIC%/%ProgramData%). shell32-rust's shellpath.rs
  still has the pre-sync 63-row table and algorithm. The FolderDescriptions read is NOT the C's
  path here (only KnownFolderManager uses it, unreachable under ReactOS). Fix: port the synced
  shellpath.c (re-translation or hand port, awaiting the user's choice); the suite's `vista`
  case is the xfail that flips.
  Closed by the re-port of the synced shellpath.c (the user chose re-translation): all 118
  CSIDL_Data rows, the parent-chain default paths, and SHGetKnownFolderPath/IDList over
  `csidl_from_id()` (Haiku, all seals, user-approved). The `vista` case's xfail is dropped:
  all 9 folders return S_OK on amd64 (`20261212-003415-ohUQpG-smoke-amd64`, modrun
  `shell32.vista`), and the 118-row table was diffed against the C's.
- **hal-rust's i386 PIC flavor did not compile: 32 type errors (FIXED 2026-12-13, lint-rs).**
  x86/pic_pic.rs defined its ten dismiss routines and one import block `extern "stdcall"`,
  and put them in `extern "system"` fn-pointer tables (HalpSpecialDismiss{,Level}Table); the
  two are distinct types to rustc on every toolchain we use (stable 1.92 and the kernel
  cell's nightly). Same ABI on i386, so the fix is the spelling (`extern "system"`,
  right on every arch). **Why no gate saw it:** i386's default HAL is the APIC flavor
  (`apic` feature); PIC is the `--hal-pic` escape hatch, and the gate's builds are its only
  type checking, so the flavor nobody builds rotted. Guard: check-tooling's
  `rust:escape-hatch-flavors` check `cargo check`s every row of `ESCAPE_HATCH_FLAVORS`
  (tools/vibeos-test/src/tooling.rs); add a row for any new opt-out.
- **`--lockdep` / `--cswitchdep` kernels lacked the pushlock self-deadlock checks (FIXED
  2026-12-13, lint-rs).** lockdep Phase A (0b90df06d64) put `lockdep_check_park` in the
  pushlock's two blocking waits, in ntoskrnl-rust. The crate split (1a1189feabf,
  2026-07-09) moved pushlock to ex-rust behind ex-rust's own `lockdep` feature, but
  `kernel-rust/lockdep` kept forwarding only to ntoskrnl-rust, so from then on every lockdep
  kernel compiled without the park checks (the Mm WS-pushlock wedge detector) and nothing
  said so. Found by the escape-hatch audit: a `compile_error!` under ex-rust's lockdep cfg
  did not fire in a lockdep check. Fix: kernel-rust forwards `ex-rust/lockdep`, and
  cswitchdep implies kernel-rust's lockdep rather than ntoskrnl-rust's. Not boot-verified
  (no `--lockdep` smoke); the default build is unchanged.
- **Rust enums at a foreign boundary: scan_foreign_enum's 31 baselined sites (FIXED
  2026-12-13, lint-rs).** A fieldless Rust enum given a value it does not list is UB, and
  rustc deletes the default/range check. After kernel32 FindClose, conutils, vf and wmi
  (enum-foreign), every site was either converted to what the C has (`i32` + consts:
  rtl-except, pnpmgr, i8042prt x8, kdbg x4 types, inbv x2, kernel32 PROFILE.encoding) or
  marked a reviewed `// foreign-enum: rust-only` exception (menuband's vtable-substitute
  `ToolbarKind`, hal arm64's `Child`: Rust-invented tags only Rust writes). Converting put
  back three defaults the C had and the enum had silently dropped: inbv BitBltAligned's
  `default: return;` (both axes) and kdbg KdbpEnableBreakPoint's `default: ASSERT(0); return
  TRUE;`. Baseline now empty; the rule gates at zero.
- **The kernel RTL's string conversions were single-byte only, so DBCS code pages (932, 936,
  949, 950) broke FAT short names (FIXED 2026-12-04, research; found the same day by the new
  `dbcs932` payload).** The unicode.c converters sized buffers at one byte per character, so
  on 932 `表.txt` became `表.TX`, a 20-byte name was judged legal 8.3, and neither opened
  (amd64 `20261204-161232-2lahTM`). Fixed in rtl-strings:
  - the converters size through the `Rtl*Size` macros' table walks (OEM twins added);
  - `RtlGenerate8dot3Name` budgets name, extension and checksum prefix in OEM bytes;
  - `RtlIsNameLegalDOS8Dot3` treats a lead+trail pair as one character, so a `\` trail
    byte is not "illegal";
  - `RtlUpcaseUnicodeToMultiByteN` got its multibyte branch (the C's is `ASSERT(FALSE)`).
  rtl-difftest grades the converters and size walks on real 932 tables; `dbcs932` PASSes
  (amd64 `20261204-170837-dPW8ME`: `表.TXT`, `テスト~1.TXT`, both open by short name).
- **gdi32 winetest `font`, wine_vdmx: `tmHeight` 0 where 39 is expected (FIXED 2026-12-05, CRT
  lane, 6de03d4266a). It was never a height bug.** The test's own fonts were never REMOVED:
  `RemoveFontResourceEx` could not remove any file-backed font, so wine_vdmx (added `FR_PRIVATE`
  by `test_vdmx`) was still enumerated in `test_GetTextMetrics` with no size ever set on its
  face. Four defects on the removal path, all in the C too, each hiding the next: wrong list
  for `FR_PRIVATE`, full path compared against a bare title, a self-deadlock on the
  non-recursive FreeType lock once a match happened, and a use-after-free in
  `FontLookUp_Cleanup`. Graded by fontgrade amd64 (`ft-baseline/vdmxfix3-amd64`): every
  `RemoveFontResourceEx() failed` assertion gone, plus wine_vdmx and EnglishFamilyName
  3917/3920. The earlier 116-vs-0 readings were prior font state from those leaked fonts.
- **amd64-bios -smp 2: BUGCHECK 0x19 BAD_POOL_HEADER, P1=3, with `USBSTOR_Cancel` in a pool
  link (FIXED BY READING, 2026-12-04, smp-bringup; upstream usbstor race; seen once, never
  reproduced; first seen in batch 251, which did not cause it).**
  `*** BUGCHECK: 0x19 (3, ntoskrnl+0x2E0360, usbstor.sys+0x22D20, ntoskrnl+0x2E0360)`, after
  the desktop marker while WOW64 DLLs were mapping. Gate `20261204-092925-JlgoQD`,
  `smoke-amd64-bios-a1/20261204-095240-Qf9ow4-smoke-amd64-bios/serial.log:2538`. Rate on that
  media: 1 in 15 boots, 1 in 9 at `--smp 2` (`20261204-095916-VNeXKN`, `20261204-101118-h1VQlg`).
  - Symbolicated with `vibeos-cli sym --serial` against ntkrnlmp rebuilt at `686ce05be01`, which
    differs from the booted tree `1f0b16db413` only in this file. An earlier reading put P2
    "inside `KdbBreakPoints`". It came from the UP `ntoskrnl.exe`, but the -smp 2 boot loaded
    `ntkrnlmp.exe` (`[FLDR] load ...\system32\ntkrnlmp.exe`), whose `.data` sits 0x6300 higher.
    The bugcheck printer labels the MP kernel "ntoskrnl.exe"; never resolve that label by hand.
    P2 = `NonPagedPoolDescriptor+0x1f8` = **ListHeads[27]**, the free list for 28-unit blocks
    (432 data bytes). Corroborated by the stack's own `+0x2E0168` (descriptor+0) and `+0x2E01B0`
    (descriptor+0x48 = ListHeads[0]). Raised in `exp_allocate_pool_unaligned` (expool.rs:1196)
    under `NtOpenFile → IopCreateFile → ObOpenObjectByName → IopQueryAttributesFile`, an
    innocent allocator. P3 = `USBSTOR_Cancel+0` is the first free entry's Blink.
  - Root, by reading: `USBSTOR_QueueAddIrp` (C `queue.c:99-117`, ported verbatim) linked the IRP
    onto `IrpListHead`, released `IrpListLock`, and only then took the cancel lock and called
    `IoSetCancelRoutine(Irp, USBSTOR_Cancel)`. On SMP the active SRB completes on the other
    CPU inside that gap: `USBSTOR_QueueNextRequest` pops the IRP, starts it, and it completes
    and is freed. The swap then writes `USBSTOR_Cancel` into freed pool at IRP+0x68. The
    offset fits once the freed IRP's memory is re-split: a 5-unit (0x50) allocation at the old
    IRP leaves a free remainder whose header is at IRP+0x50, LIST_ENTRY at IRP+0x60, and Blink
    at exactly IRP+0x68. A 3-stack amd64 IRP is 0x1A8 bytes, the same 28-unit class.
  - Fix: the cancel routine is set and ActiveSrb claimed BEFORE the IRP is linked, under the
    cancel lock and then `IrpListLock` (the order `USBSTOR_Cancel` takes them). Unproven: the
    bug was seen once, and only by its pool symptom, never at the store. rpi-bringup's atomic
    iomgr `IoSetCancelRoutine` (`c589a3fc64b`, a different mechanism) is on master too, so any
    soak tests the two together.
  - Measured, 2026-12-05. **Unfixed** (fex, 480-min polite farm, amd64-bios `--smp 2`, media
    `db6ef976a4b`): 261 boots, 2 usbstor hits, i.e. ~0.8%. The 1-in-9 above was one hit in 9 boots.
    The hits were boot 149, this exact signature, and boot 123,
    `0x0A (0, 2, 1, usbstor+0x22D82)`, inside `USBSTOR_Cancel` (+0x62), then a recursive 0xC2.
    Boot 123 is read as the same root from the other side: a cancel routine running on an IRP
    already completed and freed. That reading is inferred. upstream-sync also hit it once at
    `e7809115acc` (gate `20261204-165851-5ZNvCI`, P2 `0x6E0460`, a tree without the fix).
    **Fixed** (fex, same soak shape, no tripwire, media `243e58860c2`,
    `20261204-234651-LAUiB7-farm-all`): 237 boots, 236 ok, **0 usbstor 0x19/0x0A**, 0
    BUGCHECKs. The one failure was the UHCI abort hang (next entry). 0/237 against 2/261 fits
    the fix working but is not decisive: P(0 in 237 | unfixed 2/261) ≈ 0.16. The zero-byte
    0x19 (boot 47 below) did not recur either. With a 1/261 base rate, that clears nothing. smp-bringup's own
    `farm --boots 40 --smp 2 --tripwire IRPTRACE=1 --polite` at `947b1047868` (`20261204-161636-qyKNU1`):
    40/40 clean. That is not rate evidence, since the tripwire changes timing, but nothing fired.
  - Separate, unattributed: fex's boot 47, `0x19 (3, X, X, X with byte 5 zeroed)`, a single zero
    byte in a freed Flink, raised from `ExFreePoolWithTag ← MmDeleteRmap ← MmFreeSectionPage`.
    It is not usbstor's signature. If it recurs on the fixed build, it is its own bug: arm
    `SPECIALPOOL=*`. A tripwire that faults
    at the store would need the IRP in special pool (rpi-bringup's IRP lookaside bypass).
- **amd64-bios -smp 2: usbport `Endpoint->TransferList` corrupted on the xHCI path
  (ROOT FOUND + FIXED, smp-bringup, 2026-12-06; landed on the code argument 2026-12-08).** The usbp tripwire
  caught it: farm boot 43 of 185 (`fails/20261205-212430-amd64-bios-BUGCHECK/`, serial.log
  kept), BUGCHECK 0xA reading freed special pool `0xfffff8807041dd50` at IRQL 2 in
  `USBPORT_EndpointHasQueuedTransfers` -- `testb $0x8,(%rdx)` = `Transfer->Flags`
  (endpoint.rs:313), RDX = a `USBPORT_TRANSFER` freed while still on `TransferList`, during
  steady usbstor I/O (no abort/cancel/reset in the serial). 3 of 357 boots failed in those two
  farms: this, plus one HANG_TIMEOUT each, consistent with the hang shape below.
  **Root: `USBPORT_FlushMapTransfers` pops `FdoExtension->MapTransferList` under nothing but
  `KeRaiseIrql(DISPATCH_LEVEL)`** (C `usbport.c:2540-2552`, ported verbatim) -- a uniprocessor
  assumption, while the producer `USBPORT_QueueActiveUrbToEndpoint` inserts under
  `MapTransferSpinLock` and three callers flush. Two CPUs read the same head; both
  `AllocateAdapterChannel` it, so `USBPORT_MapTransfer` `InsertTailList`s one transfer onto
  `Endpoint->TransferList` TWICE, and the stale link outlives its one unlink + free (the second
  CPU's `RemoveHeadList` also drops a transfer that is never mapped). One mechanism for all
  three shapes: cross-linked walk (hang), garbage Flink (panic), freed entry (this catch).
  **Fix:** pop under `MapTransferSpinLock`, released before `AllocateAdapterChannel` (its
  callback takes `EndpointSpinLock`). Found while reading, same SMP class, also fixed:
  `USBPORT_CancelSplitTransfer` tested the parent's split list AFTER dropping
  `TransferSpinLock`, racing `USBPORT_DoneSplitTransfer` into completing the parent AND
  queueing it on `CancelList`. **Verification, and why it is
  the code argument:** the base rate is ~1/357 boots, which no affordable farm resolves. A
  double-map detector was armed (`USBPORT_MapTransfer` bugchecks BUGCODE_USB_DRIVER P1=0xD0B1E
  on a transfer's second map). Farm, -smp 2 SPECIALPOOL=usbp: pre-fix 140/140 ok, post-fix
  803/803 ok (P≈0.10 under the old rate: suggestive, not proof). A stress payload to make the
  race frequent (`tools/payloads/usbstorm`) found no usable route to the stick in the time-box,
  so the fix landed on the reading above plus the `scan_unlocked_list_pop` rule, per the
  control-plane decision. **The route, found 2026-12-09:** the rig's raw `usb-storage` drive
  enumerates as a USB HARD DISK (`USBSTOR\Disk&Ven_QEMU&Prod_QEMU_HARDDISK`), not a CD; the
  "NOT READY CD-ROM" was `\Device\CdRom0` = the machine's default IDE CD drive, which has no
  medium (sense 2/3A). usbstorm now reads `\\.\PhysicalDriveN` (the one reporting
  `BusTypeUsb`) raw with `FILE_FLAG_NO_BUFFERING`: post-fix, -smp 2 SPECIALPOOL=usbp, 8 threads,
  480 s, 549,373 reads / 17.3 GiB / 0 errors, no bugcheck
  (`/tmp/vibeos-cli/20261209-095435-8kKk32-smoke-amd64-bios`). About 180x a bare boot's
  usbstor traffic. **But it does NOT reproduce the race:** the negative control (MapTransferList
  lock removed, detector armed) also PASSED, 521,541 reads / 16.4 GiB, no 0xD0B1E
  (`/tmp/vibeos-cli/20261209-125228-sJCx6O-smoke-amd64-bios`). usbstor keeps one `ActiveSrb`
  per device, so a single stick feeds usbport one transfer at a time however many threads read
  it. Still OWED: a reproducer needs concurrent transfers on different endpoints (a second
  usb-storage drive in the amd64-bios rig, or storage plus a HID interrupt stream). The fix
  still rests on the code argument.
- **SCSI pass-through to a USB disk failed ERROR_INVALID_FUNCTION (ROOT FOUND + FIXED, 2026-12-09).**
  `IOCTL_SCSI_PASS_THROUGH_DIRECT` on `\\.\PhysicalDrive0` (the usb-storage disk) failed every
  CDB, INQUIRY included. **Root:** classpnp's hand-built `IOCTL_SCSI_PASS_THROUGH*` codes
  (`classpnp-rust/src/class_part_b.rs`) had access field FILE_READ_ACCESS where ntddscsi.h
  has READ|WRITE, giving 0x45xxx against the callers' 0x4Dxxx. So `ClassDeviceControl` never
  took its pass-through branch (the one that forwards with `MinorFunction = 1`), and usbstor
  correctly rejected the minor-0 IRP as bypassing the class driver. It was never exercised
  before: earlier "working" pass-through INQUIRYs went to the IDE CD drive, which cdrom.sys
  (KMDF, not classpnp) serves. **Verified:** the same INQUIRY returns OK after the fix
  (`/tmp/vibeos-cli/20261209-155808-d77Bul-smoke-amd64-bios`). **Why no lint caught it:**
  `scan_const_vs_clang` only scans crates with a `src/prelude.rs`; 178 pre-port hand
  translations have none. Widening it is in progress (`park/cvc-widen`). History of the hunt:
  - fex's boot 86 (`fails/20261205-021049-amd64-bios-HANG_TIMEOUT/`): a HANG. After
    `[WIN32K] shell ready` explorer never ran; 409 `DPC routine > 1 sec` lines (healthy: 2-4);
    CPU#0 in the walk (endpoint.rs:1801) with Entry not the head, so the list is cross-linked.
  - smp-bringup's boot 263 (`fails/20261205-180405-amd64-bios-BUGCHECK/`, media
    `47d1b395272`): a RUST PANIC, misaligned deref of `Transfer->Flags` at
    0xffffffffffffff92 (endpoint.rs:1806), so a Flink was a small garbage value. That suggests
    a transfer freed or zeroed while still linked.
  - **The machine has ONLY xHCI** (`PCI\VEN_1B36&DEV_000D` -> usbxhci, in both boots' `[DA]
    AddDevice` lines); usbuhci/usbohci/usbehci load as boot drivers but never attach. The UHCI
    root below was therefore WRONG for this bug: it is a real upstream contract fix, but it
    cannot be what boot 86 hit. Lesson: name the controller from `[DA] AddDevice` before
    reading a miniport (field manual, "A callee that completes what its caller is cancelling").
  - Ruled out by reading: xHCI poll vs abort. `XHCI_PollEndpoint` pops a TD under `ep.lock` and
    completes it after releasing that lock, but usbport calls both Poll and Abort under the
    FDO's `MiniportSpinLock`, so they cannot interleave. Poll is xHCI's only completion site.
  - Next: `farm --tripwire "SPECIALPOOL=usbp"` (usbport allocates transfers under `'pbsu'`),
    so a use-after-free of a transfer faults at the store, symbolicated.
  - **Separate, real, landed (0ee2d7e27f7): upstream usbuhci's abort could complete the
    transfer it was aborting.** Not observed (no UHCI on any smoke config):
    Root, by reading: usbport's `DmaEndpointPaused` (under EndpointSpinLock) calls the
    miniport's `AbortTransfer` on a submitted transfer. It then `RemoveEntryList`s it onto
    `CancelList` and continues the walk through its Flink. `UhciAbortNonIsoTransfer` (C
    `usbuhci.c:1727-1746`, ported verbatim) runs `UhciProcessDoneNonIsoTD` on every non-ACTIVE
    TD. When ALL of them had finished in hardware since the last poll, `PendingTds` hits 0 and
    the abort COMPLETES the transfer: `QueueDoneTransfer` moves it to `DoneTransferList`.
    usbport then unlinks it from the DONE list (without `DoneTransferSpinLock`, racing
    `TransferFlushDpc`) onto `CancelList`. It is completed twice, and the endpoint's
    `TransferList` is cross-linked into the done ring, so the next Active walk never finds its
    head. EHCI's abort never completes (only its poll does), so this is UHCI-only.
    Fix: a guard reference on `UhciTransfer->PendingTds` across the abort loop, so an abort
    never completes. usbport completes aborted transfers via `CancelList` (the miniport
    contract). Unproven: one PC sample, no list memory. On a recurrence, follow
    `Endpoint->TransferList`'s Flinks; reaching `&FdoExtension->DoneTransferList` confirms it.
  - Audit of the other miniports (2026-12-05, a call-graph reach from each `AbortTransfer` to
    its completion site, which re-finds UHCI's path): **OHCI** reaches `OHCI_ProcessDoneTD` but
    passes `IsPortComplete = FALSE`, and completion is gated on it. Upstream OHCI honours the
    contract UHCI broke. **EHCI** and **xHCI** aborts cannot reach completion at all.
  - Tripwire for anything the reading missed: usbport sets `TRANSFER_FLAG_IN_MINIPORT_ABORT`
    (0x40, `usbport.h`) across its one `AbortTransfer` call. `USBPORT_QueueDoneTransfer`
    bugchecks `BUGCODE_USB_DRIVER (3, Transfer, Endpoint, 0)` if it sees the flag, which is
    Windows usbport's response to a miniport contract violation. That faults at the
    completion, naming the transfer, instead of minutes later as a DPC hang.
    Boot 263 ran with it in the media and it stayed silent, consistent with the audit.
- **kbdal.dll (Albanian) was refused by the layout loader (FIXED 2026-12-04, upstream-sync;
  found by `kbdimage-difftest`).** Upstream's `dll/keyboard/kbdal/kbdal.c` (539b424a612) has
  `WCH_DEAD` in the AltGr column of `2 3 4 5 8 9 0 = - 6` but no dead-key table, so the new
  loader rejected it ("The layout uses WCH_LGTR/WCH_DEAD without the table"). Those keys are
  the Central European set that kbdycl.c also declares. kbdal.c now carries kbdycl's dead-key
  names and DEADTRANS rows, minus kbdycl's extra U+201A key, and kbdlayouts-rust is
  regenerated from it (`python -m rustconv.kbd_layouts --only kbdal`). The loader check
  stays. The C change is upstreamable as-is. hostapps' kbdload checks that the layout loads
  and maps keys like Windows 11; nothing yet checks the compositions against Windows.
- **WOW64: `LoadKeyboardLayout` from a 32-bit process returned NULL (FIXED 2026-12-04,
  upstream-sync; proven by hostapps' `kbdload32`, whose output now equals the native probe's
  and `kbdload.win11.txt` but for the two expected lines).** Three gaps, all exposed by upstream
  3d4a8069433's loader, where user32 opens the layout file and win32k reads it as data:
  - The SysWOW64 closure staged no layouts beyond those something happened to import, so
    most loads failed with 126. `payload_closure.rs` now follows hivesys' `Layout File`
    values from user32.dll, staging all 121 built layouts. kbdhu1, kbdmon and kbdbukx are
    declared there but not built, so it reports them and stages nothing for them.
  - win32k accepts only native images in system32, so the guest's SysWOW64 file was refused.
    The thunk (`Wow64pKbdNativeFile`) swaps in `system32\<same name>`. It takes the native
    `offTable` from that DLL's KbdLayerDescriptor, which this native layer can call. The
    kernel's checks stay strict.
  - `NtUserGetKeyboardLayoutList` went through flat, so win32k wrote 8-byte HKLs into the
    guest's 4-byte array. user32's CliImmInitializeHotKeys heap-allocates that array on every
    load and unload, so the second load overran a heap block. Now marshalled.
- **The system RNG was not cryptographic: RtlGenRandom, and BCryptGenRandom on top of it
  (FIXED 2026-12-04 by conformance, 0cf7675ff68, landed in batch 262 / master
  b120b850ab8; found the same day by research while scoping adns).** `RtlGenRandom`
  (advapi32 `SystemFunction036`) was an `RtlRandom` LCG reseeded from QPC, and ksecdd's was a
  31-bit LCG, so CNG, CryptGenRandom, rand_s, schannel and dnsapi's query IDs and source
  ports were predictable from one 32-bit seed. Now ksecdd runs a ChaCha20 DRBG with fast key
  erasure, seeded from RDSEED/RDRAND or arm64 RNDR plus timer jitter, and `RtlGenRandom` asks
  KsecDD by `IOCTL_KSEC_RANDOM_FILL_BUFFER`, as Windows does, failing rather than falling back.
  Graded by RFC 8439 known answers on the host (`tools/test_ksec_drbg.py`). Batch 262's gate
  (`20261204-222234-iUWEw3`) ran smoke:net with dnsapi's resolver drawing from it.
- **Cargo cell link: the post-build trim deletes units a sibling arch's cargo still needs,
  and cargo then drops `release/<bin>.d` (FIXED 2026-12-04, lint-rs, `ecae2c620a7` batch
  247; found 2026-12-03, seen twice).** The ninja `Cargo-linking <x>.sys` rule fails at `build-infra retarget-depfile`
  with `.../cell-link-v1-i386-<N>/i686-pc-windows-gnu/release/<bin>.d: No such file or
  directory`, right after cargo printed `Finished`. It hit integrator gate batch 245
  (`20261203-233534-8nev5r`, swenum, shard 15) and CRT's tree (`20261203-232226-cEJuOn`,
  ftp, shard 33).
  - Cause (lint-rs, reproduced end to end with trim's real planner and apply): when one arch's
    build finishes, `cli_build_helpers` trim() plans over the WHOLE worktree. It deletes
    "superseded" cargo units (same package, different deps hash, idle >24h) that are still
    live for a sibling arch's in-flight cargo. Cargo exits 0 but silently skips the uplifted
    `.d` when a unit in the closure has lost its fingerprint dep-info. In 245 the amd64 build
    finished about 2 min before i386. Its trim printed `[trim] freed 0.1 G of superseded
    cargo output (40 units ...)` (the gate's full.log, line 8).
  - Observed: rustc's own `deps/swenum-<hash>.d` existed, and only cargo's uplift was missing.
    Rerunning the same ninja rule rebuilt swenum and wrote the `.d`. Ruled out: ninja
    deps=gcc deletion (the edge's depfile is `CMakeFiles/d/<hash>.d`).
  - Fix (`ecae2c620a7`, batch 247): trim keeps every superseded unit a surviving unit still
    links (transitive, through the fingerprint deps), clears the whole plan on an unreadable
    fingerprint, and try-locks each profile's `.cargo-lock`, leaving a busy profile alone.
    `53fa89297f8` (queued in batch 253) makes it report what it did, as a `trim` stage.
  - Proof, a deliberate concurrent real-tree repro (lint-rs run 3, read by control-plane and
    the integrator): an amd64 build started inside an in-flight i386 cargo
    (`20261204-082436-kZ4K49-build-i386`, `20261204-082448-0MK4yT-build-amd64`). amd64's trim
    left 4 busy i386 profiles alone and kept 55 linked superseded units, i386's kept 43, all
    57 linked twins survived, all 48 orphans were removed, and both builds were rc=0. Durable
    evidence: `~/vibeos-trim-evidence/2026-12-04-run3/`. The `VIBEOS_TRIM=0` mitigation was
    lifted the same day. If a missing `release/<bin>.d` ever recurs, re-impose it at once
    and tell control-plane.
- **arm64 -smp 2: BUGCHECK 0x0A at KiAcquirePrcbLock with a NULL PRCB (FIXED 2026-11-29,
  smp lane; found by the fex lane).** About 1 in 4 `VIBEOS_FEX=1 VIBEOS_PAYLOAD=kmtest`
  `smoke --arch arm64 --no-net --smp 2 --ladder` runs, during `[KMTEST:BEGIN KeEvent]`.
  Cause: an AP's idle thread was never initialized. arm64's `KiSystemStartupBootStack` had
  dropped amd64's `else KiInitializeHandBuiltThread(...)`, so CPU1's idle thread kept a
  zeroed header and Affinity 0. `KeSetSystemAffinityThread` can make the idle thread a
  PRCB's Standby NextThread. When a readier displaced it, `KiDeferredReadyThread` re-readied
  it, `KiSelectNextProcessor` took `trailing_zeros(0) = 64`, and `KiProcessorBlock[64]`
  (one past the array, in .bss) was NULL. A guard caught it with the evidence
  (`20261129-084147-gptR02`: Affinity 0, Type 0, Process `KiInitialProcess`, readied from
  `KiProcessDeferredReadyList`). Red 4 of 8 before the fix, green 8 of 8 after (5 of them
  reached KeEvent). The 0x96/0x64 and 0x96/0x65 NULL-PRCB guards stay in. The read one past
  `KiProcessorBlock` lands in ntoskrnl .bss, which may explain the arm64 0x19 below (fex is
  rechecking).
- **mmixer: the mixer `EventList` was unlocked (FIXED BY READING, 2026-12-04, smp-bringup;
  upstream, found by the unlocked-list sweep, never observed).** `MMixerAddEvent`/`MMixerRemoveEvent`
  (a client opening or closing a mixer) linked and freed entries while `MMixerNotifyControlChange`
  walked the list on another client's thread. That is the class of the PnP event queue's 0x19.
  mmixer is a library and owns no lock primitive, so `MIXER_CONTEXT` gained optional
  `AcquireLock`/`ReleaseLock` hooks (gated on `SizeOfStruct`; NULL keeps the old behaviour), held
  across the add, the remove and the whole notify walk including its callbacks. Both consumers
  pass one: wdmaud.sys a KMUTEX (recursive, and the callback allocates and takes
  `WdmAudMixerEventLock` under it), wdmaud.drv a critical section (a client may close its mixer
  from inside its own callback). Unproven: no test opens and closes mixers against a control
  change, and smoke plays no audio.
- **arm64: BUGCHECK 0x19 BAD_POOL_HEADER during the kmtest sweep, --smp 2 (FIXED BY READING,
  UNPROVEN, 2026-12-04, smp-bringup; never reproduced before or since; seen once).** Root, read from batch 214's
  own kernel: b3a2a7dde72 (the tree that gate built, per the integrator) rebuilt, deterministic
  lld. P4 (+0x2AA000, va 0x6aa000) is the page of ntkrnlmp `.data` holding pnpmgr's
  `IopPnpEventQueueHead` (va 0x6aab38) after the RQ_INFLIGHT tail. That queue had NO lock: kernel
  inserts (`IoSetDevicePropertyData`, which IoDeviceProperty drives, is one) raced umpnpmgr's
  remove, which could then `ExFreePool` the list head itself. The free path's page walk met a
  zero header at PAGE_ALIGN, which is P1=8 and P3=213 (`exp_check_pool_header`'s line). LR
  (+0x3D164) is `exp_check_pool_header` itself (stale). Fix: a spinlock over every queue
  operation (pnpmgr-rust plugplay.rs). Field manual: "A lock the C declares and never takes",
  second instance. Not explained by the KiProcessorBlock fix: that entry is ~700 KB away, as
  wow64-plan.md already noted. Since: 0 hits in 14 fex runs and 12 smp-bringup runs (6
  plain + 6 SPECIALPOOL=*, armed and verified, on master before this fix:
  `20261204-0618*`/`0627*`). Those runs show no regression; they cannot show the fix. A
  recurrence is to be checked against this P1/P4 decoding (pool entry in the page holding a
  static list head), not taken as disproof. **Negative control, also null (2026-12-04):** the
  `kmtest-pnpstorm` payload (kmtest IoPnpEventStorm: IoSetDevicePropertyData from every CPU,
  each call queueing one event for umpnpmgr to remove) ran on an arm64 kernel with the queue
  lock compiled out. Result: ~2.8M events, 8 boots, --smp 2 and 4, MTTCG, zero bugchecks
  (`20261204-0925*`, `20261204-0945*`). That weakens the hypothesis but does not refute it.
  The first confound was that producers outrunning umpnpmgr keep the queue non-empty. A PACED
  run took that out: IoPnpEventStormPaced inserts one event per producer per ~10 ms, so the
  queue drains between inserts. That was null as well: ~96K paced events, 4 boots × 2 rounds,
  lock out (`20261204-1101*`). So two stressor designs could not force this window. Treat the
  fix as a correct lock on a real race, and treat its link to the batch-214 crash as P4's
  reading only. **A green kmtest-pnpstorm run says nothing about whether the lock is
  correct:** the storm passes WITHOUT the lock too. It is a soak for queue regressions, not a
  check of this fix. Original report: Gate batch 214, `ladder:arm64-fex` first pass
  (`20261129-055218-PMLdGC`, serial line 6660); the retry was green. Hit rate since:
  `conformance --arch arm64 --smp 2 --repeat 5` gave 0/5 (5 full 105-test sweeps on SMP
  ntkrnlmp, no bugcheck; `20261129-065459-qs8D1E-conformance-arm64`).
  - P1=8 (`POOL_HEADER_IS_ZERO`, `ex-rust/src/pool/expool.rs` `exp_check_pool_header`), P3=213
    (its `line!()`). P4, the "pool entry", is `ntoskrnl.exe+0x2AA000`: a page of ntoskrnl's own
    image, in what is `.bss` in a current build. So the pool code was handed a pointer into a
    static, not a block of pool. LR=`0xFFFFF800421CE164` (ntoskrnl+0x3D164 by the same base).
    It has not been symbolicated, since it needs that gate's binary.
  - It hit as `[KMTEST:BEGIN IoDeviceProperty]` started. No FEX guest was running then (the
    last guest line, fault64, came 640 lines earlier). FLIGHTREC has 0 events for the
    crashing thread.
  - That stage was not meant to boot kmtest. Its media took build-arm64's payload stamp, and
    in that tree the stamp named kmtest. `mkramdisk --fex-out-dir` now stages no payloads
    (`82a98a13a81`), so this needs a kmtest-on-arm64 run to reproduce.
  - Gate dir: `/tmp/vibeos-cli/20261129-054526-6rcqMg-gate-i386+amd64+arm64`
    (`smoke-arm64-fex-a1/20261129-055218-PMLdGC-smoke-arm64/boot0/serial.log:6660`). The retry
    (`smoke-arm64-fex-r1`, same media, `-smp 2`) ran 86 kmtest BEGINs and the ladder clean.
  - NOT the amd64 Chrome 0x19 below. That one was fixed by `a4c156522d0` (batch 211), and batch
    214's tree already contained the fix. It was also another shape: subtypes 3 and 5, a `Toke`
    block overrunning into the next header, against subtype 8 here with a pointer into `.bss`.
  - **Gate coverage gap (integrator, 2026-11-29):** no gate stage now runs the kmtest sweep on
    arm64 at `-smp 2`. `conformance:arm64` runs all 105 tests, `IoDeviceProperty` included (653
    pass), but its launch argv has no `-smp`, so one CPU
    (`20261129-055045-qHAE4e-conformance-arm64/arm64_launch.json`). smoke:arm64 stages no
    kmtest, and ladder:arm64-fex stopped doing so with `82a98a13a81`. The SMP case was visible
    only by accident, and is invisible again until a stage runs it.
  - The gate saw it only because the ladder drain ignored the bugcheck and timed out
    (SMOKE_NO_SUMMARY, retried). Fixed by `776be2c3af4`: it now classifies BUGCHECK.
- **arm64 FEX: every x64 guest that catches an exception jumped to pc 0 (FIXED on branch
  wow64-amd64 2026-11-22, landing; fex lane).** Since `536a9761765` (OutputDebugStringA raises
  `DBG_PRINTEXCEPTION_C` for real, which is correct), every arm64 FEX x64 ladder guest that
  imports a DLL exited 0xc0000005. Red: `20261122-133824-aJpIbv`. Green at `37bf0962f85`,
  before that merge: `20261121-210705-XwfSZ7`. Every catch ends in ReactOS's amd64
  `RtlpRestoreContextInternal`, which reloads DS/ES/FS. FEX refused `mov fs` in 64-bit mode
  (DecodeFailure), so no block was compiled, and the block linker handed the dispatcher host
  address 0. Fixed in FEX's OpcodeDispatcher: the selector is stored and the base left alone,
  as FEX's own hardware note says (vendor patch "64-bit segment selector loads"). **Gate gap,
  owed (merge-integrator):** the gate builds arm64 without `VIBEOS_FEX=1`, so `ladder:arm64`
  skipped and this landed green. A `ladder:arm64-fex` stage on its own `build-arm64-fex`, which
  never skips, is agreed and owed; the integrator writes it after this fix lands.
  *Closed by 7f6450c3d17 (FEX 64-bit segment-selector loads compile); the owed `ladder:arm64-fex` stage landed in f6ecb7019ec (gate_bindings.py). Verified 2026-12-10.*
- **arm64 SMP: BUGCHECK 0x0A in KiAcquirePrcbLock after an affinity change of a running
  thread (FIXED 2026-11-29, master f42328be774).** The same bug as the "NULL PRCB" entry at
  the top of this list, which has the cause (an AP idle thread left uninitialized, Affinity
  0) and the evidence. Runs that first showed it: `20261129-065203-mk18y9`,
  `20261129-074738-9XaDCT`.
- **arm64: a new thread was killed as a stack overflow with its stack barely used (FIXED on
  branch wow64-amd64 2026-11-22, landing; fex lane).** apc32 rung 5 under FEX, red since
  2026-11-08. Building an exception or APC frame, KiDispatchException and KiInitializeUserApc
  faulted the user frame in with one MmAccessFault per page, bottom first. A guard-page hit
  commits the page but does not map it, so a frame landing on the guard page failed the
  following MmIsAddressValid. Now `KiFaultInUserFrame` goes top down, retrying after a guard
  hit (`20261122-121707-bQJnhZ` red, `20261122-130337-mKp7Sw` green).
  *Closed by 8e422a1a858 (`KiFaultInUserFrame` faults the user frame in top-down; present in ntoskrnl-rust arm64/stubs.rs). Verified 2026-12-10.*
- **Installed system booted with no services: services.exe exited on the first boot after setup
  (FIXED 2026-11-22, msvcrt-homebrew lane).** `ScmCreateLastKnownGoodControlSet` copies the
  current control set with `RegCopyTreeW`, which failed with 998 (ERROR_NOACCESS) for every
  key with a subkey, and services.exe logged `CreateLastKnownGood failed: 998` and exited, so
  PlugPlay, RPC services and the rest never started. Cause: `probe_user_buffer` checked the
  alignment of a ZERO-length buffer (NtCreateKey's empty class), which `ProbeForRead` never
  does (field manual, "Restoring a dropped probe, do not TIGHTEN it"). Found by the install
  smoke's new persist stage; `install-smoke` had passed throughout because it only waited for
  Explorer. Reproduced and graded on the livecd by `--payload regcopyprobe`.
- **Installed system never installed a device, and a disable lasted one boot (FIXED
  2026-11-28, msvcrt-homebrew lane).** Found by the install smoke's persist stage
  (`VIBEOS_INSTALL_PERSIST=1`), which disables `Root\sysfb\0000`, reboots, and checks that
  it stays disabled. Four causes, one per layer:
  - (1) winlogon's boot path starts the shell itself, skipping userinit, so
    `CMP_Report_LogOn` never ran. umpnpmgr's install loop waits for that report outside setup,
    so no device was ever installed and `CMP_WaitNoPendingInstallEvents` timed out. Now
    winlogon reports the logon itself, and umpnpmgr accepts a LocalSystem caller: the kernel's
    SYSTEM token has no INTERACTIVE SID.
  - (2) Devices served outside PnP had no INF match: the e1000 (netstack), PCI virtio-blk
    (root `vioblk`) and QEMU fw_cfg. They got the Found New Hardware wizard at every logon,
    and it waited for a click. They now get a null install (`NO_DRV`) in machine.inf.
  - (3) `IoReportDetectedDevice` ignored `CONFIGFLAG_DISABLED`, so sysfb re-reported and
    restarted its disabled root instance on every boot. It now refuses with
    `STATUS_PLUGPLAY_NO_DEVICE` and keeps the node with `CM_PROB_DISABLED`; sysfb recognizes
    its root instance by enumerator when it is enabled again.
  - (4) `PiSetDevNodeProblem` set the wrong flag bit (field manual, "A hand-typed bit-flag
    literal…"), so the enable skipped the restart path and left problem 22 set.

  Run `20261128-221208-itM22b` (resumed stage-1 disk) is VERDICT=PASS.
- **arm64: committed memory faults under concurrent system-process allocation (FIXED
  2026-11-22, conformance lane: a TEST bug, not MM).** Root cause: `SystemProcessTestWorker`
  tests the allocation status only in its `while` condition, after the loop body has already
  run `CheckBufferReadWrite(Base, ...)` on every 10th index expecting success. The
  allocation that hits `STATUS_COMMITMENT_LIMIT` (0xC000012D, how both workers end) left
  `Base` NULL, so when it landed on a multiple of 10 the test wrote to and read from NULL:
  exactly `.c:90`, `.c:76` and `Match = 0` at `.c:93`. All three failing serials show the
  3 MiB thread ending at "Chunks allocated: 41" or 31 (failed at index 40 or 30); a passing
  one shows 40 (failed at 39). Which index runs out depends on how the two threads
  interleave their commit charges, hence the load dependence. It is arm64-only because
  arm64's commit limit ends that thread inside the 50 checked chunks. The fix checks a
  failed commit the way `StressTesting` already does, expecting the access violation.
  Original entry: kmtest
  ZwAllocateVirtualMemory's `SystemProcessTestWorker` runs two system threads that allocate in
  the system process at the same time. One of them got STATUS_SUCCESS committing a chunk, then
  faulted with 0xC0000005 both writing it (`.c:90`) and reading it back (`.c:76`, `Match = 0`
  at `.c:93`). Seen once, in conformance:arm64 during batch 161's gate
  (`/tmp/vibeos-cli/20261108-074334-c9UMvk-conformance-arm64`); the retry passed, and the
  batch (shell32 d3dwine) touches no MM. Seen again in batch 165's gate
  (`/tmp/vibeos-cli/20261108-095623-oBpdmQ-conformance-arm64`, same three lines, passed on
  retry): 2 of 5 gates. Third sighting in batch 178's gate (2026-11-21,
  `/tmp/vibeos-cli/20261121-204507-E0MV1s-conformance-arm64`, same `.c:76/90/93`, passed on
  retry), preserved at
  `~/vibeos-flake-farm/fails/auto/20261121-204507-DGwlpE-conformance-arm64-clean-but-ratchet-regression`.
  That red read only "native controller exited 1" until the runner learned to name the
  regression from the rounds. **Not reproduced on an idle host (2026-11-21): 0 of 20** runs
  of the test alone on a fresh boot (`20261121-213950-cpoLef-conformance-arm64`, each fails
  only the baselined `.c:145/246`), and **0 of 6** full sweeps
  (`conformance --arch arm64 --repeat 6`, `20261121-214937-c1A6Nr`). Same config as the gate
  (smp 0, MP kernel); the difference is load: the gate's failing sweep took 105 s against
  69-89 s idle, because the gate boots three arches at once. A 6-round soak beside a
  live gate (`20261121-221311-moK2xM`, load average 24.6 falling to 7.6) was also clean, but
  only its first round (125 s) ran under gate-like load: 0 of 32 samples overall. So it is
  timing-dependent; the next repro is a soak under SUSTAINED host load (run the arm64 repeat beside the other arches'
  sweeps), then a tripwire on the commit/fault path. The signature points to a race between concurrent
  commits in one process (PTE or page-table population, or the VAD), not to address-space
  layout. It is unrelated to 56755a2a231 (kernel32's user-mode sort-table mapping). Next:
  `farm --arches arm64` on the conformance payload to get a rate, then a tripwire on that
  path.
- **i386: bugcheck during user32:msg's cross-thread SetParent (FIXED 2026-11-08,
  upstream-sync lane, win32k).** `test_setparent_status` runs a thread that calls
  `SetParent(hwnd, hwnd)` on the main thread's window and exits. That thread queues a message
  with a completion callback to the main thread and is gone before the main thread answers it.
  `co_MsqDispatchOneSentMessage` then re-queues the answered message onto the dead thread's
  `SentMessagesListHead` and wakes its `pEventQueueServer`, both in the freed THREADINFO:
  0x1E at `win32k+0x6A5F0` (the InsertTailList store) or at `KeSetEvent+0xe` from the inlined
  MsqWakeQueue, 0x0A in `KxUnwaitThread`. The C has the same gap, since thread cleanup never
  detached a dying thread from callback messages it left in other threads' queues. The fix is
  `MsqDetachCallbackSender` in the thread-exit callout. An earlier reading, that the garbage
  pointer was the message's own completion event, was wrong: the faulting `cmpb $0,(%edi)`
  only showed that the event pointer was bad, and the two dispatch-site faults identify it as
  the sender's queue event. Before the fix: 2 of 3 boots
  (`/tmp/vibeos-cli/20261108-120954-SImu58-smoke-i386`); after it: 0 of 4
  (`/tmp/vibeos-cli/20261108-122938-iaRCwS-smoke-i386`). The rate swung from 7 of 8 to 0 of 6
  across the day on the same code, so it is timing-sensitive. Fixed in the same pass: sent
  messages move from a paged lookaside list to nonpaged pool (they embed a KEVENT), and a
  receiver that exits no longer frees a message its callback sender is still dispatching.
- **amd64: long boots wedged once osk.exe had leaked the GDI handle table (FIXED 2026-11-07,
  graviton lane).** The stock i386 `osk.exe` gained thousands of pens (to 8,300+ in one Chrome
  payload boot; magnify leaked too), the handle table filled, pool ran dry and win32k flooded
  `MsqSendMessage(): Not enough memory` until the guest starved, 15-60 min in. Cause: every
  32-bit `DeleteObject`/`DeleteDC` of a handle whose reuse byte had reached 0x80 failed. The
  WOW64 thunk sign-extends a 32-bit handle (as Windows does), and win32k-rust
  `GreGetObjectOwner` compared `hobj >> 16` with the entry's `FullUnique` at pointer width, so
  `0xFFFFFFFF8030` never matched `0x8030` and `NtGdiDeleteObjectApp` refused the handle as not
  the caller's. The C has the same comparison; native callers only ever hold zero-extended
  handles. Now it compares 16 bits, as `ENTRY_ReferenceEntryByHandle` already did. Graded by
  `tools/payloads/chrome/gdiprobe.c` built for both bitnesses (`gdiprobe32.exe` through
  WOW64): 20000 create/delete pairs of DCs, ICs, bitmaps, pens and brushes, flat with 0
  failed deletes, as on Windows 11; memwatch's per-process GDI line shows osk flat.
- **Chrome payload: the sweep never finishes after a Chrome hang; dhcpcsvc ApiCriticalSection
  deadlock (FIXED 2026-11-29, graviton lane `250484dd61f`/`80506e2dbf4`, on master since `52663edb906`).**
  Root cause: not dhcpcsvc. AFD's getsockname holds the FCB lock and waits synchronously
  for TDI_QUERY_ADDRESS_INFO, which netstack queued to its single worker; the worker,
  completing another IRP of that socket, blocked on the same FCB lock inside AFD's
  completion routine, and dhcpcsvc's DHCP send (held under ApiLock) waited behind it.
  Shown by rustconv-speedrun's ApiLock holder diagnostic (holder: dispatch thread in
  send_discover) and netstack's new worker watchdog (`worker STALLED ... in complete IRP`,
  run 20261129-060451-ghXo6F); ABBA identified by rustconv-speedrun. netstack now answers
  the query in the dispatch. Soak: 0 of 8 Chrome-payload boots since (was about 1 in 3; 0 of 8 by chance is about 4%): no ApiLock-stalled, worker-STALLED or Deadlock line, every sweep `done` (archived runs 20261129-071858-YsOQbY through 20261129-101452-wWV9eK in `~/vibeos-graviton-artifacts/20261128-chrome-sandbox-runs/`). Both diagnostics stay as the tripwire. History: Chrome's Run M sometimes leaves a
  thread stuck on a critical section (`[CENSUS] STUCK chrome.exe ... WrKeyedEvent`); before
  2026-11-22 the sweep's 420 s timeout dumped it, killed the tree and went on (runs
  qsFxNa, E1HUIJ: 49 sightings each, sweep `done`). Since kernel32 loads kernelbase.dll
  (`9e9ad9261f8`), 2 of 3 one-vCPU `--no-net` boots with that hang then raised
  `STATUS_POSSIBLE_DEADLOCK` about 20 times (RtlpWaitForCriticalSection timing out on
  `dhcpcsvc_rust::dhcp::api::ApiCriticalSection`, in a process that outlives Chrome) and
  the sweep stopped after killing Chrome (runs 20261122-080847-vtJV0Y,
  20261122-110401-oILhqO). Observed: the correlation and the lock. Inferred, unproven: that
  kernelbase's presence changes what Chrome calls, and that dhcpcsvc's dispatch thread,
  which holds ApiLock while it runs DHCP timeouts (as upstream does), blocks inside it while
  DHCP retries with no network. With the network on, the same media passed 3/3 with no
  deadlock raise (run 20261122-120932-HrBSDJ), so it needs `--no-net`. Not reproduced after
  cpp-cluster's dhcpcsvc upstream re-port (master `721fb70af35`, which also restored the
  critical section's "Deadlock: 0x... (owner thread ...)" report): 3/3 `--no-net` boots
  clean, Chrome's hang still occurring and recovered from (run 20261122-145506-oOy0eZ).
  Kept open on watch: those hangs were shorter than the failing ones. If it returns, the
  Deadlock line names the owner; send the run to cpp-cluster.
  **Returned 2026-11-28, with the network on**: 2 of 4 Chrome-payload boots of tip
  `f9737e55b37` / `3a0e9c5cbaf` (runs 20261128-213554-c48sVt, which had special pool on, and
  20261128-225120-uPtOjN, plain), same lock `0x7FFB1049EE0` inside dhcpcsvc, 19 timeouts,
  owner tid 0xAC / 0xC0. So `--no-net` is not a precondition. The log cannot name the holder;
  rustconv-speedrun (for cpp-cluster) is adding ApiLock holder/call-site instrumentation.
  A/B 2026-11-29: master `d3fe032bbfc` alone, 3 of 3 boots clean; the graviton branch
  from `f9737e55b37` on (Chrome's token-integrity and mitigation-mask queries now succeed),
  4 of 6 deadlocked, always in the UNSANDBOXED Chrome runs. Inferred: the branch changes what
  Chrome does and so triggers the latent lock-holding more often; it does not create it.
  Evidence: `~/vibeos-graviton-artifacts/20261128-chrome-sandbox-runs/`.
  **Holder named 2026-11-29** (cpp-cluster's ApiLock diagnostic, master `25cee70023c`; run
  20261129-034342-HtA1dL, 1 of 4 boots on trees with it). "DHCPCSVC: ApiLock stalled ... at
  adapter.rs:783 (tid 0x270): held by tid 0x1e8 since dispatch.rs:83 ... activity
  0x7FFB10297A0". The line is glued to a chrome log line, so grep unanchored. Observed: the
  holder is dhcpcsvc's dispatch thread, inside the `send_discover` timeout (the activity
  pointer is `dhclient::send_discover+0` in a dhcpcsvc.dll whose layout matches the guest's,
  with ApiCriticalSection at .data+0x2F08). The address moved to `...F08` because the
  diagnostic's statics are 0x28 bytes. Observed: its last traffic is a SEND_DATAGRAM to
  255.255.255.255:67, and from there netstack prints nothing for the rest of the boot
  (about 6000 lines), right after a busy chrome localhost CONNECT/LISTEN burst. Chrome stalls
  at the same moment. **Inferred, unproven: the netstack tditrans worker wedges or stops
  draining its inbox**. SEND_DATAGRAM is always pended and only the worker completes it
  (tditrans.rs:684), so `sendto` never returns and dhcpcsvc is a victim holding ApiLock.
  Next: a worker heartbeat or cmd taken/done trace in tditrans.
- **Chrome payload: BUGCHECK 0x19 in sandboxed Run S (FIXED 2026-11-29, graviton lane,
  `7a2aade8e5d`).** Seen twice (runs 20261128-211030-hNd1rR, subtype 3 in nonpaged pool;
  20261129-001510-zPwSBt, subtype 5 in paged pool). The second one's page walk had a `Toke`
  block overrunning into the next header with SID bytes (`01 ?? 00 00 00 00 00 05`).
  Cause: SepPerformTokenFiltering byte-copied the caller's restricting SID_AND_ATTRIBUTES
  array (as the C does), so the token's restricted SIDs pointed into NtFilterToken's
  capture, freed on return; SepDuplicateToken later copied SIDs of whatever length it found
  there, under a remaining-space bound measured from the wrong base, past the end of the
  new token. Fix: copy the SIDs into the token; all five bounds measure from VariablePart.
  Rule `scan_shallow_sid_array_copy`.
- **AFD: BUGCHECK 0x19 (subtype 0xA) in `ws2_32_apitest close` on amd64 (FIXED
  2026-11-29, graviton lane `7a3761b173c`; verified: `ws2_32_apitest.exe close OK pass=17
  fail=0`, characterize run 20261129-153018-KbgEnz; found by conformance's first apitest sweep, run
  20261129-142556-rhvVUn, serial characterize-amd64-efFJYN/round01).** Double free of an
  AFD_ACTIVE_POLL (`Afap`) block: `KillSelectsForFCB` (afd-rust select.rs) kept scanning a
  poll's handle array after `SignalSocket` had freed the poll and completed its IRP, so a
  select() naming the closing socket twice signalled the freed poll again (the C has the
  same loop). Fix: stop at the first match.
- **netstack: BUGCHECK 0xA writing a TCP receive into an unmapped buffer (FIXED 2026-12-04 by
  pend tokens, graviton lane; found 2026-11-22).** One Chrome payload boot (`--no-net`, one
  vCPU; run 20261122-094733-aQAAcc) in about twenty: `memcpy` at DISPATCH_LEVEL writing
  `fffff880…`, from smoltcp `tcp::Socket::recv_slice` called by netstack `tditrans.rs`'s bridge.
  Cause: the worker named every pended IRP by its ADDRESS; IRPs come from a lookaside list, so a
  dead request's queued command or `(irp, buf)` entry matched a new request at the same address
  and the bridge copied through the dead MDL mapping (`SendDatagram` also read its buffer with no
  liveness check: 0x50 in `send_slice`). Fix: `pend()` returns a never-reused token carried by
  every command and entry; buffers are touched only inside `with_pending`. The first attempt,
  `74b6c3b25c6` (post the cancel before completing), did NOT fix it.
  Evidence (`tools/payloads/cancelstorm`, `~/vibeos-graviton-artifacts/20261204-netstack-cancelstorm/`):
  negative control, ordering reverted: 0xA in recv_slice 60 s in (20261204-081831-qzYOs0);
  ordering fix: 3/3 crashed, 0xA ×2 + 0x50 (20261204-083037-2IMgYs); token fix: 0 recv/send
  crashes in 6 runs (20261204-085521-0qxQJE, 20261204-091058-mbMlqM with SPECIALPOOL=*). Of
  those 6, 3 died mid-storm in the stranded-completion check (next entry), and 3 finished the
  360 s storm and printed PASS. Only 2 were clean end to end: 0qxQJE payload3 then bugchecked
  0x44 at thread exit (the afd entry below), which the harness graded green until lint-rs's
  payload-postmark. Field manual: "Bookkeeping keyed by an IRP's address outlives the IRP".
- **iomgr's stranded-completion check walked a detached thread's stale SavedApcState (FIXED
  2026-12-04, graviton lane; shipped in `ad0898c9624`, 2026-10-06).** `iop_check_stranded_completion`
  runs after every `IofCallDriver` that returns a final status and walked BOTH
  `ApcStatePointer` entries. `[1]` is `&SavedApcState` even when the thread is not attached, and
  after a detach `KiMoveApcState` leaves its list heads pointing at APCs that moved back to
  `ApcState` and have since run and been freed. So on any thread that had ever attached, every
  synchronous IoCallDriver read freed memory: usually silently, as false `[IO-STRANDED]` reports
  (netstack, Afd and Npfs IRPs, in plain desktop boots as well as payloads), and as a 0xA/0x1E at
  the `Flink` load when the page was gone (3 of 6 cancelstorm runs after afd's socket close). Now
  only the live states are walked (`[1]` only while `ApcStateIndex != 0`). cancelstorm x3
  (20261204-094748-GCiAzk): no check fault, 0 `[IO-STRANDED]` lines (8-16 per run before).
  flake-report (60 days): no family symbolicates to the check.
- **afd: an IRP completed twice at process exit after a socket storm, BUGCHECK 0x44 (FIXED
  2026-12-04, graviton lane).** cancelstorm ended 3 of 3 runs in 0x44 MULTIPLE_IRP_COMPLETE_REQUESTS
  as its threads exited (20261204-094748-GCiAzk). `--tripwire IRPTRACE=1` (a ring of IRP
  init/complete/free events with unwound callers, printed on a 0x44) showed one IRP lifetime
  completed twice: afd `SendComplete` (write.rs, from netstack's send completion) on one CPU, and
  `IoCancelThreadIo` -> `IoCancelIrp` -> `AfdCancelHandler` -> `UnlockAndMaybeComplete` on the
  exiting thread. Two defects. iomgr's private `IoSetCancelRoutine` (irp.rs), which `IoCancelIrp`
  claims the cancel routine with, was a plain load then store instead of the DDK's atomic exchange,
  so it and a driver's clear could both own the cancel. And afd, faithful to the C, ignores the
  exchange's result and completes anyway; completion clears the stack location's Argument3
  (`IoControlCode` on x64) but not `MajorFunction`, so the cancel handler, reading the ioctl after
  its lock wait, fell to its default arm and completed the IRP again. Fixed: an atomic claim in
  iomgr; `AfdCancelHandler` reads major/ioctl/FileObject on entry and its default arm no longer
  completes. afd's completers still don't honour the claim (the C's design; the full DDK pattern
  would double-complete AcceptEx's parked `FCB2->AcceptIrp`), so a completion landing between
  `IoCancelIrp`'s claim and its completed-IRP check could still raise 0x48. cancelstorm x3 with
  IRPTRACE (20261204-112143-mmDe9A): 0 bugchecks, and 1-2 afd "IRP cancellation race" warnings a
  run, which are the race now handled. Soak with the post-marker watch live (lint-rs's
  `25260616833`, so a bugcheck after PASS now fails the boot): `farm --payload cancelstorm --polite`,
  17/17 boots clean, 0 failures (`20261204-181616-w9V7Es-farm-all`, branch at master + `c589a3fc64b`;
  stopped by its 240-minute cap, not a failure). The pre-fix rate was 4 of 6. Class sweep: no other interlocked-named Rust routine is a
  plain store; `interlocked-plain-store` (vibeos-lint) now gates the shape. Possibly related,
  untested: the amd64-bios `-smp 2` USBSTOR_Cancel 0x19, since `IoCancelIrp` is the claim side of
  every driver's cancel.
- **amd64 `-smp 4` Chrome payload: a CPU spins forever releasing a thread's ApcQueueLock
  (FIXED 2026-11-21, graviton lane).** 3 of 3 boots wedged right after chrome.exe spawned
  (run 20261121-190024-EhsfzY; desktop boots passed): one CPU in
  `KiReleaseApcLockFromSynchLevel`'s wait-for-successor loop, three halted. iomgr's
  stranded-completion check took `KTHREAD.ApcQueueLock`, a queued lock, with a plain
  `SpinLockGuard`; on SMP the two protocols corrupt each other. Fixed in `iomgr-rust`
  `irp.rs`; new source rule `scan_queued_lock_plain_acquire`. Verified: 3/3 `-smp 4` Chrome
  payloads reach `done` (run 20261121-221337-UwSqhY, 36 min against 158). Field manual: "One
  lock word, two protocols".
- **OptiPlex 9020: freeldr reset the board after loading the boot drivers (FIXED 2026-11-08,
  graviton lane).** Every netboot reset to coreboot ~165 ms after `[FLDR] phase: boot drivers
  loaded` (a Chrome-payload image: before the system hive). Not a code regression: the images
  outgrew the loader's map. The amd64 BIOS loader identity-maps 1 GiB, and only the page
  lookup table honoured it; `MmAllocateMemoryWithType` searched all of RAM, so on 32 GiB an
  allocation began at `0x3ffff000` and its first INT 13h copy faulted at 1 GiB, a triple
  fault with no IDT. Reproduced in QEMU at `-m 32G` (CR2=0x40000000), clean at 16 GiB. Now
  allocations stay below the mapped limit, and the loader maps 4 GiB with 1 GiB pages when
  the CPU has them (Haswell does, QEMU's default qemu64 does not). Its x86 panic handler also
  prints on the serial port now (it wrote only to QEMU's debugcon). The board reaches the
  desktop again (32686 MiB). Field manual: "The amd64 BIOS loader maps 1 GiB".
- **No device could be disabled, removed or re-enabled from user mode (FIXED 2026-11-08,
  msvcrt-homebrew lane).** `PiControlQueryRemoveDevice` returned `STATUS_NOT_IMPLEMENTED` (as
  upstream) and `PiActionStartDevice` refused anything not freshly initialized. Now a
  device action (pnpmgr-rust `devaction.rs` `PiQueryRemoveDevice`) collects the subtree plus
  removal relations. It asks every started node with QUERY_REMOVE, leaves first. Only when
  all of them agree does it REMOVE them; a veto cancels everything it asked and comes back as
  `CR_REMOVE_VETOED` with the vetoing device's type and name. `PiRestartDevice` brings a
  removed or disabled node back through AddDevice and START. Supporting fixes:
  - pnproot keeps a root PDO on REMOVE, so the node survives.
  - The kernel honours `CONFIGFLAG_DISABLED` at AddDevice, so a disable persists.
  - umpnpmgr's disable passes `PNP_QUERY_AND_REMOVE_DISABLE` and reports the veto.
  - `CM_Disable_DevNode` accepts the `CM_DISABLE_*` bits.
  - setupapi's `SetupDiChangeState` writes ConfigFlags through `CM_DRP_CONFIGFLAGS`, instead
    of opening the driver key, which failed with error 0.

  Proven by sysfbprobe step 3 on all three arches (`sysfb-pnp-design.md`). Since then:
  - The kernel-initiated path (`IopPrepareDeviceForRemoval`, used for failed starts and
    surprise removals, and `IoRequestDeviceEject`) REMOVEd a node's children before its
    siblings were asked, so a veto there left part of the subtree torn down. Since
    2026-11-29 it shares the user-mode path's rule: collect the set, ask every started node,
    leaves first, and remove nothing until all of them agree.
  - `CONFIGFLAG_DISABLED` across a reboot is proven by the install smoke's persist stage
    (2026-11-28, "Installed system never installed a device" above).
  - `SetupDiSetClassInstallParamsA` and `SetupDiGetClassInstallParamsA/W` were stubs (as in
    Wine/upstream); implemented 2026-11-21, and sysfbprobe's root enable now goes through the
    A entry point with a W readback (amd64 `20261121-202950-RndahK`, i386 `20261121-203902-TYmBQB`).
  - Failed-start root devices now stay in the tree with their problem code (Windows
    behaviour), instead of vanishing.
- **`SetPixel` on the display surface wrote black (FIXED 2026-11-08 by ccacb417164, verified
  2026-11-22; found 2026-11-07, amd64).** `SetPixel` lends its colour to the DC's text brush
  and clears `DIRTY_TEXT` so the blit keeps it. But `DC_vPrepareDCsForBlit` tested an invented
  `0x08` (`DIRTY_BACKGROUND`) for text, so a DC with a dirty background re-realized the text
  brush, black, over it. sysfbprobe now round-trips a `SetPixel` on a `CreateDC("DISPLAY")` DC
  at every screen check, and passes (`20261122-125149-qUYyoT-smoke-amd64`).
- **Fibers did not work on amd64 or arm64 (FIXED 2026-11-06, upstream-sync lane).** Both
  routines a fiber switch needs were unimplemented on 64-bit: amd64's `fiber.S` was an
  `UNIMPLEMENTED` stub (whose own print faulted, 0xC0000005) and arm64's `brk #0xf000`; upstream
  has the same TODO. Now SwitchToFiber and BaseFiberStartup are naked Rust functions in
  kernel32-rust `client/fiber.rs` for both arches, with every FIBER/TEB/CONTEXT offset from
  `offset_of!` (the .S are out of the build). Graded with `--payload k32winetest`
  (`kernel32:fiber`, built with the new `build --winetests kernel32`): 180 checks, 0 failures,
  1 skip (RtlFlsAlloc, unexported at 0x502) on i386, amd64 and arm64 alike; amd64 had crashed in
  test_FiberHandling before (`20261105-230606-fa6xw9dp`). ReactOS's copy of the test skipped
  `test_fiber_actctx`'s switch on amd64; that guard is removed. The first arm64 winetest grade
  anywhere: `--rostests` cannot produce arm64 media (ntdll_winetest and a dozen apitests do not
  compile there), hence `--winetests`.
- **i386: a second wined3d in one process could not create a GL context (FIXED 2026-11-21,
  shell32-com lane; found 2026-11-05).** Both the C and Rust d3d8/d3d9 `device` cases failed,
  and the cause was the user-mode heap, inherited from `sdk/lib/rtl/heap.c`.
  `RtlpDeCommitFreeBlock` kept a committed page between consecutive freed blocks, so their
  decommitted ranges were each one page too small to hold a block of the same size again.
  Mesa softpipe allocates about 200M of 262K tile caches per context. Every new context
  therefore reserved a fresh doubling heap segment, and two adapter inits used up the 2G
  address space. The second init's `wglCreateContextAttribsARB` then failed with error 8, and
  wined3d's legacy fallback faulted in Mesa. Fix in `rtl-heap`: a free entry that starts at an
  existing uncommitted range's end merges into that range. glsanity's identical second round
  now reuses round 1's 272M instead of reserving 256M more. The d3d8/d3d9/ddraw `device` cases
  now also run on i386. Field manual: "A user-mode heap that reserves a new segment for space
  it already freed". **Still owed:** when every attribs request fails, wined3d silently keeps
  a compatibility-profile bootstrap context it never asked for, and its legacy-only quirk
  tests then fault in Mesa. It should fail the adapter init loudly instead. **Owner: none, by decision (2026-11-29):** it
  looks deliberate upstream (old drivers); reopen only on a real failure.
- **arm64: PCI I/O-space BARs were never translated, so a port-I/O PCI device could not
  work (FIXED 2026-11-28; found 2026-11-05).** The AC97 bound and then failed START
  (`PrimaryCodecReady timed out!`): its port resources reached it untranslated (`0x500`), and
  arm64's `READ_PORT_*` dereferenced that raw number. Now the HAL reads the PCI host bridge's
  I/O window from its `_CRS` (`hal-rust/src/arm64/pio.rs`; QEMU virt: ports 0-ffff at physical
  `0x3eff0000`, under a *string* `_HID "PNP0A08"`). `HalTranslateBusAddress` turns a PCI port
  into its address in that window, and `READ_PORT_*`/`WRITE_PORT_*` reach such an address
  through the window's mapping. The codec answers, and the modrun dsound suite grades the
  device (logic, invalid, ks) on arm64 too. rtl8139's port BAR goes through it too and now works (the NDIS
  entry below).
- **A KS pin create on an AC97 wave filter never returned (FIXED 2026-11-28; found
  2026-11-05, amd64).** First filed as "a second create on the AC97's render pin never
  completes", which was the probe's own `pack(1)` `KSPIN_CONNECT`. Then filed as "a create the
  miniport refuses never returns", which was also wrong: the refused create (zeroed
  `MajorFormat`, `c000000d`) returns cleanly. The stuck thread's return address was the
  probe's *next* `KsCreatePin`, on pin 1, the bridge pin. ks `KsValidateConnectRequest`, like
  the C, does not look at a pin's `Communication`. So portcls passed the create on to
  `CPortPinWaveCyclic::Init`, which met a non-sink pin with `DbgBreakPoint(); while(TRUE);` in
  the caller's thread: any user-mode `KsCreatePin` on a bridge pin wedged a kernel thread for
  good. Fix: portcls `PcValidateConnectRequest` refuses any pin other than a SINK flowing in or
  out, and the four pin `Init`s (wavecyclic, wavepci, wavert, dmus) return an error instead of
  spinning or bugchecking. The `dsound.ks` modrun case now runs the path on every arch.
  Evidence: the hang with prints at each step, `20261128-204057-kt5TAk-smoke-amd64` (pin 1
  passes validation, then nothing).
- **The modrun grader could lose a case's single `[MODRUN] exit` line (FIXED 2026-11-08: `modrun.c` now sends it twice).**
  The smoke failed `d3d8.logic: rust: never finished (no exit line)`, but QEMU's serial log for
  the same run has the line intact (`[MODRUN] exit d3d8.logic rust rc=0x00000000 ms=690
  records=74`). `modrun.py grade` on that file passes all 8 d3d cases. The harness grades the
  text it built from live `payload_read` chunks (`tools/vibeos-test/src/payload.rs` `drain`), not
  that file, so the live stream dropped the line. Records go out twice and get checksums against
  exactly this loss; the exit line went out once. Now it goes out twice, and `parse` keys exits
  by (case, variant), so the copy is a no-op (test `exit_line_sent_twice_is_one_exit`).
  Artifact: `/tmp/vibeos-cli/20261108-121724-jbjnb78t-smoke-arm64`.
- **setupapi file-queue copies failed on the live boot, and a NULL target name went to the
  wrong file (FIXED 2026-11-01 in setupapi-rust; the C has all three bugs).** Measured with the
  modrun setupapi probe: `%TEMP%` = `X:\reactos\TEMP` EXISTS on the x86 live boot, but `X:` is
  the read-only `/MININT` CD, so creating any file there fails `ERROR_ACCESS_DENIED`. (The first
  version of this entry said `%TEMP%` did not exist. That was an inference from an
  `ERROR_PATH_NOT_FOUND`, and it was wrong.) The ReactOS arm of `do_file_copyW` staged every
  copy through `GetTempFileNameW(GetTempPathW())`, so every queued copy failed; a `%TEMP%` on
  another volume would also have broken its final `MoveFileExW`, which has no COPY_ALLOWED.
  The fix stages beside the target, as Windows' setupapi does (`SET*.tmp` in the destination
  directory), and deletes a staged file that is not moved into place. The same suite caught
  two more bugs on arm64, whose RAM-disk `%TEMP%` is writable: a NULL `TargetFilename` was
  never defaulted to the source name, and `concat_W` left the path unterminated, so the second
  copy (`b.txt`) overwrote the FIRST op's target (`a2.txt`). The livecd environment was left
  alone: a read-only system volume is the CD's nature, and setupapi was the component that
  depended on writing there.
- **Guard page in a section view loses the view's data (FIXED 2026-11-02, smp-bringup).** kmtest ZwMapViewOfSection maps a view `PAGE_GUARD | PAGE_READWRITE` and expects the
  first touch to raise STATUS_GUARD_PAGE_VIOLATION and the second to succeed. MmArmAccessFault's
  guard path asserts `ProtoPte == NULL` (pagfault.rs ~2478; upstream's C asserts the same, i.e. it
  never supported this), then writes a plain soft PTE: the prototype linkage is gone and the
  second touch DEMAND-ZEROES, so the view reads zeros instead of the file (the test does not
  check the bytes, which is why it "passes"). Was a BUGCHECK while ntoskrnl's ASSERT! panicked
  (2/2 standalone kmtest runs, 0/9 in a gate); now `KERNEL_ASSERT` / `A:kernel-assert`. Fix: write
  a lookup-needed prototype PTE carrying the protection minus GUARD, AND make the re-fault path
  honour that PTE's protection instead of overwriting it from the VAD via MiCheckVirtualAddress
  (else the guard re-raises forever). That second half touches every section-view fault.
  Done as described; amd64 conformance 107/107, ZwMapViewOfSection 135/0 and MmSection 250/4
  (both the baseline), no kernel assertion (`20261102-022452-stmb0kb8-conformance-amd64`).
- **x86 user mode never called vectored exception handlers — FIXED 2026-11-05 (cpp-cluster).**
  i386's and amd64's Rust `RtlDispatchException` dropped the `RtlCallVectoredExceptionHandlers`
  call, faithfully: the C guards it with `#ifndef _NTOSKRNL_`, and librtl only ever builds with
  `-D_NTOSKRNL_`, so ntdll lost it too. Both now gate on `RtlpGetMode() == UserMode` as arm64
  did, and amd64 runs the post-unwind continue handlers again; arm64's first-chance path now
  runs the continue handlers too, as the C does. Graded by `tools/payloads/vehprobe` (fault,
  order, continue, remove, continued raise): all PASS on i386 and amd64
  (`20261105-232703-488lty8l`, `20261105-232853-gqxpxny4`); arm64 passes the four fault cases
  and HANGed the raise, the arm64 `RtlRaiseException` bug below
  (`20261105-233150-dbuff_ay`; fixed 2026-11-08, raise PASS on arm64 in `20261108-143038-nfvwfE`). wow64's `Wow64pVeh` now runs on amd64; the amd64 ladder is
  13/13 PASS on it (`20261105-233955-5l_obhz3`), and the arm64 FEX ladder 13/13 + x86-64
  11/11 (`20261105-234852-0qxo29e9`).
- **One user-mode `ReleaseSemaphore` past the maximum bugchecked the kernel — FIXED 2026-11-06
  (cpp-cluster).** `0x1E` with code `C0000047` on all three arches
  (`20261106-153844-z1j4_6z3`, `20261106-153956-0a2bq_dj`, `20261106-154053-vv_mn6q_`). The
  Rust Nt* layer had dropped the `__except` around callees that raise by contract: the same bug
  in `NtReleaseMutant`, `PsSuspendThread` (a 128th SuspendThread), `NtSignalAndWaitForSingleObject`
  and the `NtWait*` functions, plus unprobed timeout pointers in `NtCreateNamedPipeFile` /
  `NtCreateMailslotFile`. All restored with the C's filters; `tools/payloads/sehprobe` 11/11 on
  all three (`20261106-161407-2ai5k9hl`, `20261106-161540-003xbllo`,
  `20261106-161829-9twosmpo`). Same day, the cache-manager side: a fault copying to a cached
  read's buffer left CcCopyRead as a raw access violation, which the fast I/O filter
  rejects; sehprobe's `cached_read_race` now lands 16 such faults per run, all returned as
  ERROR_INVALID_USER_BUFFER (`20261106-180539-bparahnf`). The rest of the class is
  `scan_dead_seh_handlers`'s baseline (`docs/engineering/dummy-pseh-verdict.md`, "Status").
- **i386 under `SPECIALPOOL=*` bugchecked `0x0F` SPIN_LOCK_ALREADY_OWNED in boot (FIXED
  2026-11-21, research; found 2026-10-19).** `MmDeleteSectionAssociation` freed its rmap entry
  under the PFN lock. rmap.c releases the lock first, but the Rust's lock-guard conversion had
  kept it until return. A lookaside spill goes to `MmFreeSpecialPool`, which takes the PFN lock
  itself. The `[DBLFAULT]` stack that pointed at cdfs came from a second 0x0F raised while
  unwinding the first. i386 `KeBugCheckEx` now walks the caller's EBP chain for bugchecks
  without a trap frame, and that walk showed the real path. A tree-wide scan found one more of
  the class: MmAccessFault waited at APC_LEVEL. `scan_guard_drop_late` now gates it. Also
  fixed: `SPECIALPOOL=*` on amd64 and arm64 had panicked in classpnp since `78bbf7aae1a`,
  because special pool ignored the device-extension cache alignment; it is now sized so the
  extension lands aligned. All three arches reach the desktop under `SPECIALPOOL=*` (amd64
  `20261121-231032-gbO7DV`, arm64 `20261121-231558-zGbeTn`, i386 `20261121-232125-cN2TdS`).
- **i386 double fault `0x7F/8` after netstack comes up (FIXED 2026-10-18, upstream-sync; was
  ~7% of i386 boots).** A kernel stack overflow, not the emulator: 1/20 on QEMU 11.0.50 and 2/20
  on 11.1.0 from the same media. netstack's `engine::worker` reserves a 7.3 KB frame (0x1c80) of
  its 12 KB i386 kernel stack. SNTP (`a5033d3b1ac`) then called `ZwSetSystemTime` from that
  loop. The path runs NtSetSystemTime -> RtlQueryRegistryValues -> a nested ZwOpenKey ->
  CmpParseKey -> `CmpLockRegistry`, and a uniata disk interrupt arriving during that wait went
  past StackLimit. Fix: SNTP sets the clock from a system worker thread (`ExQueueWorkItem`, a
  fresh stack). Soak afterwards: 40/40, no double fault, the time set in all 40. The worker's
  frame has since shrunk from 0x1C70 to 0x6C0 (rpi-bringup, `96e96a254d2` + the virtio
  ISR-context fix `7df93b16130`): `Link::new` is now boxed and out of line. `KiTrap08Handler` now prints the faulting EIP/ESP and the stack
  bounds, and walks the EBP chain as module+offset (`[DBLFAULT]` lines; EIP/ESP are also
  bugcheck parameters 3/4). That is what found this one.
- **Directory change notification: FIXED 2026-11-06 (smp-bringup).** Wine `change` is clean on
  amd64: kernel32 333 checks / 0 failures, ntdll 82 / 0 (payload `changewinetest`,
  `20261106-140055-_ljgcm9_`; was 12 + 7 in October). After the 2026-10-17 translation of
  `FsRtlNotifyFilterReportChange`, two fsrtl defects shared with the C remained.
  `FsRtlNotifyCompleteIrpList` kept NOTIFY_IMMEDIATELY. An overflow already delivered as
  STATUS_NOTIFY_ENUM_DIR was delivered again to the next watch, and every later watch then got
  the previous change; this was behind every failure but one. `FsRtlCheckNotifyForDelete`
  compared the watch's FsContext (fastfat: the CCB) with the deleting FileObject's (the FCB), so
  removing a watched directory never completed its watch. It now matches StreamID.
- **C++ apps: an override calling `Base::M()` recursed into itself, 36 sites (FIXED
  2026-10-16, cpp-cluster; latent).** A qualified base call is non-virtual in C++, but the
  generated Rust called the base's VIRTUAL dispatcher (`(*this_).__base0.M(..)`) from inside
  the override, so it landed back on the override: cicero 17 (CUIFWindow/CUIFShadow/CUIFMenu
  `Initialize`, `SetRect`, `PaintObject`, ...), mspaint 9 (every drawing tool's `OnEndDraw` and
  `OnDrawOverlayOnImage`: ending a stroke overflowed the stack), msutb 9, msctfime 1. Boot,
  smoke and appstorm reached none of them. cicero was regenerated with the fixed generator
  (`cpp_app._qualified_base_calls`); the other 19 sites were rewritten to `M__body` and banked.
  `tools/scan_override_self_dispatch.py` gates the shape (baseline empty). Same session:
  msctfime's `TLS::s_dwTlsIndex` shipped as 0 instead of `(DWORD)-1` (a valid TLS index that
  `Uninitialize` would free); fixed and banked, and static member initializers are now
  carried by the generator.
- **amd64 ladder: fault64 rung 1 "AV params" (exit 0xBAF2) (FIXED 2026-10-16).** The merge-queue
  gate's amd64 smoke (`-smp 2`) saw fault64.exe's access violation reach the guest with the wrong
  ExceptionInformation and rejected shell32-com a6e93b659ef8
  (`fails/auto/20261014-203148-y9_m109l-smoke-amd64-LADDER_FAIL`). Cause: amd64 `KiPageFault`
  re-read cr2 for the AV's address AFTER `sti` and `MmAccessFault`, so a preemption, migration or
  nested fault substituted another fault's address (upstream code). Now read from the trap frame.
  The new rung 3b (5000 AVs under fault churn) failed 3/4 `-smp 2` guest runs on the old kernel
  and passed 6/6 on the fixed one. Field manual: "A per-CPU register read after `sti` belongs to
  whoever faulted last".
- **ws2_32: `getservbyname("ftp", "tcp")` failed INTERMITTENTLY on amd64 (FIXED 2026-10-17).**
  In one of two identical amd64 modrun runs both the C and the Rust ftp printed `ftp: ftp/tcp:
  unknown service` (`/tmp/vibeos-cli/20261014-194635-5y1gb4y3-smoke-amd64`). Cause, from the
  code: mswsock's `OpenNetworkDatabase` (and ws2_32's `GetProtoOpenNetworkDatabase`, dnsrslvr's
  `OpenHostsFile`) read `Tcpip\Parameters\DatabasePath`, which nothing in our hives sets. Until a
  NIC's TCP/IP settings create that key they fall back to `system32\drivers\etc`; once it exists,
  `RegSize` stays 0 and the C expanded an uninitialised zero-byte block as the directory (dnsrslvr
  returned no hosts file at all). amd64 is the only arch whose smoke boots with a NIC, so it
  depended on whether the NIC had been configured yet. Any failure now falls back to the default
  directory; ftp's suite runs on amd64 again and passed 8/8 in 4/4 amd64 modrun runs
  (`/tmp/vibeos-cli/20261017-132346-vwy2z0pe-smoke-amd64`). Not directly observed: the key's
  presence in a failing guest.
- **`apc32.exe` rung 7: kernel panic in `KiInsertQueueApc` (FIXED 2026-10-15, `61998182a8f`).**
  ntoskrnl panicked at `ke/apc.rs:138`, "index out of bounds: the len is 2 but the index is 2",
  during the rung-7 timer/thread storm. It was not a teardown race: `NtSetTimer`'s translation
  passed `KeInitializeApc`'s environment as a `u8` (`movb $2,%r8b`) while the callee compares
  all of `r8d`, so stale upper bits skipped normalization and left `ApcStateIndex` 2. Fixed by
  the DDK's 32-bit `KAPC_ENVIRONMENT` and an `extern "system"` callback (field manual: "A small
  enum value does not make its ABI a byte"). Evidence: `queue-batch-01791758650912626247/
  20261011-184411-z164r63f-gate-*` and `fails/auto/20261011-185307-ydzbq0v5-smoke-amd64-BUGCHECK`.
- **OptiPlex USB 3 card: root hub sometimes never enumerates, and the boot stalls (FIXED
  2026-10-11, rare trigger not yet seen again on the board).** The stalled boot's log shows
  `[XHCI] start: controller did not halt (USBSTS 10)`: usbxhci gave the Renesas card 20 ms
  to halt, and usbport reported the failed START as success (upstream's C does the same), so usbhub
  waited forever on a root hub with no controller behind it. usbxhci now waits 200 ms and
  resets anyway, and usbport fails the START. Forcing the failure in QEMU found two more
  upstream bugs on that path (usbport never disconnects its interrupt; scsiport ignores a
  failed interrupt connect and bugchecks 0xA), both fixed (field manual, "A USB controller
  starts, and usbhub waits for its root hub forever"). Four cold boots since then had every
  root hub ready and no halt miss. Still open on that card: usbhub has no SuperSpeed hub
  support (the hub's USB 3 half fails START asking for a 0x29 descriptor). The I217's
  interrupt works since 2026-10-13 (pci.sys writes the routed GSI into the Interrupt Line).
  The ~3 minute serial silence after `[SYSDRV] loading` Ndisuio/Afd/Netio seen in those
  boots did not recur on 2026-10-13 under `serial_times.py` (longest gap after the kernel
  starts: 4 s); those boots predate the debug-port lock and KdpStub's FIFO wait, the likely
  cure, though that was not shown. See `docs/engineering/optiplex-bench.md`.
- **gui32 read back nothing on arm64 — FIXED 2026-10-08.** The arm64 syscall path (`trap.rs`,
  `usercall.rs`) checked TEB64's GDI batch count, so a 32-bit guest's batched PatBlt was still
  unflushed when GetPixel ran (the C `KiWow64GdiBatchCount` fix was in the cohab-flipped
  `trap.c`). gui32 is graded on its full pass (`0x600D`) on both hosts now.
- **arm64: a software raise that a handler CONTINUES never returns — FIXED 2026-11-08.** The
  arm64 `RtlRaiseException` (rtl-diag `exception.rs`) handed the dispatcher a context captured
  mid-body of itself, so `ZwContinue` after `EXCEPTION_CONTINUE_EXECUTION` resumed inside it and
  dispatched again, forever, with `ExceptionAddress` NULL. It is now a `global_asm!` routine like
  amd64's except_asm.S: capture before any nonvolatile register is touched, then Pc = Lr = the
  return address and Sp = the caller's. The two reverted attempts (2026-10-06) tripped smss's
  `seh_poc_user.c` probe 1 with `CORRUPT x21`; this one carries `.seh_save_fplr_x` /
  `.seh_stackalloc` unwind codes for its own frame, and probe 1 passes clean, so the earlier
  asm's missing unwind data is the likely culprit (not re-proven: that code was never
  committed). `vehprobe`'s raise case now returns on arm64 and is graded there
  (`20261108-143038-nfvwfE`). Also: ContextFlags is CONTROL|INTEGER; the old `CONTEXT_FULL` over a
  zeroed FP area made a continue zero d8-d15.
- **msvcrt.dll Wine winetest `misc`: FIXED 2026-10-04, was "exits 128"** (i386). The
  subtest died after misc.c:375's `_popen` failed with EACCES and the test ran `fgets` on the
  NULL stream. Root cause in kernel32-rust, not msvcrt: `GetEnvironmentVariableA/W` kept the
  pre-242937b1229 sizing (reserve one char for the NUL) while rtl-strings' query follows
  upstream ef70bdf9907 (needs room for the NUL), so every size-then-fetch caller got an empty
  string; msvcrt's COMSPEC came back `""` and `_popen` tried to execute `X:\reactos\bin\`.
  Now 832 tests, 11 failures: all `I10_OUTPUT` rows whose expected trailing bytes are native's
  rounding residue (`...9`), which Wine marks `todo_wine_if`. `tools/payloads/popen` checks
  `_popen`. msvcrt_apitest `ieee` is 33 failures of 286 (was 35), mostly `_j0`/`_j1` value
  rows that want native's bits.
- **amd64: an exception caught in fastfat looped until the stack overflowed (0x7F/8) —
  FIXED** (2026-09-27). The trigger was `FatPreallocateCloseContext`'s pool tag 0 (the
  translation's invented constant; C has `TAG_FAT_CLOSE_CONTEXT`), which equals
  `PoolHitTag`'s default and hit the pool tracker's `DbgBreakPoint`. That tag was fixed on
  2026-09-26, along with a sweep of every kernel crate for a literal-0 tag. The unwinder was
  innocent. `KiBreakpointTrap` dispatched a kernel int3 with IF=0, and the except block that
  caught it resumed with interrupts still off. FatMountVolume's retry then sent
  `IOCTL_DISK_GET_PARTITION_INFO_EX`: it completed synchronously, but its
  `IopCompleteRequest` APC (a self-IPI) could not fire, so `FatPerformDevIoCtrl` returned
  without waiting. The APC ran later and set a KEVENT in a dead frame, overwriting the
  retry's saved RBP. The next dispatch walked into that value and looped.
  `KiBreakpointTrap` and `KiGeneralProtectionFault` now dispatch with the trapped frame's IF
  (as `KiPageFault` already did). The new check found the same bug on arm64 (`irqs=1/0`),
  where the sync-exception path keeps DAIF masked on purpose. There `RtlSehTryExcept`
  restores PSTATE.I on the catch, as the i386 catch already restored IF. Native C
  `__try`/`__except` on arm64 still resumes masked; the trap-level fix is owed to the arm64
  lanes. With the tag-0 repro restored, the boot survives and the
  retried mount succeeds. The per-boot `[SEH-TRY] rust hw faults` test now checks IRQs
  after each catch (`irqs=1/1`), and smoke fails any self-test `(FAIL)` line
  (`SELFTEST_FAIL`); until then nothing read those verdicts. Found with `gdb probe`, whose
  hardware watchpoint armed at function entry named `KeSetEvent` as the writer.
- **i386 with a hard disk attached BUGCHECKs 0x1E after the volume mounts — FIXED**
  (2026-09-26). The volume was not the cause; loading fastfat was. When fs_rec saw the FAT
  volume it demand-loaded fastfat, and on i386 its DriverEntry returned into its caller's
  stack. `rust_cohab_forceinline.c` bridged the bare cdecl names of eight wdm FORCEINLINE
  helpers (`KeInitializeSpinLock`, `ExInitializeFastMutex`, the `Io*IrpStackLocation`
  family, `IoSetCompletionRoutine`) to their stdcall bodies with `.set _X, _X@N` ALIASES,
  so every cdecl call popped its arguments twice. DriverEntry made two (+8 bytes): its
  ESP-relative epilogue popped the return address into EBX and DriverObject into EBP, and
  `ret 8` jumped to RegistryPath on `IopInitializeDriverModule`'s stack. Every register in
  the trap frame matches that arithmetic. Fixed with real cdecl->stdcall thunks;
  `scan_cdecl_alias` (in `check`, baseline empty) forbids the alias shape, and the field
  manual's convention-mismatch list has it as manifestation 7. Verified: `smoke --arch i386
  --repeat 3` with the disk, 3/3, `C:\TEMP` found each boot. The disk is now attached by
  default on i386 as well. Found with a gdb probe once two tool gaps were closed: `gdb
  start` never attached the disk (now shares `vm.temp_disk_args`), and triage resolved
  i386 MP faults against the UP kernel (the loader names ntkrnlmp `ntoskrnl.exe`).
- **fastfat never marked a new directory entry as used — FIXED** (2026-09-26). Seen as
  an i386 `FatDeleteDirent` ASSERT (`FreeDirentBitmap` bits not set, twice per boot), but
  the cause was on every arch: the Rust `FatCreateNewDirent` had lost the tail of the C
  (`dirsup.c:414-534`) — the orphaned-LFN check, the "dirents really are unused" verify, and
  `RtlSetBits` on the free-dirent bitmap. So every new dirent stayed FREE in memory, and a
  later create that searches for deleted slots (`RtlFindClearBits`) could be handed a live
  entry and overwrite another file's dirent. arm64's system volume is fastfat. Restored;
  smoke 2/2 on all three arches, ASSERT gone, no FILE_CORRUPT raises.
- **Kernel user-pointer probes: a bad pointer bugchecks, and some never check — FIXED**
  (2026-10-04). The C syscalls probe inside `_SEH2_TRY` and return the exception code;
  this kernel has no SEH, so a raising probe was an unhandled exception (BUGCHECK 0x1E)
  wherever the C returns `STATUS_ACCESS_VIOLATION`, and several hand-ported helpers did
  no `MmUserProbeAddress` check at all (a user caller could make the kernel read or
  write a kernel address). Every raising `ProbeForRead`/`ProbeForWrite`/typed-probe call
  in Rust (~160, 20 crates) now uses `ntkrnl_sys::probe`'s `Result` probes with the C
  handler's cleanup; `ProbeAndCaptureUnicodeString` and `DefaultQueryInfoBufferCheck`
  were fixed centrally. `scan_raising_probes` gates the class at zero. Found on the way:
  open-coded 32-bit range tests (`ptr < 0x80000000 { check }`, i.e. no check for a kernel
  pointer; `0x7FFFFFFF` rejecting valid 64-bit user pointers) in config-rust and
  `ExQueueWorkItem`; WMI's capture writing a kernel stack address into the caller's user
  struct (a C bug); `KsSetInformationFile` probing its own pool buffer (a C bug: every
  call failed). Drivers outside ntoskrnl that use the probes need ntkrnl-sys feature
  `import_mm_user_probe_address`.
- **Post-probe user access: the probe passes, the access bugchecks — FIXED (syscall bodies and callees)**
  (2026-10-05). A probe proves where a buffer is, never that it stays mapped; the C
  touches it inside `_SEH2_TRY`, Rust touched it with plain loads and stores.
  `MmProbeAndLockPages` raises the same way. Done: `MmTryProbeAndLockPages` exported and
  used by every Rust caller outside a real `seh::` frame (`scan_raising_probes` now gates
  that name too); the query syscalls run against a pool copy of the caller's buffer
  (`ntkrnl_sys::probe::OutputBounce`, rebasing the pointers that point into it):
  NtQuerySystemInformation, NtQueryInformationToken/Process/Thread, NtQueryObject,
  NtQueryVirtualMemory, NtQueryInformationAtom, the Cm query/enumerate calls; the se
  captures (SID, SID array, ACL, LUID array, security descriptor, object type list) copy
  fault-tolerantly and pin the count/size they were sized by, so a racing caller cannot
  grow a SID or ACL past its allocation; win32k's captured strings
  (`safe_user_io::capture_string_buffer`); `ntkrnl_sys::probe::write_back` for the
  `IoStatusBlock`/handle/length write-backs. Real bugs found on the way:
  **NtQueryValueKey** "probed" by raw-storing into its output pointers with no range
  check, then had CmQueryValueKey write the value there — a user-chosen KERNEL address
  received registry data; **NtUserDefSetText** never probed the text buffer (kernel
  memory became the window title); **NtQuerySystemEnvironmentValue** had lost its whole
  probe block; NtAdjustPrivilegesToken/NtAdjustGroupsToken leaked a token reference per
  call; SeCaptureSidAndAttributesArray leaked its validation array per call and returned
  a freed array on failure; SeCaptureLuidAndAttributesArray never copied into a
  caller-supplied buffer and left `*Dest` dangling (a double free from NtFilterToken;
  the dangling pointer is the C's too). Part 2 burned the scanner's baseline from 114 rows to ZERO: every Nt* syscall body now loads and stores a pointer argument through `read_back`/`write_back`/`safe_copy_raw`/`copy_from_user` (`ntkrnl_sys::probe::read_back` is the new load-side twin of `write_back`), and the empty baseline makes any new raw access a `vibeos-cli check` failure. More real bugs: **NtWriteFile** read `Key` unprobed; **NtLoadKeyEx** "probed" each OBJECT_ATTRIBUTES with a one-byte touch (no range check); **NtGdiOpenDCW** had dropped the C's clear of `pUMdhpdev` (arbitrary-address handle store) and allocated a caller-sized DEVMODE it then wrote as a full DEVMODEW (pool overflow, the C's too); **NtUserRegisterClassExWOW** copied a whole WNDCLASSEXW after range-checking only `cbSize`; **NtGdiPolyDraw**'s `ProbeArrayForRead` was an empty fn; **NtUserSetCursorIconData**, d3dkmt Create/DestroyDCFromMemory, `NtUserBuildHwndList`'s `pcHwndNeeded` and `NtUserGetIconInfo`'s `lpModule` had no probe at all; NtOpenObjectAuditAlarm and NtPrivilegedServiceAuditAlarm re-read `PrivilegeCount` after it sized the buffer (double fetch, the C's too — the copy is pinned now); NtCreateToken and NtImpersonateClientOfPort probed with a stricter alignment than the C. Part 3 (2026-10-06) taught the scanner to follow a pointer argument into the callee it is passed to, transitively (96 rows on its first run, 0 now). Real bugs: **ObpCaptureObjectCreateInformation** read OBJECT_ATTRIBUTES and the QoS raw after the probe, and **ObpCaptureObjectName** copied the name raw — every NtCreate*/NtOpen* with attributes, any process; **SepCaptureSecurityQualityOfService** read the QoS pointer three times (probe, check, copy — swappable between); **NtAllocateLocallyUniqueId** stored outside any try (the C's too); **LpcpMoveMessageChecked** stored the header raw and re-read DataLength from the receiver's buffer to size the payload copy — a racing thread chose how much kernel message memory was copied out; **NtCreateThread** returned on a failed handle store leaving the inserted thread suspended for ever (the C kills it); **ApphelpValidateData** stored the handle into a KERNEL local through `probe_write_user`, so every user-mode apphelp lookup failed STATUS_ACCESS_VIOLATION; **NtGdiCreateDIBSection** never probed `Bits` and stored the section address through it (arbitrary-address write, the C's too); **NtGdiSetDIBitsToDeviceInternal** sized the source bitmap from the header, not `cjMaxBits` (pool over-read; with `cjMaxBits == 0` the caller's unprobed pointer was the pixel source); **NtGdiExtCreateRegion** read the unprobed `Xform`; **NtUserMessageCall** handed a pointer message's raw `lParam` to the window procedures it runs in the kernel (WM_NCCALCSIZE: a RECT store at any address), as did a same-thread send to a server-side procedure and the broadcast's sends; `CopyMsgToUserMem` re-measured a WM_CREATE message from user memory on the way back (pool over-read); `MsgMemorySize` and the broadcast's "Environment" test walked user strings raw; KdSystemDebugControl/KdChangeOption read and wrote the caller's buffers raw; NtPlugPlayControl's class-association and alias helpers handed user strings and GUIDs straight to Io* (the C's too). **NtGdiEngAlphaBlend/BitBlt/StretchBlt/LockSurface** now refuse user-mode callers: they took the caller's SURFOBJ/CLIPOBJ pointers and drew through `pvBits`, an arbitrary kernel write no probe can fix (Windows honours them only for user-mode printer drivers, which vibeos does not have). Part 4 (2026-10-06) closed two scanner blind spots and swept the bugs they had hidden. The scanner now (a) follows a pointer field read OUT of a `read_back` capture — `cap.Buffer`, lifted into a local, or handed straight to a callee (`f(oa.ObjectName)`) — and flags a raw deref/copy of it, while a scalar field passed as a length is not; and (b) catches a raw primitive whose pointer argument sits on a LATER line (`copy_nonoverlapping(\n InputBuffer, ..)`), which the per-line match had silently dropped — a false "clean" tree-wide. It also learned `.offset()` (not only `.add()`) and `slice::from_raw_parts`. Real bugs found and fixed: **NtDeviceIoControlFile/NtFsControlFile** (`IopDeviceFsIoControl`) copied the caller's InputBuffer into the system buffer raw (METHOD_BUFFERED and METHOD_*_DIRECT); **NtSetInformationFile/NtSetVolumeInformationFile** copied FileInformation/FsInformation raw (and deref'd a null quota alloc); **NtAddAtom/NtFindAtom** copied the caller's name raw into the pool capture; **NtRaiseHardError** copied the caller's Parameters raw; **NtPowerInformation** wrote SystemBatteryState/PowerCapabilities/ProcessorInformation straight through the caller's OutputBuffer (the processor arm as six field stores through a cast pointer); **NtGdiGetPath** copied the path points/types into the caller's buffers raw and then ran GdiPathDPtoLP on that user memory in place (now a kernel temp → transform → publish); **SepAccessCheckAndAuditAlarm** wrote the AccessStatus/GrantedAccess result lists back with a raw `*p.offset(i) = ..` loop, reachable from four Nt*AccessCheck*AuditAlarm syscalls; **NtGdiGetTextFaceW** NUL-terminated the caller's FaceName raw after an otherwise fault-tolerant copy; **NtGdiExtCreateRegion** iterated the caller's RGNDATA rect array raw (array-of-structs); **NtUserThunkedMenuItemInfo** (`IntSetMenuItemInfo`) copied the menu text from the captured MENUITEMINFO's un-repointed `dwTypeData` raw (embedded pointer). **Reviewed-safe:** NtGdiGetDIBitsInternal writes the caller's pjBits raw but pins it with EngSecureMem first (nolint). **Still blind:** an array of user pointers/structs indexed element by element, a capture made by a primitive other than `read_back`, and method calls — NtGdiExtCreateRegion and NtUserThunkedMenuItemInfo were found by reading, not by the scanner.
- **PnP interface alias query never returns the alias — FIXED 2026-10-08** (was OPEN
  2026-10-06). `IoGetDeviceInterfaceAlias` ignores the caller's buffer and overwrites the
  whole UNICODE_STRING with its own pool copy (`deviface.rs`,
  `*AliasSymbolicLinkName = AliasSymbolicLink`), so `PiControlGetInterfaceDeviceAlias` (the
  upstream C as well) allocated the alias and then leaked it without ever writing the
  `AliasSymbolicLinkName` buffer umpnpmgr passed — yet returned success. The length
  contract is now settled from primary sources, not guessed: the SetupAPI client
  `CM_Get_Device_Interface_Alias_ExW` declares the buffer `_Out_writes_(*pulLength)` with
  `pulLength` in WCHARs, and umpnpmgr's `PNP_GetInterfaceDeviceAlias` sets `*pulLength =
  AliasSymbolicLinkNameLength` then `*pulTransferLen = *pulLength + 1` (the + 1 is the NUL).
  So `AliasSymbolicLinkNameLength` is a WCHAR count: in = caller capacity, out = alias
  length EXCLUDING the terminator. `PiControlGetInterfaceDeviceAlias` now copies the pool
  alias back into the user buffer (NUL-terminated) and writes the WCHAR count, all through
  the fault-tolerant `safe_copy_to_user`/`write_user` as the sibling
  `PiControlDeviceClassAssociation` does, with `STATUS_BUFFER_TOO_SMALL` when the alias
  plus terminator exceeds the caller's capacity. Not covered by any apitest (no rostest
  calls the alias path), so verified by the settled contract + the shipping sibling's
  mechanism + boot; a guest round-trip test is owed if the path ever regresses.
- **cdrom FeatureProfileList: the correct value takes the boot down — FIXED** (2026-10-08).
  `cdrom-rust/src/init.rs` held `FeatureProfileList = 0x0003` instead of cdrom.h's 0x0000
  because the correct value bugchecked: with 0x0000 QEMU's DVD-ROM is correctly identified
  as MMC, so the device start runs `DeviceSetRawReadInfo` + `DeviceGetMmcSupportInfo`'s
  TYPE_ONE probe, and the teardown that follows corrupted the pool (amd64/i386 0x19
  BAD_POOL_HEADER at the next free, arm64 hang; special pool escalated it to 0x1E in
  `ExReturnPoolQuota`). 0x0003 masked it by never exercising that path. The roadmap's two
  open questions resolved into **two independent frees**, not one read-past:
  (1) **The real pool corruption was a double-free in `DeviceSetRawReadInfo`.** The C
  `FREE_POOL` is a free-AND-null macro (`ExFreePool(p); p = NULL`); the translation rendered
  it as a by-value `fn` that cannot null the caller's local, AND added a spurious
  `FREE_POOL(buffer)` in the success branch that the C does not have (the C success branch
  is a bare `break`, init.c:2537, with one FnExit free). So FnExit freed the same pointer
  again. Fixed: removed the spurious success-branch free, null `buffer` after the fail-path
  free. The free-list dump showed one pointer freed twice back to back.
  (2) The `FxRequest::Release` read-past (the `--tripwire SPECIALPOOL=CDRO` fault at
  `wdf01000.sys+0x197FE`) was real but **special-pool-only** and orthogonal; see the
  SPECIALPOOL entry below. With both fixed, `FeatureProfileList` is restored to 0x0000 and
  all three arches boot to desktop (gate smoke i386/amd64/arm64 green; conformance i386/amd64
  green — the only gate red was the unrelated non-deterministic arm64 ExFastMutex ratchet
  flake). Landed `8f224096404`. The broader class — `FREE_POOL` as a non-nulling fn across
  cdrom-rust/classpnp — was then AUDITED across the storage stack (2026-10-08, cdrom-rust +
  classpnp-rust + disk-rust, $0 static scan): per function, group `FREE_POOL` calls by exact
  freed lvalue and flag any same-pointer pair with no `return`/`break`/`continue`/reassignment/
  null between them (the `DeviceSetRawReadInfo` signature). Result: **zero remaining real
  instances.** cdrom-rust and disk-rust clean; classpnp-rust's 52 raw hits (mostly
  `ClassDeviceControl`'s `'switch: loop { match ioctl {…} }`) are all mutually-exclusive match
  arms / loop edges (`break 'switch`, `continue 'retry`) / value-reads-before-free — triaged,
  none real. `DeviceSetRawReadInfo` was the sole instance anywhere, because the translator
  reproduces the C's control flow faithfully: each branch frees then leaves its path, so the
  "second free" the C's null-guard neutralised is never reached on the same path. The
  `macro_rules!`-that-nulls migration was therefore considered and **rejected** — it would
  churn ~100 call sites (`FREE_POOL!` form, cast-stripping, assignable-lvalue requirement) for
  no live bug. Documented in the field manual with the detection heuristic; CLOSED.
- **arm64: CPUs 2 and 3 never schedule a thread at `-smp 4`. FIXED** (landed
  `c141e7f6f8de`, 2026-09-26). Two causes: a hand-written `KNODE` stand-in put
  `ProcessorMask` at offset 0 (the real field is at 32), so every thread's ideal
  processor was CPU 0; and the System process kept the affinity captured before the APs
  started, where NT widens it with `KeSetAffinityProcess`. Fixing them exposed a third:
  arm64 `KeAcquireSpinLockRaiseToDpc` only raised IRQL and never took the lock, which
  under real concurrency corrupted the PFN lists (`0x4E`). `smoke --smp 4` 3/3, and the
  Pi runs four cores to the desktop.
- **Notepad's menu bar renders blank. FIXED on master, cause not traced** (seen
  2026-09-26 morning on arm64 QEMU and the Pi). The same evening the Pi drew the full
  `File Edit Format View Help` bar on build `f5abd8cee6a4`; the fix came in with a
  master merge and was not identified.
- **`ntkrnl-sys` had DRIFTED from the C headers on all three arches, and three tools that
  would have caught it were broken by one cause and all three exited 0. FIXED 2026-09-26**
  -- regenerated, plus the one translation the stale island had been hiding (below). i386
  boots to desktop; arm64/amd64 are verified by the landing gate.

  **The regen surfaced a stale TRANSLATION, not a bindings bug.** i386 went to BUGCHECK 0x19
  (pool header corrupted just past a 56-byte `TAG_NONE` block, identical down to
  flight-record `seq=522` every run) while the baseline booted clean. `SPECIALPOOL=*`
  turned it into a 0x50 whose trap frame put the write in `pnpmgr-rust`
  `IopGetBusTypeGuidIndex`. Upstream `a7f658e3221` (CORE-12791) had redesigned
  `IO_BUS_TYPE_GUID_LIST` from a struct with an inline `Guids[]` tail into a global struct
  holding a separately allocated `PGUID` array; it arrived with the 1,269-commit merge into
  `pnpmgr.c`/`pnpinit.c`, both already cohab-flipped, so the fix went dead on arrival.
  The Rust kept the old algorithm, and the stale island kept describing the old struct, so
  the two agreed with each other and nothing complained. Against the real header the first
  GUID was written over the `Guids` pointer and 12 bytes past a 44-byte block: 8 bytes into
  the next pool header on i386, and silently into the 16-byte rounding slack on 64-bit
  (so amd64/arm64 carried the corruption without crashing). Ported; the old body also freed
  the list and then released a mutex inside it on allocation failure, which upstream's
  shape removes.

  **That points at a much larger owed queue:** `upstream_triage.py` flags **428 ORACLE
  commits inside the already-merged range** (`28a26f3b664^1..^2`) -- upstream changes to C a
  CMake comment has switched off, i.e. files we translated -- and the oracle work so far
  read only the unmerged tail. Each landed as dead C next to Rust nobody re-read. (A first
  count said 465; the tool then learned to separate cohab-flipped files from modules this
  port never builds, which moved 25 to UNBUILT. It cannot tell a fix from a feature, so 428
  is a reading list, not a bug count -- in the unmerged tail 3 of 13 hits were real
  correctness bugs, and `a7f658e3221` was one of these 428.)

  Ruled out along the way, by tool: no extern arity mismatch in any kernel crate on i386
  (`verify_signatures`, after fixing its HIGH false positives from comments inside param
  lists); the four arity changes the regen made all match the existing Rust definitions.

  **`ntdll-sys`, `winlogon-sys` and `winsrv-sys` were stale too -- REGENERATED 2026-09-30.**
  A different root cause: each generator lifts flags from one ninja rule, and that rule's `.c`
  went to Rust when the module was flipped (`csrsrv/init.c`, `winlogon.c`, `consrv/alias.c`).
  The grep then found nothing and bindgen ran with no `-I`/`-D` at all, so these islands could
  not have been regenerated since the flip; `verify_sizes.py` did the same and exited 0 having
  checked nothing. Both now lift from a still-compiled stub TU and hard-fail on empty flags.
  winsrv-sys's anonymous-member inlining (`CONSOLE_START_INFO` embeds `CONSOLE_PROPERTIES`)
  silently stopped too -- bindgen 0.73 spells the padding `__BindgenOpaqueArray8<...>` and a
  miss was a WARN -- now fatal, with a layout assert. The regen surfaced one real ABI bug:
  `ConDrvCreateScreenBuffer` is cdecl in `conoutput.h` but the Rust was `extern "system"`, and
  once the island said so LLVM turned the i386 call into `ud2`. Upstream's
  `OBJECT_HANDLE_ATTRIBUTE_INFORMATION` -> `..._FLAG_INFORMATION` rename followed in three crates.

  What was wrong: `EPROCESS` measured 1000 bytes in C and 992 in Rust on arm64 (the Rust
  struct stopped at `Cookie` and omitted `ULONGLONG CycleTime`, which the header adds under
  `#if defined(__REACTOS__)` as a "Temp HACK until we switch to NTDDI_VISTA"); `ETHREAD` 1032
  vs 1016; also `EJOB`, `KIPCR`, `ARBITER_ALTERNATIVE`, `IO_BUS_TYPE_GUID_LIST`,
  `PS_JOB_TOKEN_FILTER`, `RTL_BSD_DATA`, `STACK_TRACE_DATABASE` -- ~10-11 structs per arch,
  and 5,623 lines / 55 new + 10 removed structs between the committed arm64 island and a
  fresh run.
  Root cause is ONE line in two places: the bindgen wrapper and `verify_sizes.py` both
  define `__wfi()`/`__yield()` as zero-arg function-like macros, and since
  `intrin_arm64.h` landed (`28a26f3b664`, 2026-09-20) `intrin.h`'s `void __yield(void);`
  prototype parses as a one-argument invocation of that macro. So `bindgen` ABORTS on arm64
  (no arm64 regeneration has been possible since 2026-09-20) and `verify_sizes.py` emitted
  ZERO arm64 assertions -- and, because the error is in a header rather than in the
  generated file, its retry loop that blanks offending type lines could never clear it.
  All three scripts reported success. All three are FIXED now (stubs dropped -- a real clang
  handles the asm bodies that only libclang could not -- plus real `error:` diagnostics
  instead of the include chain, and `verify_sizes.py` now honours `all_ok` in GENERATE mode,
  which is what let it lose a whole arch and still print "Done."). A fourth tool bug sat
  behind them: `postprocess_bindgen.py`'s two helper extractors used a non-greedy match
  bounded only by `\n#\[repr`, so they ran past the NEXT type's `#[derive(...)]` line and
  swallowed it -- `__BindgenOpaqueArray` arrived derive-less and broke `#[derive(Copy, Clone)]`
  on every struct containing one, `_KPRCB` included. `\n#\[derive` is now in both boundary
  sets. Note the
  `_INTRIN_H_`/`_INTRIN_X86_H_` defines beside the stubs are inert -- `intrin.h` is
  `#pragma once` + an unconditional `#define __INTRIN_H_` with no `#ifndef`, and
  `_INTRIN_X86_H_` matches nothing in the tree.

  **`tools/verify_offsets.py` has the SAME bug** (same `intrin.h:1029` failure, same rc=0,
  same silent arm64 skip -- and it ignores `--arch` and runs all three anyway), and its
  regenerated amd64/i386 files moved 80 of 132 lines, which is independent corroboration
  from a second implementation. It also makes the drift FIELD-LEVEL, not just trailing
  size: 43 `offset_of!` assertions fail on amd64 across 7 structs. Earliest drifted field
  per struct, which is what decides severity:
  `_IO_BUS_TYPE_GUID_LIST.Lock @ 0` (a field inserted at the FRONT -- every field after it
  is displaced), `_PS_JOB_TOKEN_FILTER.CapturedSids @ 8`, `_ARBITER_ALTERNATIVE.Alignment
  @ 24`, `_RTL_BSD_DATA.ErrorInfo @ 68`, `_EJOB.UIRestrictionsClass @ 248`, and -- benignly
  -- `_KPRCB.FeatureBitsHigh @ 11416` and `_KIPCR.ContextSwitches @ 11808`, both new tail
  fields on structs of 11824 bytes. So the reason the OS still boots is that the two
  boot-critical structs (KPRCB/KIPCR) drifted only at the TAIL; the front-loaded drift is in
  structs the boot path does not reach. That is luck, not safety. (I first wrote that all
  the drift was tail padding. That was wrong, and I had not yet run the offset verifier
  when I wrote it.)

  **What the regen actually cost, versus my estimate.** I sized it from the size assertions
  (7 structs, 66 consumer references) and called the risk "concentrated in a handful of
  files". The consumer counts were right and the conclusion was right, but the reasoning was
  luck: severity and blast radius are inversely correlated here. Consumer files outside the
  generated files themselves --
  `KPRCB` 22, `KIPCR` 16, `RTL_BSD_DATA` 15, `EJOB` 6, `PS_JOB_TOKEN_FILTER` 5,
  `IO_BUS_TYPE_GUID_LIST` 2, `ARBITER_ALTERNATIVE` 0 (66 references total). The two with the
  most consumers are exactly the two that drifted only at the tail, so regenerating them
  APPENDS fields and leaves every existing access at its current offset; the one with
  offset-0 drift has 2 references.

  Seven real defects fell out, every one structurally invisible beforehand: four
  `CloseProcedure` callbacks declared with `ULONG` handle counts where `OB_CLOSE_METHOD`
  passes `ULONG_PTR` (`config-rust` `CmpCloseKeyObjectCallback`, `mm/section.rs`
  `MmpCloseSection`, `iomgr-rust` `IopCloseFile`, `lpc-rust` `LpcpClosePort`) -- **two of them
  hidden behind `core::mem::transmute`, with comments citing each other as precedent for
  "the identical drift"**; `ob-rust` importing `ObpSetHandleAttributes` from the substrate
  when it is `static` in C and the crate defines its own; and three MISSING
  `rtl-bootdata::BsdItemTable` rows after `RtlBsdItemMax` grew 16 -> 19, an out-of-bounds
  index that nothing could detect because the array length and its bound came from the same
  stale file. Fixing the callbacks needs `ntkrnl_sys::ddk::ULONG_PTR` specifically, not
  `base::ULONG_PTR` (`usize`): same width, distinct type, and only the declared alias coerces
  into the slot. See the field manual, "A self-consistent pair of DERIVED values cannot
  detect its own staleness".
- **`SPECIALPOOL=*` cannot get an i386 boot past `wdf01000.sys`. FIXED, 2026-10-08.** It
  faulted (0x50, READ) in vendored KMDF `FxRequest::Release`: the source reads `m_Completed`
  only behind `retValue == 1 &&`, but clang hoisted the load of `this+0x6a` above the check
  (it treats `this` as dereferenceable), so after `FinalRelease` deleted the object it
  read freed memory. Harmless on a normal pool (the value is discarded), fatal under
  special pool because the freed page is unmapped. Fixed in
  `vendor/wdf/shared/core/fxrequest.cpp` (`8f224096404`): capture `m_Completed` into a local
  before the `__super` Release, alongside the sibling `IsReserved()`/`IsAllocatedFromIo()`/
  `IsCanComplete()` flags the function already copies there — value-identical, and the
  post-free read is gone. `wdf.patch` regenerated to match. Direct `SPECIALPOOL=*` i386
  confirmation is owed (not in the gate); the amd64 special-pool run that pinned the double-
  free is now unblocked of this read.
- **`test_payload_launched` misses a launch marker that IS in its own serial log.
  ROOT-CAUSED + FIXED 2026-09-26: `restore_snapshot`'s flush ate it.** A fast payload
  finishes inside the settle window; a CHATTY one never lets serial go idle, so the settle
  timed out and kept none of its window (unconsumed, as read below -- correctly); the
  `ready` snapshot was taken with the payload already done; then the first test's
  `restore_vm` ran `restore_snapshot`, whose `read_available` flush discarded the unread
  bytes, marker included, and rewound the guest past the payload's exit so it never printed
  it again. Reproduced live on a ucrtdiff shard (marker at 02:28, pytest still draining at
  02:57). Fix: `QemuVM._absorb_pending()` moves pre-snapshot output into `_boot_output` on
  the settle timeout and before `savevm`; unit-tested both ways. Original report
  (2026-09-25): `smoke --arch i386 --payload oldcrt`: the payload's
  `payload/i386-uefi_serial.log` carries `[OLDCRT] done PASS` at byte 78,018, pytest
  reported `Boot complete (70445 bytes)` and then `drain-end: budget` -- 300s of draining
  without matching the marker -- and failed the run
  (`/tmp/vibeos-cli/20260925-210919-beje4luf-smoke-i386`). ucrtdiff showed a relative
  the same day: pytest never finished after `[UCRTDIFF] done` reached its log, and the
  main thread sat in `poll`. Read and ruled out, NOT reproduced: `read_until` and
  `read_until_idle` both leave `_pos` correct (the settle's TimeoutError path does not
  consume), and the drainer appends the same text to `_buf` that it tees to the file.
  So the in-memory stream and the tee diverge somewhere not yet found. Until it is, a
  payload's verdict must be read from its serial log, not from the smoke exit code.
- **Pyright does not cover the harness core -- RESOLVED (2026-10-05).** `_PYRIGHT_ROOTS` now
  covers all of `tests/qemu`. The first pass found 18 errors, none a live bug: unchecked
  `Optional` `vm._proc`, PIL's loose `getdata()` typing (now a histogram count), net-port
  reads off the base `ArchConfig` (now narrowed to the net configs, failing loudly
  otherwise), and a dead write of `vm._idle_cpu_pct` that nothing read.
- **THREE user32 winetest subtests BUGCHECK i386 0x1E, and two of them land on
  probe-then-raw-access leads the entry below already lists as OPEN. FIXED** (2026-09-26,
  `d295a7227d3` + `79b1a131ad7`). All 24 user32 subtests now sweep to completion with zero
  quarantined and zero BUGCHECKs. Four distinct faults, not three -- fixing `win`'s
  `NtUserFlashWindowEx` merely uncovered a second one behind it at `win32k.sys+0x91F6E`,
  which disassembles to an INLINED ProbeForWrite followed by `movl %eax, (%edi)`:
  `ONEPARAM_ROUTINE_GETPROCDEFLAYOUT`'s `*pdwLayout = ppi->dwLayout` in
  `NtUserCallOneParam`. `scan_probe_then_deref.py` had reported that file clean because the
  probe is on `Param` and the store goes through `pdwLayout = Param as PDWORD` -- an ALIAS.
  One assignment hid a live unprivileged kernel crash from the tool written to enumerate
  this exact class; the scanner now propagates taint across such casts (+8 leads elsewhere).
  `input` was correctly filed as a different shape and is a different shape: there is no raw
  dereference in the function at all. It hands a UNICODE_STRING whose `Buffer` is a user
  pointer to `RtlIntegerToUnicodeString` / `RtlAppendUnicodeToString`, which write through it
  with a bare `RtlCopyMemory`, so the fault lands INSIDE ntoskrnl with our frame as the
  caller. Fixed by building into a kernel buffer and publishing, the way
  `NtUserLoadKeyboardLayoutEx` in the same file already does for the read direction.
  The original diagnosis, kept because the reasoning was sound and one part of it was wrong:
  The first sweep of a whole conformance suite (`--winetest-sweep`, native i386, no WoW64
  anywhere) found all three; each one blinds every subtest after it, so they had to be
  quarantined one at a time to see the next:
  | subtest | BUGCHECK PC | lead |
  |---|---|---|
  | `win` | `NtUserFlashWindowEx+0x6f` | `painting.rs:2006` — probed `pfwi`, then `RtlCopyMemory` off it |
  | `msg` | `NtUserPeekMessage+0xf3` | `message.rs:3275` — probed `pMsg`, then `RtlCopyMemory` into it |
  | `input` | PC in ntoskrnl, `NtUserGetKeyboardLayoutName+0x158` as caller | not characterized |
  **What this changes is the priority, not the inventory.** The 152 bulk-copy leads below are
  already known and already open; what they lacked was any evidence they were reachable. Two
  are now demonstrated machine-killers, reached by a stock Wine subtest doing nothing exotic.
  A scanner count is audit debt; a reproducer is a bug.
  `input` is a different shape and should not be assumed to be the same one: its PC is in
  ntoskrnl rather than win32k, and it follows a run of
  `(win32k-rust/src/keyboard.rs:1689) err: Cannot copy key state` — the `capture_from_user`
  of the 256-byte key-state array failing repeatedly, which is the SAFE helper, not a raw
  access.
  Repro: `build --arch i386 --rostests` once for the binary, then
  `build --arch i386 --winetest-sweep` and boot `smoke --arch i386 --ladder` with
  `VIBEOS_LADDER_DRAIN_FLOOR=1500`. Add `--winetest-skip "input msg"` to get past the first
  two.
- **The user32 winetest A/B, whole suite, both sides: 17 identical and 7 guest-only.
  REFERENCE, ALL SEVEN RESOLVED** (2026-09-25; `combo`, `winstation`,
  `scroll`, `dde`, `uitools` FIXED and `monitor` no longer diverging, 2026-09-26, see below). First time the WoW64 control has run across a whole
  suite instead of two subtests. Same 21 subtests both sides, same quarantine
  (`input msg win`, all three BUGCHECK — see above), so the columns are comparable.
  Seventeen matching is the control doing its job; those are OUR user32, not the seam.
  | subtest | native i386 | WoW64 | |
  |---|---|---|---|
  | `combo` | 23 failures | ~~CRASH `0xc0000094`~~ **23 failures** | **FIXED 2026-09-26** — a width bug, as the shape said; now identical assertion-for-assertion |
  | `winstation` | 13 failures | ~~CRASH `0xc0000005`~~ **13 failures** | **FIXED 2026-09-26** — three bugs, one of them not WoW64's; see below |
  | `dde` | ~~TIMED OUT~~ **24** | ~~CRASH `0xc0000005`~~ **24** | **FIXED 2026-09-26**; the guest now PASSES one assertion native fails (929) |
  | `monitor` | 20 failures | ~~23~~ **20** | **NO LONGER DIVERGES 2026-09-26** — cause unattributed, see below |
  | `uitools` | 0 failures | ~~1~~ **0** | **FIXED 2026-09-26** — executing the guest GDI batch; 42 tests both sides |
  | `scroll` | ~~140~~ **14** | ~~17~~ **14** | FIXED 2026-09-26 on BOTH sides; now identical line for line |
  | `dialog` | **CRASH `0xc0000005`** | 78 failures | the NATIVE side is worse; this one is not the seam's |
  **`combo` was win32k reading guest user32's private `HEADCOMBO` at the amd64 layout.**
  `NtUserGetComboBoxInfo` does not ask the control; it follows the pointer in the window's
  extra bytes into user32's own struct. A WoW64 guest's is 32-bit, so `hwndList` came from
  16 bytes too far, the test sent `LB_GETITEMHEIGHT` to a non-window, got 0, and divided by
  it. Fixed by reading at the OWNER's layout (`window.rs` `CaptureComboState`; same fix for
  `NtUserGetListBoxInfo`'s `LB_DESCR.page_size`), probed and captured, which also closes an
  unprobed kernel read: the process controls that pointer via `SetWindowLongPtr`. Verified:
  guest 460 tests / 23 failures, native i386 the same 23, and the 28 output lines diff
  IDENTICAL once handle values are normalized. Repro loop is now
  `build --arch amd64 --winetest-sweep --winetest-only combo` (seconds, not a 40-min sweep).
  **`winstation` was three bugs stacked.** (1) `NtUserCreateDesktop` had no marshaller, and
  its loud refusal returned a non-zero status that the guest read as a valid `HDESK`. (2)
  Behind it, `NtQueryObject` was a flat thunk, so `ObjectNameInformation` came back in the
  host's 16-byte `UNICODE_STRING` layout and the test dereferenced a junk `Name.Buffer`.
  That one affects every guest: kernel32 (`dosdev`, `GetFinalPathNameByHandle`) and
  advapi32's HKCR code ask for object names too. (3) `EnumWindowStations` failing with
  `ERROR_INTERNAL_ERROR` was NOT the seam: win32k sized its fallback buffer from a
  `NtQueryDirectoryObject` NULL/0 query, which reports bytes written rather than bytes needed,
  and only a 64-bit kernel's 32-byte entries overflow into that path. Now 13 failures on
  both sides. Two differences remain, neither attributable: the foreground-window asserts
  (a timing-sensitive loop, failing on both sides at different iterations) and 1054
  (`WM_NCHITTEST` on an invisible desktop), which native never reached because its child
  launch failed first with `CreateProcessA` error 2 on `argv[0]`. FIXED the same day:
  winlogon passed a bare exe name as argv[0], and an lpApplicationName resolves against
  the CWD only. The guest had worked by accident, via WoW64's system32 -> syswow64
  redirection. With full paths, 1054 fails on BOTH sides (not the seam), and only one
  foreground-loop iteration differs.
  **`monitor` re-measured 2026-09-26: 20 and 20**, and the assertion lists match line for line
  except one native-only `WaitForSingleObject returned 102` (3181), a native timing miss.
  The +3 does not reproduce, and WHICH three assertions they were was never recorded (the
  09-25 log died with `/tmp`), so the fix cannot be attributed: that day's `NtQueryObject`
  marshaller and the upstream merges since are both candidates, and neither is proven.
  Record per-assertion diffs, not counts, or a disappearing divergence cannot be explained.
  **`dde` was three things, and the middle one was never about DDE.** (1) The DDE
  post/get user callbacks (13/14) had no WoW64 bridge: `[WOW64CB] callback 13 NEEDS
  64->32 MARSHALLER`, so every cross-process DDE data message failed to post. (2) With
  the bridge in, the posted `WM_DDE_DATA` still carried `lParam 0`, because the guest's
  `PackDDElParam` got NULL from `GlobalLock` on a handle `GlobalAlloc` had just returned.
  kernel32 fills `SystemRangeStart` at startup with
  `NtQuerySystemInformation(SystemRangeStartInformation, &x, 4)`, which the WoW64
  marshaller passed through to a host that answers 8 bytes. It failed
  `STATUS_INFO_LENGTH_MISMATCH` in EVERY guest (19 per boot), left the value 0, and
  `GlobalLock`'s `hMem >= SystemRangeStart` then refused every FIXED global in every
  32-bit process. Class 50 is now marshalled (0x80000000, matching the guest's
  0x7FFEFFFF user ceiling). (3) Found on the way: gui32 had improved to a full `0x600D`
  (desktop readback now works) and the ladder failed it for not being the soft-pass
  `0x600E`. The queue's integration tree does not stage the guests, so only lanes saw
  it; `ladder.ALSO_ACCEPTED` now names the upgrade. Now 24 on both sides; against a quiet
  native run the guest differs only by PASSING 929, plus one extra trailing byte in the
  2510 failure both sides share.
  **`uitools` FIXED 2026-09-26: guest 42 tests, 0 failures, same as native**, re-measured
  with `build --arch amd64 --winetest-sweep --winetest-only uitools` once the guest batch
  was executed rather than reset. The diagnosis, kept because it was the first measured
  cost of the discard: it was the discarded guest GDI batch. `uitools.c:58` does `SelectObject(GetStockObject(BLACK_BRUSH))` then
  `FillRect(hdc, &r, NULL)` — a NULL brush means "use the DC's current brush", so user32
  correctly goes straight to `PatBlt(PATCOPY)`. The traced syscalls for that subtest show
  `NtGdiGetStockObject`, `NtGdiCreateBitmap`, `NtGdiSelectBitmap`, `NtGdiGetPixel` — and **no
  `NtGdiPatBlt` and no brush select at all**. Both are batched, the batch is reset rather
  than executed, the fill never happens and `GetPixel` returns white. The GDI-batch entry
  says executing them needs four 32-bit record layouts and names `GDIBSPATBLT.hbrush`
  first; this is that record. It also says the discard "costs no drawing that was not
  already dropped" — true, and now known to cost a conformance assertion as well.
  **`scroll` diffed 2026-09-26, and the 140 -> 17 was neither a win nor a loss.** The whole
  gap is the `write_process` child: native's reports "128 failures in child process" with
  its output invisible, the guest's runs 12 tests with 2 failures (905/911). The parents
  differ by exactly three guest-only failures, 161/170/179 (`GetScrollPos(SB_CTL)` wrong
  after a `SetScrollPos` that worked). FIXED: guest user32 read the control's `SBCALC` as
  `pwnd as PSBWND`, i.e. off the end of its 32-bit WND SNAPSHOT instead of the window's real
  extra bytes. It now goes through `wnd_extra_base` (scrollbar.rs `SBCalcOf`), the fix M11
  made for EDIT. Guest now 14. **The native 140 was a crash, not 140 failures**: winetest
  reports a child's EXIT CODE as its failure count, and native's `write_process` child
  died with `0x80` (csrss terminating a second-chance exception). i386 could not show it,
  since it had neither the `[EXIT-THR]` trace nor the second-chance `[KI-EXC]` tripwire amd64
  has had for months. Both are now on i386, and the first run named
  `uxtheme!ThemeSetScrollInfo`: `ThemeGetWndData` returned the OWNER's heap pointer for
  another process's window (the property is global, the pointer is not), and
  `ThemeDestroyWndData` had always guarded this while the getter never did. Also fixed: its
  default path passed an uninitialized `SCROLLINFO`. Native 140 -> 14, identical to the
  guest line for line, 905/911 included. Also fixed: i386 `wow64_unsupported` fired in
  NATIVE processes ("SBINFO ... results will be garbage" on bare i386), a false alarm now
  gated on `IsWow64()`.
  **The original caution stands as method:** a conformance suite reporting fewer failures
  usually means it stopped asking. A conformance suite reporting fewer failures usually means it stopped
  asking, not that we got better, and the byte counts (896 native vs 1271 guest) do not
  settle it either way.
  Cost, for budgeting a wider sweep: most subtests are under 3s natively; the outliers are
  `dde` 180s (the timeout itself), `sysparams` 128s, `class` 21s, `clipboard` 20s,
  `monitor` 14s. Under WoW64 the same suite is roughly 3x that — `class` 115s, `sysparams`
  80s, `clipboard` 73s — so a 21-subtest guest sweep needs a drain floor near 2400s.
  Repro: `build --arch <a> --winetest-sweep --winetest-skip "input msg win"` on both
  arches, then `smoke --arch amd64 --ladder` and `smoke --arch i386 --ladder`.
  **Stated because it would otherwise read as a green run: the amd64 sweep boot FAILED.**
  `BUGCHECK 0x19 (BAD_POOL_HEADER, param1 0xa)` at serial line 996885 — 348k lines AFTER
  `sweep complete` at 648787 — during the stock-applet phase with doom running, with a
  free-list dump whose entries mostly carry `tag=00000000`. The A/B numbers above all
  predate it and are unaffected, but the boot is not green and this is NOT attributed:
  whether 21 extra guest processes provoked it or it is the pre-existing amd64 pool flake
  was unmeasured. **Discriminator run 2026-09-26: a plain non-sweep ladder boot, stock-applet
  phase included, is clean** (no BUGCHECK;
  `/tmp/vibeos-cli/20260926-102824-75mdh3kl-smoke-amd64`). That leans toward the sweep's
  extra processes, but it is ONE boot and a pool flake is by nature intermittent, so it
  lowers the prior rather than settling it. The next sweep boot is the real test.
  (Original artifact lost to a `wsl --shutdown`.)
- **arm64 media did not stage ucrtbase.dll, so no arm64 process could import it. FIXED**
  (2026-09-23). Symptom: an exe importing ucrtbase.dll never reached its first
  instruction and printed NOTHING on serial, while the boot itself reached
  `shell ready`. `LoadLibraryA("ucrtbase.dll")` from a bare-entry exe returned
  **err=126 ERROR_MOD_NOT_FOUND** (msvcrt.dll loaded fine in the same probe), which was
  the first error code this failure ever produced -- a static import fails before any
  code runs, which is why it was silent.
  Cause: `qemu/mkramdisk.sh` staged ucrtbase.dll only under `VIBEOS_FEX=1`. The DLL is
  built, and it IS in the livecd graft list -- but arm64 boots `boot.img` from the
  ramdisk script and never the livecd, so nothing noticed. Fixed by staging it
  unconditionally beside msvcrt.dll.
  Worth remembering as a shape: the i386 and arm64 media are assembled by DIFFERENT
  pipelines, so "it is in the CD file list" proves nothing about arm64. Check the media
  the arch actually boots (`arm64_launch.json` names it).
  This had blocked Tier-2 ucrt difftesting, which must run on arm64 because its fault guard
  resumes by skipping one fixed-length instruction (VEH itself fires on all three arches since
  2026-11-05).
- **`SHObjectProperties` on a file hangs in ole32 marshalling. FIXED 2026-09-25**, and it was
  five bugs deep. Right-click > Properties now opens a correct sheet (name, type, location, size,
  dates, attributes) on i386; `tools/payloads/comprobe` checks it end to end with a screenshot.
  1. No interface had a proxy/stub registration: `CoGetPSClsid` gave `REGDB_E_IIDNOTREG` for
     IDataObject, IStream, IUnknown... The livecd registers COM from `setup -mini`
     (syssetup `InstallLiveCD`), which never got that far: kernel32's INI parser computed every
     length in BYTES (`PROFILE_Load`), so `GetPrivateProfileStringW` on `unattend.inf` never
     returned. Same file: `CurProfile` was its own static instead of `MRUProfile[0]`, and a
     `return TRUE` was dropped.
  2. Even with setup unstuck, ole32's `DllRegisterServer` wrote nothing: the upstream sync kept
     `7675017f60d`'s `.rc` change but lost its `add_idl_reg_scripts` line
     (`tools/test_wine_registry_resources.py` guards it now).
  3. Every value on the sheet drew as one glyph: `NtGdiGetCharABCWidthsW` read the LFONT as
     the realized FONTGDI, so its SharedFace guard refused every call and every
     `SS_*ELLIPSIS` static truncated. Same fix repairs dxdiag's values and Regional Options.
  With setup's LiveCD phase now running, PlugPlay starts too, which is what devmgmt and dxdiag
  were failing on (`RPC_S_SERVER_UNAVAILABLE`). setup no longer launches userinit when a shell
  is already up (vibeos's winlogon starts it directly).
- **arm64 `test_start_menu_opens` on fresh media: bare wallpaper, no taskbar. FIXED
  2026-09-23 (`5e2fb0703c2`); re-verified 2026-09-24 on fresh arm64 media: the start menu
  opens over the desktop with the taskbar and tray drawn. Two bugs, both needed.**
  Arm64 winlogon spawns `cmd.exe` while explorer starts, and cmd's console connect wedged
  csrss:
  1. **No console font could exist.** win32k never enumerated `\SystemRoot\Fonts`. It
     loaded a hardcoded list instead: 6 fonts on arm64, and nothing on x86 ("deferred to
     winlogon", which added 8 by name). Neither list held consrv's default face "VGA"
     (`UniVGA16.ttf`) or its "Terminal" fallback. So `InitFonts` failed, `WM_NCCREATE`
     failed, and `GuiInitFrontEnd` fell into `GuiDeinitFrontEnd`. That waits forever on
     `hGuiTermEvent`, because the input thread skips `NtSetEvent` when `hWindow` is NULL.
     The API thread serving cmd's connect was left parked there for good. Stacks taken
     via the census:
     - tid 148: `GuiDeinitFrontEnd` ← `GuiInitFrontEnd` ← `ConSrvConnect` ←
       `CsrApiRequestThread`.
     - The input thread: idle in `NtUserGetMessage`.
     Fix: upstream's directory enumeration is restored in `IntLoadSystemFonts` on all
     arches (enumerating once and filtering the extension, because our FAT driver ignores
     the search pattern). winlogon's font list is gone, and arm64 stages `UniVGA16.ttf` and
     `lucon.ttf`.
  2. **`KAPC_STATE_ACTUAL_LENGTH` was `size_of` (48/24), not the unpadded 43/23**
     (`ke/apc.rs`, since the Feb KE translation). Every attach/detach copied `ApcState`'s
     tail over `SavedApcState`'s, i.e. into `FreezeCount` (and on 64-bit `SuspendCount`).
     Any thread that ever attached to another process, which includes every thread that
     created one, then read as suspended. win32k refused all sends to it with "Sending to
     Suspended Thread". This is the same predicate as the i386 hang behind the desktop-thread
     cursor-callback hack (Tier 1 above).
  - **Measured:**
    - Both fixes: arm64 gate 7/7 with `cmd.exe` present; 0 suspended sends; cmd's
      `PROCESS_ATTACH` completes.
    - Fonts only: 2 passes, then 1 boot where explorer never started.
    - amd64: passes.
  - **Exposed, then FIXED (i8042prt):** fix 2 lets win32k's RIT really block in the
    WH_KEYBOARD_LL hook send, so keystrokes queued up. That exposed an upstream race in
    `i8042KbdDpcRoutine`:
    - It hands kbdclass `KeyboardBuffer[0..n]` outside the interrupt lock, then only does
      `KeysInBuffer -= transferred`.
    - A key the ISR appended during the callback sits behind a stale slot 0. The next DPC
      re-delivered the old key and lost the new one: one Esc make twice, its break never
      delivered.
    - Ctrl+Esc then toggled the start menu open and shut. i386 went from 4/4 on master to
      about 1/3 with fix 2.
    The DPC now compacts the tail as the mouse DPC always did. i386 is 8/8; amd64 3/3.
  - **Not caused by these fixes:** the arm64 PC/LR/FP=0 fetch fault (`ESR=0x86000007`,
    during services' `ScmStartUserModeService`), which is the registered smp-bringup flake.
    A/B under 5-way parallel load: 9/10 boots with fix 2, 9/10 with it reverted, one
    PC=0 fault in each. That is well above the registered 1.7%.
  - **Correction:** an earlier version of this entry said winsrv's `DbgPrint`s never reach
    serial. That was false. It was read from a stale `qemu/arm64_smoke_live.log` dated
    2026-08-06. In a worktree, pytest's serial lives under `/tmp/pytest-of-*/`. The kmtest
    and stale-payload inferences above it were refuted as well.
- **shell32's DllRegisterServer "returned 0x80070002 on the livecd". FIXED (2026-11-01): it
  never did; the harness made it fail.** `tools/payloads/regdiff` points HKLM at an EMPTY
  sandbox key, and `SHELL_RegisterShellFolders` reads through it: userenv's profile lookup
  wants `HKLM\...\ProfileList` (0x80070002), and once that was seeded,
  `CreateEnvironmentBlock` wanted the Session Manager environment (0x80070006, a stale last
  error). regdiff now seeds both, plus CurrentVersion's values, before registering. Measured
  on i386, amd64 and arm64: the C++ shell32 (`bf5c0d1573f`, no shell32 change) and the Rust one both return
  S_OK, and their registrations are identical (881 lines; unregister 218). The payload also
  probes every folder `SHELL_RegisterShellFolders` registers, against the real registry and
  inside the sandbox; the only failures are My Music/Videos/Pictures, which do not exist on
  the CD (the probe passes no CREATE). One true but unexercised finding:
  `ExpandEnvironmentStringsForUserW((HANDLE)-1, ...)` fails ERROR_INVALID_HANDLE, because
  `CreateEnvironmentBlock` treats SHGetFolderPath's Default User token as a real token. No
  shell32 path on this boot reaches it, so it is recorded here, not patched.
- **`CmUnloadKey` removes a hive from the hive-file list AFTER closing its files and
  unlinking it, reading an already-invalidated `LinkData` node. FIXED 2026-09-26** (opened
  2026-09-22; entry was stale — the fix landed four days after it was written and the entry was
  never updated. Re-derived from the live tree 2026-10-08). Upstream's `396019984c9`
  ("[NTOS:CONFIG] Fix CmpRemoveFromHiveFileList() management", #9564, CORE-6491) was ported
  IN FULL, not just the two-line reorder:
  - **The reorder** (`4490bf2afb3`, on master): `cmapi.rs` `CmUnloadKey` now runs
    `CmpRemoveFromHiveFileList(CmHive)` BEFORE `CmpCloseHiveFiles(CmHive)` (cmapi.rs:1927/1929),
    so the read happens while the node is still valid.
  - **The cached-path member**: `CMHIVE::HiveRootPath: UNICODE_STRING` exists in the bindgen
    layout (the Vista+ struct change); `CmpAddToHiveFileList` captures the path into it
    (`cmhvlist.rs:339`), and `CmpRemoveFromHiveFileList` deletes the hivelist value via that
    cached `HiveRootPath` (`cmhvlist.rs:361/391`) rather than re-deriving a `LinkName` from the
    unlinked node. The in-code comment there documents the exact UAF this avoids.
  Net: the invalidated-node read is gone by construction (the path no longer depends on node
  validity at all), so the original symptom — `\Registry\Machine\USetup_Software` left listed
  under `HKLM\SYSTEM\CurrentControlSet\Control\hivelist` after a clean unload — cannot recur.
  Docs-only closure; no code change was needed.
- **`NtUserScrollDC` probes three user RECTs and then dereferences them raw — BUGCHECK 0x1E.
  FIXED 2026-09-23**, verified by boot: `user32_apitest ScrollDC` now exits **code=0**, a clean
  pass, where it previously took the machine down. Took THREE attempts, and why is the lesson:
  the first captured only the reads, the second patched the write-back of the SIBLING
  (`NtUserScrollWindowEx`) because that block matched the search text uniquely, and only the
  third reached `NtUserScrollDC`'s own store at `scrollex.rs:709`. Each time a `count == 1`
  assertion passed and I read that as "the crashing instruction changed"; the BUGCHECK PC never
  moving was the falsifying evidence. The check that settles it is about the FAULT, not the
  edit: 0 raw 16-byte stores and 3 `KmProtectedCopyMemory` calls between `NtUserScrollDC` and
  its sibling. Originally (2026-09-23). `win32k.sys+0xF8970` = `NtUserScrollDC+0x180`,
  `win32k-rust/src/scrollex.rs`; found by `user32_apitest ScrollDC`, whose name corroborates
  the symbol. Identical shape to `NtUserSetSysColors` below: `SafeProbeForRead` validates the
  RANGE and not the MAPPING (it cannot touch-test under DUMMY_PSEH), the C wraps probe AND
  copy in one `_SEH2_TRY`, and our Rust does `rcScroll = *(prcUnsafeScroll as *const RECTL)`
  outside any guard. Same fix: capture through `KmProtectedCopyMemory`
  (`win32k-rust/src/copy.rs`). **Third instance of this class, which made it systematic
  rather than incidental.** Now enumerated and GATED: `tools/scan_safe_probe_deref.py`
  flags a pointer passed to a `*SafeProbeFor{Read,Write}` call (the suffix match catches
  ks.sys's `KsSafeProbeForRead` mirror) and then dereferenced raw rather than through a
  fault-tolerant copy, reusing `scan_raw_user_access`'s `_walk` for the access detection,
  arm-awareness and capture-shadow rules; the kernel-mode arm of an explicit
  `if mode != KernelMode` is trusted and skipped. It gates at ZERO (empty baseline,
  `vibeos-cli check`). Building it turned up a **fourth** instance the three win32k fixes
  had not — ks.sys's `KsFastPropertyHandler` did a raw `copy_nonoverlapping` from the
  user `Property` on its UserMode arm after only the range-only `KsSafeProbeForRead`
  (the KernelMode arm's raw copy is correct and trusted); FIXED 2026-10-07 by routing it
  through `ntkrnl_sys::probe::safe_copy_raw`, the same primitive the rest of that file
  already used.
- **`NtGdiCreateBitmap` BUGCHECKed 0x1E in a naked `memcpy`. FIXED 2026-09-24**, verified
  by boot (`exit win32u_apitest.exe NtGdiCreateBitmap code=2` — real test failures, no
  crash). Symbolicated stack, top and bottom frames agreeing:
  `NtGdiCreateBitmap+0x1F9` → `memcpy+0xD` → `cnt_rust::cabi::raw_move+0x5C`, exception
  0xC0000005. **The site carried a comment correctly diagnosing the bug and a fix that
  did not address it**: someone restored the dropped `ProbeForRead` and left
  `UnsafeSetBitmapBits` copying `cjSize` bytes off the caller's pointer with a plain
  `RtlCopyMemory`. The probe is validate-only, so this is the field manual's "a restored
  probe does NOT re-protect the USE", written down and walked into anyway. Upstream puts
  `ProbeForRead` AND `UnsafeSetBitmapBits` in one `_SEH2_TRY` whose handler deletes the
  surface and returns NULL; both call sites now honour that, using a `-1` sentinel rather
  than 0 because a legitimate call can copy zero bytes and `NtGdiSetBitmapBits` returns
  that count to user mode. **First confirmed-live member of the 152-lead bulk-copy
  class**, and it needed BOTH remaining scanner blind spots at once (bulk copy, one frame
  down in a callee) — now closed, with a regression test.
- **The apitest parser scored 14 real results as broken, because wine/test.h
  PLURALISES. FIXED 2026-09-23.** `SUMMARY` required `(\d+) failures\)`, so a subtest
  with exactly one failing assertion prints `1 failure)` and matched nothing. The row
  then kept its initial `NO-END` status, its pass/fail counts were discarded, and
  `NO-END` is in the ratchet's BAD set — so an entirely ordinary
  one-assertion-failed result read as a broken subtest. Measured on the first
  verification sweep: `NO-END` 31 → 17, `FAIL-EXIT` 76 → 90, and 65,324 passing
  assertions became visible that had been thrown away. **This one would have poisoned
  the baseline**: the floor is a SET OF ASSERTION IDENTITIES, so banking it would have
  omitted 14 subtests' identities permanently and silently. `1 test executed` has the
  same trap and is covered too. The remaining 17 `NO-END` rows are genuine — they exit
  0x80 having printed no summary at all — and are a separate open question.
- **`NtGdiCreateDIBSection` read `(*bmi).bmiHeader.biSize` raw after probing it — BUGCHECK
  0x1E. FIXED 2026-09-23**, verified by boot: `win32u_apitest NtGdiCreateDIBSection` now runs to
  completion (`code=29`, real test failures, no crash). The faulting instruction was
  `win32k.sys+0xFAD1A` = `+0x4A`, `movl (%r9), %r10d`, now a `KmProtectedCopyMemory` call. The
  size is also captured into a local, which stops it being re-read from user memory after
  validation. `tools/scan_probe_then_deref.py` finds this site statically at `dibobj.rs:1822`.
- **`gdi32_apitest SetSysColors` BUGCHECKs 0x1E — `NtUserSetSysColors` probes a user array
  and then reads it unguarded. FIXED 2026-09-23** (root-caused 2026-09-22).
  `win32k.sys+0xFADD8` = `NtUserSetSysColors+0xE8`, the instruction
  `movl (%rdi,%r14,4), %eax` reading `lpaElements[0]`; fault address `0`. The test's second
  call is `SetSysColors(1, NULL, crColors)` and it asserts `FALSE`/`ERROR_NOACCESS`, so the
  NULL is deliberate. `SafeProbeForRead` is validate-only by design (it cannot touch-test
  under `USE_DUMMY_PSEH`), so NULL passes the range check; the C reads the array inside the
  same `_SEH2_TRY` as the probe and catches the AV, while our Rust calls `IntSetSysColors`
  outside any guard. A new member of the probe-then-raw-read cluster documented in
  `ntkrnl-sys/src/probe.rs`, and the first found in win32k rather than ntoskrnl. Fix is the
  one `win32k-rust/src/copy.rs` already uses for `MmCopyFromCaller` — capture through
  `KmProtectedCopyMemory` — but **chunked**, since `cElements` is caller-controlled to
  `0x3FFFFFFF`. Write-up: `docs/engineering/active-lanes/upstream-sync-phase4-review-queue.md`.
  Fixed as described: a 256-element chunk loop in `NtUserSetSysColors` feeds `IntSetSysColors`
  kernel memory. **The capture is in the syscall, not the helper** — `IntSetSysColors` is also
  reachable with kernel pointers, so protecting it there would have been wrong.
- **Console creation HANGS a CUI process launched by winlogon — FIXED 2026-09-23.** Five
  bugs, the last three found only once console creation began to work:
  1. win32k never loaded consrv's "VGA" font.
  2. `KAPC_STATE_ACTUAL_LENGTH` made attached threads look suspended.
  3. consrv's handle table was indexed through winsrv-sys's opaque 1-byte
     `_CONSOLE_IO_HANDLE`, so `.add(i)` stepped one byte and entries overlapped. csrss
     died on the first console close: AV in `ConSrvCloseHandle`, BUGCHECK 0xF4 on i386.
  4. 22 of `GuiVtbl`'s 25 slots, plus `GuiConsoleInputThread`, were Rust-ABI fns
     transmuted into NTAPI slots, under a comment claiming they were `extern "system"`.
     Six of them returned u8 for C's BOOL.
  5. The same ABI shape was in msgina's dialog procs and advapi32's crypt callbacks.
  Two new gates, `scan_opaque_ptr_arith` and `scan_fnptr_abi_transmute`, keep 3–5 at zero.
  The i386 native user32 `class` winetest now runs end to end with a real console: winlogon
  no longer detaches it, and since the follow-ups below neither is the WoW64 guest.
  Follow-ups, 2026-09-23:
  - **WoW64 guest console (WORKS).** On amd64 the guest `user32:wsprintf` runs with a
    console: 58 tests, 0 failures, the same as the native i386 control. The ladder stays green.
  - **SxS (FIXED).** `CreateActCtxW` failed about 130 times per x86 boot. rtl-actctx queried
    `FileEndOfFileInformation`, which is a SET-only class on NT (upstream ReactOS has the same
    bug; Wine allows the query). It now uses `FileStandardInformation`, and the count is 0.
  - **Class-test 0xc0150010 (ENVIRONMENTAL) — FIXED on amd64 2026-09-26.** The winetest
    wrote its manifest to `GetTempPathA` = `X:\reactos\TEMP`, read-only on the livecd. The
    harness now attaches a FAT disk holding `\TEMP` (`vm.py _temp_disk_args`, default ON for
    amd64) and winlogon points the winetest children's TEMP/TMP at `C:\TEMP` when it exists.
    Guest `user32:class` now runs to completion (32 failures) instead of crashing. Attaching
    that disk found two classpnp bugs that had hung or crashed EVERY boot with a hard disk:
    `ClassCompleteRequest` spinning on a lock the release build never initializes, and a cdecl
    `ClasspSendSynchronousCompletion` in an NTAPI slot (i386). i386 stays opt-in
    (`VIBEOS_QEMU_TEMP_DISK=1`) until the bug below is fixed.
  - **arm64 winsxs enabled.** comctl32 had no arm64 `ARCH` or manifests. Staging them
    exposed a fastfat byte-vs-u16 copy that BUGCHECKed 0x50 at smss. That bug and six more of
    its shape (cmvalche, mountmgr, iomgr) are fixed, and `scan_wide_byte_copy` gates the class.
  - **The 50 ms `KeDelayExecutionThread` in `co_IntInitializeDesktopGraphics` is REMOVED.**
    It was a March workaround for a race fixed since; 12 boots passed without it.
- **WoW64 guest user32 read 64-bit shared structures with its 32-bit layout — FIXED
  2026-09-24; guest `user32:class` now fails exactly what the native control fails.** The first real conformance
  suite under WoW64 found this. The guest `user32:class` used to die with an execute AV
  after ~1.4 KB of output. It now runs to the same ending as the native i386 control (the
  read-only-TEMP 0xc0150010) with no faults. Fixed:
  1. **`gpsi` was never normalized.** Every read after `dwSRVIFlags` (offset 0 in both
     layouts) was misplaced: system metrics, colours, brushes, icons, event-hook bits, the
     class-proc tables. `wow64.rs` now has `ServerInfo64` with 64-bit layout guards and a
     `psi` accessor module that reads it live. There is no snapshot, because several fields
     change at runtime. Every guest call site goes through it.
  2. **Host class procs reached the guest.** win32k keeps the 64-bit user32's
     `apfnClientA/W` as the system procs. Such a proc is now swapped for the guest's proc
     in the same PFNCLIENT slot wherever one crosses over: the WND/CLS/CPD normalizers, the
     WINDOWPROC callback, and GetClassInfo. The guest's procs are swapped back going in:
     RegisterClassExWOW, and new manual SetWindowLong/SetClassLong(WNDPROC) and GetCPD
     thunks (`dll/win32/wow64/wow64_pfnmap.c`).
  3. **win32k refused `SetWindowLong(GWL_WNDPROC)` from every WoW64 caller**, even through
     the Ptr entry point. It compared the op size to `sizeof(LONG)` rather than to the
     caller's pointer size (`UserCallerPtrSize()`). No 32-bit app could subclass a window.
  4. `CALLPROCDATA`, `PROPERTY` (client-side `GetProp`), and `NtUserBuildPropList`'s
     `PROPLISTITEM` had no 32-bit shape. comctl32's IP-address control crashed on the
     NULL `GetProp` returned once subclassing started working.
  Second pass, same day. It took the guest-only failures from 17 to 1:
  5. **`GETPFNSERVER` was truncated.** `aStoCidPfn` holds the 64-bit user32's `apfnClientW`,
     so `psi::pfn_server` now maps it like any other proc. Server-side windows had read
     `GWLP_WNDPROC` as 0 (class.c:731/732, ScrollBar 774/778).
  6. **The WINDOWPROC callback discarded `WM_GETTEXT` output.** It is the one
     `MMS_FLAG_WRITE` message the copy-back list lacked (719).
  7. **Icons:** the COPYIMAGE callback, `NtUserGetIconInfo` and `NtGdiExtGetObjectW` had
     no marshallers. Guest `GetIconInfo`, `CopyImage` and `GetObject` on a bitmap all failed,
     so win32k could not derive a class small icon (1190–1219).
  8. **comctl32 was loaded in every guest at startup.** Delay-load had never been on:
     rpcrt4's delay imports were ordinary ones, loading wininet → shell32 → comctl32. Now
     ON by default on i386/amd64 (the guest's DLLs are i386); see the ledger for arm64
     (1292–1346, 1632/1643). The native run's
     "comctl32 not loaded" failures (1315/1322) are shared now.
  Still OPEN, guest-only:
  - ~~`SysAnimate32` window creation (class.c:1357)~~ FIXED 2026-09-24. Animate
    `LoadLibrary`s `msvfw32.dll`, a literal inside comctl32 that the roots-only literal scan
    missed. The amd64 livecd now passes `wow64-closure.py --library-literals`: 180 modules,
    +25 MB stripped, ISO 295 → 334 MB. The guest failure list is now IDENTICAL to the native
    control's. The arm64 FEX ramdisk (fixed 140 MB) stays roots-only.
  Also fixed with it: amd64 media had staged only amd64 `winsxs` assemblies, so the guest's
  comctl32 failed `CreateActCtxW` for both of its manifests. The x86 common-controls
  assemblies are now staged beside syswow64 (`dll/win32/wow64cpu/CMakeLists.txt`).
  Repro: amd64 media with `build-fex-hello` guests and an i386 `--rostests`
  user32_winetest, then
  `smoke --arch amd64 --until "[WT] user32:class: exit" --fail-on "user32:class: CRASHED"`.
- **Stock WoW64 applets (taskmgr, magnify, osk) died at `exit_status=0x80` about one boot
  in three — FIXED 2026-09-20.** Root cause was a native-stack LEAK, not recursion and not
  the 1 MB reserve: `BTCpuSimulate` stashes the 64-bit dispatcher RSP at `CpuArea+8`, a
  user callback runs the guest through a nested `BTCpuSimulate` that overwrites it, and the
  callback exits by `NtCallbackReturn` rather than returning through the asm, so the outer
  value was never restored. Every callback then cost ~4 KB permanently; taskmgr exhausted
  its 1 MB at ~950 callbacks. Fixed by saving/restoring the slot around the nesting in
  `Wow64pUserCallbackCommon`. Measured after: `exit_status=0x80` 3 -> **0** per boot, user
  stack pre-faults 2 -> **0**, `STACK EXHAUSTED` 1 -> **0**, and taskmgr reaching 4915
  callbacks with its dispatcher RSP flat. Two earlier fixes were prerequisites for even
  seeing it — guest stacks could not grow at all (TEB32 `DeallocationStack` was never
  published), and a genuine overflow could not be REPORTED (the exception record went below
  the faulting Rsp, which on overflow is already the floor), which is what laundered every
  stack bug into an anonymous `0x80`. Field manual: "A nested BTCpuSimulate clobbers the
  saved dispatcher RSP".
- **win32k: 32 dropped `_SEH2_EXCEPT` handlers across 11 files, in `NtUser*` syscall
  paths — FIXED 2026-09-20** (`d89e8bd99ee`, `c5877c15d97`, `b6c0dde1ca3`).
  All 32 restored with `SafeProbeForRead`/`SafeProbeForWrite` + `safe_copy_raw`
  rather than the `MmUserProbeAddress`-dependent helpers (a plain `extern static`
  for that DATA export is unsatisfiable from a separate driver, and arm64 LINK_FAILs
  on it). The scanner that found them now reports **0 files, 0 handlers**:

        python3 tools/scan_dropped_seh_pairs.py --deleted win32k-rust:win32ss/user/ntuser

  Two caveats kept deliberately. `UserGetClassName` is NOT a literal restoration:
  it writes into the caller's buffer from inside opaque RTL calls, and real SEH
  catches a fault raised inside a *callee* while `safe_copy_raw` only protects a
  copy we perform — there is no protected-CALL primitive, so it queries into a
  kernel temp and copies out. And the restored `NtUserEnumDisplaySettings` body is
  **unvalidated**: the boot never calls it (`grep -ci EnumDisplaySettings serial.log`
  → 0), so green means "nothing regressed", not "this works".
  Still open, registered here rather than silently dropped: the `lpDevMode`
  zero-length probe in `NtUserEnumDisplaySettings`, and 14 lower-confidence
  scanner pairs the tool prints as "confirm by hand".

  Original survey kept below, because the two findings in it generalise: Same class as the LPC bug closed today and
  larger. Reproduce with:

        python3 tools/scan_dropped_seh_pairs.py --deleted win32k-rust:win32ss/user/ntuser

  | file | handlers in the deleted C |
  |---|---|
  | `class.rs` | 10 |
  | `display.rs` | 6 |
  | `ime.rs`, `kbdlayout.rs` | 3 each |
  | `cursoricon.rs`, `menu.rs`, `message.rs` | 2 each |
  | `accelerator.rs`, `console.rs`, `desktop.rs`, `sysparams.rs` | 1 each |

  **Why no scanner found this before.** The ordinary pairing needs the C on disk.
  These flips DELETED `win32ss/user/ntuser/*.c` (commit `8d3c33ee41e`), so basename
  matching silently fell through to `win32ss/user/user32/...` — a different
  component — and reported nothing about the kernel side. The oracle was never
  gone, only out of the working tree: `git log --diff-filter=D` finds the deletion
  and `git show <sha>^:<path>` prints the C back. That recovery is now the
  scanner's `--deleted` mode, opt-in because it shells out to git per file.

  **`class.rs` is the worst and is a DIFFERENT defect, not just a missing handler.**
  It defines its own local `probe_read_generic<T>(ptr, default) -> T` that
  range-checks and, on failure, **returns `default`** — where the C macro RAISES.
  So an out-of-range user pointer yields a zeroed `UNICODE_STRING` that the caller
  consumes as real data: a silent wrong answer rather than an error. And when the
  range check passes it does a bare `read_volatile`, which still faults on an
  in-range-but-unmapped page. Both halves are wrong, in opposite directions.

  That local helper also **defeats name-based detection**: it collides exactly with
  `ntkrnl_sys::probe::probe_read_generic`, which has different semantics, so any
  scan keyed on the bare name scores the file as protected. It hid the highest-count
  file in the tree from this very survey until the collision was noticed. Match
  QUALIFIED paths only.

  *Was, when surveyed:* "32 sites across the kernel's user-facing surface is not
  unsupervised overnight work." It was done overnight after all, by four
  concurrent agents writing one file each with the owner's explicit go-ahead,
  batched and gated centrally. The LPC pass was the worked template —
  `LpcpMoveMessageChecked` / `LpcpVerifyMessageDataInfoChecked` show the
  checked-variant-alongside-original shape, and the handler taxonomy (returns /
  goto-cleanup / falls-through / swallows) is in the field manual.
- **The vendor registry did not see Rust crates — 58 of them, including the TCP/IP
  stack. DONE** (found and fixed 2026-09-20, the finding prompted by the owner asking
  whether smoltcp was on the vendor list; it was not). `vendor.yaml` models vendored **C trees**, and its
  question — "is this C ours to translate?" — is meaningless for a crate, because crates
  are the translation DESTINATION. But the registry's other job, provenance and
  licensing for what we ship, applies to `smoltcp` exactly as much as to zlib, and that
  job quietly went unscoped. `THIRD-PARTY-NOTICES.md` is a shipped legal artifact with
  58 crates' worth of nothing in it.
  **`--suspects` cannot find this either**: it walks directories for foreign copyright
  headers, and crates.io dependencies live in `~/.cargo/registry`, outside the repo. So
  both halves of the registry are blind to the same category, which is why nothing
  surfaced it.
  Shipped and unrecorded, from `cargo metadata`: **smoltcp 0.13.1 (0BSD)** behind
  `netstack.sys`, **virtio-drivers 0.13.0 (MIT)**, **iced-x86 1.21.0 (MIT)**,
  **zlib-rs + libz-rs-sys 0.6.3 (Zlib)**, `managed` (0BSD), plus heapless / defmt /
  zerocopy / safe-mmio and the rest. All 58 are permissive — 33 `MIT OR Apache-2.0`, 11
  `MIT`, 3 `Unlicense OR MIT`, 3 `MIT/Apache-2.0`, 2 `Zlib`, 2 `0BSD`, 2 `BSD-2-Clause
  OR Apache-2.0 OR MIT`, 1 `Apache-2.0 OR MIT`, 1 `(MIT OR Apache-2.0) AND Unicode-3.0`
  — so this is a recording gap, not a licence problem.
  FIXED: `tools/rust-crates.yaml`, generated by `tools/vendored.py --write-crates` and
  gated by `check` against `sdk/lib/rust/Cargo.lock` — against the lockfile and not
  live `cargo metadata`, so `check` still needs no cargo and no registry cache.
  18 of the 58 ship; the notices file gained a Rust crates table.
  **The shipped/host split is best-effort and the file says so**, because cargo's graph
  cannot settle it here: `netstack-cargo` does not depend on `netstack-rust` in cargo
  terms at all — it pulls only panic-common and the link helper, and CMake links the
  real crate in afterwards, so walking edges from the 34 crates `add_cargo_module`
  builds reaches ZERO external crates. Only the negative is provable (proc-macros and
  crates reachable solely from harnesses or build helpers), so `ships` is false only
  when certain and true otherwise — over-listing costs a line, under-listing is the
  failure that matters.
  ALSO SURFACED BY THIS: we now ship **two zlibs** — the vendored C one (1.3.2) and
  `zlib-rs` 0.6.3 via `libz-rs-sys`. Possibly deliberate, never recorded.
- **`vibeos-cli conformance` exits 0 on media that launched ZERO tests. FIXED 2026-11-21
  (conformance lane):** a hand run now fails by default on any regression, bad launch or
  kernel assertion, and a zero-launch sweep reports every row as "never launched", which is
  a regression. `--report-only` restores exit 0 but records verdict WARN. Original report
  (2026-09-19): Verified in an artifact: `launched: 0`, `sweep_rc: 1`, and every baseline row
  reported as the literal string **`in baseline (OK) but never launched`**. A test that never
  ran is scored **OK**, so zero launches means zero regressions means
  `ratchet holds: no regressions vs baseline`, exit 0. Two guards exist and neither covers
  this: the run is **report-only unless `--gate`** (`conformance.py:8-9,900`), and the
  zero-launch abort needs **three CONSECUTIVE** no-launch rounds (`NOLAUNCH_ABORT = 3`), which
  a single hand run can never reach. In the merge queue it does fail — correctly — so the
  consequence is narrow but nasty: **anyone reproducing a queue failure by hand gets a green
  shell and a red reality**, which is exactly backwards for the one workflow where you are
  trying to tell whether you fixed it. Minimum fix is to make `launched: 0` its own loud
  verdict independent of `--gate`; "no tests ran" is not a ratchet result at all.
- **RETRACTED 2026-10-03: "arm64 WoW64 guests fault INSIDE FEX's code cache" was never a bug.**
  Settled by rebuilding the tree it was measured on (`c3bacfab2d4`, worktree
  `vibeos-fex-sept`, same `lua32.exe` by sha256) and booting it. Demonstrated:

  1. **`lua32` passes on the September tree** — all six rungs, `exit = 0x600d` — once the boot
     is not cut short (`smoke --until "sqlite32.exe exit"`; twice, artifacts
     `20261003-205955-c25w6b__` and `20261003-210513-ias8s8nj`).
  2. **The September "death" was the ladder harness.** That tree's `watch()` computes
     in-flight optional guests from the serial drained *since the call*, so it breaks the
     moment the last parity guest reports if `lua32`'s launch line has not arrived yet — and
     winlogon only launches `lua32` after the last parity guest exits. Reproduced with
     `--ladder` on the September tree (`20261003-205536-fvua4odz`): drain stopped at 73.7s of a
     420s ceiling, `LADDER_FAIL: lua32.exe never reported`, while the serial after the stop
     shows `lua32` still alive, making syscalls. Fixed `8756f3fbe4a` (2026-09-26, "ladder drain
     stops racing launches") — after the September measurement, before the October farm.
  3. **The symbolicated `[UEXC]` records are the normal path.** The September tree logs 3
     LookupCache AVs in *every* FEX process, including the nine that pass, at the same RVAs and
     the same first address `0x7FFFBEFB7858` the September entry quoted as the crash. They are
     FEX's designed overcommit emulation (below) and they recover.
  4. **`sqlite32`'s failure is real but is a KERNEL bug, not FEX:** `BUGCHECK 0x1E`
     (`0xC0000098`, `STATUS_FILE_INVALID`) raised via `RtlRaiseStatus` on sqlite32's own thread,
     raising frames outside ntoskrnl's symbol table (a driver; fastfat is the obvious suspect for
     an on-disk database, unproven). **`2252abfbb61` — the fastfat dirent-bitmap fix — is NOT
     the cure:** cherry-picked onto the September tree it removes the `FatDeleteDirent` ASSERT
     (3 hits → 0) but `sqlite32` still bugchecks identically. Something else between 09-13 and
     10-03 fixed it; `sqlite32` passes 10/10 at HEAD. Owed to the fastfat/IO lane as a
     bisect, not to FEX.

  Inferred (consistent with all of the above, not separately tested): the "size correlation"
  was a coincidence of which guests were OPTIONAL — `lua32` and `sqlite32` were the only two
  subject to the drain race, and both happen to be big; the size-matched control was optional
  too. None of the four arm64 exception-path fixes is needed to explain anything. The
  overcommit analysis and the 10-boot farm below remain accurate as descriptions of FEX's
  behaviour; they are no longer evidence of a bug.

  **History, kept because the retraction is only as good as the record it corrects.**
- **arm64 WoW64 guests fault INSIDE FEX's code cache — DOES NOT REPRODUCE at
  `87944d5e281`+ (2026-10-03), and the measurement CONFIRMS the overcommit mechanism rather
  than clearing it.** One `smoke --arch arm64 --ladder` run, artifact
  `/tmp/vibeos-cli/20261003-100335-xc8cw6oq-smoke-arm64`: **all 11 parity guests PASS, and both
  stress guests PASS** — `lua32.exe exit = 0x600d` with all six rungs (parse/GC/4000 longjmp
  unwinds/400-deep recursion/500 coroutine switches/format round-trip), `sqlite32.exe exit =
  0x600d` with all five. In September these two were the only reds and `lua32` died *before*
  printing `[lua32] start`.

  **The faults did NOT go away — they are now RECOVERED, which is the point.** The same run
  logged **55 access violations inside `libwow64fex`, at exactly two RVAs**:

        30x  RVA 0x10740  DFSC 0x7 (translation fault, L3)
        25x  RVA 0x0FB88  DFSC 0x6/0x7 (translation fault, L2/L3)

  Symbolicated **against the binary that actually ran** (`sha256
  2ea16e3c702120611e35bf9d1e979d3e9dfa2c9e62198f573ef808d2e5092edb`, ImageBase `0x180000000`,
  built 2026-10-03 — NOT the September binary, per the warning below), using the nearest
  preceding `T` symbol from `llvm-nm`:

        0x0FB88 +0x20   FEXCore::LookupCache::FindBlock(InternalThreadState*, unsigned long long)
        0x10740 +0x158  FEXCore::LookupCache::AddBlockMapping(InternalThreadState*, ...)

  Four processes loaded the plugin at four different bases (`0x410000`, `0x480000`, `0x4D0000`,
  `0x510000`) and every AV resolves to one of those two RVAs against *its own* base. So: the
  read side and the write side of the lookup structure still take translation faults on cold
  pages, at the same rate and the same two sites as when the guests were dying — **and the
  guests now pass.** That is precisely what the designed overcommit emulation predicts (see the
  mechanism section below): the AV is step one, `OvercommitTracker::HandleAccessViolation`
  commits 64K and returns `true`, the instruction retries. September's bug was never "a fault
  happened"; it was that the recovery did not complete.

  **10-boot farm, 2026-10-03: 0/10 failures, and 539 recovered faults.**
  `smoke --arch arm64 --ladder --repeat 10` (sequential, one boot slot — artifact
  `/tmp/vibeos-cli/20261003-200522-wtpis3_x-smoke-arm64`, 21m09s). Every boot: **14 guests
  pass**, `lua32` and `sqlite32` both `0x600d`. **140/140 guest verdicts green.** Per boot the
  same two sites still fault and still recover:

        LookupCache AVs/boot   51-56   (total 539: FindBlock 239, AddBlockMapping 300)
        other AVs/boot         ~200    (total 1998, also recovered)
        alignment fixups/boot  ~1192   (total 11920, x86-on-arm64, expected)

  The narrow spread (range 5 over 10 boots) says this is **not a rare race** — it is a
  deterministic function of how many cold pages the cache touches, firing ~54x per boot and
  recovering every time. 539 demand-commits, 539 recoveries, 0 deaths.

  **The commit-and-retry chain is verified end to end — from logs we already had, no new
  instrumentation.** The kernel's `[UEXC]` dump carries `P1` = `ExceptionInformation[1]`, the
  fault address. Attributing each AV to its process by load base, across all 10 boots:
  **538 LookupCache AVs, 0 repeat faults on the same page, 0 faults inside a 64K window an
  earlier fault would have committed.** Every AV is the first touch of a fresh region, and
  that process's next fault always lands outside the 64K `HandleAccessViolation` commits — so
  handler reached, commit succeeded, instruction retried, 538/538. Reads 238 / writes 300,
  matching `FindBlock` (reads) and `AddBlockMapping` (writes). The first fault in a process is
  at `0x7FFFBEFB7858`, **byte-identical to the September address above** — `MEM_TOP_DOWN`
  places the reservation identically every time, so the two measurements are directly
  comparable.

  **What that says about September.** A failed *commit* would show as a repeat fault at the
  same address — a retry loop, i.e. a hang. September's guests instead **died with
  `c0000005`**, which means the AV went *unhandled*: either `Query.Enclosed` was false (the
  address was not in a registered overcommit interval) or the plugin's handler was never
  reached. No September serial survives the disk failure to tell those apart, so the only way
  forward is to reproduce it: build the 2026-09-13 tree and boot it.

  **What 0/10 does and does not bound.** It is strong evidence against the JULY rate and weak
  evidence against a low one: at July's 3/6 (50%) a 10/10 green run is p=0.001; the 95%
  confidence upper bound from 0/10 is only ~26%. **And the farm was deliberately polite** —
  sequential, one slot, so as not to disturb other lanes. July's 3/6 came from a 6-VM soak and
  its mechanism is described as hitting "whichever guest is mid-actctx when starved", i.e. it
  is host-contention-sensitive. A sequential farm is the condition LEAST likely to reproduce
  it, so this result rules out a frequent contention-free failure and says little about the
  contended case. **The remaining experiment is a deliberately-contended soak**, run when it
  will not collide with other lanes — not more sequential boots, which buy more of the same.

  **What this does NOT establish.** One green run does not retire a nondeterministic bug — this
  one was always intermittent (`file32` faulted once and passed later), so a single pass is
  weak evidence on its own and the honest status is "not reproducing", not "fixed". Nor does it
  identify a fix: four arm64 exception-path changes landed between the September measurement
  and this one (NEON through `NtContinue` `501f350f3d0`, PSTATE.I on a Rust SEH catch
  `1a06337252d`, `brk #0xF000` dispatch `1406ebb8d77`, VA 0-64K unmap `a828512ac9b`) and any,
  none, or a combination could be responsible. **Owed: a `farm` soak for a rate**, which is the
  only thing that can distinguish "fixed" from "got lucky", plus a bisect if it stays green.
  Note also 200 further AVs outside any FEX image, 181 of them at a single PC
  `0x7FFFDFFA02B0` — unidentified, also recovered, probably another designed-AV mechanism
  (FEX's `CallRetStack` grows on fault the same way); not investigated.

  **The September evidence, kept because it is what the above is measured against.**
- **arm64 WoW64 guests faulted INSIDE FEX's code cache — the 2026-09-13 measurement, and it is the best candidate
  yet for the "unstable class" below** (2026-09-13). Found by `lua32.exe`, the second
  third-party stress guest (`tools/stress/lua/build.sh`), on its first arm64 ladder run.
  Two different guests in the SAME boot died with `c0000005`, and both faulting PCs resolve
  into the same FEXCore subsystem:

        lua32.exe   PC=0x0048FB88  base=0x480000  RVA 0xFB88
                    -> FEXCore::LookupCache::FindBlock
                       ESR=0x92000006 (data abort, translation fault), addr 0x7FFFBEFB7858
        file32.exe  PC=0x00420FD0  base=0x410000  RVA 0x10FD0
                    -> FEXCore::Context::ContextImpl::InvalidateThreadCachedCodeRange
                       ESR=0x92000004, then 0x56000000

  One looks a block up in the cache; the other invalidates a cached code range. That is one
  subsystem, approached from its two opposite sides, which is what a corrupted or raced code
  cache looks like -- and a racy code cache produces exactly the *variety* of nondeterministic
  outcomes recorded in the entry below (lock conflict / execute-at-NULL / BUGCHECK / hang)
  rather than one clean repro. Treat those two entries as possibly the same root.

  **Why the symbolication is trustworthy here** (it is the whole finding, so it was checked
  rather than assumed): the two processes loaded `libwow64fex.dll` at DIFFERENT bases --
  0x480000 and 0x410000, read off each process's own `CPU layer libwow64fex.dll loaded @` line,
  not guessed -- and two independent base subtractions both landing in FEXCore's cache code is
  not something a wrong base produces; a wrong base yields unrelated symbols. Resolved against
  `build-fex-arm64/Bin/libwow64fex.dll`, which is the exact binary `mkramdisk.sh` stages
  (PE ImageBase 0x180000000). **Do not symbolicate this against a rebuilt FEX**: a fresh
  `tools/fex/build-fex.sh` of the same vendored source produces a DIFFERENT binary
  (md5 differs), so its addresses do not transfer.

  `file32.exe` is a PARITY guest that passes normally, so this is not a stress-guest-only
  problem and not a lua32 defect -- lua32 merely reached it first and made it legible. It also
  means a red `file32` on arm64 should be read as a suspected code-cache fault before anything
  file-related.

  **DISCRIMINATED 2026-09-13: it is NOT translated-code volume. The hypothesis below is
  FALSIFIED, and the prediction was committed before the run.** A size-matched control was
  built — the same Lua 5.4 objects linked in, 505,344 bytes against the real guest's 508,928
  (0.7% apart), but with `main()` returning the PASS code immediately so that not one Lua opcode
  ever executes. Staged via `VIBEOS_LUA32_EXE` and verified by hash that the control, not the
  real guest, reached the media. Result: **the control faults identically**, at the same PC, in
  the same function, while all nine parity guests PASS in the same boot:

        control  PC=0x0048FB88  base=0x480000  RVA 0xFB88  -> FEXCore::LookupCache::FindBlock
        control  PC=0x00490740  base=0x480000  RVA 0x10740 -> FEXCore::LookupCache::AddBlockMapping

  So a guest that runs essentially no guest code fails the same way as one that runs six rungs of
  interpreter, GC and coroutine switching. Code volume, `setjmp`/`longjmp`, the block cache being
  *invalidated* — none of it is the trigger. The naive image/address-range reading is what
  survives.

  **The mechanism this points at, and it is on OUR side of the contract.**
  `FEXCore/Source/Interface/Core/LookupCache.cpp:27` sizes one large allocation as
  `VirtualMemSize / PAGE_SIZE * 8 + CODE_SIZE + MAX_L1_SIZE` and indexes it by GUEST ADDRESS:
  the header comment is `PageMemoryMap[VirtualMemoryRegion >> 12]`. Its own comment notes "at
  64GB of virtual memory this will allocate 128MB of virtual memory space" — i.e. it is a large
  SPARSE reservation, and `CTX->SyscallHandler->MarkOvercommitRange(PagePointer, TotalCacheSize)`
  says out loud that FEX expects Linux-style overcommit: reserve big, touch lazily, fault pages in
  on demand. Both faulting functions are the read side and the write side of exactly that
  structure, and the fault is ESR `0x92000006` — a translation fault, i.e. touching a page that
  is not backed.
  **INFERENCE, not yet observed:** if our MM does not demand-commit that sparse range the way
  FEX assumes, then a guest whose code spans more pages indexes further into the map and reaches
  an unbacked page, while a tiny guest never does. That fits every datum — the size correlation,
  the two fault sites, the nondeterminism, and `file32` (8K) faulting once and passing later.
  It is testable directly: dump the region's `MEM_COMMIT`/`MEM_RESERVE` state around
  `PagePointer` at the moment of the fault.

  **READ THE CODE 2026-10-03, and it reframes the question: the fault is step one of a
  DESIGNED mechanism, so the bug is that the recovery does not complete.** FEX does not assume
  the OS overcommits. It *emulates* overcommit on Windows, explicitly, in three parts:

  1. `LookupCache.cpp:40` calls `FEXCore::Allocator::VirtualAlloc(TotalCacheSize, false, false)`
     — the third argument is `Commit`, and it is **false**. `AllocatorHooks.h:49` turns that into
     `MEM_RESERVE | MEM_TOP_DOWN` with **no `MEM_COMMIT`**, `PAGE_READWRITE`.
  2. `LookupCache.cpp:49` registers the range: `MarkOvercommitRange(PagePointer, TotalCacheSize)`
     → `OvercommitTracker::MarkRange` (`Source/Windows/Common/OvercommitTracker.h`), whose class
     comment is literally *"Emulates memory overcommit of reserved regions with exceptions"*.
  3. The first touch of a reserved page raises `EXCEPTION_ACCESS_VIOLATION`.
     `BTCpuResetToConsistentStateImpl` (`WOW64/Module.cpp:893`, and :879 on the pre-thread path)
     calls `OvercommitTracker::HandleAccessViolation(FaultAddress)`, which commits and returns
     `true` so the faulting instruction is retried.

  So **an AV inside `LookupCache` is expected, by design, on every cold page.** `FindBlock` and
  `AddBlockMapping` are the read and write side of that structure and are exactly where the
  first touch of a new region happens — which is why both faulting PCs land there, and why a
  never-executed control faults identically: it is page-count, not code, that decides how far
  into the map you reach. What our evidence shows is not "FEX touched an unbacked page" (normal)
  but **"the page was still unbacked when the instruction retried"** — the handler did not run,
  or ran and failed, or ran and succeeded but we resumed wrong.

  **Three candidate break points, and the non-Wine path is the demanding one:**

        if (IsWine)  -> commit the WHOLE allocation from Info.AllocationBase
        else         -> VirtualAlloc(AlignedFaultAddress, min(Query.Size, 64KB),
                                     MEM_COMMIT, PAGE_READWRITE)

  We are not Wine, so we take the `else`: **repeated partial `MEM_COMMIT` at an arbitrary
  page-aligned offset inside an existing `MEM_RESERVE`, 64K at a time.** That is a specific MM
  capability, and it is the first thing to check — does our `NtAllocateVirtualMemory` support
  committing a sub-range of a reservation at a non-base address? The other two: does our arm64
  exception dispatch deliver a user-mode data abort on a reserved page to the plugin's handler
  at all, and do we resume correctly when it returns `true`? Note the `IsWine` split means
  upstream has *two* tested paths and we exercise the one Wine never does.

  **Candidate (b) is already WEAKENED by reading our side (2026-10-03).** `NtAllocateVirtualMemory`
  is Rust (`sdk/lib/rust/ntoskrnl-rust/src/ARM3/virtual.rs`) and its "MEM_COMMIT on top of an
  existing reservation" path (from :2552) does implement the private demand-zero case properly:
  it page-aligns the caller's range, requires only that it *fit inside* the found VAD rather
  than start at its base, charges commit, then walks `MiAddressToPte(Starting)..Last` calling
  `MiMakePdeExistAndMakeValid` on the first PDE and at every PDE boundary, writing a demand-zero
  invalid PTE per page. A 64K commit at an arbitrary page-aligned offset is exactly what that
  loop handles. So the MM capability FEX needs appears present; that pushes suspicion onto (a)
  delivery and (c) resume — the same arm64 exception machinery that has taken four fixes since
  these faults were measured (NEON through `NtContinue` `501f350f3d0`, PSTATE.I on a Rust SEH
  catch `1a06337252d`, `brk #0xF000` dispatch `1406ebb8d77`, and the VA 0-64K unmap
  `a828512ac9b`). Reading further is lower value than one boot: **re-measure before theorising.**

  This supersedes "dump `MEM_COMMIT`/`MEM_RESERVE` at fault time" as the next experiment — that
  would confirm the page is uncommitted, which the design already predicts. **Instrument
  `HandleAccessViolation` instead**: whether it is reached, what `Query.Enclosed` says, and what
  the `VirtualAlloc` returns. A probe outside the vendored tree can do it (see
  `docs/engineering/wow64-x64-guest-design.md`), or the kernel side can log reserved-page AVs in
  a WoW64 process.

  **The `TPIDRRO_EL0` lead is FALSIFIED as an explanation of this fault — but it uncovered a
  real, separate bug (checked 2026-10-03).** The lead was: `WOW64/Module.cpp:527` computes
  `IsWine = !!GetProcAddress(NtDll, "wine_get_version")`, `CPUFeatures.cpp:84` sets
  `HostFeatures.SupportsCPUIndexInTPIDRRO = !IsWine`, so FEX takes the real-Windows path and
  assumes our kernel publishes a CPU index in `TPIDRRO_EL0`; I reasoned that a garbage index
  into a per-CPU L1 structure "lands exactly in `LookupCache`". **It does not.** `LookupCache`
  has no CPU-index dependency whatsoever — `grep -niE 'processorid|cpuindex|tpidr|percpu|CPUID'`
  over both `LookupCache.cpp` and `LookupCache.h` returns NOTHING. The feature bit has exactly
  three consumers, and none is the block cache:

        FEXCore/Source/Interface/Core/JIT/MiscOps.cpp:233  DEF_OP(ProcessorID) -> mrs TPIDRRO_EL0
        FEXCore/Source/Interface/Core/CPUID.cpp:1354       GetCPUID = GetCPUID_TPIDRRO
        FEXCore/Source/Interface/Core/CPUID.cpp:1029       SUPPORTS_RDTSCP = SupportsCPUIndexInTPIDRRO

  So it cannot explain a translation fault in the code cache, and the entry no longer claims it
  can. I wrote "a garbage index ... lands exactly in `LookupCache`" without reading either file;
  the disconfirming grep took one command. (AGENTS.md, "a confident prediction about directly
  observable behaviour, made by someone who did not observe it".)

  **What IS true, and is its own bug: our arm64 kernel never writes `TPIDRRO_EL0`.** An
  exhaustive search of our source (excluding `vendor/`, bindgen islands and offset checks) finds
  the name in exactly one place — the `ULONG64 Tpidrro_El0` field of `KSPECIAL_REGISTERS` in
  `sdk/include/ndk/arm64/ketypes.h:266`. A declaration, never an `msr`. For contrast we DO write
  `TPIDR_EL1` (the PCR pointer: `ntoskrnl/ke/arm64/kiinit.c:198`, read by `ctxswitch.S`,
  `KeGetPcr`, `ARM3/helpers.rs`). Consequences, both guest-visible and neither yet observed in a
  boot: FEX **advertises RDTSCP to the guest** in CPUID on the strength of that bit, and lowers
  the guest's processor-ID op to a bare `mrs TPIDRRO_EL0` — so a 32-bit guest calling RDTSCP or
  reading its CPU index gets whatever the firmware left in a register we never initialise or
  context-switch, uniform across threads and architecturally UNKNOWN at reset. Note FEX's own
  comment at `MiscOps.cpp:239`: on Windows without this feature it is `ERROR_AND_DIE_FMT`, i.e.
  upstream treats "Windows host that does not publish the CPU index" as a programming error.
  Worth a guest rung of its own; it is not what kills lua32.

  **NOT corroborated after all — the July analysis names two mechanisms that do not operate in
  our build (checked 2026-10-03). See `m14-startup-flake/README.md` for the full working.**
  Short version: `GuardSignalDeferringSection` is `#else`-branched to a bare lock with no
  deferred-signal refcount on `_WIN32` (`SignalScopeGuards.h:259`), so `CompileBlock` defers
  nothing and a fault inside it reaches the VEH normally; and `MmWorkingSetManager`
  (`ARM3/wslist.rs:504`) has no live caller — `ke/balmgr.rs` has its calls commented out under
  "NO WS Management Yet!" — so nothing trims a working set and no page can be "evicted between
  the prefault and `RtlCreateActivationContext`". The empirical numbers may still be real; the
  explanation is refuted, and **this entry previously cited it as independent corroboration on
  the strength of its prose alone.** Kept below as the historical record.

  **Recovered July work, which reached A mechanism FIRST and appeared to explain the
  size correlation.** `docs/engineering/active-lanes/m14-startup-flake/` holds three patches
  recovered from a stale subagent worktree (`fex-arm-m4`, last touched 2026-07-17) before it was
  removed. Their analysis, arrived at independently and two months earlier: FEX's block compiler
  reads guest code at a call target **inside a signal-deferring section** (`CompileBlock` →
  `GuardSignalDeferringSection`); if that target page is **not yet resident**, the compile yields
  an empty block whose entrypoint is 0 and `ExitFunctionLink` branches straight to it. Measured
  then: **~3 of 6 guests died under a 6-VM soak**, victims varying (gui32/file32/hello32/doom)
  "because it hits whichever guest is mid-actctx when starved" — every WoW64 process's
  `LdrInitializeThunk` runs `RtlCreateActivationContext`, which calls `__alloca` /
  `get_manifest_in_module` on ntdll32 pages *other* than the caller's, so the demand-fault loses
  the race under host contention.

  **That is what makes the control experiment's result make sense.** The never-executed 505K
  control failing identically says the trigger is PAGES MAPPED AND RESIDENT, not code executed —
  a bigger image spans more pages, so more of them can be non-resident when `CompileBlock` reads
  them, and the control has the same page count as the real guest. It also states the
  Linux-vs-Windows assumption from the other direction: *"Upstream FEX assumes CompileBlock never
  fails for a mapped RIP (true on Linux, where the frontend read faults the page in); the
  Windows/WOW64 compile path can observe the transient."* Note the July fault signature is host
  `PC=0` via a null block, while 2026-09 sees faults *inside* `LookupCache` — related family,
  possibly the same root at different stages; **do not assume they are identical without
  evidence.** All of it predates the disk failure and none has been re-verified on this box.

  **Both leads say the same thing about provenance**: the fault executes inside vendored FEXCore,
  but the suspicious inputs are ours — our memory manager's handling of a large sparse
  reservation, and a CPU register our kernel may not set. "Unmodified locates the faulting code,
  not the cause."

  **Superseded hypothesis, kept because the prediction was on the record before the test.**

  **Size correlation, and it reframes the hypothesis.** lua32 was added expecting its
  `setjmp`/`longjmp` rungs to stress the block cache -- but it faults BEFORE printing
  `[lua32] start`, so it never reached `main` and no rung ran. What the two failing guests
  actually have in common is SIZE: `lua32` 509K and `sqlite32` 1.1M, against <=19K for every
  parity guest that passes (hello32 3K ... marshal32 19K). That is a 25-55x gap with nothing in
  between, which makes code-cache capacity/eviction on a large image a better candidate than any
  control-flow pattern. Cheap disconfirming test for whoever picks this up: build a guest that
  is LARGE but control-flow trivial (pad hello32 to ~1M of never-executed code, or link Lua and
  call nothing). If it faults, this is about image size and cache pressure; if it passes, size is
  a red herring and the trigger is what the big guests DO. Note the one exception that keeps this
  honest: `file32` is 8K and faulted too -- but at a different site
  (`InvalidateThreadCachedCodeRange`), earlier in the same boot, and it passes in other boots, so
  it may be the first corruption rather than a counterexample to the size pattern.

  **Next step**: the fault is INSIDE vendored FEXCore -- but that locates the faulting code, not
  the cause, and the two must not be conflated. "We did not patch the file, so the bug is
  upstream's" is an unwarranted inference, and this tree has just produced the counterexample:
  every blocker on running x64 guests turned out to be OURS, in a tree where FEX is equally
  unmodified (`docs/engineering/wow64-x64-guest-design.md`). So "what do we HAND FEXCore" is as
  live a hypothesis as "FEXCore has a bug" -- the guest binaries we build, the memory layout we
  give them, how our loader stages them, our threading. Keep both doors open. Either way the
  useful work is to characterise the trigger from our side -- lua32's rungs are ordered by control-flow violence (`pcall`/`error` longjmp, then
  deep recursion after stack reallocation, then coroutine switching), so bisecting which rung
  first faults localises it to a specific invalidation pattern. lua32 currently faults before
  printing `[lua32] start` at all, which points at process/thread startup rather than at any
  rung, so start there.
- **Stock 32-bit GUI apps cascade into an execute-at-NULL fault under WoW64 — ROOT-CAUSED
  AND FIXED 2026-09-20.** It was the GDI TEB batch, never flushed for a guest, overrunning
  `GdiTebBatch.Buffer` into `CLIENTINFO.pDeskInfo`. **This is field manual §9.41 a second
  time** — same bug, and two of that entry's four recorded symptoms are literally
  "CLIENTINFO corruption" and "a user32 `ValidateHandle` AV" — reached through the wrong
  **TEB** instead of the wrong **offset**, which is why `scan_magic_offsets`, the detector
  added for §9.41, cannot see it.

  Every link measured rather than argued:

  1. A guest's gdi32 bumps `TEB32->GdiBatchCount` (`win32ss/gdi/gdi32/include/gdi32p.h:517`).
  2. Every arch's trap path tested **TEB64**'s, so the flush never fired for a guest.
     Measured with per-case latches across a full boot: only ever `wow64=0`.
  3. So nothing reset the batch. Measured: count ran past `GDI_BatchLimit` (20) to 0x2d and
     `Offset` climbed monotonically to 0x628.
  4. Over the limit, gdi32 calls `NtGdiFlush()` on EVERY append and then writes at
     `Buffer + Offset` **without re-checking** (`gdi32p.h:498-515`), trusting the kernel to
     have zeroed `Offset` — true for a native process, never for a guest.
  5. `Buffer` spans TEB32+0x1DC..0x6B4 (`GDIBATCHBUFSIZE` 0x4D8); `Win32ClientInfo` is
     0x6CC and `pDeskInfo` 0x6E4, i.e. **0x508 from the buffer base**. Measured: `Offset`
     passed 0x4D8 and hit exactly 0x508.
  6. `user32!ValidateHandleNoErr` reads it by absolute displacement
     (`mov %fs:0x18,%eax; mov 0x6e4(%eax),%edx`), null-checks it, PASSES (a batch record
     byte is not NULL), dereferences, AVs.

  **Fix:** read the TEB the guest actually writes — `wow64_teb32()` in
  `ntoskrnl-rust/src/ke/amd64/traphandler.rs`, and `KiWow64GdiBatchCount()` in
  `ntoskrnl/ke/arm64/trap.c` shared with `ke/arm64/usercall.c` so the syscall and
  user-callback return paths cannot disagree — plus `Wow64ResetGuestGdiBatch()` from
  `NtGdiFlushUserBatch`.

  **Verified:** notepad faulted 58 times in every one of six boots; with the fix it is
  **0** and reports `still running = PASS`. Whole-boot guest faults 177+ -> 2, both
  survivors being `fault32`/`thread32`'s own deliberate test faults. Zero faults remain
  anywhere in user32's range.

  **The owed half is PAID (2026-09-26):** the guest batch is now EXECUTED, not reset.
  `flush_guest_batch()` in `win32k-rust/src/gdibatch.rs` widens each i386 record into a
  kernel scratch buffer (sign-extending the four HANDLE fields, as the generated thunks do)
  and runs it through the native executor. "Costs no drawing that was not already dropped"
  turned out to be the wrong cost to count: gdi32's `DeleteObject` on a region or brush with
  a user attribute is itself batched (`GdiBCDelRgn`/`GdiBCDelObj`), so every such delete was
  dropped and its handle leaked. See the osk entry under Known bugs.

  **Why `--ladder` could not see any of this for a week**, which is the reusable part:
  `ladder.watch()` stops draining once every GRADED guest reports, and the stock applets
  run after the parity set and are not graded. So the flag whose job is watching the ladder
  ended at 86.8s with the applet phase unobserved. Fixed with
  `VIBEOS_LADDER_DRAIN_FLOOR=<seconds>` (`tests/qemu/cli/ladder.py`), which only ever
  extends the drain; set it above `LADDER_TIMEOUT_SECONDS` (420) or it does nothing.
- **A guest fault is AMPLIFIED into process death by a NULL SEH handler — FIXED
  2026-09-20** (`617e235048a`). charmap went 55 guest faults -> 1; whole-boot guest faults
  115 -> 5 (two of which are fault32/thread32's deliberate ones).
  `RtlDispatchException` validated the registration RECORD's stack bounds and alignment but
  never the handler — there was an explicit `RtlIsValidHandler`/SafeSEH TODO at that exact
  line — so a null handler was CALLED, faulted at address 0, re-entered the dispatcher,
  which re-walked the same chain and called it again one frame deeper.
  `rtl-except/src/i386/except.rs` now rejects a handler in the low 64K or inside
  `[StackLow, StackHigh]` (a handler pointing into the thread's own stack is never code —
  that was the cascade's first frame, executing at `001ff49b`). Full SafeSEH still needs
  the image's handler table and remains the TODO.

  **The exit code is what shows it is a fix rather than a suppression:** charmap went from
  `EXITED = 0x80` — csrss terminating after the cascade reached second chance, which
  laundered the real cause — to `EXITED = 0xc0000005`, the actual AV propagating cleanly.
  Measured chains, healthy vs broken, are in the commit. Lands in the i386 ntdll, so it
  protects native i386 too.
  *(Superseded text below.)*
  (2026-09-20). Separate from the entry above and now the more important of the two: it
  turns ANY single guest fault into ~55 and a dead process.
  `ntdll32!RtlpExecuteHandler2`'s `mov 0x18(%ebp),%ecx; call *%ecx` runs with `ecx == 0`,
  once per nesting level at descending `esp`, with `edx` pinned at
  `ntdll32!RtlpExceptionProtector` (ntdll32+0x32d0) throughout — which is how the frames
  are identified. Fixing the CLIENTINFO corruption removed one TRIGGER and left the
  amplifier: `charmap.exe` still shows the same 55-fault cascade from a different first
  fault. Start from the guest-SEH frame the WoW64 layer builds
  (`Wow64pBuildGuestExceptionFrame`) and the handler chain handed to the guest dispatcher.
  The `EXITED = 0x80` verdict on a stock applet is this: csrss terminating the process
  after an exception reached second chance.
- **The initial WoW64 guest stack was a hardcoded 64K instead of the image's
  SizeOfStackReserve — FIXED 2026-09-20.** `dll/win32/wow64/wow64.c` allocated
  `Wow64pAllocBelow2G(0x10000, ...)` for the guest run stack while every stock applet
  declares `SizeOfStackReserve = 0x100000`. Any guest with frames deeper than 64K walked
  off the bottom of its own stack, and the compiler's stack-probe helper found it first:
  charmap died at `__alloca+0x12` — `test %ecx,(%ecx)`, the page probe — reading `001efd84`
  with the stack mapped `001f0000..00200000`, one page BELOW the allocation.

  **It also explains the "corrupt SEH chain" filed separately: same bug, other end.**
  `Wow64pThreadInit` publishes those bounds as TEB32 `NtTib.StackBase/StackLimit`, and i386
  `RtlDispatchException` validates `fs:[0]` registration records against them — so once
  `esp` left the region the chain was out of bounds and read as zeros. The all-zero record
  0x44 below `esp` was a symptom, not a second defect.

  Now reads `SizeOfStackReserve` from the guest's own `IMAGE_NT_HEADERS32` (floor 64K, cap
  16MB, rounded to 64K). Verified: `stack=001f0000..002f0000` (1MB) and **charmap goes
  55 faults -> 1 -> 0 and PASSES**. Whole boot: 13 PASS / 1 EXITED, 4 guest faults (two
  deliberate), 0 bugchecks.

  **Known simplification:** `Wow64pAllocBelow2G` is `MEM_RESERVE|MEM_COMMIT`, so this
  commits the whole reserve where Windows reserves it and commits one page plus a
  `PAGE_GUARD` that grows on demand. ~1MB per guest, no guard-page growth path needed, and
  it cannot fault where the real thing would have grown. On-demand growth is the
  refinement, not the fix.
- **`charmap.exe` faults in its OWN code under WoW64 — FIXED 2026-09-20** by the guest
  stack sizing above; it was never charmap's bug. Original text kept because the
  misattribution is instructive: the fault WAS in charmap's own image, which made it look
  app-specific, but the faulting function was the compiler-inserted `__alloca` probe and
  the real defect was the stack it was probing. (2026-09-20). Previously
  masked by the CLIENTINFO cascade, visible now that it is fixed. First fault is
  `eip=0040335a` — charmap's own image at base 0x400000, NOT user32 — reading `001efd84`
  while `esp=001fea38`, i.e. ~0xCB4 BELOW the stack pointer: a stack-guard shape rather
  than a bad pointer. **Now the LAST failing applet** (8 PASS / 1 EXITED) and, since the
  amplifier fix, it reports its real cause: `EXITED = 0xc0000005` instead of `0x80`, and
  takes 1 fault instead of 55. Its SEH chain is genuinely corrupt at that point —
  `fs:[0]` points 0x44 bytes below its own `esp` at an all-zero record — so "why is
  charmap's registration chain abandoned" is the question, and the stack-guard read
  suggests looking at stack depth first.
- **`NtGdiFlushUserBatch` reads and writes the 64-bit TEB for a 32-bit guest — FIXED
  2026-09-20**, as part of the GDI-batch root cause above; it was not latent after all, it
  was the bug. Kept because the reasoning below is how it was found, including the wrong
  turn.
  (2026-09-20). `win32k-rust/src/gdibatch.rs:625` does
  `let pTeb = NtCurrentTeb() as *mut ntkrnl_sys::ddk::_TEB` — the **64-bit** TEB — then reads
  `GdiBatchCount`, `GdiTebBatch.HDC` and `GdiTebBatch.Buffer` from it and walks the batch
  records. A WoW64 guest's gdi32 batches into **TEB32** (`GdiTebBatch` at 0x1D4, 32-bit
  layout), which is a different structure at a different address, so for a guest this reads
  one TEB and the writer used the other.

  **It is REACHABLE, and it is the leading suspect for the `pDeskInfo` corruption above.**
  Being commented out of `win32ss/win32u/win32u.spec:158` only removes the user-mode syscall
  export; `win32k-rust/src/main.rs:890` registers the same function as the `BatchFlushRoutine`
  callout, and every arch's trap path calls it through `KeGdiFlushUserBatch` — amd64 at
  `ntoskrnl-rust/src/ke/amd64/traphandler.rs:210`, i386 at `ke/i386/traphdlr.c:1854`, arm64 at
  `ke/arm64/trap.c:200`. None of that logs.

  The two halves that make this a WoW64 bug are both checked in the tree: the guest's gdi32
  does `pTeb->GdiBatchCount++` on ITS TEB (`win32ss/gdi/gdi32/include/gdi32p.h:517`), i.e.
  TEB32, and the kernel tests `TEB64->GdiBatchCount` before flushing. So **a 32-bit guest's
  GDI batch can never be flushed**, and "the GDI TEB batch was never flushed" is the exact
  title of field manual **§9.41**, whose four recorded symptoms include *CLIENTINFO
  corruption* and *a user32 `ValidateHandle` AV* — which is the entry above, precisely. The
  adjacency that made §9.41 corrupt CLIENTINFO exists on TEB32 too: `GdiTebBatch.Buffer` runs
  0x1D4..0x6B4 and `Win32ClientInfo` starts at 0x6CC.

  **Not proven, and the missing step is named:** each append gdi32 makes is bounded by
  `Offset + cjSize <= GDIBATCHBUFSIZE`, so an unflushed batch should stop batching rather
  than overflow. Either some path skips that check, or the corruption arrives another way.
  §9.41 was a wrong OFFSET (0x74 vs 0x1740) and is gated by `scan_magic_offsets`; this would
  be the same class through a wrong TEB, which that scanner cannot see.
- **No scanner catches a C `ASSERT` that VANISHES in translation — CLOSED (2026-09-06) by
  `tools/scan_dropped_asserts.py`.** 89 findings baselined; gated at 0 NEW. It pairs each C
  `FORCEINLINE` under `ntoskrnl/include/internal/**` + `ntoskrnl/mm/ARM3/*.h` against its
  same-named Rust twin and reports FEWER asserts on the Rust side. Covered by 11 unit tests
  (`tools/test_scan_dropped_asserts.py`) and a bad/good control in `test_scanner_controls.py`.
  Registered in the **deferred** source partition, not `source-early` as scoped below: the
  registry's contract is that unaudited new scanners stay deferred, and five of the six early
  scanners currently have a live rglob-vs-cargo-delete defect. It prunes `target` during the
  walk and tolerates `OSError`, so promotion is a deliberate audit somebody should do, not a
  drive-by. The residual 89 are real owed work, mostly the MM working-set lock family
  (`MiLockWorkingSet` and kin, 4-7 asserts each, all shipping zero) and the PTE writers.
  Original finding, kept because the reasoning is what made the scanner correct:
  `MI_MAKE_HARDWARE_PTE_USER` was translated without the
  four ASSERTs the C original opens with (`ASSERT(ProtectionMask & MM_PROTECT_ACCESS)` and
  friends, commented *"check that we are not setting valid a page that should not be"*). On
  arm64 those asserts were the only thing between a zeroed protection mask and a `Valid = 1`
  descriptor the MMU rejects, so their absence turned a loud precondition failure into a pager
  reporting success forever with interrupts masked — an unobservable freeze. (Restoring them
  did NOT fix #39: with the guard in place and silent, the wedge still reproduces at the same
  site. The dropped assert is a real defect that hid a real bad PTE; it was not the wedge's
  cause.)
  `scan_assert_to_ub` does **not** cover it: that gate catches an assert lowered to
  `unreachable_unchecked()` (present and wrong), not one deleted outright.
  **Do not file this as "clone `scan_dropped_prints`".** That scanner's oracle is rustconv's
  trailing C comments in the same `.rs`, and the two implementations that carried this bug
  (`ntoskrnl-rust/src/ARM3/helpers.rs`, `ntkrnl-sys/src/inline/mm.rs`) are HAND-WRITTEN bridge
  modules with no trailing C — a same-file diff has nothing to compare and reports clean on the
  exact function that cost the boot. The oracle has to be cross-file: the C `FORCEINLINE` in
  `ntoskrnl/mm/ARM3/miarm.h` (and `ke.h`) paired by name against its Rust twin.
  Shape precedent already exists — `scan_extern_decl_drift.py`, `scan_extern_arity.py` and
  `verify_signatures` all pair C declarations against Rust. Unlike `verify_signatures` this one
  reads **no generated headers** (source `.h` + source `.rs` only), so it is not build-dependent
  and is a `source-early` candidate (see the promotion caveat above).
  Two scoping rules: the finding must be *"fewer asserts than the C"*, not *"no asserts"* (a
  partial drop is the same class; #39 dropped 4 of 4, the easy end — and the shipped scanner
  does find real partial drops, e.g. `MiDereferencePfnAndDropLockCount` at 7 of 8); and it need not generalise
  beyond the `miarm.h`/`ke.h` FORCEINLINE surface, where hardware-precondition asserts live and
  the bridge modules deliberately mirror C names. Closest model: `scan_invented_constants`.
- **`test_build_invalidation.py` bounced conductor batches — FIXED (2026-09-06), root cause was the HOST CLOCK.**
  (2026-09-06). Two different tests in the file have failed the same way:
  `test_generated_rust_tracks_directory_input_add_edit_remove[files-depfile]` (line 522) with
  `ninja explain: restat of output leaf older than most recent input .../generated.rs`, and
  `test_lockfile_only_git_pin_change_requires_explicit_edge[False]` (line 472). Both are the
  *no-op rebuild* assertion — `assert fixture.invocations() == before` — failing with
  `Left contains one more item: 'leaf'`, i.e. a spurious rebuild.
  **It is load-dependent, not random**: the file passed 3/3 run in isolation, and failed
  roughly 1 run in 3 inside `check-tooling`, which runs 27 checks on a machine already carrying
  the build fleet. That is precisely when the conductor runs it, so it preferentially fires
  where it costs the most — it already cost one two-lane batch a TOOLING_FAIL, which the
  conductor then split to find a culprit that did not exist, and it blocked this lane's `land`
  preflight three times running.
  **Neither the fixture nor cargo was at fault. `CLOCK_REALTIME` on this host steps BACKWARDS
  ~2.4s every 32s**, so an output is stamped older than the input it was just built from. See
  the consolidated entry below and the field manual, "The HOST CLOCK steps backwards, so an
  output is older than its own input".
- **RVA arithmetic on a PE mapped as DATA crashed the WoW64 layer — FIXED** (2026-09-05).
  `Wow64pPatchTransitionSlot` runs on every successful `NtMapViewOfSection` and guarded only on
  DOS magic + PE signature + `Size >= 0x1000`, none of which separates an IMAGE mapping
  (sections at RVAs) from a raw DATA mapping of the same file (sections at FILE offsets). ws2_32
  maps msafd.dll as data before loading it properly, so the export walk read RVAs into raw file
  bytes and **wow64.dll took the access violation on the guest's behalf** — which is why the
  faulting address was inside no guest module. The discriminator is the ViewSize: an image view
  equals SizeOfImage, a data view is the file page-rounded (msafd: file 0x55400 -> 0x56000
  observed, vs SizeOfImage 0x49000). `Wow64pFindExport32` was also written for one trusted
  input (our own ntdll32) and now sees every module a guest maps, so all of its RVAs are
  range-checked and the name compare is bounded. Symptom to recognise again: `rip` inside
  wow64.dll after a map, with a guest that never reached its DllMain.
- **32-bit `socket()` returned WSAEINVAL because the WSH helper was unstaged — FIXED,
  BOOT-VERIFIED** (2026-09-05, ladder run `20260905-233102-smoke-amd64`: `socket()` succeeds,
  `select()` is reached and issues four AFD IOCTLs where there were previously zero). With the
  RVA-on-a-data-mapping crash above fixed, msafd.dll loaded for real and `socket()` STILL
  failed with `0x2726`. The cause was the SAME
  dynamic-edge blind spot one hop deeper: msafd reads `HelperDllName` from the registry and
  `LoadLibraryW`s the WSH_* helper (msafd-rust `misc/helpers.rs`), which nettcpip.inf declares
  as `%SystemRoot%\System32\wshtcpip.dll`. That DLL was BUILT and never staged into SysWOW64,
  `LoadLibraryW` returned NULL, and helpers.rs returns WSAEINVAL straight out of WSPSocket.
  Visible in the log as two `NtQueryAttributesFile => c0000034` immediately after msafd's
  DllMain. **The one-hop fix is what disguised it**: staging the provider made every symptom of
  the previous bug vanish while the module it loads at runtime was still missing, because the
  error surfaces a full frame from the absent DLL. `wow64-closure.py` now keys the derivation
  by READER (ws2_32 reads LibraryPath/PackedCatalogItem, msafd reads HelperDllName) and follows
  dynamic edges transitively. Lesson: a runtime-load edge is never known to be the last one.
- **AFD IOCTLs were REFUSED because async I/O was unsupported under WoW64 — FIXED,
  BOOT-VERIFIED** (2026-09-06, ladder `20260906-132106-smoke-amd64`: **9/9 guests PASS**,
  marshal32 `0xbb04` -> `0x600d`, AFD refusals 4 -> 0, IOCTL statuses `4x c0000002` ->
  `3x SUCCESS + 1x 00000102`). This was the E25 blocker: msafd always passes an Event because
  AFD is inherently async, and `Wow64pRefuseAsync` refused on sight, so the E25 marshallers had
  never once run. The refusal was CORRECT when written — the only IOSB wow64.dll could give the
  kernel was a host one on its own frame, and pending on that is the dead-frame-IOSB class
  (field manual §9.36). Fixed the way that comment already said was owed: the kernel writes the
  GUEST's 8-byte block, which outlives the thunk by construction. The machinery existed already
  (M15b, built for `NtReadFile`/`NtWriteFile`); the IOCTL family was simply never wired into it.
  Three obligations in `IopDeviceFsIoControl`, each **silent** rather than loud if skipped:
  probe the guest block at 8 bytes not 16, mark the IRP, and narrow the write on the fast-I/O
  path — which completes inline, never builds an IRP, and so can never see the flag. Marshalled
  IOCTLs still complete synchronously and the reason is the PAYLOAD, not the IOSB: the widened
  input, WSABUF array and AFD_POLL_INFO shadow are host-heap blocks the thunk frees on the way
  out, and METHOD_BUFFERED copies SystemBuffer back into that shadow AT COMPLETION. The
  unmarshalled path has no shadow and is genuinely async now. Blocking has one trap worth
  remembering: msafd's `SockEvent` is a SYNCHRONIZATION event, so the thunk's own wait consumes
  the very signal `MsafdWaitForAlert` is about to wait for — missing the re-signal is a guest
  hang with no error printed anywhere. `IOCTL_AFD_SEND_DATAGRAM` was the last refusal in this
  family and is now marshalled too (see the entry below). Still OPEN: a guest `ApcRoutine`.
- **A guest `ApcRoutine` is still refused, but NOT for the reason previously recorded — FIXED
  2026-10-07**: 32-bit user APCs (QueueUserAPC, ReadFileEx completion routines, waitable-timer
  routines) run on both hosts, graded by the new `apc32.exe` (Apc64.c at 32 bits); IOCTL
  completion routines are wired the same way but no guest grades them yet. The routine is queued as wow64's `Wow64ApcRoutine` with the guest's routine and
  context packed into the 64-bit context, which runs the guest's own `KiUserApcDispatcher` in a
  nested simulate (wow64_callback.c). It found an amd64 KERNEL bug on the way: the 64-bit
  syscall trap frame never recorded CS, so a WoW64 thread's APC context resumed in compat mode
  (field manual, "A WoW64 thread NtContinues a native context into 32-bit compat mode").
  `NtQueryDirectoryFile`/`NtLockFile` still refuse async (they complete on a host IOSB).
  Original entry (2026-09-06): This entry said "no 64->32 user-APC dispatch"; that was written from the
  refusal's own comment and is wrong. The guest-entry half EXISTS and is load-bearing:
  `Wow64pBuildLoaderApcFrame` (`wow64.c`) builds a `KiUserApcDispatcher`-ABI frame and
  `Wow64pKiUserApcDispatcher32` is resolved out of ntdll32 at startup, and that pair runs on
  EVERY guest thread start (`Wow64pGuestThreadStart`), not on some experimental path. What is
  actually missing is two smaller things. First, INTERCEPTION: the kernel's `KiInitializeUserApc`
  builds a 64-bit `UAPC_FRAME` and points the trap frame at the 64-bit `KiUserApcDispatcher`, so
  a guest's 32-bit `ApcRoutine` handed through would eventually be `call`ed as native x64 — x86
  bytes executed as x86-64. wow64.dll needs to substitute its own host-side thunk as the
  `NormalRoutine`, carrying the guest routine and context as arguments. Second, the frame builder
  hardcodes `Wow64pLdrInitThunk32` at `[E+0]`; it needs the routine as a parameter. Neither is
  architecture. Nothing on the ladder needs it today (msafd uses Events, not APCs), so it stays
  a loud refusal by choice rather than by blockage — but whoever picks it up should not go
  looking for machinery that is already there.
- **FIXED (2026-09-06): `IOCTL_AFD_SEND_DATAGRAM` was the last refused AFD payload, so 32-bit
  guests could not send UDP at all.** `AFD_SEND_INFO_UDP` is 56 -> 104 and the audit calls it
  SEMANTIC because it embeds `TDI_REQUEST_SEND_DATAGRAM` and `TDI_CONNECTION_INFORMATION`.
  Reading both consumers shrank the job a long way: `AfdPacketSocketWriteData` reads only
  `BufferArray`, `BufferCount` and `TdiConnection.RemoteAddress`, and msafd's `WSPSendTo` fills
  only those plus `AfdFlags` and `RemoteAddressLength`. **`TdiRequest` is written by NEITHER
  side**, so it is carried as opaque zero padding — synthesizing a host-shaped `TDI_REQUEST`
  would invent content nobody supplies and the driver would read it back as though the guest
  had meant it. `RemoteAddress` points at a `TRANSPORT_ADDRESS` (LONG + `TA_ADDRESS`{USHORT,
  USHORT, UCHAR[]}) which is pointer-free and width-identical, so widening the pointer is the
  whole job, exactly as `RECV_DATAGRAM` already does for its `Address`. Three independent
  witnesses agreed on 56/104: the bindgen types, a host layout program, and the audit baseline.
  A NULL `RemoteAddress` is now refused because `AfdPacketSocketWriteData` dereferences it
  unconditionally — a native i386 guest can still walk the kernel through that null deref, which
  is a separate pre-existing hazard. Oracle: marshal32's new sendto rung, whose teeth are not
  that `sendto` succeeded but that the socket comes back IMPLICITLY BOUND — AFD only reaches
  `WarmSocketForBind` by dereferencing `RemoteAddress` for `Address[0].AddressType`, so AF_INET
  plus a real port proves the driver read the family through the pointer we widened.
- **FIXED (2026-09-05): freeldr printed NOTHING — all ~2200 `ERR`/`FIXME` sites were silenced
  by a dropped disjunct, and `/DEBUG=` was dead code.** A boot log contained zero `DbgPrint2`
  output; the `[freeldr]`/`[FLDR]` stamps that *do* appear ride a separate hand-added path, which
  is why the gap was never obvious. Three independent defects in `freeldr-rust/src/debug.rs`,
  all in one function: (1) the port kept only the first half of the C's gate
  `if (!(DbgChannels[Mask] & Level) && !(Level & DBG_DEFAULT_LEVELS)) return;` — the second term
  is channel-independent and is what makes ERR and FIXME always-on, so requiring an open channel
  silenced every one of them; (2) the `err:`/`fixme:`/`warn:`/`trace:` level tag was dropped, so
  nothing was distinguishable from anything else; (3) `DbgPrint2`/`DbgPrint` were non-variadic
  (stable Rust cannot *define* a C-variadic) and printed their format string literally, so `%s`
  and `%lu` came out as those two characters. Separately `DbgParseDebugChannels` was a no-op stub
  and is the ONLY caller of `DbgAddDebugChannel`, so no boot option could ever set a channel bit
  — WARN/TRACE were unreachable rather than merely off — and `DebugDumpBuffer` was a stub too.
  All four fixed. The formatter takes varargs on stable by declaring the argument slots as fixed
  parameters and handing the resulting array to `_vsnprintf` as a `va_list`, which works because
  `va_list` is `*mut c_char` on all three targets; **no call site changed** (3038 of them) since
  the callee's arity is invisible to a cdecl/win64 caller. Field manual: "Which of the four is
  silent is a property of the HEADER" (whose freeldr row this corrects) and "A printf-style
  callee can take varargs on stable Rust".
- **FIXED (2026-09-06): system cursors load, and the residual NULLs are correct behaviour
  wearing an alarming message.** `SYSTEMCUR(ARROW) == NULL, should not happen!!` was firing **78x** per boot (6 system  classes x 13 GUI processes) and kept firing to within 300 lines of `shell ready` —
  `gasyscur[ROCR_ARROW].handle` was NULL for the *entire* boot, so every server-side class
  registered with `hCursor = NULL`. Chain: `co_IntInitializeDesktopGraphics` normally loads
  cursors/icons via `KeUserModeCallback`, but that block is `#if !defined(_USE_DUMMY_PSEH)` and
  `-D_USE_DUMMY_PSEH=1` is on all 5924 i386 TUs, so it is compiled out and deferred to
  `co_IntDeferredCursorsAndIcons()` on a real GUI thread. Instrumentation showed that deferred
  path was entered **exactly once per boot**, on the desktop thread, where its own guard returns
  immediately — so it never ran at all. Fixed by also calling it from `co_int_graphics_check`,
  **after** `co_add_gui_app`: ordering is load-bearing, because `NtUserSetSystemCursor` only
  stores into `gasyscur` for a process that already has `W32PF_CREATEDWINORDC`, and calling
  before that loads every cursor in user mode and then silently drops it in the kernel (the
  syscall just returns FALSE — a first attempt did exactly this and moved the count not at all).
  Result: 78 -> 24, boot green at 37s, and the feared `LoadImageW`/`RtlVirtualUnwind` AV from
  letting the callback finally run did **not** materialise.
  **Read the count as `6 x (processes that missed)`, not as a raw number.** Observed 78 (13x6),
  24 (4x6) and, on a later boot with no win32k change in between, 30 (5x6) — every value seen so
  far is an exact multiple of the six cursor classes. So movement in units of 6 is just how many
  GUI processes happened to register before the deferred load on that boot, and only a
  **non-multiple of 6** would mean something structural changed. Worth knowing before someone
  reads 24 -> 30 as a regression and goes looking for one; verified here that neither the
  origin/master merge nor the varargs work touched the win32k cursor path at all. **The residual 24 is 4 processes x 6
  classes that register system classes without ever passing through `co_int_graphics_check`, so
  the hook cannot fire for them**: every one of the 24 is emitted strictly *before* the load
  (serial lines 1263-1513 vs the load at 1552), and there are zero in the 750 lines after it.
  **CLOSED 2026-09-06 — the residual is correct behaviour, and the message was the bug.**
  An instrumented boot logged every `UserRegisterSystemClasses` with its pid and whether cursors
  had loaded, plus which of the three bail branches the deferred load took. It resolved the one
  question that mattered — whether those early processes ever draw anything — and they do not.
  That boot showed 42 (**7**x6, the rule holding at a new multiple): pids 0x8c (csrss) and six
  background services (eventlog, dcomlaunch, srvsvc, wuauserv, spooler…), each of which pulls in
  user32/comctl32 for message-only windows and never renders. The deferred load then ran
  (two `BAIL=desktopthread`, then `LOADING`), and **every process that draws visible UI
  registers after it with `loaded=1` and takes the real cursor** — winlogon (0x9c, line 1802),
  msgina's status dialog, explorer (0x238, line 1899, `_tWinMain` at 1910). Zero NULLs after the
  load, as before.
  So there is no gap to close, and the Tier-1 DUMMY_PSEH pointer that used to sit here was
  wrong twice over: `co_IntInitializeDesktopGraphics` is already Rust (no C `#if` reaches it),
  and the block is skipped because the callback would run on the system desktop thread, whose
  process has no `KernelCallbackTable` — a constraint DUMMY_PSEH resolution does not touch.
  Fixed by making the diagnostic honest instead: `SYSTEMCUR(ARROW) == NULL` is only reported
  when `gbDesktopCursorsAndIconsLoaded != 0`, i.e. when it genuinely should not happen. Before
  the load it is the expected state, and 42 lines/boot of `should not happen!!` for something
  that must happen is a diagnostic that trains people to ignore it.
  Not a translation defect: every link (`SYSTEMCUR_ARROW`, `LoadSystemCursors`'s
  `!gpsi || !gpsi->hIconSmWindows` guard, `co_add_gui_app`) was diffed against the retired C and
  is byte-faithful.
  Still genuinely skipped and NOT covered by this entry: `MenuInit: skipping co_IntSetupOBM
  (DUMMY_PSEH)` — a separate OBM bitmap path, unmeasured here.
- **FIXED (2026-09-06), was: blocks every lane's landing ~50% of the time — `tools/test_build_invalidation.py`
  is flaky.** Landed tonight (`2e016c6595f` "Cover native source and header invalidation layers",
  in as `41589edd0c53`). Measured 5 consecutive full-file runs on an IDLE host: **3 failed, 2
  passed** (see the fuller 6-run table below). No
  `pytest-randomly`/`xdist` installed, so it is not test-order shuffling; every failure is in the
  "did ninja re-run `leaf`" assertion class, in both directions, which points at mtime/timestamp
  sensitivity rather than a missing dependency edge. Every test passes in isolation in ~5s.
  **Frequency and signature, 6 full-file runs on an idle host: 4 failed, 2 passed, and FOUR
  DIFFERENT tests** — `test_generated_rust_tracks_directory_input_add_edit_remove[directory-depfile]`,
  `test_native_inputs_reach_linked_rust_executable[source-only-source-S]` and
  `[source-only-header-c]`, and `test_lockfile_only_git_pin_change_requires_explicit_edge[False]`.
  Never more than one per run. **The dominant signature is a SPURIOUS `leaf` rebuild**: 3 of the 4
  are `Left contains one more item: 'leaf'` — an extra `leaf` invocation on a `compile()` that
  should have been a no-op — and only the first was the opposite (a rebuild that failed to
  happen). `leaf` is the one target with extra inputs (`include_str!("../payload.txt")` +
  `env!("SCHEMA")`), so it is the most-dependent target in the fixture and the one most likely to
  trip a timestamp comparison.
  Impact while it was open: `vibeos-cli land` runs `check-tooling` as a pre-queue gate, so it
  aborted landings that had nothing to do with it, and the conductor runs the same check inside
  its gate (a red batch there costs 3 builds + 4 boots of fleet load before the split exonerates
  the innocent lanes).
  **ROOT-CAUSED AND FIXED (2026-09-06). It was never the fixture, cargo, load, or a missing
  dependency edge: `CLOCK_REALTIME` on this host is NON-MONOTONIC.** `ninja -d explain` names it
  outright — `restat of output leaf older than most recent input ../leaf/src/main.rs` with the
  input **1.86s NEWER** than the output built from it. Measured directly: over 120s of
  `CLOCK_MONOTONIC_RAW` the host lost **9.57s** of realtime in **4 backward steps of ~2.4s**, and
  `CLOCK_MONOTONIC` runs **8.09% fast**. Reproduced independently by the control-plane lane.
  Cause is a **runaway feedback loop between `systemd-timesyncd` and the kernel's own slew**:
  timesyncd steps the clock back, the kernel slews harder to catch up, the slew saturates at its
  `tick` ceiling of **11000** (nominal 10000) where it has no headroom left and can never
  converge, so timesyncd steps it back again — with the poll pinned at its **32s floor**
  (`timedatectl show-timesync --all`, `PacketCount=3966`) and its own `NTPMessage` showing our
  clock 3s ahead of the server. WSL2 adds a second time authority on the same clock:
  `/proc/cmdline` carries `hv_utils.timesync_implicit=1`.
  **My first attribution was wrong and is worth recording as the trap:** I read the oversized tick
  as the kernel compensating for a miscalibrated guest TSC, on the strength of `dmesg`'s
  `Adjusting tsc more than 11% (4482949 vs 4434052)`. That line is real but **incidental**, and it
  points at hardware — which is how you end up costing the fleet a `wsl --shutdown` for something
  a `systemctl` fixes. Two pieces of evidence settle it: `tick` at 11000 is **saturated, not
  merely large** (my own 10773 sample was mid-adjustment, not the steady state), and after
  stopping timesyncd the kernel returns to `tick 10000` with `freq` ≈ **-0.14 ppm** — a genuinely
  11%-off TSC would have left a large residual correction behind, and there is none.
  **This is bigger than the flake, and the other direction is a FALSE GREEN**: a source edited
  just after a step gets an mtime OLDER than an artifact built before it, so ninja/cmake/cargo
  skip the rebuild and a stale artifact ships. Rule out the clock first for any "impossible"
  staleness on this fleet.
  Fix landed in the fixture: `CLOCK_MONOTONIC` carries the same NTP slew as `CLOCK_REALTIME`, so
  realtime advancing *less* than monotonic isolates a step and nothing else — no sleep, retry, or
  threshold tuning, honouring `write()`'s "No sleeps or retries hide invalidation failures". On a
  proven step the fixture **skips loudly with the measured step size** instead of reporting a
  dependency-edge failure it cannot observe; a real invalidation bug fails on EVERY run, not only
  when the clock steps, so the guard cannot mask one. Validated 4/4 full-file runs green (was 4/6
  FAILING), 3-4 skips per run, rotating to a different test each time so nothing goes permanently
  unexercised.
  **Host clock FIXED (2026-09-06), by the control-plane lane with the user's approval:**
  `systemctl disable --now systemd-timesyncd` — one service, persistent across WSL restarts, and
  **no `wsl --shutdown`**, so no lane lost context and nothing paid was at risk. Verified here
  independently over 90s: REALTIME/MONOTONIC/MONOTONIC_RAW agree to five decimals, **0 backward
  steps**, `adjtimex tick 10000 freq -0.138 ppm offset 0`. What remains is a constant ~1.55s
  absolute offset (the frozen residue of the last backward step), stable within noise and harmless
  for build correctness since every mtime carries it equally. Two things measured NOT to work:
  switching `current_clocksource` to `hyperv_clocksource_tsc_page` (slew is reapplied), and the
  WSL kernel cmdline.
  **The fixture guard STAYS** — it defends against a step from any cause and re-arms the moment
  timesyncd is ever re-enabled. One documented limit: it catches STEPS, not slew; a pure frequency
  error moves both clocks together and slips past it.
- **Constants that are INVENTED and say so — FIXED, and now gated** (2026-09-05). Found while chasing
  `SP_UNTAGGED` into `disk-rust`. Tree-wide, 127 `const` definitions carry `// placeholder`,
  `// typical`, `// guess` or `// adjust as needed`, and `disk.rs:617` has a whole block under
  the header *"Constants used by the function (values typical of Windows DDK; adjust as
  needed)"*. These are not drift from a real value — they are numbers the model made up, and
  they compile. Two were live in that one block: `SRB_FUNCTION_STORAGE_REQUEST_BLOCK = 0xF0`
  (real `0x28`, and not any `SRB_FUNCTION_*`) and `SP_UNTAGGED = 0xFFFFFFFF` (real `(UCHAR)~0`
  == `0xFF`; the `((ULONG)~0)` one is the neighbouring `SP_UNINITIALIZED_VALUE`). This is a
  DISTINCT class from `scan_const_contradictions`, which can only see a name that disagrees
  with ITSELF — a constant invented once, consistently, is invisible to it. A gate is cheap
  here because the sites are self-labelled: grep the annotation, resolve each against its
  header, and fail on any that survives. Worth doing before the class grows.
  Done: `tools/scan_invented_constants.py` (wired into `vibeos-cli check`, baseline
  `tools/lint-baseline/scan_invented_constants.txt`) scrapes the self-accusing comment, then
  resolves each name against a NARROWLY scoped oracle — the C module the crate translates plus
  the SDK headers — and classifies MISMATCH / AMBIGUOUS / UNRESOLVED. A repo-wide catalog was
  deliberately not used: it collides on short names and its findings are overwhelmingly false
  (§9.113b). 209 self-labelled sites, 29 MISMATCH, all fixed; **11** remain, none of them a
  mismatch. The interesting half is that ~65 of the labelled constants were CORRECT — the
  comment was the only thing wrong — which is why the annotation alone was never a defect list.
  What the 29 were: fastfat `VIRTUAL_VOLUME_FILE = 1` where `fatprocs.h`'s `_TYPE_OF_OPEN`
  starts at 1 and 1 is `UnopenedFileObject`, so every later decode of the virtual volume file
  said "not open"; fastfat `TAG_VPB` frozen as `0x20425056` (`" BPV"`, invented) against
  `nodetype.h`'s `'vtaF'`, a tag no free could ever match; cabinet's LZX decoder sizing its main
  tree with a function-local `LZX_NUM_CHARS = 0` while the decode loop split literal-from-match
  on the correct file-scope 256; scsiport numbering `CmResourceType*` from 0, which shifts every
  resource type down one and collides `CmResourceTypePort` with `CmResourceTypeNull`; disk's
  `SRB_EX_DATA_TYPE_SCSI_CDB16 = 0` (real `0x40`) and a PERMUTED
  `FAILURE_PREDICTION_SMART`/`_IOCTL` pair; `SRBEX_DATA_SCSI_CDB16_LENGTH` frozen at 32 where
  the C is `20 + sizeof(ULONG) + sizeof(PVOID)`, i.e. correct on 64-bit and four bytes long on
  i386 — now computed. Plus 156 `TRACE_LEVEL_*`/`TRACE_FLAG_*` declarations across
  cdrom/disk/classpnp normalised to `storswtr.h`: the flags are an ORDINAL enum (0..17) that the
  translation had spread across ~40 distinct bitmask-looking values, and even the two `glue.rs`
  "canonical" copies were off by one. Those are log-filtering only — the ReactOS
  `StorDebugPrint` marks the flag `UNREFERENCED_PARAMETER` — but they now have one oracle.
- **cmlib `CmpSelectLeaf` panicked on any multi-leaf index root — FIXED** (2026-09-06).
  It wrote `*RootCell` through `addr_of_mut!((*IndexKey).List[i])` at three sites
  (i = SubKeyIndex, +1, -1). An array index inside a raw-ref still emits a bounds check, and
  bindgen renders the C flexible array as `[HCELL_INDEX; 1]`, so each panicked for every
  i >= 1 — i.e. as soon as a key's subkey list has more than one leaf. The file's own accessor
  comment forbids exactly this (`NEVER index List[i] for i>=1`); the sites read as
  address-taking rather than indexing, which is how they slipped past. Measured in the shipped
  i386 object: 4 `panic_bounds_check` sites in the function, 3 pushing an array length of 1;
  after routing them through `index_list_ptr`, only the legitimate length-2
  `SubKeyLists[Type]` check remains. Small hives boot, which is why smoke never caught it.
  **This entry previously said the opposite, twice over, and the correction matters more than
  the fix.** It said both functions were truncated and that they *did not ship*. Both false:
  `CmpAddToLeaf` and `CmpSelectLeaf` are complete (call-site table-diff vs the C: HvGetCell
  8/8, CmpMaxIndexPerHblock 5/5, HCELL_NIL 13/13), and the kernel links the Rust —
  `cmindex.c` is in `CMLIB_RUST_FLIPPED` and REMOVE_ITEM'd, so its appearance at
  `CMakeLists.txt:10` is the shared list feeding the *bootloader*. The C `libcmlib.a` in
  `build-i386` is a 248-byte placeholder. The entry came from `cmindex.rs`'s 2026-06-07 review
  header, whose four "REAL BUGS" had all been fixed by `85479bd0878` without the text being
  updated. **A stale review header reads as current and is worse than none**; the ABI
  complaint it also carried is likewise dead (the five NTAPI callees are defined locally as
  `extern "system"`). Header rewritten in place.
- **classpnp `ClasspAccessAlignmentProperty` spun forever on arm64 — FIXED** (2026-09-05).
  An empty `_ => {}` catch-all as the last arm of a `match` that IS the body of a
  goto-elimination `'work: loop`. utils.c's switch has no `default:`, so an unmatched value
  falls out of the switch onto `Exit:`; the empty arm instead reaches the end of the loop and
  re-matches the unchanged scrutinee forever. arm64 emitted a literal `b .` INSIDE the
  function. Found only because this lane linked `classpnp.sys` for arm64 — **it is not in
  arm64's default target set**, so no arm64 sweep had ever scanned that binary (exactly the
  ucrtbase/`exp2` blind spot, one driver over). Swept the tree for the shape: 0 others.
  Worth fixing separately: a `build-arm64` that silently omits a driver every other arch
  builds means every post-link gate is blind to it.
- **classpnp's `KeRaiseIrql`/`KeLowerIrql`/`IoWMIDeviceObjectToProviderId` shims called
  THEMSELVES — FIXED** (2026-07-26 found, 2026-09-05 fixed). Each `#[no_mangle]` body in
  `classpnp-rust/src/ddk_shims.rs` declared an `extern` block for its OWN name and called it.
  A local strong definition beats an importlib thunk, so the call bound to the enclosing
  function; LLVM tail-folded all three to a single instruction — `4fb90 <KeRaiseIrql>: eb fe
  jmp 4fb90` on amd64, `b .` on arm64. Any classpnp path that touched IRQL spun that CPU
  forever with no bugcheck and no serial output. Same family as the "never hand-write memcpy
  in Rust" rule in AGENTS.md: **a `#[no_mangle]` shim may never call the symbol it defines.**
  The fix is per-arch `cfg`, not a better forwarding body — define a symbol ONLY on the arch
  where none is importable: i386 keeps the `KfRaiseIrql`/`KfLowerIrql` FASTCALL inlines
  (already correct), amd64 gets real CR8 bodies for both, arm64 defines neither and binds
  `hal.spec:84,86`. **The trap that cost a link:** `ntoskrnl.spec:635` really does export
  amd64 `KeLowerIrql`, but `-private`, and `spec2def.c:750` keeps private exports out of the
  *import lib* — so the question is never "is it exported" but "is there an importlib entry".
  Verified in the emitted code on all three arches (CR8 on amd64, `adrp/ldr/br x16` import
  thunk on arm64, `call @KfRaiseIrql@4` unchanged on i386), all three smoke green with zero
  assertions, and the three entries are out of `tools/lint-baseline/scan_self_recursive.txt`.
  Note classpnp.sys is not in arm64's default target set, so it was linked explicitly to
  verify. Field manual: "NEVER hand-write memcpy…", third route to the same `jmp .`.
  > Found via `scan_ud2`'s driver sweep. The other 11 spins in the same report are **faithful**:
  > upstream ReactOS really does write `UNIMPLEMENTED; while (TRUE);` in pcix's arbiter and
  > power paths, so `loop {}` is correct there and must NOT be "fixed" — check the C before
  > touching one (`ario_Initializer` has it commented out, `ario_Constructor` does not).
- **FIXED (E22, 2026-08-01): every 32-bit process silently lost the `cbSize`-validated USER32
  APIs.** `TrackMouseEvent` (so no 32-bit app ever received `WM_MOUSELEAVE`/`WM_MOUSEHOVER`),
  `GetCursorInfo`, `GetGUIThreadInfo`, `GetComboBoxInfo`, `GetMenuInfo` and `SendInput` (all
  synthesized input) returned `FALSE`/`ERROR_INVALID_PARAMETER` under WoW64 and nowhere else.
  Each struct states its own `sizeof` and win32k version-checks it against the **host** size,
  so the call was refused before the payload was read — a *field-perfect* marshaller does not
  help, which is why five of the six were waiting on a generator that copied `cbSize`
  verbatim. `marshalgen` now emits a value-guarded size rewrite (`WowAmSizeIn`/`WowAmSizeOut`)
  and `NtUserSendInput`, whose size is an argument rather than a field, is hand-written.
  Audit baseline 209 → 203. Field manual: "A struct that carries its own `sizeof` is rejected
  before a single field is read".
- **FIXED (E23, 2026-08-02, task #82): every error code win32k set was invisible to a 32-bit
  guest.** `win32k-rust/src/error.rs` — `EngSetLastError` writes
  `NtCurrentTeb()->LastErrorValue`, which in kernel mode is the **64-bit** TEB, while a 32-bit
  guest reads `TEB32` at `WowTebOffset`. win32k reports failure by setting last-error and
  returning FALSE, so a 32-bit app got the FALSE and never the reason; anything branching on
  the code (`ERROR_CLASS_ALREADY_EXISTS`, `ERROR_NO_MORE_ITEMS` to end an enumeration loop)
  misbehaved. The whole USER/GDI surface; ntdll was never affected (NTSTATUS returns,
  converted by the guest's own ntdll32). wow64.dll now mirrors last-error at the layer
  boundaries — **into the kernel copies up, into the guest copies down** — at four sites
  (`wow64_win32k.c` syscall entry/exit, `wow64_callback.c` callback entry/return), so TEB32
  and TEB64 behave as the single variable a native 64-bit process has. The callback pair is
  not optional: it closes a hole the syscall pair creates, where a guest window proc's own
  syscall would overwrite the `ERROR_TIMEOUT` that `co_IntSendMessageTimeout` sets and
  `BroadcastSystemMessage` reads back. Found by E22's unfixed-media control run
  (`err = 0x00000000` where win32k had just set `ERROR_INVALID_PARAMETER`); `marshal32` rung 8
  now drives one API two ways so a *code* has to travel, not merely appear. Field manual:
  "The kernel sets last-error in the 64-bit TEB and the 32-bit guest reads TEB32".
- **FIXED (2026-08-05, task #48): msgina's `StringCchPrintfW`/`StringCbPrintfW` dropped their
  bound — a stack overrun.**
  `msgina-rust/src/lib.rs` renders both as macros that DISCARD the count argument and forward to
  user32's variadic `wsprintfW`, which bounds to 1024 wchars internally. `shutdown.rs:1091`
  formats a resource-loaded format string plus `gContext.UserName` into `szBuffer2: [u16; 256]`,
  so a long user name writes up to 768 wchars past the end of a stack array; the C
  (`StringCchPrintfW(szBuffer2, ARRAYSIZE(szBuffer2), ...)`) truncates safely and returns
  `STRSAFE_E_INSUFFICIENT_BUFFER`. Introduced by the msgina translation, not present upstream.
  Two other msgina strsafe entry points are hand-approximations of the same header
  (`StringCbCopyNExW` drops the fill paths, the `IGNORE_NULLS` handling, and computes
  `pcbRemaining` differently from the worker). The same call site had a second bug the macro
  hid: `UserName` is a `[WCHAR; 256]` and was passed to the variadic BY VALUE, so `%ws` read the
  first pointer-width bytes of the name text as an address — C decays an array to a pointer at a
  call and Rust does not. Fixed by `sdk/lib/rust/strsafe-rust`, one faithful header port that
  msgina/syssetup/desk (and sysdm next) all consume; the four divergent copies are what made
  this possible, so the crate is the fix for the class and not just the instance.
- **FIXED (2026-08-01): the registry's `HIVE_*` flag family was open-coded and half wrong.**
  `scan_mask_drift`'s first sweep found eight bare literals across five config-rust files, four
  of them with the wrong value. `CmLoadKey` set `0x4` and `CmUnloadKey` set `0x40` for
  `HIVE_IS_UNLOADING` (**0x20**); the two guards that consume it tested `0x4` (cmparse) and
  `0x200` (cmkcbncb). Only the load-side set and the cmparse test agreed, *by coincidence*, so
  the C's "don't resolve a key in a hive that is unloading" protection was inert on the unload
  path — `CmpParseKey` and `CmpCreateKeyControlBlock` would happily open keys and build KCBs in
  a hive mid-unload. `CmpLoadHiveThread` cleared `0x80` instead of `HIVE_NOLAZYFLUSH` (**0x2**),
  so that hive stayed excluded from the lazy flusher permanently, and `cmdata`'s SAM entry was
  tagged `0x8` (`HIVE_HAS_BEEN_FREED`) for the same flag. All eight now import one
  `config_rust::hiveflags`. Field manual: "A hand-typed bit-flag literal that names the wrong
  member".
- **FIXED (E21, 2026-08-01): `NtOpenKey` denied every `KEY_WOW64_32KEY` open.** The Rust port
  masked a bare `0x0100` where the C masks `KEY_WOW64_RES` (0x0300), so the 32KEY bit reached
  `ObCheckObjectAccess` and came back `STATUS_ACCESS_DENIED` — while the identical
  `RegCreateKeyEx`, which masks correctly, succeeded. Hit **native 64-bit** callers too (rapps,
  `reg /reg:32`, apphelp), not only WoW64 guests. Proven by positive control: unfixed media
  reported `wow64flags: KEY_WOW64_32KEY refused, status = 0xc0000022`; fixed media 9/9 ladder.
  The same commit fixed two more in that file: `NtOpenKey` stored `*KeyHandle = NULL` **before**
  any probe and only ever checked alignment, never the user/kernel boundary (kernel-mode write
  to a caller-supplied address — the #67/#68 class), and `ProbeAndCaptureObjectAttributes`
  open-coded `0x12F2` for `~OBJ_VALID_KERNEL_ATTRIBUTES` (0x107F2), rejecting `OBJ_OPENLINK` /
  `OBJ_FORCE_ACCESS_CHECK` (latent — every `NtLoadKey*` caller passes `OBJ_CASE_INSENSITIVE`
  alone). Regression-guarded by marshal32 rung `CheckRegistryWow64Flags` (0xBAE7–0xBAEA), so
  `smoke --ladder` now catches it. **This is NOT registry redirection** — that landed
  separately as E24 below, which also moved this strip out of `NtOpenKey`/`NtCreateKey` and
  into `CmpParseKey`, because once the two views differ the flags have to select one before
  being cleared.
- **FIXED (E24, 2026-08-02): Wow6432Node registry redirection was entirely absent (task #66).**
  A 32-bit process shared the 64-bit `HKLM\Software`, so nothing it wrote was isolated and a
  COM `InprocServer32` it read named a 64-bit DLL it could not load. Implemented in CM, as one
  wrapper around `CmpParseKey` (`config-rust/src/cmwow64.rs`): every key open funnels through
  that parse procedure — Ob's only bypass is for directory objects, which a key never is — so
  it catches direct `NtOpenKey` callers as well as advapi32. Rewriting paths in `wow64.dll`
  (where FILESYSTEM redirection lives) was rejected: registry opens are overwhelmingly
  RELATIVE, so it would have cost a handle-to-path syscall on every open. Gated on
  `EPROCESS.Wow64Process`, so the all-64-bit boot path cannot be affected, and compiled to
  `false` on i386. **Deliberate deviation from Windows:** a redirected open that misses falls
  back to the 64-bit key (Wine's model) instead of hiding it, because nothing populates
  Wow6432Node here and redirecting reads into an empty node would have hidden every OS key a
  32-bit app reads. Writes still land in the private node. Revisit when we ship 32-bit-only
  components. Proven by marshal32 rung 9 (0xBAFA–0xBAFE), which asserts the two views
  *disagree* — the default handle's own `KeyNameInformation` says Wow6432Node AND the same
  path under `KEY_WOW64_64KEY` cannot see the value just written.
- **FIXED (2026-08-01): i386 `KeFlushCurrentTb` under-flushed the TLB.** It dropped the C's
  `KF_GLOBAL_PAGE` branch, so the CR4.PGE toggle never ran and global TLB entries survived
  every flush — and `patpge.rs` does enable PGE. Found by the commented-C mask oracle with no
  symptom to go on; amd64's C genuinely is CR3-only, so only the i386 copy had drifted.
- **i386 does not LINK on the merged tree — three fastfat ABI breaks, TRAIN BLOCKER, 2 of 3
  OPEN** (2026-07-28). `ld.lld: undefined symbol: _FatAddMcbEntry@20`, `_FatStringTo8dot3@12`,
  `_FatBreakOnInterestingIoCompletion`. Present in every i386 build tonight including the
  first, and the defining commits (`2cd4e781d1c` and the fastfat batch) are from
  **origin/master**, so it arrived with the merge, not from the smp lane. *Not* verified
  against master standalone — that check is owed.
  **The generalisable part:** i386's stdcall name decoration bakes the argument-list size into
  the symbol (`@N`), so it is a **free ABI checker that the 64-bit arches do not have**.
  amd64/arm64 link all three of these GREEN while passing a wrong argument layout. When an
  i386-only `undefined symbol: _Foo@N` appears, the bug is nearly always a real cross-arch ABI
  mismatch, not an i386 quirk — read the `@N` delta as the byte-count delta it is.
  - `FatAddMcbEntry` — `fsctrl.rs` widened `Lbo` u32→i64 (LBO is LONGLONG; "for Fat32, LBO is
    >32 bits", fat.h:34) and fixed `allocsup.rs`, but `fileinfo.rs:147` and `strucsup.rs:95`
    kept `i32`/`u32` ⇒ callers want `@20`, definition exports `@24`. **FIXED** (both decls +
    the call-site casts).
  - `FatStringTo8dot3` — `fileinfo.rs:100` declares `OemName: *mut OEM_STRING` where
    `namesup.rs:96` defines it **by value** (4+4+4=12 vs 4+8+4=16), and the third parameter
    disagrees as well: `*mut OEM_STRING` vs the definition's `*mut [u8; 11]` (an 8.3 name
    buffer, `&Dirent->FileName` in the C). That is a translation question, not a decl typo.
    **OPEN.**
  - `FatBreakOnInterestingIoCompletion` (and its `…ExceptionStatus`/`…IrpCompletion` siblings)
    — `fatdata.rs` defines them under `#[cfg(debug_assertions)]` **and without `#[no_mangle]`**,
    so they export no C symbol under any configuration, while `deviosup.rs:76/:1811` declares
    and reads one unconditionally. **OPEN.**
  *Closed by 747d5a28559 (fatdata.rs `FatBreakOnInterestingIoCompletion` family now unconditional + `#[no_mangle]`) and b95747b1c49 (callers use `namesup::FatStringTo8dot3` with matching signatures); `FatAddMcbEntry` was already FIXED above. Verified 2026-12-10 against origin/master source (no i386 link was run).*
- **PFN `CacheAttribute` was never initialised → `VirtualProtect` made private pages uncached —
  FIXED 2026-07-26** (task #75, field manual "An uninitialised PFN `CacheAttribute`…").
  `MiNonCached` is 0, so every page off the free list read as deliberately-uncached and
  `MiFlushTbAndCapture` force-ORed `MM_NOCACHE` on every protection change. Harmless-ish on x86
  (a perf loss); on arm64 `MM_NOCACHE` = MAIR AttrIndx 1 = Device-nGnRnE, where every unaligned
  access alignment-faults — a livelock with the PC pinned. Upstream ReactOS has the same gap.
  Fixed by setting `MiCached` in the three `MiInitializePfn*` paths, as Windows does. Very
  likely also the source of the long-standing `[ALIGN] FAR=0x1D11Bxx / 0x7E0B377E` diagnostics
  in other WoW64 guests, which FEX's unaligned handler had been absorbing.
- **WoW64/FEX: four CONCURRENT guest threads AV on arm64 — FIXED 2026-07-26** (task #73,
  wow64-plan Phase E16). arm64 `thread32.exe exit = 0x600d`, all nine rungs; the whole arm64
  WoW64 probe ladder is now 7/7, i.e. parity with amd64. **FEX was never at fault** — three
  independent bugs, each masking the next:
  (1) `MiInsertSharedUserPageVad`, which reserves `MM_SHARED_USER_DATA_VA` with a VAD so the
  allocator knows the page is taken, was `#[cfg(target_arch = "x86_64")]` — amd64 had it, arm64
  did not, which is exactly why arch-neutral threading code passed on amd64 and died on arm64.
  The 5th WoW64 TEB landed on 0x7FFE0000; its `StackBase`/`StackLimit` read back as the *clock*,
  and `MmCreateTeb`'s zeroing wiped KUSER_SHARED_DATA process-wide;
  (2) `Wow64pVeh`/`Wow64pPrepareForExceptionHook` dereferenced the CPU area with no NULL check,
  so the handler faulted *inside itself* and buried the real exception — that is where E15's
  bogus "libwow64fex fault PCs" came from;
  (3) `NtSetInformationThread(ThreadZeroTlsCell)` zeroed `TEB64->TlsSlots[i]` for every thread,
  but a 32-bit guest's TLS lives in TEB32 and TEB64 slot 1 is `WOW64_TLS_CPURESERVED` — so a
  guest `TlsFree(1)` wiped wow64.dll's per-thread guest register file process-wide. Needed **no**
  marshalling change: same `ULONG` at the same offset in both worlds, only the target structure
  differs, so no layout-diff tool would flag it.
  Still owed on its own merits (NOT this bug): we wire only `BTCpuNotifyMapViewOfSection` of
  FEX's memory-notification contract, though it exports `BTCpuNotifyMemoryAlloc`/`Free`/
  `Protect`/`Dirty`. **→ closed by #74 below, and it was a missing capability, not tidy-up.**
- **WoW64: every `RegSetValueEx` from a 32-bit guest BUGCHECKed the box — FIXED 2026-07-26**
  (wow64-plan Phase E20). A **local denial of service from any 32-bit app**, not a correctness
  wart. `UNICODE_STRING` is 8 bytes in the guest and 16 on the host (`Buffer` at offset 4 vs
  8), so a flat-thunked `PUNICODE_STRING` made the kernel read the string pointer from *past
  the end* of the guest's struct — a wholly unrelated address assembled from the two words
  that followed. `Length`/`MaximumLength` share offsets and arrived intact, which is what made
  it look plausible. `NtSetValueKey` was flat while `NtQueryValueKey` one line away was already
  marshalled: registry **reads worked and writes killed the machine**. Serial signature:
  `[PROBE-AV-R] ABOVE-USERPROBE Addr=0040400000580056 Len=38` → `RtlRaiseStatus(0xC0000005)`
  → `BUGCHECK 0x1E` (`Len=38` = 19 WCHARs = the exact name the guest passed, so only `Buffer`
  was wrong). Fixed across all 27 ntdll services whose only divergence is a bare
  `PUNICODE_STRING`/`OBJECT_ATTRIBUTES`. Baseline 246 → **209** (+0 added); ntdll table now
  172 auto / 124 manual. Proof obtained in the right order: the `marshal32` rung was written
  and run against **unfixed** media first (it bugchecked), then against the fix (it passes), so
  the test is known to be able to see the bug rather than merely being green.
- **WoW64: 19 syscalls wrote FOUR BYTES PAST a 32-bit guest's variable — FIXED 2026-07-26**
  (wow64-plan Phase E19). Each takes a guest pointer to a cell the kernel fills with a
  *pointer-sized* value (`HANDLE`, base address, region size). Flat-thunked, the guest's
  4-byte cell went straight to a host kernel that stores 8, so every **successful** call
  scribbled the next four bytes of guest memory — the adjacent local, or the next struct
  field. `NtOpenProcessToken` was among them, so every `OpenProcessToken()` from a 32-bit
  guest did it. Invisible because the call succeeds and returns the right value in the right
  place; only the collateral write is wrong, so damage surfaces later and elsewhere (same
  signature as the calc heap corruption and the `IO_STATUS_BLOCK` overflow). Found by mining
  the `marshalgen audit` baseline rather than by reading code — a flat thunk over a divergent
  payload *is* the absence of code. Tell that it must come from the tool: `NtOpenProcessTokenEx`
  was already marshalled while plain `NtOpenProcessToken` beside it was not. Baseline 278 →
  **246** (+0 added). Proof: `marshal32.exe`'s new out-cell rung (canary after the handle
  cell, call required to succeed, canary `volatile` so the compiler cannot fold the check
  away), green on both arches. **Still open:** the array-payload group (AWE, `NtGetWriteWatch`,
  `NtCompactKeys`, `NtRaiseHardError`) — their kernel side returns `STATUS_NOT_IMPLEMENTED`
  today, so nothing corrupts and no marshaller can be tested; and the five `SEMANTIC` cases
  (`PORT_MESSAGE`, `TOKEN_GROUPS`), which belong with the CSR-LPC-32 layer.
- **`selfmod32.exe` was RED on amd64 since E17 and the gate could not see it — FIXED
  2026-07-26** (wow64-plan Phase E19). Its rung-5 fixture writes a scratch file under
  `%WINDIR%`: a writable ramdisk on arm64, a **read-only CD** on the amd64 livecd, so it
  exited `0xBAD9`. E17 verified it on arm64 and staged it for amd64 without watching it run
  there. The durable point is about the harness: **the probe ladder runs AFTER the desktop
  marker, and the ordinary smoke stops at that marker**, so any late-rung, single-arch
  failure is invisible to `gate`. Rung 5 now skips loudly with the errno on a read-only volume
  (file32's existing precedent) and rungs 6-7 still run; arm64 keeps full rung-5 coverage. Both
  ladders now 9/9. **Mechanised the same day so it cannot recur: `vibeos-cli smoke --arch X
  --ladder`** drains serial past the desktop marker until all nine guests report and fails the
  boot on a wrong or missing verdict (`tests/qemu/cli/ladder.py`, 7 unit tests including the
  selfmod32 case). This blind spot had already been *written down* once — in the
  `_MmCopyFromCaller` entry above, "the smoke gate stays GREEN through this: the boot marker
  fires long before the ladder runs" — and still cost a day, which is the argument for a flag
  over a note.
- **WoW64/FEX: a 32-bit guest could not execute code it generated at runtime — FIXED
  2026-07-26** (task #74, wow64-plan Phase E17). wow64.dll wired one of the CPU layer's eight
  memory notifications. FEX's decoder **refuses to translate any guest address outside the
  executable set it has been told about** (`Frontend.cpp` `CheckRangeExecutable`), and that set
  is filled only by those notifications plus a one-time address-space sweep at
  `BTCpuProcessInit` — so images ran and **everything the guest allocated afterwards was
  un-executable**: ATL/MFC thunks, VB6/Delphi trampolines, packers, self-extractors, any JIT.
  Now wires `BTCpuNotifyMemoryAlloc`/`Protect`/`Free`/`Dirty`/`UnmapViewOfSection`/`ReadFile`/
  `FlushInstructionCache2`/`ProcessExecuteFlagsChange`, with the Before/After pairing the
  contract requires (`After` is a lock/unlock flag inside FEX, not a status report) and gated on
  the target being the current process. Five syscalls became manual to carry the side effects;
  `NtRead`/`NtWriteVirtualMemory` had a second, independent flat-thunk bug — the trailing
  `*ReturnSize` is a `ULONG_PTR`, so the host wrote 8 bytes into the guest's 4-byte cell.
  Verified by the new `selfmod32.exe` (7 rungs; most fail *silently wrong*, so it checks values,
  not survival), with **amd64 as the control**: `wow64cpu` exports none of these, so the same
  guest must pass there with 0/8 wired.
- **WoW64/FEX: a guest hardware fault never reached the guest's own SEH on arm64 — FIXED
  2026-07-26** (task #77, wow64-plan Phase E18). The last arm64 ladder gap: `fault32.exe` was
  amd64-only and `thread32.exe` rung 7 ran behind an explicit `noseh` skip, both now dropped.
  On arm64 a guest fault is a **host** fault inside FEX's JIT; when
  `BTCpuResetToConsistentState` cannot handle it, it hands the fault back in guest terms
  (registers reconstructed into the CPU area, `EXCEPTION_RECORD` rewritten with
  `ExceptionAddress` = guest `Eip`, host `CONTEXT` replaced with the pre-JIT-entry one) and
  returns — leaving wow64.dll to dispatch. `Wow64pRedirectGuestFault` builds the i386
  `KiUserExceptionDispatcher` frame on the guest stack (E5's builder, verbatim), points the
  guest context at it, and returns `EXCEPTION_CONTINUE_EXECUTION`, which resumes inside
  `BTCpuSimulate` and re-enters the guest at its own dispatcher. Before it, the fault had
  nowhere to go and the simulate loop re-faulted forever. Breakpoints deliberately keep the
  pre-E18 behaviour — the discriminator matches `int 2d` DebugService, not a real `int3`.
  **The arm64 WoW64 ladder is now 9/9** (hello32/win32/file32/async32/marshal32/fault32/
  thread32/selfmod32 `0x600D`, gui32 `0x600E`).
- **amd64 WoW64 `g_MsgMemory` SendMessage payload over-read — FIXED 2026-07-24**
  (§9.116 diagnosis, §9.118 fix, task E13). Fixed in the **WoW64 thunk layer**, not win32k:
  §9.116 had concluded "the fix is win32k-side", but every `co_IntDoSendMessage` call sits
  inside one syscall, `NtUserMessageCall`, which is where real Windows thunks messages.
  `Wow64Manual_NtUserMessageCall` now marshals the lParam payload through the **generated**
  `wow64_cb_automarshal.c` table the callback direction already used, so the two directions
  cannot disagree about a layout. Auditing that boundary found **two more** divergences on
  the same syscall, one of them live since the first 32-bit GUI guest: `ResultInfo` under
  `FNID_SENDMESSAGE` is a `ULONG_PTR` out-slot, so win32k stored **8** bytes into user32's
  **4**-byte `LRESULT` local — a guest-stack smash on *every* SendMessage (the E7 shape on a
  much hotter path); and `DOSENDMESSAGE` (12 vs 16) under `FNID_SENDMESSAGE{FF,WTOOPTION}`.
  Verified: old signature absent from the log entirely, **spider and eventvwr now PASS**
  (both are re-enabled in the winlogon ladder as the regression test), **21 applets + 7
  probe guests green on amd64**.
- **`ProbeForWrite` raises unhandled in kernel mode → BUGCHECK 0x1E — FIXED 2026-07-25**
  (task #67, §9.133). Chain was `ProbeForWrite+0x90` → `ExRaiseAccessViolation+0x14` →
  `RtlRaiseStatus(0xC0000005)` → no handler under `USE_DUMMY_PSEH` → 0x1E. **The raise site
  was `KiInitializeUserApc` (`ke/amd64/usercall.rs`), whose C `_SEH2_TRY`/`_SEH2_EXCEPT` had
  been translated to a BARE BLOCK with the handler body dropped** — `exception_occurred` was
  declared and tested but never assigned, so the recovery arm was provably dead code. Fixed
  per dummy-pseh-verdict Tier 1 (validate-first `probe_user_buffer` + the C `__except` body
  restored); `ke/i386/usercall.rs` already carried the identical conversion, so amd64 was
  simply missed. Found by instrumenting the previously-undiagnosed ACCESS_VIOLATION arm of
  the probe: `Addr=-1280 = -sizeof(UAPC_FRAME)` identified the caller by arithmetic alone,
  and **refuted** the leading E12/wrong-width-marshal hypothesis in one boot.
  **Neither doom nor devmgmt was the culprit — `osk.exe` was**; they were downstream victims
  of the box-kill. Root of the bad pointer is the flat `NtCreateThread` thunk (§9.134, task
  #64): it returns SUCCESS while building a thread with a zeroed trap frame. Verified same
  boot command before → after: BUGCHECK 1→0, PROBE-AV 1→0, doom frames died→2022.
  Still-relevant sibling is task #68 (win32k's
  `_MmCopyFromCaller`/`_MmCopyToCaller` copy user buffers unguarded — `SafeProbeFor*` is
  validate-only and does not touch-test, so any user process, 32- or 64-bit, can kill the
  box with a partially-unmapped buffer; `KmProtectedCopyMemory` is
  the available fix and it is **no longer amd64-only** — that parenthetical was stale on BOTH
  counts: arm64 has shipped it since 2026-07-17 (the §9.93 `save_next` fix cleared the §9.69
  wedge; `ntoskrnl-cargo/build.rs` pushes `kmsafecopy.c` for aarch64), and i386 got it
  2026-07-24 as an exception-table fault-fixup primitive (§9.123). **FIXED 2026-07-25:** both
  `_MmCopy{From,To}Caller` in `win32k-rust/src/copy.rs` now route through it on all three
  arches, and it is exported from `ntoskrnl.spec` because win32k.sys is a separate PE that
  cannot carry its own i386 copy (the extable keys on a link-time PC in the kernel's
  `KiTrap0EHandler`). The probe deliberately stays validate-only.)
  devmgmt/msconfig/sndrec32/kbswitch stay staged with their winlogon launch held so the 21
  passing rungs keep reporting. Note the smoke gate stays GREEN through this: the boot
  marker fires long before the ladder runs.
- **C assertion macros lowered to UB / to a BUGCHECK — FIXED 2026-07-25** (§9.120).
  Found by a fresh-eyes catalog sweep, not by a crash. `PAGED_CODE()`/`NT_ASSERT()` are
  DIAGNOSTICS (KdPrint+RtlAssert under DBG, **nothing** in retail) and are never
  `__assume(0)`; three translations had lowered them to `unreachable_unchecked()` (UB —
  cdrom, fastfat) or to an unconditional retail `KeBugCheckEx` with an **invented** stop
  code (classpnp, `0x35u32` = NO_MORE_IRP_STACK_LOCATIONS, unrelated to IRQL). All latent,
  none had fired. **The §9.113 gate reported a clean 0 the whole time**: its regex required
  the digits to be followed directly by `,`/`)`, so the Rust type suffix in `0x35u32` hid
  the site from 2026-06-09 through the entire 07-24 sweep — *a lint that under-matches is
  indistinguishable from one that passes.* Regex fixed; new gate
  `tools/scan_assert_to_ub.py` (empty baseline) keeps the class at zero.
- **arm64 0x1E / `[WAITDEP]` ALL-ONES residual — CLOSED 2026-07-17** (§9.92 item 4). The
  "~2 hits / 2 days" residual was the SAME netstack-TDI wait-block bug as §9.36 on the
  *synchronous*-completion path the 07-08 fix didn't cover (`IofCompleteRequestInner`'s
  deferred special kernel APC landing on the freed block during the next self-test's IRP
  build). Fixed by leaking the wait-block on the sync path too; arm64 conformance boot went
  `BUGCHECK 0x109` → clean `sweep=done`. `ke/waitdep.rs` stays always-on — a fresh
  `[WAITDEP]` 0x109 is NEW evidence, triaged from scratch (per §9.54: symbolicate the FIRST
  banner in a log, never the last). Deeper owed root, still open: arm64 does not promptly
  deliver a self-targeted special kernel APC queued at PASSIVE_LEVEL (real NT delivers it
  before `IofCallDriver` returns — what makes the classic stack-event sync-IRP idiom safe).
- **`PsLocateSystemDll` failed on EVERY arm64 boot, invisibly — FIXED 2026-07-26.** Found by
  arming the arm64 silent-suppression family (below) and booting once. The serial said
  `[PS] PsLocateSystemDll FAILED subcode=8 status=0xC000007A` on a **green** boot.
  Subcode 8 is `PspLookupKernelUserEntryPoints`; `0xC000007A` is `STATUS_PROCEDURE_NOT_FOUND`.
  Cause: it looked up `ExpInterlockedPopEntrySList{End,Fault,Resume}`, which `ntdll.spec`
  declares **`-arch=i386` and `-arch=x86_64` only** — there is no arm64 row, and the built
  arm64 `ntdll.dll` exports none of the three (0 occurrences, vs 3 each for the four
  `Ki*Dispatcher`s looked up just above). They exist to fix up a fault inside the *x86*
  user-mode SLIST pop; the sole consumer in the tree is `ke/i386/traphdlr.rs`, which already
  NULL-guards. Fixed by gating the three lookups to the arches that export them.
  **Why it went unseen for so long is the real lesson:** the failure is reported through
  `iomgr`'s `io_trace`, which was `#[inline(always)] fn io_trace(_s: &[u8]) {}` on aarch64 —
  a no-op, so all 40 of its boot-milestone and FAILED reports were discarded on the only arch
  that needed them, and LLVM dropped the strings from the binary entirely
  (`"[IO] IopInitializeBootDrivers"`: 0 occurrences before, 2 after). `IoInitSystem` then
  *continued booting* ("continuing on ARM64"), so this escape hatch was **permanently**
  exercised and could never have signalled a genuine system-DLL failure. `io_trace` now routes
  to `ARM64_UART_TRACE`; 26 `[IO]` lines reach the serial where every prior soak log has zero.
  Verified: the `FAILED` line is gone and `[IO] IoInitSystem returning TRUE` appears instead.
  **Impact on the four faces is NOT established** — the NULL pointers were harmless on arm64,
  so this is a spurious failure made real-looking, not (yet) a known cause of B/C/D. What it
  does buy: the hatch means something again, and 26 boot milestones are now visible.
- **`ex/init.c`'s whole 54-call `[EXP]`/`[PHASE1]` trace ladder was dropped in translation —
  RESTORED 2026-07-26.** Ran the `io_trace` lesson tree-wide as a count-vs-count audit of every
  cohab-flipped pair, and `ex/init.c` → `ex-rust/src/init.rs` came back **54 → 0**: not one of
  its boot milestones survived, in the single file that owns Phase 1. That is why every arm64
  soak log looks featureless — a hang anywhere in Phase 1 produced a bare `HANG_TIMEOUT` with no
  way to name the step it died on. 40 sites restored via a `uart_trace!` **macro** (never a
  no-op fn — see the field manual entry). Measured on a green 54s boot: **6 `[EXP]` + 26
  `[PHASE1]`**, a complete ladder from `ExpInitializeExecutive entered` through
  `IoInitSystem succeeded!` to `ExpLoadInitialProcess (SMSS)` / `[SMSS] Status=0x0`.
  Three of the restored sites are the silent `#[cfg(not(target_arch = "aarch64"))]` bugcheck
  suppressions (`IoInitSystem`, `PsInitSystem`, `SeRmInitPhase1` — same tolerate-and-continue
  shape as `PsLocateSystemDll` above), and a fourth is worse: an arm64-only
  `if IoInitSucceeded == 0 { ExpInitializationPhase += 1; free; return; }` that **abandons Phase 1
  outright** — no smss, no desktop, and not one byte on the serial. That path presented as an
  indistinguishable hang; it now announces itself.
  The audit's other two shortfalls were judged and deliberately **left dropped**:
  `mm/section.c` (32→0) and `ARM3/procsup.c` (33→10) lost per-page / per-process hot-path
  forensics that would drown the serial. The one exception restored from section.c is
  `MiGrabDataSection`'s rate-limited `INCREATE/INDELETE` spin probe — it fired **0 times** on the
  green boot, so it costs nothing and only speaks when that loop is wedged.
  **Noticed, not fixed (pre-existing, not this lane's change):** the arm64 serial carries
  **1,116 `[PS]` lines / 243 KB per boot**, ~2,250 of them per-thread `PspCreateThread` /
  `PspUserThreadStartup` traces that fire on *every* thread creation. Whether that volume
  perturbs TCG boot timing is untested — flagging it as a candidate, not a claim.
- **net suite one-test timeout (`test_tdi_selftest_roundtrip` et al) — FIXED 2026-08-09, root
  cause was the HARNESS.** Three independent guest consumers (netstack `engine.rs`'s outbound
  client, `tditest.rs`'s TDI roundtrip, `nettest.exe`) all dialled the same slirp guestfwd
  endpoint `10.0.2.100:9999`, and slirp hands an echo to the FIRST socket matching (addr, port)
  — so one consumer got the reply and the others timed out. `-cmd:cat` masks this on the native
  backend by forking a fresh `cat` per CONNECTION; the windows-host rewrite bound the whole
  forward to ONE `-chardev` byte stream, making it a coin flip. Fixed by giving each consumer
  its own port + chardev + echo server (`vm.GUESTFWD_ECHO_PORTS`). **Every earlier diagnosis
  here was wrong** — host contention, a VPN, the host resolver, a red base — and two of the
  discriminators this registry recommended were backwards: the ~4× wall clock is just the loser
  waiting out its marker timeout, and "the engine-level echo to the very same endpoint succeeds
  in the same boot" identified the thief, not an alibi. Field manual, "`NET_FLAKE` that is not
  a flake". Cost: ~90% gate failure and a day of wedged merge queue.

## Check-back ledger "Verify-if-fixed" items checked off (moved 2026-12-10)

- [x] **Delay-load 0x1E blocker — CLEARED, VERIFIED** (2026-07-11): i386 built with
  `VIBEOS_ENABLE_DELAYLOAD=ON` (557 helper refs = delay-load live) boots to `shell ready` +
  `SwitchDesktop OK` in 33s, **0 `BAD gate` hits** (§9.13/§9.24 fixed the family). **Now-
  actionable follow-on:** flip `VIBEOS_ENABLE_DELAYLOAD` default ON in `sdk/cmake/gcc.cmake`,
  ×3-gate, delete the arm64 `arm64_*_stubs.c` optional-DLL hacks. *(archive/delay-import-llvm-mingw-roadmap)*
  **Flipped on all three arches, 2026-09-24:** `VIBEOS_ENABLE_DELAYLOAD` is now an option
  defaulting ON. The WoW64 `user32:class` found the eager loads, which put comctl32 in every
  RPC-using process. arm64 needed an 8-aligned IAT in `gen-delaylib.py`, then exposed #43
  (below), which it was held OFF for until that was fixed. The four arm64 `arm64_*_stubs.c`
  optional-DLL hacks were deleted 2026-09-25 (advapi32 LSA logon, rpcrt4, user32 libpng,
  consrv ole32/shell32), and every arch now uses the same delay-import lists. rpcrt4's stubs
  had included `VARIANT_UserMarshal` and `BSTR_UserMarshal` returning nothing, which silently
  broke OLE automation marshalling on arm64 alone.
- [x] **amd64 whpx net 13/15 — A/B done, inbound failure is GENUINE** (verified 2026-07-11):
  wedge fixed → VM boots fully under whpx, but both guest listeners never announce (echo +
  TDI `:8888`) — a whpx-specific inbound-listen bug (passes on TCG). Moved from "verify" to a
  real open issue in the whpx spike doc §Remaining; not a quick fix, deferred.
- [x] **arm64 taskbar 0x50 — NOT reproducing** (verified 2026-07-11): arm64 gates green
  through the taskbar path (gate `20260710-233422` OK) with the tray clock rendering (§9.22).
  A green gate = shell-ready reached without the child-control fault. Closed.
- [x] **gdb-engine i386-under-WHPX arch mismatch — FIXED** (verified 2026-07-11):
  `gdbengine.py` sets `set architecture i386:x86-64` for i386+whpx. Whpx spike doc updated.
