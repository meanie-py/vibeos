# smp-bringup lane

> **Status 2026-12-22:** the lane's done-criterion is met: the amd64/arm64 `--smp 4` and
> amd64-bios `--smp 2` soaks ran clean on 2026-12-20 (numbers below, "SMP soak: DONE"). The
> `MmMdl` hang work that followed has landed.
>
> **Owner:** lane `smp-bringup`.
>
> **Next:** the open items under RESUME HERE.

## RESUME HERE (2026-12-22)

- **`MmMdl` hangs: three causes fixed, landed in batch 506** (`ff273d029f3`). Page-out blocked on
  a lock whose holder was waiting for the balancer; a balancer pass woke only one waiter; the
  balancer waited for its own pass. On master since: i386 166 of 166 runs, amd64 132 of 132. The
  hang in batch 495's gate (`20261222-015102-eGRxff`) left no stack, so its cause is unknown.
- **Landed with it:** i386 page-table counts no longer leak, the smoke and conformance verdicts
  count a failed ASSERT in any Rust crate, and arm64 reports PAGE_GUARD.
- **Landed in 501:** arm64 drops the loader's stale low mappings when a view reuses the range.
- **Open:** the loader's VA==PA map of arm64's low 1 GB (roadmap), and two FSCTL gaps nobody
  has started: cdfs `FSCTL_INVALIDATE_VOLUMES` and npfs `FSCTL_PIPE_QUERY_CLIENT_PROCESS`.

## Earlier RESUME HERE (2026-12-20)

- **MM-teardown corruption: no longer chased.** 0 of 12 in each of three farms, the last on
  2026-12-20 with the TLB and iomgr race fixes; recorded as "TLB or iomgr race,
  unattributed". Landed on the way: the `MmGetSegmentRmap` INDELETE fix and the
  `scan_stubbed_condition` lint. The roadmap entry has the numbers and the re-farm command MM
  batches use as their regression check.
- **The appstorm32 launcher FS/TEB hang is closed:** fixed by fex (`e9d08277659`); 0 of 24 boots
  with the fix (12 on master `334fa594b4f`), 7 of 24 without (known-bugs-closed.md).
- **The PRCB-migration class.** The TLB shootdown, bugcheck freeze and KD fixes are `780e28e1111`
  (on master). On top of it, landed with `prcb-next`: the iomgr counter race, the i386 APIC IRQL, `pinned_prcb()` at
  every site the audit found safe, and the `scan_prcb_unpinned` lint. arm64's shapes are latent
  (roadmap, "Prerequisites for arm64 kernel preemption").

## Earlier RESUME HERE (2026-12-14)

- **TOP, owned from 2026-12-14 (start Friday): amd64 pool corruption in MM process teardown.**
  Assigned by control-plane, because it is corruption and this lane has the tripwire and IRP
  tooling. Found by fex. The shape:
  `MmCleanProcessAddressSpace` → `MiRosCleanupMemoryArea` → `MiRosUnmapViewOfSection` →
  `MmUnmapViewOfSegment` → `ExFreePoolWithTag(TAG_MM_REGION)` faults as a process exits.
  - **Rate and catch status, from fex's report to control-plane:** 0x1E and 0x19 (the 0x19 is
    in the `MmDeleteRmap` neighbourhood), 2 in ~13 boots, and neither `SPECIALPOOL=MRGN` nor
    `SPECIALPOOL=*` caught it. fex is updating the roadmap entry to match.
  - **fex's roadmap entry** (on `wow64-syswow64-exes` @ `35eb6f921fa`, not yet on master when
    this was written) still says 1 in 9 boots with only 0x1E. Its first hit was
    `/tmp/vibeos-cli/20261213-085903-xTfllu-smoke-amd64`.
  - **Repro recipe (from that entry):** amd64 `-smp 2` (ntkrnlmp, so symbolize against the
    MP kernel), payloads vdmprobe+appstorm32, crashing as vdmprobe.exe exits. vdmprobe alone
    did not reproduce in 8 boots.
  - **First moves:**
    1. Re-read the entry on master for anything fex added after `35eb6f921fa`.
    2. Farm the recipe with no tripwire, to get a base rate on current master.
    3. Special pool missed a corruption on a pool block, so the stray store may hit a
       *non*-pool page, or the bad free may be a double free of a valid MRGN block. Check the
       region list's ownership under SMP before assuming an overrun: is the working-set or
       address-space lock held across the region walk vs a concurrent `MmDeleteRmap`?
  - **Did this lane's soak ever hit it? No.** The 2026-12-13 daytime soak (amd64 + arm64
    `--smp 4`, `SPECIALPOOL=Irp IRPTRACE=1`, media `e89220fcd5b`) ran 27 boots, all ok
    (amd64 13, arm64 14). Those were plain smoke boots without appstorm32, so they do not
    exercise the repro. A null result is not evidence against the bug.
