# Real hardware as a daily driver, then self-hosting — scoping

**Status (2026-12-20): D0 done; D1 and D2 in progress; the QEMU half of D2 landed (`85af32e1ff5`).** D3 onward
not started. Owner: none assigned. **Next:** finish D2 on the board (three boots from the stick).
**Done when** D8's exit is met. D3 needs the user's OK.
Scoped 2026-12-12 as research only: no build, boot or bench run went into the first version.
Roadmap Phase 1 item 4, which absorbs §10 ("kill the VM-only shortcuts");
see [`../product/vibeos-roadmap.md`](../product/vibeos-roadmap.md).

**Summary.** The bench board already boots the amd64 MP kernel to Explorer. It does so off a
netbooted RAM disk, with NVMe, AHCI, xHCI/EHCI, HID, the Intel NIC, 32 GB of RAM and 8 CPUs
all working. Setup already installs to disk and the installed disk boots, but only in QEMU.
The daily-driver gap is therefore narrow and concrete: install to a real disk on the board,
audio (no codec function driver exists), SuperSpeed hubs, and soak/power behaviour. Self-hosting
is much further away. Only `cmake.exe -E` has run in the guest. There is no NTFS, and the build
front door is Linux-only (`unshare`, mtools, xorriso). Treat it as a staged ladder, with stage 4
(the whole tree) many months out.

Notation: **[M]** means measured, with the source cited. **[I]** means inferred and not
checked. Dates are when the cited doc recorded the fact.

---

## RESUME HERE (2026-12-19; branch `crashpad-nopool`, worktree `vibeos-graviton`)

