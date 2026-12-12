# smp-bringup lane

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
- **In the integrator's queue:** `usb-starve` @ `85058e369c6`, SOLO. KiIdleSchedule was ReactOS's ASSERTMSG stub, so an idle CPU never took ready threads from a peer's queue. A CPU pinned at DISPATCH by device interrupts then stranded its readers for minutes: usbstorm at -smp 2 had cpu0 at 0% idle, 77% DPC, and 4 of 8 readers starved. That looked like "the second USB disk starves" only because the thread-to-disk mapping followed CPU parity. Fixed in `ke/thrdschd.rs` (`ki_idle_schedule`) for all three idle loops. Green on smoke --smp 2 and --smp 4 ×2 on all arches, and on a 60 min amd64 --smp 4 farm (74/74). usbstorm now FAILs a starved reader thread.
- **Owed:**
  - usbstor has no SRB timeout: `IoStartTimer` is commented out in upstream's C (`drivers/usb/usbstor/fdo.c:269`) and so in `fdo.rs`, so a wedged SRB is never reset. Don't just uncomment it. `USBSTOR_TimerRoutine` resets on the same ActiveSrb across two 1 s ticks and ignores the SRB's `TimeOutValue`, so under TCG or a DPC-saturated CPU it would reset healthy devices. A real fix honours `TimeOutValue`: a feature, low priority.
  - A usbstor request-latency probe is parked, unvalidated: it never fired, and its slot table can leak. It is in stash "usb-starve: usbstor iolat probe (unvalidated, parked)" and `~/vibeos-rust-staging/usb-starve-20261210/`.
  - Copy `~/vibeos-rust-staging/flipped-drift-mmio-triage.md` into `flipped-drift-queue.md` once upstream-sync lands that file.
- **Moved off this lane:** the DX follow-ons (d2d1/dwrite translation, modrun grades, replay-unsafe dwrite edits) are upstream-sync's; `port integrate` refuses d3dwine/ddraw until upstream-sync-dx lands.