- **SMP soak: DONE 2026-12-20, clean.** Ten hours on the fixes branch `15aaddc53e7` (batch 474:
  PCI lock, unmap/image flush, arm64 SwapBusy), farms side by side
  (`/tmp/vibeos-cli/20261220-142250-K3pur8-farm-all`, `…-YadX3u-farm-all`):
  - amd64 and arm64 `--smp 4`, `SPECIALPOOL=Irp IRPTRACE=1`: 540 and 545 boots, all reached
    the desktop; no bugcheck, no special-pool or IRP-trace report.
  - amd64-bios `--smp 2`, `IRPTRACE=1`: 652 of 653. The one failure was the harness:
    `VM_CLEANUP_FAIL`, the QEMU guardian not confirming stop within 45 s under host load
    (`~/vibeos-flake-farm/fails/20261220-204534-amd64-bios-VM_CLEANUP_FAIL`; the guest had
    reached the desktop, nothing leaked). The only one in the corpus; not chased.
  - USBSTOR_Cancel 0x19 and the TransferList entry: 0 in 653 boots. With the earlier 14,
    the re-judgement those entries asked for is done; see the roadmap entries.
  - The MM-teardown repro (vdmprobe + appstorm32, `--smp 2`) ran separately: 12 of 12 clean
    on `686250dd585` (`20261220-102531-Qdpd3A-farm-all`); recorded as unattributed.

## RESUME HERE (2026-12-12)

- **usb-starve, reworked after the batch-334 bounce:** idle stealing is ON for amd64 and arm64
  and OFF for i386, documented in i386 `KiIdleLoop`. Two fixes from the hunt land on every
  arch:
  - i386 `KiSwapContextEntry` reads NpxState only after the SwapBusy spin;
  - the steal skips SwapBusy threads.
  The i386 A/B and the two use-after-frees it exposed: roadmap Known bugs, "Idle stealing
  exposes use-after-frees in the socket/IO close path".
- **Next (owed, cross-arch):** the 0x1E. NtClose → IopDeleteFile delivers an APC on freed
  memory after a TDI connect timeout. Special pool on the file-object/IRP tags, plus a farm
  of the TDI-connect-timeout test at amd64 --smp 4.
- **`conformance-smp`** (submitted alone, ahead of usb-starve): by-hand conformance now
  boots the gate's CPU count and records `cpus`.
- **Done 2026-12-20:** the amd64-bios -smp 2 farm for the USBSTOR_Cancel 0x19 and
  TransferList entries, 652 of 653 boots clean (the soak entry above).

## Earlier RESUME HERE (2026-12-10)

- **Landed, verified on origin/master:** batches 318 (`classpnp-spt-ioctl`), 320 (`cvc-widen`) and 324 (`pat-wc`, the `47cbb082e27` PAT write-combining port: first PAT boot green on every arch). Batch 327, `usbstorm2` @ `d0d68cdf9e0` (master `11228fe2def`): usbport keeps one AllocateAdapterChannel in flight per FDO (`5e113838cbb`). The cause is a per-device-object Wcb that two outstanding allocations cross-wire, and upstream's C has the same hazard. Batch 327 also brings two-disk usbstorm, QEMU extra args after the arch args, and farm preserving payload serial logs. A/B at -smp 2, 60 min: pre-fix 10/18 boots BUGCHECK 0xFE (P1 0xD0B1E double-map), post-fix 0/11. Records are in `~/vibeos-rust-staging/usbstorm2-doublemap-20261210/`.
- **LANDED (was queued):** `usb-starve` @ `85058e369c6`. KiIdleSchedule was ReactOS's ASSERTMSG stub, so an idle CPU never took ready threads from a peer's queue. A CPU pinned at DISPATCH by device interrupts then stranded its readers for minutes: usbstorm at -smp 2 had cpu0 at 0% idle, 77% DPC, and 4 of 8 readers starved. That looked like "the second USB disk starves" only because the thread-to-disk mapping followed CPU parity. Fixed in `ke/thrdschd.rs` (`ki_idle_schedule`) for all three idle loops. Green on smoke --smp 2 and --smp 4 ×2 on all arches, and on a 60 min amd64 --smp 4 farm (74/74). usbstorm now FAILs a starved reader thread.
- **Owed:**
  - usbstor has no SRB timeout: `IoStartTimer` is commented out in upstream's C (`drivers/usb/usbstor/fdo.c:269`) and so in `fdo.rs`, so a wedged SRB is never reset. Don't just uncomment it. `USBSTOR_TimerRoutine` resets on the same ActiveSrb across two 1 s ticks and ignores the SRB's `TimeOutValue`, so under TCG or a DPC-saturated CPU it would reset healthy devices. A real fix honours `TimeOutValue`: a feature, low priority.
  - A usbstor request-latency probe is parked, unvalidated: it never fired, and its slot table can leak. It is in stash "usb-starve: usbstor iolat probe (unvalidated, parked)" and `~/vibeos-rust-staging/usb-starve-20261210/`.
  - Copy `~/vibeos-rust-staging/flipped-drift-mmio-triage.md` into `flipped-drift-queue.md` (that file is on master now; still owed).
- **Moved off this lane:** the DX follow-ons (d2d1/dwrite translation, modrun grades, replay-unsafe dwrite edits) are upstream-sync's; `port integrate` refuses d3dwine/ddraw until upstream-sync-dx lands.

## arm64 clock drift: measure it on a Pi (owed, 2026-12-23)

`arm64/clock.rs` used to arm each tick 10 ms after the last interrupt *ran*, so system time lost
every interrupt's latency: 95 ticks a second under TCG, 100.0 since each tick is due one period
after the last. The same code runs on the Pi 4 and Pi 5, where the loss should have been much
smaller, but nobody has measured it before or after. When the bench is reachable: compare
`KeQueryTickCount` with `KeQueryPerformanceCounter` over a minute (100 ticks a second are due).