1. **D2, the real USB install: stage 1 passed on the board (2026-12-18), the installed stick
   did not boot (`Disk error`).** Fixed in QEMU on 2026-12-19, along with what a removable stick
   exposed next (field manual, "An installed USB stick prints Disk error before FreeLdr"):
   vfatlib's FixedMedia-only hard-disk test, disk-rust's LowerPdo-for-DeviceObject slip
   (`geometry.c(1010)` assertion 31x on the board), vfatlib's superfloppy FAT type, and the
   regtest CD jumping into an inactive MBR. `install-smoke --arch amd64-bios --target usb`
   (removable, pre-partitioned stick) passes end to end with the persist stage:
   `20261219-160157-wMF2Is`. Next on the board: `netboot.sh stage-setup`, `tools/optiplex/
   bootmenu.sh 3` (see optiplex-bench.md's Pico notes), ENTER on GRUB's netboot entry, then
   three boots off the stick (a plain plug cycle boots it) with the file-persistence check. The
   NVMe stays untouched (D3 needs the user's OK). The OptiPlex Shelly restores power after an
   outage (seen 2026-12-19): expect the board on after a power cut.
2. **Boot 2 after GUI setup on AHCI**: fixed (hdc.inf; field manual, "The installed system's
   second boot hangs starting an AHCI disk"); `install-smoke --target sata` passes with
   its persist stage (`20261221-161318-DF0HAy`). On the board, a NIC with no driver now shows the
   New Hardware Wizard on the first desktop; cancel it, or the install stays pending.


## 0. Which machine: the bench is a 9020, not a 7010

The roadmap (item 4, §12) and `modern-windows-compat-roadmap.md` ("The test bench: OptiPlex
7010") name an **OptiPlex 7010**. The board on the bench is a **Dell OptiPlex 9020 SFF**:
Haswell i7-4770, Lynx Point PCH, I217-LM, Libreboot 25.06 with a SeaBIOS payload
([`optiplex-bench.md`](optiplex-bench.md) [M]). A 7010 is Ivy Bridge with an 82579LM NIC, and
Libreboot does not list it. Every hardware fact below is about the 9020. **Q1 settled
2026-12-13:** the board's coreboot runs the `OptiPlex 9020` mainboard code and its iGPU reports
subsystem 1028:05A5, so "7010" was a mislabel; the references are renamed.

## 1. Daily driver: what an install on the bench needs

Existing docs: [`optiplex-bench.md`](optiplex-bench.md) (hardware table, netboot, vendor
drivers), [`bios-boot.md`](bios-boot.md), [`usbxhci-design.md`](usbxhci-design.md),
[`smoltcp-netstack-design.md`](smoltcp-netstack-design.md),
[`sysfb-pnp-design.md`](sysfb-pnp-design.md), [`pi-wifi-design.md`](pi-wifi-design.md),
[`rdp-server-design.md`](rdp-server-design.md), and
[`active-lanes/x64-primary-plan.md`](active-lanes/x64-primary-plan.md) (amd64 becomes the
shipped arch, which makes this board the reference PC).

| Area | In tree (Rust status) | On the 9020 today | VM-only / shortcut | Missing |
|---|---|---|---|---|
| **Boot path** | `freeldr.sys` BIOS loader, all-Rust, restored `75286adca6a` (§10f), gated as `smoke:amd64-bios`; `uefildr.efi` for UEFI | Netboot only: GRUB on the NVMe → iPXE (i386 build) → `sanboot` of a RAM-disk image (`/RDPATH … /RDEXPORTASCD`). About 50 s to kernel handoff and about 2 min to `shell ready` [M, 2026-10-13]. The loader's >1 GiB allocation reset was fixed 2026-11-08 (`known-bugs-closed.md`) | The whole OS runs from a RAM disk exported as a CD | Booting from an installed disk. SeaBIOS already boots the NVMe (it boots GRUB from it today), so freeldr over INT 13h on NVMe is expected to work [I] |
| **Storage** | `nvme.sys` (`nvme-rust`, MSI-X, 63 commands in flight, direct DMA), uniata for AHCI (`storahci` exists but is commented out in `txtsetup.sif`), the classpnp/disk/partmgr/mountmgr chain, fastfat, cdfs: all Rust | P310 NVMe with its partitions seen; the SATA DVD works through uniata + `cdrom.sys` [M, 2026-10-10] | The netboot image has no writable system volume | Install target (§1.1); NTFS (§2.2) |
| **Setup / install** | `usetup` and `setuplib` fully flipped (`rust-port-status.md`); `install-smoke` passes amd64-bios (~10 min) and amd64-uefi (11m45s, since slowed to 44-50 min, OPEN) [M, roadmap registry] | Never run | `install-smoke` installs onto a 4 GB **IDE** disk under QEMU (`tests/qemu/cli/README.md`); NVMe as the install target is unexercised | An install onto NVMe (or USB) on the board. Text setup's `[HardwareIdsDatabase]` in `boot/bootdata/txtsetup.sif` has no `PCI\CC_0C0330 = usbxhci` and no usbxhci in `[InputDevicesSupport.Load]`, while every input device on the board sits on the xHCI. Interactive text setup may therefore have no keyboard [I]. An unattended install avoids the question |
| **USB** | usbport/usbxhci/usbehci/usbhub/usbstor/usbccgp, hidusb/kbdhid/mouhid: all Rust. `usbhub3` + `ucx01000` flipped 2026-12-05/08 but **untested past DriverEntry**: no UCX client exists | xHCI + 2x EHCI start; Pico, Razer and a 413d:2114 HID device bind; Renesas uPD720201 card starts [M] | §10a migration owed: USB HID as the default smoke input, retire `i8042prt`/`arm64input` | **SuperSpeed hubs**: usbhub asks a USB 3 hub for a 0x29 descriptor, the hub stalls, START fails [M]. Also no isochronous transfers and no suspend/resume (`usbxhci-design.md` limits) |
| **Network** | `netstack-rust` (smoltcp) drives the I217 itself (`pch.rs`, device IDs incl. `0x153A`); `e1000.sys` flipped (8254x only); NDIS 5/6 + WDI in ndis.sys for vendor binaries | I217: DHCP, gateway ping, interrupt-driven since 2026-10-13 (RTT 2.7 ms vs 48 ms polled) [M]. Vendor RTL8153 (XP x64 and Win10 drivers) and RTL8821CU Wi-Fi (WPA2, 12 h soak, 699/702 pings) [M] | — | **TCP throughput on the I217 is unmeasured.** The only bulk numbers are from the Pi boards, and the 8 MiB echo stall on the Pi 4 is still OPEN. The MAC is locally administered (Libreboot's GbE region) |
| **Audio** | `hdaudbus` (Rust), `portcls` (Rust, but "nothing that boots loads portcls"), drmk, kmixer, sysaudio, wdmaud, audiosrv: Rust (`native-base-translation.md` A′). `hdaprobe` payload proves hdaudbus on QEMU's ICH6 + `hda-duplex` | Controller 8C20 starts (reset wait raised to 100 ms); codec ALC280 enumerates as `HDAUDIO\FUNC_01&VEN_10EC&DEV_0280` with **no function driver**; the HDMI audio controller 0C0C starts but its codec verbs time out [M] | — | **An HD Audio codec function driver**, i.e. a portcls miniport. Nothing in the tree, and nothing to translate: ReactOS has none. This is the biggest piece of new code in the daily-driver half |
| **Display** | `sysfb` (Rust, PnP since 2026-11-07: binds PCI class 03, refuses S3/S4) | HD 4600 runs as a VBE linear framebuffer at the panel's native 1920x1080; no native driver [M] | — | sysfb step 5 on the OptiPlex is done: sysfbprobe PASS at 1920x1080 on 2026-12-13 (`3411f2c7ff5`, D0 below) [M]. GPU acceleration is item 5 / §12c and out of scope here |
| **ACPI / power** | `acpi.sys`: Rust glue over vendored ACPICA C (kept by policy; Phase 1 item 2 wants it translated) | `_PRT` routing works (GSI 16-23); `pci.sys` writes the routed GSI back to Interrupt Line [M]. Powers on when the plug restores power [M] | — | Shutdown-to-S5, the power button, thermal and reboot on the board are **unverified** [I]. S3/S4 are refused by sysfb by design |
| **SMP / memory** | `ntkrnlmp.exe` / `halmp.dll` are what the board boots | 8 processors (MADT), `[MM] physical memory: 32686 MiB` [M] | — | Open SMP bug: "Idle stealing exposes use-after-frees in the socket/IO close path" (roadmap registry, 2026-12-12). A daily driver runs for hours with the network busy, which is exactly that path |

### 1.1 The install target is the real decision

The NVMe holds the netboot stager: GRUB, the iPXE chain and Linux. Wiping it removes the
hands-free test loop. Three options:

1. **A disposable USB stick as the system disk.** x86 already boots from USB under SeaBIOS
   (§10b, `smoke:amd64-bios`). It carries no risk to the stager, but it is not the NVMe the
   item names.
2. **A VibeOS partition on the NVMe** next to Linux, plus a GRUB `chainloader` entry for its
   boot sector. This keeps netboot (as the default entry) and installs where the item says.
   It needs the user's approval to repartition (**Q2**).
3. A second SATA SSD on the AHCI port. This needs hardware (**Q2**).

Recommendation: do 1 first, then 2.

### 1.2 Ordered path

Every rung on the board is driven by `tools/optiplex/` (plug `power.sh`, `serial.sh` on COM7,
`hdmi.sh` capture, Pico keyboard/mouse/disk). The Shelly plug reports watts, which gives a
power-off test an oracle for free. Bench USB sticks are disposable. Ask before touching the
NVMe.

| # | Rung | Exit criterion | Where |
|---|---|---|---|
| D0 | **Done 2026-12-13.** Housekeeping: settle Q1 (7010 vs 9020: a 9020, references renamed), fix the stale sysfb "OptiPlex blocked" entry, run sysfb step 5 on the board | sysfbprobe PASS on the 9020 at 1920x1080 (met: `VERDICT=PASS (0 failures)`, VBE 0x192, serial `serial-20261213-154631`) | bench, netboot |
| D1 | **QEMU rehearsal of the real layout.** Give `install-smoke` a target-disk option (NVMe, USB) and an xHCI-only input option. Per AGENTS.md, that is a change to the tool, not a hand-run. Run it `-m 32G -smp 8` under SeaBIOS | `install-smoke --arch amd64-bios` installs onto an NVMe and a USB disk and boots them to Explorer. **Status 2026-12-13:** the options exist (`--target ide\|nvme\|usb --input ps2\|xhci --memory --smp`, branch install-reboot-fixes). USB + xHCI at 32G/8 CPUs passes (`20261213-150422-2kzWBT`). NVMe reached Explorer twice (`20261213-144026-DKUznt`) but has not yet passed end to end: once the known PlugPlay START_PENDING flake, once a FAT left short of a file's cluster chain after text setup (roadmap bug registry). Fixes it needed: ucx01000 copied, HAL reboot without an 8042, the SeaBIOS NVMe BAR kept below 4G, setup waiting for a late USB disk and a new partition | QEMU |
| D2 | **Install onto a USB stick on the board.** Netboot a bootcd variant, which needs a `netboot.sh` mode that stages `bootcdregtest.iso` as the RAM-disk CD the same way it stages the livecd. Run setup unattended, then boot the stick from SeaBIOS | 3 plug-cycle boots from the stick reach `shell ready`; a file written in boot 1 reads back in boot 3. **Status 2026-12-13:** tooling done and rehearsed, waiting on a stick in the board. `netboot.sh stage-setup` stages the bootcd as the RAM-disk CD with `DestinationDiskBus = usb` (setup lists only USB disks and installs onto the single one, so the NVMe is never in its list). `install-smoke --target usb --input xhci --decoy nvme` with `VIBEOS_INSTALL_CD=<that image>` passed (`20261213-163054-XXsOWm`): decoy NVMe at disk 0 byte-identical, installed stick to sysfbprobe PASS. Open: after setup the board netboots again unless SeaBIOS is told to boot the stick (Pico key at the boot menu) | bench |
| D3 | **Install onto an NVMe partition** (after Q2), with a GRUB chainload entry | Same as D2, from NVMe, with netboot still working as the default GRUB entry | bench |
| D4 | **Network as a daily driver**: measure I217 TCP bulk both ways (start from the Pi tests' 8 MiB echo, then 1 GiB), DNS, HTTPS (rapps works through mbedTLS, `smoltcp-netstack-design.md`) | 1 GiB transfer intact, SHA-256 checked, at a recorded rate; 24 h soak with the host pinging once a minute | bench, installed |
| D5 | **USB completeness**: SuperSpeed hub support. Choosing between extending Rust usbhub (0x2A descriptor, SET_HUB_DEPTH, SS port status) and making usbxhci a UCX client so that `usbhub3`/`ucx01000` run is **Q5**. Do the §10a input migration alongside | The Renesas card's SuperSpeed hub (`2109:0815`) starts; a stick behind it reads and writes. Before `usbhub3` is used: plug and unplug devices repeatedly, some of them while they're being recognised | QEMU (`usb-hub` on a USB 3 port), then bench |
| D6 | **Audio**: a Rust HD Audio function driver as a portcls WaveRT miniport (new code, no C counterpart, like `wowx64.dll`). Develop it on QEMU `hda-duplex` (extend `hdaprobe`), then on the ALC280 (pin config from its default-config verbs) | QEMU: a WAV played through `mplay32`/`sndrec32` advances the stream position and arrives in a host `-audiodev wav` file. Bench: see **Q4** | QEMU, then bench |
| D7 | **Power**: Start → Shut Down / Restart on the board | The plug reads ~0 W within N s of Shut Down; Restart reaches `shell ready` again | bench |
| D8 | **Use it**: the owner's workload (**Q3**) for a week; failures go to the bug registry | Defined by Q3 | owner |

D1, D5 (QEMU half) and D6 (QEMU half) need no bench and can start now. D2-D4 and D7 are
serial on the bench lease.

## 2. Self-hosting: building VibeOS on VibeOS

### 2.1 What the build uses today

The build is a Linux-hosted cross build ([`host-setup.md`](host-setup.md), 14+ host
dependencies). Pinned rustc/cargo **1.100.1** (`rust-toolchain.toml`; no build of the OS uses
nightly); llvm-mingw **clang/lld 19.1.7**; cmake, ninja, ccache, sccache; bindgen
+ libclang; bison, flex; GNU `windmc`/`windres`; mtools, dosfstools, xorriso; Python (the
whole `vibeos-cli`/rustconv layer); git. `tools/canon-run.sh` runs every build inside an
`unshare --map-root-user --mount` namespace bind-mounted at `/tmp/vibeos`. That mechanism
exists only on Linux.

Scale [M]: one amd64 cold build took **900 s** of ninja time on the 24-CPU / 47 GB host with
warm compiler caches, and the graph has **10,483 targets** (`build-system.md`,
`disk-optimization.md`, 2026-10-15). Disk per amd64 build was 5.2 GiB of CMake build directory
plus 11.8 GiB of cargo targets with sharded bodies (21.6 GiB private). A sibling worktree's
shared cargo target measured **26 G and 332K files** today. The board has 8 threads and
32 GB. Even at native speed a cold build there would take several times as long, before any
filesystem or process-creation overhead [I].

### 2.2 Filesystem

VibeOS reads and writes **FAT and CDFS only**. ext2, btrfs and NTFS were removed on
2026-06-09 in `14a0563b291` (~196K lines of C; its message says "ntfs to be replaced by a
Rust implementation later"). Measured against the tree and a build:

- **Size limits are fine.** FAT32's 4 GiB file limit is not hit: the largest build output is
  `livecd-rw.iso` at 1.09 GB, the largest rlib 57 MB, and the largest tracked source 9.2 MB.
- **Paths fit, but only just.** The longest tracked path is 175 characters, the longest
  build-dir relpath 185 and the longest cargo-target relpath 195. Under `C:\src\vibeos\` that
  is about 210, under MAX_PATH (260). Whether our kernel32 enforces 260 or honours `\\?\` is
  unchecked [I].
- **No symlinks are needed**: 0 tracked. `.build-tools/llvm-mingw` is an untracked host
  symlink.
- **Hardlinks**: FAT has none. Cargo hardlinks `deps` to the final artifacts, and is expected
  to fall back to copying [I].
- **Case collision.** `dll/win32/kernelbase/DllMain.c` and `dllmain.c` are both tracked. A
  checkout onto any case-insensitive filesystem, real Windows included, gets one of them. Fix
  that in the tree regardless of this item.
- **Directory fan-out** is modest: at most 286 files in one `deps` directory. Whole-volume
  FAT behaviour with ~350K files (free-cluster scans, fastfat cache) is unmeasured.

So FAT32 can probably *hold* a build. NTFS matters more for robustness (journaling across the
plug cycles we use as a test tool) and for whatever Windows tools assume. Options: re-port
upstream's ntfs (read/write maturity is poor upstream [I]), write NTFS in Rust (the `ntfs`
crate is read-only [I]), or stay on FAT32. **Q6.**

### 2.3 The toolchain on the OS

The plan is to run stock Windows-hosted binaries: rustup's `x86_64-pc-windows-gnu` host
toolchain, llvm-mingw's Windows-hosted release (UCRT), and the cmake, ninja, Python and Git
Windows builds. Building our own toolchains for VibeOS would be a separate and larger project.

- **Precedent [M].** The `hostapps` payload (`tools/payloads/hostapps`) stages Program Files
  binaries out of the repo and runs them in the guest. 7-Zip, CMake and GnuPG went 30/30 green
  (2026-10-18). `cmake.exe` ran `--version`, `-E tar/sha256sum/make_directory/capabilities`,
  but never configured a project. Chrome for Testing 157 passes `--headless --dump-dom`, and
  reaching that took 12 runtime blockers (`modern-windows-compat-roadmap.md`, Rung 1).
  `tools/win10_surface.py` already ranks import gaps.
- **`rustc`, `cargo`, `clang`, `ld.lld` and `ninja` work [M]** (2026-12-27, payload `hosttools`, run
  `20261227-221823-Fjrmyf`, amd64 under WHPX with 1 CPU and 4 GB): Rust 1.100.1 for
  `x86_64-pc-windows-gnullvm`, llvm-mingw 20250114 (clang and lld 19.1.7), ninja 1.12.1, unchanged,
  from a FAT32 disk. Each starts, and C and Rust programs compile, link and run, also through ninja
  and `cargo build`. Times there: `rustc -V` 2.9 s the first time and 0.9 s after it; a C hello
  5.7 s; a Rust hello 12.8 s; `cargo build` of a new project 7.7 s. Windows 11 on the same PC takes
  0.2 s and 0.5 s for the two hellos.
- **Not tried:** `python`, `git`, and cmake configuring a project.
- **Floor.** Current rustc requires Windows 10 APIs for its Windows hosts: Rust 1.78 raised
  the minimum [I, from release notes]. The NT 10.0.22631 retarget landed (`558865d4c44`), so
  version checks pass. Missing APIs will surface the way Chrome's did. Git for Windows sits on
  the MSYS2 runtime (Cygwin-style `fork` emulation), the hardest of the set. Gitoxide (`gix`)
  or copying the tree in are the fallbacks.

### 2.4 Staged target, and how far off each stage is

| # | Stage | Exit | Distance (honest) |
|---|---|---|---|
| S0 | Each tool starts: `rustc -V`, `cargo -V`, `clang --version`, `ld.lld --version`, `ninja --version`, `python -V`, `git --version`, and `cmake` configuring an empty project. Do it as a `hostapps`-style payload in QEMU amd64 | All exit 0 with the right output | rustc, cargo, clang, lld and ninja **done** [M] (§2.3). cmake is half-done [M]; python and git are untried, git is the outlier [I] |
| S1 | Compile and run hello: C (clang + lld → x86_64-w64-mingw32 PE) and Rust `std` (rustc) | Both run in the same guest | **Done** 2026-12-27 [M] (§2.3) |
| S2 | `cargo check --offline` of one leaf crate from `sdk/lib/rust`, with a vendored registry (`cargo fetch --locked` on the host) | Clean check, output identical to the host's | Weeks to months [I]: build scripts, jobserver, and rustc's threading and mmap all run on our kernel |
| S3 | Build one cargo cell (a small driver or DLL) through `reactos-link` to a PE | `tools/pe_equiv.py --code` equals the Linux-built PE | Months [I] |
| S4 | The amd64 tree to `livecd.iso`, then boot it | `smoke --arch amd64` green on the guest-built ISO | Many months [I], gated by things outside the OS: a Windows-host build front door (no `unshare`; media without mtools/xorriso; bison/flex/windmc/bindgen on Windows), plus NTFS-or-FAT32 scale and ~10K process spawns per build |

**Make the tree build on a real Windows 11 host before S4.** Every S4 blocker that is about the
build front door rather than about VibeOS shows up there, with a working OS as the oracle.
It also separates "our infra is Linux-shaped" from "our kernel is wrong", the same split the
[`winref.md`](winref.md) reference VM gives the API work.

Measure early, cheaply, from QEMU: CreateProcess throughput (a ninja graph is ~10K spawns),
and file-create and stat rate on fastfat at ~350K files. The `procstorm`/`sysbench` payloads
are the place.

## 3. Risks

- **The bench loop.** Installing to the NVMe can break the netboot stager. Option 2 in §1.1
  keeps GRUB as the default entry, and COM7 still shows coreboot if it goes wrong.
- **Power cuts on FAT.** The plug is our reset button, and FAT has no journal. Expect chkdsk
  runs (autochk is wired, `14a0563b291`) and the occasional lost file on the installed disk.
- **SMP stability under real load.** The idle-stealing UAF is open, and a daily driver is
  long-running and network-heavy. D4's soak is the test.
- **Audio has no oracle on the bench.** The capture path is VGA → HDMI, which carries no
  sound (**Q4**).
- **Scope creep into §12.** A native Intel GPU driver, Win10 drivers and Chrome with a GPU are
  item 5 / §12, not this item. Daily-driver display is the VBE framebuffer.
- **Self-hosting's long pole is infrastructure, not the OS.** The Windows-host build front
  door is a tooling project. It belongs to the tooling lane's Rust front door
  (`tools/vibeos-build/`), not to a kernel lane.

## 4. Open questions for the user

1. **Q1.** The roadmap and modern-compat doc say OptiPlex **7010**; the bench is a **9020**
   (i7-4770, I217-LM). **Settled 2026-12-13:** coreboot runs the `OptiPlex 9020` mainboard
   code and the iGPU's subsystem ID is 1028:05A5; "7010" was a mislabel, references renamed.
2. **Q2.** Install target: may we repartition the bench NVMe to add a VibeOS partition and a
   GRUB chainload entry? Or add a SATA SSD? USB sticks are assumed disposable.
3. **Q3.** What counts as "using it" as a daily driver? Terminal + editor + browser
   (Chrome headless only today) + SSH? That decides what D8 measures.
4. **Q4.** Audio verification on the bench: is a line-out → host line-in cable (or a USB
   audio capture dongle) acceptable, or do we accept the QEMU `-audiodev wav` oracle plus
   stream-position checks on hardware?
5. **Q5.** SuperSpeed hubs: extend the Rust `usbhub`, or make `usbxhci` a UCX client so that
   the translated-but-unrun `usbhub3`/`ucx01000` carry the load? The second exercises
   paid-for code, the first is smaller.
6. **Q6.** Filesystem for self-hosting: stay on FAT32, re-port upstream NTFS, or write NTFS in
   Rust?
7. **Q7.** Self-hosting toolchain: stock Windows binaries (assumed here), or build our own
   for VibeOS? Is git required in the guest, or is a copied-in tree fine through S3?
