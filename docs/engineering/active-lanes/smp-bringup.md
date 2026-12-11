# smp-bringup lane

## RESUME HERE (2026-12-10 evening, parked until 12-11 evening)

**usb-starve was BOUNCED from batch 334, and the lane's job is the i386 regression below.** Branch `usb-starve-i386` (worktree `vibeos-starve-i386`) = `2e1977381cd` + one UNTESTED WIP commit. Artifacts: `~/vibeos-rust-staging/usb-starve-i386-20261210/` (the gate's three i386 conformance dirs, the special-pool run, and `symbols-i386-mp.tsv` for kernel `2509e9d18436`). Fails: `~/vibeos-flake-farm/fails/auto/20261210-17{3544-ycTusK,4400-yonr5H,4653-DisrQ6}-conformance-i386-*`.
- **Symptom.** Gate `20261210-171212-RIVGpb`: i386 conformance (mp_kernel) failed 3/3 at the usb-starve tip. amd64 and arm64 conformance, and every smoke including amd64-bios, were green. Master's own i386 conformance was green in batch 333 (one run).
  - r1 and r2: the SAME bugcheck, `0x19 P1=3 P2=P4=ntoskrnl+0x31BA1C`. P2 = `NonPagedPoolDescriptor+0x48`, a small-block free-list head, so this is a nonpaged use-after-free write detected at a later free.
  - The detecting free is process teardown: ps `kill.rs:504` → `procsup.rs:1209` → `section.rs:3467/3427/3358` → `rmap.rs:582` → `rmap.rs:96` `RmapListFree` → `ExFreePoolWithTag`. That stack is where it is NOTICED, not where it is written.
  - a1: a different crash, `0x1E` AV at iomgr `irp.rs:1531`, entered from afd.sys during the TcpIpConnect listen.
  - No earlier fleet fail has the P1=3 signature (old i386 0x19s are P1=5 and P1=a).
- **Special pool (`VIBEOS_TRIPWIRE="SPECIALPOOL=*"`, conformance i386 ×3, `20261210-180323-QUNNhZ`): NO FIRE, and the bugcheck did NOT reproduce, 0/3.**
  - Special pool was really armed: its only regressions are the pool-tag and pool-type asserts that headerless allocations fail by design (ExPools, IoDeviceObject:196/205).
  - Either the timing shift hid the race, or the corrupted block never comes from special pool. A lookaside-cached block is the prime suspect: it returns to the lookaside SList, not to pool.
- **Ruled out by reading, in that order:**
  - The i386 idle-loop hook matches amd64's.
  - PrcbLock and ThreadLock use the same simple_lock word as everywhere else.
  - Every `KxQueueReadyThread` site sets SwapBusy before the PRCB lock drops, and `KiSwapContextEntry` spins on it before reading `KernelStack`.
  - SMP NPX flush on switch-out is present (upstream 091855fc4f9).
  - The SList is ABA-safe: pop is `cmpxchg8b`, and push bumps the sequence.
  - Every PRCB's `LockQueue[NonPagedPoolLock].Lock` points at the one global lock.
  - `KiTbShootdownSingle` and `KiTbShootdownBroadcast` IPI every other active CPU synchronously.
  - `RQRUNNING` oracle lines also appear on master's green run (30 there vs 74-95), so they are not the discriminator.
- **Found, untested (the WIP commit):**
  - `KiSwapContextEntry` read `NewThread->NpxState` and `Cr0NpxState` BEFORE the SwapBusy spin. Stealing makes "take a thread its old CPU is still switching away from" common, and in that window the old CPU may still be flushing that thread's FPU state. Moved the spin first.
  - `ki_idle_schedule` now skips SwapBusy candidates. They are re-armed via `contended`, so the idle CPU re-checks them on its next pass.
  - Stale NPX state would corrupt FPU registers, NOT pool. So this is a real bug but may not be THE bug.
