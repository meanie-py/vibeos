# smp-bringup lane

> **Status 2026-12-20:** active. The PRCB race fixes (`780e28e1111`) and the `MmGetSegmentRmap`
> fix (`3b3cd1a7a6c`) are on master; branch `prcb-pin` is merged and gone. The MM teardown
> corruption is not reproduced, which is not the same as fixed.
>
> **Owner:** lane `smp-bringup`.
>
> **Next:** the teardown soak (amd64 `--smp 2` appstorm32 farm), then the SMP soak. `prcb-next` landed
> (`pinned_prcb()` `08bce9d56c7`, the lint and the converted sites `e815229d1ee`).
>
> **Done when:** the amd64/arm64 `--smp 4` and amd64-bios `--smp
> 2` soaks have run with their top clusters fixed.

## RESUME HERE (2026-12-18)

- **MM-teardown corruption: not reproduced on current master (0/12 base, 0/12 with the fix),
  likely fixed by batch 410.** Landed with this: the `MmGetSegmentRmap` INDELETE fix and the
  `scan_stubbed_condition` lint. The roadmap entry has the numbers and the re-farm command MM
  batches use as their regression check.
- **New, found doing it: the appstorm32 launcher FS/TEB hang**, 7 of 24 boots (roadmap Known
  bugs, "the launcher wedges in CreateProcess"). Root-caused and fixed by fex (`e9d08277659`);
  re-farm appstorm32 once it is on master.
- **The PRCB-migration class.** The TLB shootdown, bugcheck freeze and KD fixes are `780e28e1111`
  (on master). On top of it, landed with `prcb-next`: the iomgr counter race, the i386 APIC IRQL, `pinned_prcb()` at
  every site the audit found safe, and the `scan_prcb_unpinned` lint. arm64's shapes are latent
  (roadmap, "Prerequisites for arm64 kernel preemption").
- **Next: the teardown soak.** amd64 `--smp 2` appstorm32 farm on a tree with the fixes above,
  Codex's PFN checks (`ae075e2b201`) and fex's hang fix (`e9d08277659`). A `PFN_LIST_CORRUPT` with
  P1 `'PFNv'` (mm/freelist.rs) is a teardown lead: report its serial and caller path.
- **Still owed:** the SMP soak (amd64/arm64 `--smp 4`) and the amd64-bios `--smp 2`
  re-judgement (recipe below, PARKED 2026-12-14).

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
- **SMP soak: PARKED 2026-12-14 for the fleet's week-long pause; relaunch Friday.** It never
  ran overnight. The fresh worktree's cold i386 build hit the 3h `VIBEOS_BUILD_TIMEOUT`, and
  amd64 can't stage WoW64 without `build-i386`. Then control-plane stopped it so the integrator
  had the host. Friday's recipe, worktree `vibeos-smp-soak` (branch `smp-soak`):
  1. `git merge origin/master`.
  2. Build in order, i386 first (amd64 media copies SysWOW64 from it):
     `VIBEOS_BUILD_TIMEOUT=21600 ./vibeos-cli build --arch i386`, then amd64, then arm64.
     The i386 build is cold-ish, so it needs more than 3h.
  3. Farms, side by side:
     - `farm --arches amd64,arm64 --smp 4 --minutes 600 --tripwire "SPECIALPOOL=Irp IRPTRACE=1"`;
     - `farm --arches amd64-bios --smp 2 --minutes 600 --tripwire "IRPTRACE=1"` (the
       re-judgement below);
     - **plus the MM-teardown repro above**: amd64 `--smp 2` with the vdmprobe + appstorm32
       payloads. First a base rate with no tripwire, then armed.
  4. Then farm-report, and fix the top cluster.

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
- **Still owed:** amd64-bios -smp 2 farm for the USBSTOR_Cancel 0x19 and TransferList
  entries (stopped at 14/14 reached; it needs hundreds of boots).

## Earlier RESUME HERE (2026-12-10)

- **Landed, verified on origin/master:** batches 318 (`classpnp-spt-ioctl`), 320 (`cvc-widen`) and 324 (`pat-wc`, the `47cbb082e27` PAT write-combining port: first PAT boot green on every arch). Batch 327, `usbstorm2` @ `d0d68cdf9e0` (master `11228fe2def`): usbport keeps one AllocateAdapterChannel in flight per FDO (`5e113838cbb`). The cause is a per-device-object Wcb that two outstanding allocations cross-wire, and upstream's C has the same hazard. Batch 327 also brings two-disk usbstorm, QEMU extra args after the arch args, and farm preserving payload serial logs. A/B at -smp 2, 60 min: pre-fix 10/18 boots BUGCHECK 0xFE (P1 0xD0B1E double-map), post-fix 0/11. Records are in `~/vibeos-rust-staging/usbstorm2-doublemap-20261210/`.
- **LANDED (was queued):** `usb-starve` @ `85058e369c6`. KiIdleSchedule was ReactOS's ASSERTMSG stub, so an idle CPU never took ready threads from a peer's queue. A CPU pinned at DISPATCH by device interrupts then stranded its readers for minutes: usbstorm at -smp 2 had cpu0 at 0% idle, 77% DPC, and 4 of 8 readers starved. That looked like "the second USB disk starves" only because the thread-to-disk mapping followed CPU parity. Fixed in `ke/thrdschd.rs` (`ki_idle_schedule`) for all three idle loops. Green on smoke --smp 2 and --smp 4 ×2 on all arches, and on a 60 min amd64 --smp 4 farm (74/74). usbstorm now FAILs a starved reader thread.
- **Owed:**
  - usbstor has no SRB timeout: `IoStartTimer` is commented out in upstream's C (`drivers/usb/usbstor/fdo.c:269`) and so in `fdo.rs`, so a wedged SRB is never reset. Don't just uncomment it. `USBSTOR_TimerRoutine` resets on the same ActiveSrb across two 1 s ticks and ignores the SRB's `TimeOutValue`, so under TCG or a DPC-saturated CPU it would reset healthy devices. A real fix honours `TimeOutValue`: a feature, low priority.
  - A usbstor request-latency probe is parked, unvalidated: it never fired, and its slot table can leak. It is in stash "usb-starve: usbstor iolat probe (unvalidated, parked)" and `~/vibeos-rust-staging/usb-starve-20261210/`.
  - Copy `~/vibeos-rust-staging/flipped-drift-mmio-triage.md` into `flipped-drift-queue.md` (that file is on master now; still owed).
- **Moved off this lane:** the DX follow-ons (d2d1/dwrite translation, modrun grades, replay-unsafe dwrite edits) are upstream-sync's; `port integrate` refuses d3dwine/ddraw until upstream-sync-dx lands.
