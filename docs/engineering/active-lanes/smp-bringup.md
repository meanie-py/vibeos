# smp-bringup lane

## RESUME HERE (2026-12-09)

- **Landed, verified on origin/master:** the usbport -smp 2 double-map fix `9bcec2014d8` and its detector `b919513f66c`; the usbstorm payload (batch 314, `207746f97f9`; it is a NEGATIVE control, so the pre-fix race still lacks a reproducer, see below); MiUnmapSystemImage (`6c515f5aa66`); the upstream ports `4cba65d760a` (`644d0df65ac`) and `2b15735e98c` (`ddab7b7103c`, batch 315); dx d3d10/d3d11 (`d6b11367420`). The usbport row in `scan_unlocked_list_pop`'s baseline was dropped once the scan stopped firing there.
- **In the integrator's queue:** `classpnp-spt-ioctl` @ `5597f9eeac3` (pass-through IOCTLs carried FILE_READ_ACCESS only), then `cvc-widen` @ `c5671f6b2c9` (SOLO: scan_const_vs_clang over all 567 crates, plus 41 const fixes). The first boot of cvc-widen's win32k (WINVER, ROP4_NOOP), i8042prt (ID_NONE) and arm64input (IOCTL codes) changes is the integrator's gate: a red smoke in input or stretchblt is this lane's.
- **Owed:**
  - `47cbb082e27`, PAT write-combining for win32k and co. Port into the Rust (ntoskrnl, win32k and the NDK side), boot path, so build and smoke on all three arches.
  - A two-device usbport reproducer. One usb-storage device cannot race MapTransferList, because usbstor keeps one ActiveSrb per FDO; two disks on one controller can.
  - Copy `~/vibeos-rust-staging/flipped-drift-mmio-triage.md` into `flipped-drift-queue.md` once upstream-sync lands that file.
- **Moved off this lane:** the DX follow-ons (d2d1/dwrite translation, modrun grades, replay-unsafe dwrite edits) are upstream-sync's; `port integrate` refuses d3dwine/ddraw until upstream-sync-dx lands.