- **Next step:** in `vibeos-starve-i386`, run `./vibeos-cli conformance --arch i386 --repeat 3`. `tools/payloads/kmtest/kmtest-sweep-i386.exe` is already copied in; the run builds the kernel.
  - If it passes 3/3, split the two changes to see which one matters.
  - If it still fails, the leading suspect is a lookaside-cached small block used after its free. Arm special pool on the lookaside tags (TAG_RMAP first), or make the lookasides allocate-through, so special pool sees the reuse.
  - Re-tip the integrator only with a fix plus i386 conformance A/B counts.
- **amd64-bios -smp 2 farm (task (1): the USBSTOR_Cancel 0x19 and TransferList registry entries):** stopped at wind-down after 14 boots at `2e1977381cd`, 14/14 reached. Not enough to close either entry: base rates are 2/261 and ~1/357, so it needs hundreds of boots. Owed.
- **Landing queue:** `listpop-waivers` @ `817dc748366` (unlocked_list_pop waivers and baseline 4→0, usbhub3 pop under m_ConfigLock, AFD close drain) was accepted by the integrator to ride with winedlls3. Verify with `git merge-base --is-ancestor` plus the gate's summary.json.

## Earlier RESUME HERE (2026-12-10)

- **Landed, verified on origin/master:** batches 318 (`classpnp-spt-ioctl`), 320 (`cvc-widen`) and 324 (`pat-wc`, the `47cbb082e27` PAT write-combining port: first PAT boot green on every arch). Batch 327, `usbstorm2` @ `d0d68cdf9e0` (master `11228fe2def`): usbport keeps one AllocateAdapterChannel in flight per FDO (`5e113838cbb`). The cause is a per-device-object Wcb that two outstanding allocations cross-wire, and upstream's C has the same hazard. Batch 327 also brings two-disk usbstorm, QEMU extra args after the arch args, and farm preserving payload serial logs. A/B at -smp 2, 60 min: pre-fix 10/18 boots BUGCHECK 0xFE (P1 0xD0B1E double-map), post-fix 0/11. Records are in `~/vibeos-rust-staging/usbstorm2-doublemap-20261210/`.
- **In the integrator's queue:** `usb-starve` @ `85058e369c6`, SOLO. KiIdleSchedule was ReactOS's ASSERTMSG stub, so an idle CPU never took ready threads from a peer's queue. A CPU pinned at DISPATCH by device interrupts then stranded its readers for minutes: usbstorm at -smp 2 had cpu0 at 0% idle, 77% DPC, and 4 of 8 readers starved. That looked like "the second USB disk starves" only because the thread-to-disk mapping followed CPU parity. Fixed in `ke/thrdschd.rs` (`ki_idle_schedule`) for all three idle loops. Green on smoke --smp 2 and --smp 4 ×2 on all arches, and on a 60 min amd64 --smp 4 farm (74/74). usbstorm now FAILs a starved reader thread.
- **Owed:**
  - usbstor has no SRB timeout: `IoStartTimer` is commented out in upstream's C (`drivers/usb/usbstor/fdo.c:269`) and so in `fdo.rs`, so a wedged SRB is never reset. Don't just uncomment it. `USBSTOR_TimerRoutine` resets on the same ActiveSrb across two 1 s ticks and ignores the SRB's `TimeOutValue`, so under TCG or a DPC-saturated CPU it would reset healthy devices. A real fix honours `TimeOutValue`: a feature, low priority.
  - A usbstor request-latency probe is parked, unvalidated: it never fired, and its slot table can leak. It is in stash "usb-starve: usbstor iolat probe (unvalidated, parked)" and `~/vibeos-rust-staging/usb-starve-20261210/`.
  - Copy `~/vibeos-rust-staging/flipped-drift-mmio-triage.md` into `flipped-drift-queue.md` once upstream-sync lands that file.
- **Moved off this lane:** the DX follow-ons (d2d1/dwrite translation, modrun grades, replay-unsafe dwrite edits) are upstream-sync's; `port integrate` refuses d3dwine/ddraw until upstream-sync-dx lands.
