# `vibeos-cli` — the build / check / smoke / debug front door

**If you are an agent about to build, boot, or debug VibeOS: start here.** This
one CLI is the front door to the whole loop. It exists so you don't have to
remember which arch needs `ninja livecd` vs `mkramdisk --refresh`, whether your
boot media is stale, what the boot marker is, or how to attach gdb to a UEFI
boot. It does the bookkeeping; you read a one-line verdict and a log path.

Invoke it via the repo-root wrapper (worktree-aware — finds the right Python):

```bash
./vibeos-cli <subcommand> --arch <arch> [opts]
```

`<arch>` is one of `amd64 arm64` (or the explicit `amd64-uefi`/`amd64-bios`), and `i386`
for `build` only: it feeds SysWOW64 and no longer boots. **There is no default arch on
purpose** — agents bisecting across arches must say which one, every time.

---

## Why this exists (read this once)

Three classes of bug kept biting us, and all three are *invisible* without
tooling:

1. **False green from stale artifacts.** Cargo's incremental cache and stale
   thin-archives (`ar crT` never removes members) let a build "pass" while the
   binary on the boot media is the *old* one. An agent edits Rust, the smoke
   goes green, and the change was never actually tested. → **Provenance &
   staleness gating** (`provenance.py`). Smoke *refuses to boot stale media*.
2. **Per-arch build divergence.** x86 is `ninja livecd`; arm64 is a staged
   binary set + `mkramdisk --refresh` (and forgetting the re-stage means you
   boot last week's `ntoskrnl`). The "q35 vs pc" / "PAE vs non-PAE" class of
   divergence between the fast path and the real smoke. → **One source of truth
   for build+boot facts** (`archcfg.py`), shared by `build`, `smoke`, and
   `boot`.
3. **Token-flooding boot logs.** Dumping a full serial log into the transcript
   burns budget and buries the verdict. → **Bounded summary to stdout, full log
   to a file** (`artifacts.py`). Every run writes
   `/tmp/vibeos-cli/<ts>-<cmd>-<arch>/` with `summary.json` (machine-true,
   re-readable — never scrape stdout), `full.log`, `commands.jsonl`, plus any
   screenshot/serial/debugcon captured.
   With `smoke --payload`, the payload runs in its own boot: read its output in
   `payload/<arch>-uefi_serial.log`. The top-level `serial.log` is the smoke boot's
   capture, which ends soon after the shell marker, so a payload that looks stuck there
   may have finished (a phantom "hang" read that way was filed as a bug, 2026-12-21).
   `summary.json` says what the run proves: `worktree`, `commit` (full HEAD SHA) and
   `dirty` (anything uncommitted, with `dirty_paths`) as they were when the run STARTED,
   plus `commit_end` / `dirty_end` if they changed under it. Media can lag HEAD, so
   commands that boot it (smoke, farm, stress, conformance) add `media_source`: the commit
   the media was built from, or `commit: null` and `why` when no build stamp vouches for it.
   While a run works, its verdict is `RUNNING` with its pid. One ended by SIGTERM, Ctrl-C or
   a hangup says `STOPPED`, with `signal` and `stopped_epoch`; after SIGKILL it keeps saying
   `RUNNING` under a dead pid. Either way `incomplete` is true and nothing is proven.

The CLI is also a *control plane*, not a reimplementation: the `debug` verbs
**wrap the proven `qemu/*.sh` toolkit** rather than re-porting it. Use whichever
layer fits — see "Relationship to `qemu/`" below.

---

## Subcommands — what each is for, and the strategy

### `build --arch X [--seed] [--publish-seed] [--clean] [--incremental] [--check] [--strict] [--no-cache] [--extra-target T]`

`build --arch X --headers-only` prepares host tools and generated SDK/assembly headers
for compiler-based generators without linking the OS or staging guest payloads. It
retains the build lock, configure and resource guards, reports a partial `build-headers`
run, and invalidates any boot stamp before mutation. If the dir's last full build is of
today's sources and its headers are all there, it does nothing and the stamp stays. It
cannot be combined with `--clean`, `--extra-target`, build checks, artifact-store or shard
options. Otherwise a later full build is required before smoke testing. `check` and `check-tooling` run it
themselves for each arch whose build dir lacks those headers (minutes each, once per
worktree), so building one arch is enough before either.

`build --arch X --test-tree --winetests S[,S…]` builds only the named Wine suites
(`<s>_winetest`) in their own per-worktree dir, `build-X-tests`, under the same lock, broker and
disk admission (budget `build-tests`, 1 GiB). It skips ninja-prime (its Rust link cells read the
canonical `build-X`) and makes no media and no stamp; it leaves `test-tree.json` naming the
source tree it built. A payload that stages a Wine test exe takes it from there
(`tools/payloads/wow64winetest`), so `--winetests` never goes sticky in `build-X` and the winetest
A/B control never puts the exe on that dir's media. `prune` deletes these dirs as rebuildable.
Cold, user32 builds in about 70 s (199 MiB); a warm rerun is a no-op.

`build --arch i386 --usermode` builds the `usermode` ninja target in place of `livecd`: every
user-mode module livecd carries, and no kernel, HAL, driver, boot loader or boot media
(`vibeos_add_usermode_target`, sdk/cmake/CMakeMacros.cmake). That is everything amd64's
SysWOW64, the ladder guests, the system32 twins and arm64's FEX staging read from build-i386,
so it is all amd64/arm64 builds need of it (x64-primary-plan.md, cut step 2). It drops the dir's
boot stamp first (its media is no longer current), writes none, and cannot be combined with
`--headers-only`, `--extra-target` or `--publish-seed`; other arches refuse it. It leaves a
receipt named `<tree>.i386-usermode.json`, which `build_arch: i386` payloads (appstorm32 and
the like) accept as "built from this tree"; readers of the full `.i386.json` receipt are unaffected.
When `build-i386` is older than the tree, a build with a payload that runs 32-bit programs
(`wow64winetest`, `appstorm32`, …) stops at the `wow64-source` stage with the command that
refreshes it, because the payload would grade old DLLs. Any other media gets a warning there.

Compile the boot media for one arch, lint the binary, index symbols, and write a
provenance stamp.

- **`--extra-target T`** (repeatable) also builds a Ninja target the boot DAG does not
  include, keeping the full boot build and its guards — instead of raw `ninja T`.

- **`--seed`** starts a new worktree from the last landed build instead of from nothing: it
  clones the published snapshot by reflink, dates your sources by content, then builds only
  what differs (i386: a usable build in 3.5 minutes, against 110 cold). It only starts a build
  that is not there. It refuses, with the reason, when this arch already has outputs here, no
  snapshot is published, the snapshot's commit is not an ancestor of HEAD, or the toolchain
  differs. After a Rust toolchain bump one command is enough, i386 first: output that only another
  stable rustc made can't be used again, so the seed removes it, for every arch, and says so. It
  stops if a build is running in one of them. After merging master, build warm: seeding again costs 10 to 20 minutes an arch.
  It is worth that where a tree's build output has grown by tens of GB that no other tree
  shares. With nothing running in the tree, delete `build-i386`, `build-amd64`, `build-arm64`
  and `sdk/lib/rust/target` (keep `.cache` and `.responses`), then seed i386 first.
  Headers-only output (what `check` makes for an arch that was never built) does not block
  it: the seed discards that, and the next `check` makes the other arches' again.
- **`--publish-seed`** publishes this build as that snapshot. It needs a green build of a clean
  tree. You rarely need it: `land --direct` publishes all three arches after every
  gated push. Publish from a tree that linked its own cells: one that was
  seeded itself has cargo's records only of what it has linked since. Snapshots live in
  `~/.local/share/vibeos/seeds/<arch>`; `VIBEOS_SEED_DIR` moves them, and must name a
  directory on the worktrees' filesystem. Design and proofs: `docs/engineering/build-cost-plan.md`.

- **Fast local iteration:** source lint is no longer part of a normal build.
  Use `check` for source analysis or opt into advisory lint with `build --check`.
  The gate runs the complete source inventory separately. `--incremental` turns on rustc
  incremental (a kernel `.rs` edit recompiles the ~13s `ntoskrnl-rust` crate in
  ~5s instead), trading the Rust sccache wrapper (sccache + incremental are
  mutually exclusive) — ccache for C/C++ stays on. **Both are LOCAL-only:**
  incremental artifacts are non-reproducible and the lints gate correctness, so
  the `gate`/CI path uses neither. Measured: warm i386 build ~97s → ~40s with the
  combo (under load; the ratio holds quiet).

- **Canonical build path (2026-07-03):** every build runs with the worktree
  bind-mounted at `/tmp/vibeos` (unprivileged userns — `tools/canon-run.sh`,
  `canon.py`), so compiler argv + embedded paths + CMake caches are identical
  from every worktree. A missing `build-<arch>` is auto-provisioned (fresh
  configure, fast on cache hits); a legacy real-path one is auto-migrated (loud
  `canonize` stage, one-time full rebuild). Raw ninja against a canonical dir:
  `bash ../tools/canon-run.sh ninja <target>` from inside it.
  `--seed` provisions it from the published snapshot instead.
- **Warm by default** (incremental — fast iteration). `--clean` is *cold*: it removes
  every rust target dir, **every file cargo publishes from one** (read from `build.ninja`, not a
  list) **and every other PE image** in the build dir, so each cell is linked again or restored by the cell cache, whose key covers its inputs.
  The `clean-check` stage says how many of each, and fails if any image is older than the build.
  `VIBEOS_CELL_CACHE=0` links them all. C objects stay. The
  stamp records which mode was used; warm builds are flagged because cargo
  incremental *can mask regressions*.
  The host helpers in `sdk/lib/rust/target` stay, so measure a cold build in a fresh tree.
- **Where the time went:** `summary.json` gives each stage its seconds. `start` is everything
  before the build proper (the wait for the build folder, the artifact store), `prepare` the
  options, payloads and environment, `binary-lints` all lints on built files together (each
  lint's own stage carries its findings, not its time).
- **Cache is MANDATORY** (disable with `--no-cache` / `VIBEOS_BUILD_CACHE=0`):
  C/C++ through ccache, Rust through sccache, dirs keyed off `VIBEOS_ROOT` (the
  worktree-parent). With the canonical path, hits are shared **across worktrees
  for both languages** and across the clean-smoke target nuke (measured:
  100%/100% on a `--clean` replay). Reports a per-build hit-rate stage (also a
  determinism gauge). Also fires a detached ≤1/day hardlink-dedup of the cache
  trees (`tools/dedup-build-cache.sh`). Design + status:
  `docs/engineering/build-system.md`.
- **Strategy:** iterate warm; do a `--clean` build before you believe a green
  result or hand off. The clean build is the only one that proves a cold-link
  state. (The smoke harness's clean-build does the same nuke for the same
  reason.)
- Runs binary lints (`scan_ud2`, sacred primitives, self-recursion, flex-array
  panics, export thunks). Source lints are opt-in (`--check`); `--no-check` skips
  the binary lints as well — it is what `gate` passes, because the gate runs them
  as its own `lint:<arch>` lane over the same objects (for months the flag was
  parsed and ignored, and every gate build paid 3-4 minutes of scanners twice).
  Strict source verification runs through `check --strict` / `gate`.
- Build failures are **classified**: `CMAKE_CONFIGURE_FAIL` /
  `CARGO_CHECK_FAIL` / `LINK_FAIL` (with i386 PE-decoration hints on undefined
  symbols — `_Foo@N` = stdcall, `@Foo@N` = fastcall, `_Foo` = cdecl) /
  `RESTAGE_FAIL`. The classification tells you *which layer* broke without
  reading the log.
- arm64 automatically re-stages into `ramdisk.img`/`boot.img` (the trap that
  silently boots a stale kernel otherwise).

### `smoke --arch X [--allow-stale] [--repeat N] [--until M] [--fail-on RE] [--tripwire CFG] [--timing] [--no-net] [--nvme] [--ladder] [--attach-on-fail]`
**The verdict front door.** Staleness preflight, then boot the real media via
the same `QemuVM` the pytest harness uses (slots, reaper, lifetime cap, live-log
all included), then auto-triage on failure.

- **`--attach-on-fail`** keeps a FAILED boot's VM running, with a gdbstub, instead of
  tearing it down, and prints its run-id (also the `attach` stage and `summary.json`
  `attach`). It is handed to the debug toolkit: `./vibeos-cli gdb inspect <run-id> bt 30`
  (windows-host), `gdb status`, and `gdb stop <run-id>` when done; `ps`/`kill` list it as
  `smoke --attach-on-fail`, owned by your session, reaped at the usual lifetime cap.
  `serial.log` is a snapshot from the moment of failure (the live serial was the smoke
  process's socket). With `--repeat N` the loop stops at the first kept failure. A pass,
  a launch failure or a harness exception still tears down as normal.

- **`--arch amd64-bios`** boots the same amd64 media through SeaBIOS (legacy BIOS,
  `freeldr.sys`) instead of OVMF, with the ISO on a USB stick (xHCI) as a Libreboot
  machine would boot it. Every gate that includes amd64 runs it as the
  `smoke:amd64-bios` lane. `VIBEOS_QEMU_BOOT_TRANSPORT=usb-ehci|ide-cd|usb-storage`
  picks the boot device on any x86 arch. See `docs/engineering/bios-boot.md`.

- **`VIBEOS_QEMU_LOADER_FAT=1 pytest tests/qemu/test_loader_fat.py --arch amd64-bios`** boots
  FreeLdr from a FAT12, a FAT16 and a FAT32 hard disk, as far as its menu. The smokes boot from CD,
  so nothing else runs these boot sectors. Every gate that includes amd64 runs it as the
  `loader-fat:amd64-bios` lane, and keeps each disk's text screen in the lane's folder.
- **`VIBEOS_QEMU_NOLOGON=1`** (live CD) boots with the `/NOLOGON` option: no user is logged on
  and the shell runs as SYSTEM, as every live CD boot did before the logon became the default.
  Use it when the logon itself is what is broken. The run fails (`WRONG_LOGON`) if a user is
  logged on anyway. Every gate that includes amd64 runs it as the `smoke:amd64-nologon` lane.
  On a real machine, add `/NOLOGON` to the `Options=` line in the media's `freeldr.ini`.
  A payload with `also_without_logon: true` under `test:` in its `payload.yaml` boots a second time
  this way (stage `payload-nologon`), for the part of it that only SYSTEM can run. Either boot failing
  fails the run. As Administrator the payload prints `NOT RUN as this user` for that part; in the boot
  without a logon that line is a failure.
  `conformance` run this way fails on ObSecurity: 14 of its checks expect a logged-on
  administrator. That is how every live CD boot was before, not a new bug; the baseline holds the
  result with a logon (697 pass, 0 fail).

- **`--gic 3`** (arm64) boots QEMU virt with a GICv3 and an ITS (`VIBEOS_QEMU_GIC=3`;
  the default is the GICv2 the Pi 4 has) and FAILS the boot (`GIC_NOT_V3`) unless the HAL
  prints `[GIC] GICv3: distributor`, and with `--nvme` (`GIC_NO_ITS`) unless an ITS came up
  for MSI-X (`[HAL] GICv3 ITS: N of M up`, N at least 1). With `--smp N` it also carries the
  IPIs, which are `ICC_SGI1R_EL1` writes there instead of GICD_SGIR, and the ITS spreads
  each device's messages across the CPUs.

- **`--smmu`** (arm64) puts an SMMUv3 in front of the PCI root complex
  (`VIBEOS_QEMU_SMMU=1`, `iommu=smmuv3`) and FAILS the boot (`SMMU_NOT_BYPASSED`) unless the
  HAL found it in the IORT and reports it passing DMA through untranslated (no vibeos
  driver knows about an IOMMU). With `--gic 3 --nvme` the ITS's DeviceIDs then come through
  the SMMU's own IORT mapping.

- **`--nvme --tripwire NVME_LOSE_COMPLETION=<n>`** has nvme.sys throw its n-th I/O
  completion away, so that command hangs, and FAILS the boot (`NVME_NOT_RESET`) unless
  the driver reset the controller 30 s later, failed the command back and the retry
  succeeded (`NVME_AFFINITY=<mask>` likewise sets the controller's interrupt Affinity
  Policy, which the HAL must honour).

- **`--nvme --tripwire NVME_FAIL_START=1`** has nvme.sys connect its messages and then
  fail START, and FAILS the boot (`NVME_NOT_RELEASED`) unless the driver disconnected,
  pci.sys turned MSI-X off at REMOVE, and the PnP manager gave every message vector back
  to the HAL (`[PNP] message interrupts: N back to the HAL, 0 refused`). Nothing else in a
  boot removes a device.

- **`--cpu <model>`, `--headless`, `--boot-nvme`** (arm64) shape the machine like a
  Graviton instance: a Neoverse core (`neoverse-n1`/`-v1`/`-n2`, `VIBEOS_QEMU_CPU`),
  no display device so UEFI hands over no GOP (`VIBEOS_QEMU_HEADLESS=1`; FAILS
  `NOT_HEADLESS` unless sysfb ran on its in-memory frame), and the boot image on an
  NVMe namespace as EC2's root volume is (`VIBEOS_QEMU_BOOT_NVME=1`; FAILS
  `NVME_BOOT_DISK_NOT_SEEN` unless nvme.sys published it). More vCPUs than host CPUs
  stretch the silence watchdog to 15 minutes: UEFI goes quiet that long under TCG.

- **`--smmu --tripwire SMMU=TRANSLATE`** (arm64) drives the SMMUv3 for real instead of
  bypassing it, and FAILS unless it translated (`SMMU_NOT_TRANSLATING`), every started
  device's stream was attached (`SMMU_NOT_ATTACHED`), and nothing faulted
  (`SMMU_FAULT`). Add `NVME_BAD_DMA=<hex>` and nvme.sys aims one Identify there: the
  boot then FAILS (`SMMU_MISSED_BAD_DMA`) unless the SMMU faulted it. nvme.sys is
  DMA-remapping compatible, so with `--nvme` its controller must get a domain of its
  own (`SMMU_NO_DOMAIN`) that reaches only what its DMA adapter maps. Add
  `NVME_STRAY_DMA=1` and it aims an Identify at a RAM page it never mapped: FAILS
  unless the page came back untouched (`SMMU_STRAY_DMA_LANDED`) and the SMMU faulted
  it (`SMMU_MISSED_STRAY_DMA`). The identity map would have let that write land.

- **`--gic 3 --nvme --smp <n> --tripwire ITS_MISSTEER`** (arm64) binds every LPI one
  CPU over from the one it is handed out for, so only the ITS's MOVI, when the driver
  connects the interrupt, gets it delivered where its interrupt object is. FAILS
  (`GIC_LPI_NOT_MOVED`) unless an LPI was moved; the `--nvme` checks still prove its
  interrupts arrive.

- **`--xhci [msix|msi|line]`** (any arch) attaches the USB rig's `qemu-xhci`, keyboard and
  mouse (`VIBEOS_QEMU_XHCI=1`), interrupting by MSI-X (the default), plain MSI or its line
  (`VIBEOS_QEMU_XHCI_MSI`), and FAILS the boot unless usbxhci ran (`XHCI_NOT_ENGAGED`), the
  keyboard enumerated, which takes transfer interrupts (`XHCI_NO_TRANSFERS`), and usbport
  took a message (`XHCI_NOT_MSI`) or the line (`XHCI_NOT_LINE`) as asked. With `msi`,
  `--tripwire XHCI_MSI_MESSAGES=<n>` asks for a multiple-message MSI block of n, and the
  boot FAILS (`XHCI_MSI_BLOCK_SHORT`) unless pci.sys enabled exactly that many.

- **`--nvme-bridge`** (arm64, implies `--nvme`) puts that controller behind a PCIe root
  port, on bus 1 (`VIBEOS_QEMU_NVME_BRIDGE=1`), as a server's devices are, and FAILS the
  boot (`NVME_NOT_BEHIND_BRIDGE`) unless the PnP manager started the root port as well as
  the `--nvme` checks passing: config space past bus 0 (the HAL's ECAM from the MCFG),
  pci.sys driving the bridge's bus, and the requester ID of a device off the root bus.

- **`--nvme-segment`** (arm64, implies `--nvme`) puts that root port and controller on a
  `pxb-pcie` expander whose buses start at 0x80, and sets the `PCI_SEGMENT_SPLIT`
  tripwire: the HAL then presents those buses as PCI segment 1 (QEMU has only one),
  publishes its root bus, and routes its MSIs and DMA by segment 0's IORT entry, which
  is where they really go. FAILS (`NVME_SEGMENT_NOT_PUBLISHED`) unless segment 1's root
  was published, then as `--nvme-bridge`: what a Graviton's second root complex takes.

- **`--nvme`** (any arch; the default for `amd64-bios`, which is the OptiPlex 9020's
  stick + NVMe drive, opt out with `VIBEOS_QEMU_NVME=0`) attaches a QEMU `nvme`
  controller with one 64M MBR+FAT16 namespace (`VIBEOS_QEMU_NVME=1`) and FAILS the
  boot (`NVME_NOT_ENGAGED`) unless nvme.sys prints
  `[NVME] controller 0: namespace 1 published as a disk`, (`NVME_NOT_MSIX`) unless its
  MSI-X messages connected (`[NVME] controller 0: MSI-X: `; it would otherwise work on its
  pin and hide the break), (`NVME_POLLING`) unless a completion arrived by interrupt
  (`[NVME] controller 0: interrupts working`), (`NVME_NOT_QUEUED`) unless its self-test
  read had at least two commands in flight at once, and (`NVME_BOUNCED`) unless that read
  moved by DMA to the reader's pages rather than through the bounce buffer: one command at
  a time, or every byte copied, still works, so neither would otherwise fail a boot. The net
  suite never inherits the knob: QEMU's nvme device blocks the `savevm` it takes.
  `VIBEOS_QEMU_NVME=1 pytest tests/qemu/test_nvme.py --arch <a>` goes further: the
  desktop copies the namespace's file and the host reads the copy back.

- **Net suite (amd64) runs by default** and folds into the verdict — a netstack
  regression turns the smoke red like any other, never hidden. It is a *second
  full UEFI boot* (the virtio-net config), kept separate from the plain boot so
  the desktop-reach North Star stays free of slirp/hostfwd flake; that isolation
  is why it's an extra boot. `--no-net` skips it for fast local boot-only
  iteration (an escape hatch, not the gate default).
- **`--payload P --payload-only` boots once.** A plain `--payload` run boots to the desktop,
  checks that boot, and boots again to run the payload. With `--payload-only` the payload's
  boot is the only one, and it gets every check the first would have had: the desktop
  marker and `shell ready` (by the time the boot ended, not later), bugchecks, panics,
  kernel assertions and the device checks over the whole run, the stuck-thread counts, and
  the `LAUNCH_FAIL` / `HANG_TIMEOUT` classes a retry depends on (`payload_boot.rs`). There is
  no desktop screenshot. The gate's payload lanes run this way.
- **Early-hang watchdog:** a boot that emits serial then goes fully silent past a
  safe threshold (`ArchConfig.hang_silence_seconds` — 120s x86 / 240s arm64) is
  declared WEDGED and fails *fast* instead of burning the full `boot_timeout`
  (saves ~4–5min on a genuinely wedged arm64/x86 boot). A slow-but-progressing
  boot keeps emitting, so it is never false-tripped.

- **Hard-fails on stale or missing media** — it will *not* silently boot the
  wrong binary. If you're bisecting and *want* the current media regardless, pass
  `--allow-stale` (you'll get a loud WARN). Otherwise: `build` first.
- `--like RUN_DIR` reproduces an earlier boot's conditions. Every smoke records its
  guest-visible knobs (smp, devices, payload, tripwire, memory, net) and the identity of
  the media it booted as `invocation` in summary.json; `--like` applies each knob the
  command line leaves unset, prints every one it took and every one that differs (an
  explicit flag wins), and refuses (`MEDIA_MISMATCH`) when the media was rebuilt since.
  RUN_DIR may be a gate lane folder (`<gate>/smoke-amd64-bios-a1`). Use it to re-run a
  gate failure: a plain `--repeat 6` of a gate's `--smp 2` 0x19 boots ONE vcpu and goes
  green. A run older than the record is read from its QEMU argv (smp, nvme, `-m`), and
  says its other knobs are unknown.
- `--repeat N` runs N independent boots sequentially to characterize a flake; a partial pass
  (`0 < pass < N`) is reported `FLAKY` and counts as **FAIL** — a flake is a real
  signal, not green.
- Each `boots[]` entry in `summary.json` includes `timings`: total wall time,
  start, marker watch, desktop settle, and stop. Start also exposes accelerator
  resolution, admission wait, launch-lock wait, and preparation (media plus process
  launch). These components overlap: preparation and waits are part of start;
  total includes all phases. Compare identical smoke options and successful boots.
- **`--ladder` — the WoW64 probe guests, which a plain smoke CANNOT see.** They
  are spawned by winlogon *after* explorer, i.e. after the desktop marker this
  boot already matched, so the ordinary `smoke`/`gate` stops watching before the
  first guest runs. A guest can therefore be RED on one arch indefinitely with
  every gate green — that is not hypothetical, `selfmod32.exe` exited `0xBAD9`
  on amd64 for a day (read-only livecd volume vs. arm64's writable ramdisk) and
  nothing reported it. `--ladder` keeps draining serial after the marker until
  all nine guests report, and **fails the boot** on a wrong or missing verdict.
  Run it on **both** 64-bit arches after touching a ladder guest, `wow64.dll`,
  or a marshaller. arm64 needs media built with `VIBEOS_FEX=1`; a boot with no
  guests staged is reported `LADDER_NOT_STAGED` with the build recipe rather
  than as a regression. Expected-verdict table and rationale:
  `tests/qemu/cli/ladder.py`. `VIBEOS_LADDER_ONLY=hello32,thread32` grades just those guests and
  stops once they report (the gate's one-CPU arm64 boot). Bounded extra watch — with the flag off, the boot
  path is unchanged.
- `--until` overrides the success marker (default: the arch's boot marker
  `[EXPLORER] _tWinMain entered`, on **all three arches**); `--fail-on RE`
  aborts at the first match of a hard-failure regex.
- **Green requires `shell ready`, not just the boot marker.** After the marker,
  the settle-window serial is scanned (not discarded): a BugCheck / Rust panic
  / kernel debugcon `PANIC:` during settle fails the boot, and `shell ready`
  must follow the marker (else `SHELL_NOT_READY`). A custom `--until` skips the
  shell-ready requirement (early-marker debug boots).
- On failure it captures a screenshot + debugcon triage, classifies
  (`RUST_PANIC` with file:line — including kernel panics that only reach
  debugcon / `BUGCHECK 0xNN` / `HANG_TIMEOUT` with a slow-vs-wedged
  characterization + census/lockdep wedge self-confirmation / `FAIL_MARKER` /
  `SHELL_NOT_READY` / `KNOWN_FLAKE`), and symbolicates the faulting PC via the
  offline index. All in the summary — no manual objdump round-trip.
- On a green boot, kernel `[CENSUS] STUCK` / `[LOCKDEP]` self-reports surface
  as a `health` WARN stage (+ `census_stuck` in summary.json) — the
  "boots green but threads are silently parked forever" signal, trendable
  across runs.
- Every smoke boot owns `<run-dir>/bootN/serial.log` (zero-based), including
  `--repeat` runs. `summary.json` lists all results under `boots`; its top-level
  serial archive selects the first failure, or first success if all passed.
  Use those paths for live observation and evidence, not the legacy per-arch log.
- **`VIBEOS_QEMU_HOSTILE=all` (amd64) boots a QEMU stripped down to what a 2018+
  mini PC gives you**, so real-hardware bugs show up at smoke speed. Or name the
  hazards to bisect, e.g. `VIBEOS_QEMU_HOSTILE=q35,serial`:
  - `q35`: ICH9 chipset, AHCI boot media, HPET.
  - `cpu`: `-cpu max`, so TCG enforces the CPU's features.
  - `nops2`: no i8042; input only through USB HID on xHCI.
  - `novga`: GOP from ramfb only.
  - `mem`: 6 GiB.
  - `serial`: no COM1; the console UART sits at I/O 0x5000, named only by an
    injected ACPI SPCR, the way AMT serial-over-LAN or a BMC is on a real PC.

  All of them, plus `VIBEOS_QEMU_SMP=4`, boot green as of 2026-10-03. Opt-in, not
  in the gate. `vibeos-cli gdb start amd64` honours the same knob.

  arm64 takes the same variable, with the ways a Raspberry Pi differs from
  QEMU's default virt (`all` applies them too):
  - `a76`: `-cpu cortex-a76`, the Pi 5's core (ARMv8.2: PAN and friends enforced).
  - `el2`: firmware hands off at EL2, as both Pis' UEFI do, so the loader's drop
    to EL1 runs.
  - `mem`: 6 GiB. This is what caught the 4 GiB Pi 5's silent hang (nonpaged
    pool sizing underflow).

  `a76,el2,mem` boots green on arm64 as of 2026-10-04. amd64 `mem` sees only
  4 GiB until the roadmap's "amd64 RAM above 4 GiB" bug is fixed.
- A payload run that hangs leaves the guest's RAM behind (an ELF of ~550 MB under
  `/mnt/c/temp/vibeos-hang-ram/<worktree>/`; the run's `guest-ram.txt` names it, the
  newest five are kept). `VIBEOS_CRASH_RAM=1` does the same after a bugcheck, for a
  crash whose cause is in a structure and not on the serial line. Copy the image and
  the binaries of that build away before the next build. `VIBEOS_HANG_RAM=0` turns
  both off, `VIBEOS_HANG_RAM_DIR` moves them.
- `--tripwire "KD=KDBG"` (amd64) boots with the kernel's built-in debugger on: it stops at a
  breakpoint, at a fault nobody handles and at a BUGCHECK, with a prompt (`kdb:>`) on the serial
  line. The smoke answers every prompt with `cont`. With `KD=KDBG KD=BREAK` the boot stops once
  on purpose, the smoke types `smoke_checks::DEBUGGER_COMMANDS` and a `debugger` stage grades
  the answers. Nothing else turns it on; an installed system can, with the boot option `/KDBG`.
- `--tripwire "SPECIALPOOL=Gla5"` arms per-boot kernel debug knobs via QEMU
  fw_cfg (no media rebuild; kernel side `ntoskrnl-rust/src/tripwire.rs`) —
  special pool turns silent pool corruption into an immediate symbolicated
  bugcheck at the corrupting store. The `special-pool` stage says what it did
  not cover. Full recipe: field manual §9.18. A word the kernel doesn't know, or can't act on,
  fails the run (`TRIPWIRE_REFUSED`) and the message lists the words there are. Loader options
  such as `/NETSTACK=NDIS` aren't tripwires.
- `--tripwire "BADCLOSE=1"` prints a `[BADCLOSE]` line with the process, the handle and the
  caller's stack (module+offset) for every close of a handle that isn't open, from the kernel and
  from 64-bit and 32-bit programs. Such a close can hit someone else's handle once the number is
  used again.
- `--tripwire "POOLFAIL=Gla4/50"` makes every 50th allocation of pool tag `Gla4` (win32k's
  regions) fail, from the pool or a paged lookaside list, to see how its owner copes. The
  serial log counts them: `[POOLFAIL] failure 3, allocation 150`.
- `--timing` stamps every live-log serial line with elapsed seconds
  (`VIBEOS_SERIAL_TIMESTAMPS=1`, serial_client.py tee — never touches the
  marker-matching buffer) and prints a boot-phase report after the boot:
  phase table (firmware → freeldr → kernel → SMSS/csrss → explorer), the
  largest silent gaps, and per-file freeldr load throughput (the `[FLDR]`
  stamps from `boot/freeldr/freeldr/ntldr/winldr.c`, enabled by the
  `Debug=` line in `boot/bootdata/livecd.ini`). Standalone analyzer:
  `python3 tools/boot_phase_report.py <run-dir>/boot0/serial.log
  [--sizes build-<arch>]`. This is how the 27s freeldr silent gap and the
  5s menu-countdown tax were found (docs/engineering/
  performance-investigation.md).

### Windows media cache and cleanup

Windows launches automatically reuse content-addressed, read-only media across
worktrees. Every launch hashes its source; a per-run hard link pins the cached
image. Writable firmware variables and scratch disks remain private. Cold fills
use small buffered writes to avoid DrvFS allocation failures. The cache retains
up to 2 GiB plus media pinned by active runs; no opt-in is needed.

`./vibeos-cli windows-cleanup --dry-run` reports abandoned staging paths;
`./vibeos-cli windows-cleanup` removes them. Smoke, gate, farm, and debug launches
also sweep automatically, at most once every five minutes. Cleanup recognizes
only tool-owned paths older than one hour, protects live Linux owners and media
referenced by Windows QEMU command lines, and refuses deletion if Windows process
inspection fails. It shares the launch lock so it cannot race a new launch.
Completed runs still remove their own staging immediately. The sweep recovers
leftovers after interrupted runs and retires old unpinned cache entries.

Each boot directory contains `<arch>_launch.json` (actual backend, accelerator,
argv, admission and preparation timings) and `<arch>_qemu.stderr.log`. Stderr is
a file, so an undrained pipe cannot stall QEMU or hide a host crash. TCG remains
the default accelerator; WHPX is opt-in pending a green network suite and a
measured workload improvement.

### `farm [--arches L] [--boots N | --minutes M] [--tripwire CFG]` / `farm-report [--since TS] [--sha S]`
**The flake farm** — soak independent boots (parallel worker per arch; the
hostlock CPU-lease pool is the throttle) into a durable corpus at
`~/vibeos-flake-farm/corpus.jsonl`: one JSONL record per boot with verdict,
classification, stop code, the self-symbolicating bugcheck banner lines,
tripwire arming, sha and duration; failure artifacts are copied out of
reboot-volatile `/tmp`. `farm-report` clusters failures into ranked
`(arch, classification, stop code, top symbol)` families with sample paths —
a 1-in-50 flake becomes overnight statistics instead of lore. Canonical
overnight soak: `farm --arches amd64,arm64 --minutes 480 --tripwire
"SPECIALPOOL=*"`. Staleness-gated like smoke.

**`farm --payload NAME` soaks a payload instead of a bare boot.** Every boot runs
`smoke --payload NAME`'s own stage (the suite boots its VM), so a failure is
classified the way smoke classifies it — a `BUGCHECK` the payload provokes is a
`BUGCHECK`, anything else unclassified is `PAYLOAD_FAIL` — and the stop code and
faulting symbol come from the payload's serial, so `farm-report` families a
1-in-20 netstack 0xA under one payload like any boot failure. Each record carries
`payload`. A payload the arch cannot run is refused before the first boot.

**`--workers N` and `--polite`.** `--workers N` runs N boot loops per arch on one shared
`--boots` budget (each record carries `worker`; `farm-report` pools them into one rate per
arch), and each boot still takes a broker permit, so N workers mean at most N permits for
that arch. `--polite` asks before every boot, per worker. Read its output by the closing
tally (`polite: yielded K checks (about M min)`), not by counting lines: a worker prints
`polite: yielding: <reason>` only when its reason CHANGES, so one line can stand for many
consecutive checks (a 20-minute 2-worker soak printed 5 lines for 8 yields).

### `flake-report [--days N] [--arch A] [--source smoke|conformance] [--min K] [--json]`
**Which fleet failures are flakes.** `farm-report` reads only `farm` soaks; the fleet
runs `smoke`/`gate`/`conformance`, so this reads the durable ledger (every run) plus the
preserved evidence under `~/vibeos-flake-farm/` (history from before ledger rows carried
signatures). Each failure is reduced to a signature (`BUGCHECK 0x1E post-marker @ fn`,
`HANG_TIMEOUT wedged | <last serial>`, `assert File.c:N`, the payload/ladder that failed),
then graded at the commit it was seen on: **FLAKE** = present in one run and observed
*absent* in another at the same commit; **DETERMINISTIC** = present in every observing run
(n≥2); **UNGRADED** otherwise. A run only counts as absence if it could have seen the
failure (a lost boot says nothing about an assertion it never reached). Dirty-tree runs
are listed separately and never graded, because their commit does not name the code. The
evidence pointer says so when it pointed into `/tmp` and is gone.

### `stress --arch A [--profile LIST] [--repeat N] [--shift S] [--smp N] [--cores C] [--timeout-scale F] [--sample-pcs SECS] [--until MARKER]`
**Reproduce "host load" as named mechanisms** — not a gate stage. "It only fails
under load" bundles three different things, and a loaded host is a bad instrument
because it changes all three at once. `stress` boots the same media through a matrix
of one-knob profiles and prints the failure rate per profile; the matrix is the
diagnosis:

| profile | knob | a failure here is |
|---|---|---|
| `baseline` | none | a bug (or stale media), not load |
| `slow-cpu` | `-icount shift=N,sleep=off` (`VIBEOS_QEMU_ICOUNT_SHIFT`): guest clock advances 2^N ns per instruction whatever the host does | a guest-side timeout: the guest sees ~20 min pass during a 40 s boot |
| `lockstep` | `-smp 2` + single-threaded TCG (`VIBEOS_TCG_THREAD=single`) | a cross-CPU race, now with a stable interleaving to debug under |
| `starved-smp` | `-smp 2` MTTCG, QEMU pinned to one host core | the "host load" race: the scheduler preempts a vCPU mid-critical-section |
| `tight-clock` | harness budgets ×0.5 (`VIBEOS_BOOT_TIMEOUT_SCALE`) | a healthy boot crossing the wall clock — fix the budget, not the OS |

A profile that could not be applied (nothing pinned, UP kernel on an SMP profile)
is reported `NOT_APPLIED`, never green. Rows land in `<run>/rows.jsonl` with the
same evidence fields as `farm`; failures keep their artifacts. The three env knobs
work on their own too (`VIBEOS_QEMU_ICOUNT_SHIFT=7 ./vibeos-cli smoke --arch amd64`)
and `slow-cpu`'s icount is what `rr record` needs, so a flake caught under it can be
replayed under GDB. Exit 1 when any cell failed. Its first run (2026-10-09, amd64,
one boot per profile) already named one: `slow-cpu` turned the `[SEH-USER]` boot
self-test red with `child exit=0x103` — sehtest waits 60,000 guest-ms for its child
(`WaitForSingleObject(pi.hProcess, 60000)`), and under `shift=7` that budget is gone
before the child finishes; the other four profiles, including a 534 s boot pinned to
one core, were green. A starved `-smp 2` boot later failed it the same way with the
child's correct exit code already set, so the budget is now 300,000 ms and a timeout
prints `(wait TIMED OUT)` rather than passing for a broken filter.

**`--until MARKER` reaches a payload's window.** Each boot ends at its success marker,
by default the arch boot marker: the desktop, before any startup payload has run. A
payload's own done line (`--until "[TEBSWITCH] done"`, on media built with that payload)
keeps every boot running through the payload, so a payload-side race can be starved too.

**`--sample-pcs SECS` profiles a SLOW boot**, which a hang capture cannot: a slow boot
is spread over thousands of instants, none of them stuck. Every SECS it reads
`info registers -a` over the harness's own QMP (under `QmpClient.lock`) and records
each vCPU's PC, its x86 `HLT=` flag (idle vs spinning), the frame-pointer chain and a
48-word stack scan; afterwards it ranks where non-halted vCPUs were found and their
likely callers (`<run>/pcsample.txt`, raw rows in `boot0/pcsamples.jsonl`). The env
form `VIBEOS_QEMU_PC_SAMPLE=0.5` works under any boot. A sample is where a vCPU was
FOUND, not a cycle count: a vCPU the host descheduled reports where it was parked,
which under starvation is the point. First use (2026-10-09): the 534 s `starved-smp`
boot is the amd64 TLB-shootdown protocol — 92.5% of busy samples in `ki_tb_shootdown`,
split between the ack-wait (`KiTbFlushWaitCount`) and the sender lock
(`KiTbFlushLock`). Two vCPUs on one host core pay a host timeslice per round trip,
because `pause` does not yield under TCG; one vCPU pinned the same way boots in 70-111 s.

### `gate [--arches i386,amd64,arm64] [--retries N] [--no-build] [--clean] [--no-net]`

The source-scanner suite runs **once in two disjoint partitions**. Five audited
Rust-source checks start with the builds (`source-early`); all other checks wait
for the build matrix (`source-deferred`) so generated inputs belong to this
worktree. New scanners default to deferred. Children report executed inventories,
and the parent rejects missing/incorrect coverage. Standalone `--scope source`
still runs the whole source suite. Cargo-link, committed-drift, binary and
cohab guards remain per architecture. After the last build, `--scope store-owners` reads every
artifact-store reference once for all architectures and fails if the lint has one on file under
a wrong owner. A push stamp requires it, the shared source
result and every requested architecture's guards, as well as the other gate stages.
The underlying `check --scope source-early --strict`,
`check --scope source-deferred --strict`, `check --scope source --strict`,
`check --scope store-owners --strict` and `check --scope arch --strict --arch X` commands are explicitly partial diagnostics,
not standalone full checks. They cannot combine with `--only` or baseline updates;
ordinary `check --strict --arch X` still runs both partitions.

**The parallel pre-land verdict** — the North Star "gate ×3 (all arches green)"
done concurrently instead of by a serial human loop. It submits every arch's build
concurrently (`--no-build` to skip), sharing compiler/linker execution slots, then launches each arch's
smoke as soon as its own build finishes. A lane that fails retryably gets up to
`--retries` (default 2) fresh attempts, one at a time, and passes on the first green.
A rerun starts as soon as the attempt before it failed, beside the lanes still running,
unless load itself is the cause: `HOST_STARVED` always waits for the other lanes to end,
and `NET_FLAKE` and a slow `HANG_TIMEOUT` keep their last attempt for then
(`gate_run::retry_waits`). Retry-eligible: a *documented*
flake (`KNOWN_FLAKE` / `FLAKY`), an environment failure (`LAUNCH_FAIL`), a serial line
that broke while QEMU ran on (`SERIAL_LOST`: QEMU's own copy of it was no help either, and
nothing before it shows a crash; repeated once, a second break stays red), a payload whose
only extra failed checks have a `repeat <suite> <subtest> <file>:<line> <roadmap title>` row in its
ratchet and whose other failed checks are all in the `steady` row beside it (`KNOWN_FAULT`; repeated
once, a second red stays red; the `known-faults` stage names both runs and how often that check has
needed a repeat, counted from the gates' lines in `vibeos-ledger.jsonl`), or a
`HANG_TIMEOUT` that smoke characterized as **slow/contended** (serial still
flowing at the deadline) with **no** kernel census/lockdep wedge self-report.

- **A fresh regression is never retried.** `BUGCHECK` / `RUST_PANIC` /
  `FAIL_MARKER` / `SHELL_NOT_READY` / `STALE_MEDIA` / `UNKNOWN` — and a
  HANG_TIMEOUT that went **silent** (wedge-shaped) or that the kernel's own
  `[CENSUS]`/`[LOCKDEP]` instrumentation confirmed — fail the arch immediately;
  retrying a regression away is exactly what the North Star forbids. (The old
  blanket HANG_TIMEOUT retry dated from the native-KVM contention era and let a
  ~50% service wedge pass a 3-attempt gate ~87% of the time.)
- **The build broker puts the landing gate first too.** Compiler and linker
  processes are admitted by `tools/host-jobs` (18 CPU slots on a 24-vCPU box, link
  cap 4). A landing gate (`VIBEOS_JOB_CLASS=integration`) ranks ahead of a
  lane's own `build` (`interactive`), and while any gate job is present the top half
  of the slots are gate-only (`VIBEOS_HOST_JOB_LAND_RESERVE`, default slots/2, 0
  disables it). In return, while a lane job waits that could start, the gate leaves
  lanes 2 of the 18 slots (`LANE_FLOOR`), so a lane is delayed by a gate, never
  starved; ageing to top rank after 120 s does not do that, because a gate's own
  tickets still sort first. Before 2026-10-09 the order was the reverse, and a gate that took
  530 s on a quiet host took 1500-2100 s whenever 15-20 lane builds overlapped it —
  which the whole queue then paid per landing (submit-to-verdict median 39 min).
- **Builds and source lint share memory admission.** The same broker reserves
  estimated memory before granting a CPU slot: C/C++ compilation starts at
  512 MiB, Rust compilation (including artifact-store executors) at 4 GiB, links
  at 2 GiB (Rust compiler links retain 4 GiB), and source lint at 6 GiB.
  Linter bootstrap also reserves 6 GiB and runs Cargo with one job. Standalone
  direct binary invocations and artifact-only checks are outside this source-lint
  admission path.
  The default budget is host RAM minus headroom (one eighth of RAM, capped at
  8 GiB); finite cgroup v2 ancestor limits reduce usable RAM and availability.
  Cgroup availability credits clean inactive file pages as reclaimable cache,
  excluding dirty/writeback pages; host availability remains an upper bound.
  Admission requires both space in the reservation budget and current available
  memory for outstanding, not-yet-consumed reservations plus headroom. These are
  soft estimates, not allocation limits; running processes are never suspended
  or killed. Other programs can still consume memory after admission.
  Use the same policy across lanes: `VIBEOS_HOST_MEMORY_MIB` sets the total
  budget, `VIBEOS_HOST_MEMORY_HEADROOM_MIB` sets headroom, and
  `VIBEOS_HOST_JOB_MEMORY_MIB` overrides the current command's estimate.
  The strictest queued policy applies. A request larger than its own budget
  fails before execution. After 120 seconds a memory-blocked job stops smaller
  jobs backfilling behind it, allowing active reservations to drain. CPU width is
  different: a `--cpus N` ticket waits 120 seconds for all N slots, then takes what is
  free (at least one) rather than blocking the queue. The command sees the granted
  width through `@HOST_JOB_CPUS@` and `VIBEOS_HOST_JOB_CPUS`.
  Older brokers cannot enforce this policy for their own commands; new brokers
  conservatively account for old tickets and recheck grants before execution.
- **Memory observations live beside the shared job queue.** `host-status` shows
  reservations, availability, headroom and the `job-metrics.jsonl` path under
  `VIBEOS_HOSTLOCK_DIR` (default `/tmp/vibeos-qemu-locks/host`). The log records
  command/owner, queue and execution duration, exit code, 100 ms process-tree RSS
  samples, kernel `wait4` peak RSS, CPU time, and host memory PSI before/after.
  Each record also names its memory-profile key and the profile before/after the
  run. That log turns over in minutes on a busy fleet, so `job-metrics-kept.jsonl`
  beside it keeps, for about a week, every job that is not a per-unit compile/link (lints,
  rust jobs, tests, gate checks) and any per-unit job that moved an existing profile
  materially (by 128 MiB and a quarter). A move that large can be traced to the run,
  tree and argv that wrote it; the hair-shifts of every lane re-recording a shared
  unit key are left to the main log, or they fill the kept one in minutes.
  A cached request whose daemon side was seen compiling (`cache_observation`
  worker/exited/none_long) is kept too: those are the server-side rustc peaks.
  RSS samples may miss short peaks and double-count shared pages; `wait4` is
  the largest-process high-water mark, not a simultaneous tree peak. Local sccache
  workers are discovered on the configured sccache endpoint, matched through an
  exact per-request environment marker and charged by their own VmHWM (a worker's
  peak survives between 100 ms polls) on top of the client tree's RSS. The shared server
  itself and remote workers are excluded. `cache_worker_pids` reports how many worker
  PIDs matched; `cache_worker_exited` counts candidates that refused their environment
  because they were exiting; `cache_scan_denied` counts live ones that refused it.
  `cache_observation` names what a cached request showed: `worker`, `exited`,
  `none_short`, or `none_long` (no worker although it ran ≥300 ms, long enough that a
  miss would have been seen). A hit runs no worker, so `none_long` near zero means
  unmatched requests are hits or short misses. No compile-time read of the marker is
  allowed (`scan_cache_key_env`): it would enter sccache's key. Discovery starts after
  100 ms so short cache hits avoid scanning the process table. A command's learned
  profile (peak plus 25% and 64 MiB, at least 256 MiB) replaces its kind's
  conservative default (lint 6 GiB, rustc 4 GiB, link 2 GiB) in both directions,
  except for `cargo` and rustc commands, where it can only raise the default:
  their compiler may run in an sccache server the sampler cannot attribute.
  For a `--cpus` job the peak belongs to the width it ran at: it ages out after five
  runs that started at least that wide, or a week, so narrow runs never lower what a
  wide or growing run reserves (`memory-profiles/.wide/`, `profiles.rs`).
  Profiles use command arguments and working directory with the worktree root
  normalized (`VIBEOS_JOB_REPO`, else the cwd's enclosing `.git`), and per-run
  temporaries (`--basetemp`) dropped, so a command learns once for the whole
  fleet. A profile unused for 7 days is pruned. Memory history is advisory, not
  a build artifact. Metrics rotate
  at 64 MiB, retaining one previous file. Compiler exit wakes the sampler
  immediately, so short jobs do not wait for the next 100 ms sample.
- **Measure builds and lint together with `build-bench`.** For example,
  `./vibeos-cli build-bench --arches i386 amd64 arm64 --repeat 2` runs the build
  matrix alongside early source checks, then runs deferred source and architecture
  checks after the artifacts exist. Add `--clean` for clean build outputs; it does
  **not** clear shared compiler caches, nor the cell cache (`VIBEOS_CELL_CACHE=0`). Clean times
  from before 2026-12-24 left about 700 cells an arch unbuilt. A clean committed tree is required, and
  input changes fail the benchmark. This measures resource use, not boot correctness.
  Summaries and per-child artifacts live under `.cache/build-bench/` by default
  (`--output` selects a new summary path). Independent `/proc` samples stream every
  200 ms to JSONL with host memory, OOM counters and CPU/memory/I/O PSI. Compare
  elapsed times and minimum available memory with the recorded build policy,
  environment and cache statistics in child build summaries. Host samples include
  other lanes; repeat on comparable host load before claiming a speedup.
- **Concurrency is safe to over-submit.** Each smoke is a `vibeos-cli smoke`
  subprocess that self-throttles on the host boot-CPU pool (`hostlock` `bootcpu`,
  capacity-derived — 8 on a 24-vCPU box, was a flat 4) and the global QEMU cap
  (16); the per-arch serialize cap is bypassed on the default windows-host TCG
  backend, so same-arch retries run in parallel too. **Half that pool is reserved
  for landing**: boots under a landing gate (`VIBEOS_JOB_CLASS=integration`)
  queue separately and take the reserved permits first; every other boot — a lane's
  own smokes, payloads, sweeps — fills only the rest, so the job that unblocks the
  fleet never waits behind it. `VIBEOS_LAND_BOOT_RESERVE` resizes it (0 disables);
  `host-status` shows it.
- **A VM also waits for memory on Windows.** Its QEMU takes the guest's memory and about
  1.6 GiB more from Windows, not from WSL, so with its place taken it starts only if 4 GiB
  stay free to commit there (`tools/vibeos-test/src/vm_memory.rs`). A landing's VMs go first,
  one that is just starting counts in full, and with no VM of ours running one always starts,
  with a warning. The wait counts as waiting for a place, not as test time; it prints
  `[memory] waiting for memory: …`, and `host-status` lists who holds and who waits. If
  Windows doesn't answer, the VM starts without the check and says so. While the integrator's
  `~/vibeos-rust-staging/handoff/BOOT-HOLD` exists, only a landing's VMs start; the others wait.
  That goes for VMs on the Linux side too, and each looks for the file once more right before its
  QEMU starts, as its media may have taken 40 s. A hold's time counts neither for the wait nor,
  while its VM has no place, for the limit of the suite around it, unless the file is over four
  hours old. A run whose only red stages never got a VM ends as `NOT_RUN`: exit 1 and green for
  nobody, but no failure of what it was to test, and nothing for the flake farm.
- **`cohab:<arch>` — fresh object coverage.** `tools/verify_cohab_
  coverage.py` asks each flipped C object what it *exports* (`llvm-nm`, after every
  `-D`, `#ifdef` and ABI decoration) and checks that something linking ahead of the
  static library defines it. Unlike standalone checks, it requires objects
  produced by this gate. Source analysis cannot answer: `cargo check` never codegens, so
  `global_asm!` is never assembled and `#[export_name]` never becomes a symbol.
  Eight msvcrt `__stdcall` stubs shipped as `___adj_fdiv_m16i@4@4` — `#[export_name]`
  STACKS with i386 PE decoration rather than replacing it — and built, linked and
  booted green while the C bodies stayed live and the flip did nothing. Needs both
  `--no-lint` and `--no-build` unset: it can only judge artifacts this run produced,
  and it refuses an archive older than the tree rather than report staleness as
  findings. Failure classifies `COHAB_FAIL` and blocks the stamp.
- Exit 0 only if **every** arch is ultimately green. The summary carries a
  per-arch `matrix` (verdict / classification / attempts / recovered / run_dir);
  each arch's own `summary.json` lives under the gate's artifact dir.
- Auto-push discipline unchanged: a ×3-clean-gate-green landing is still what
  authorizes a push — but drive it through `land` (below), not by hand.

### `land` — lanes don't land themselves
Lanes land by messaging the integration session (`merge <branch> @ <sha> — <what>`;
`docs/engineering/active-lanes/integration.md`). Plain `land` prints that message
with the branch, sha, subjects and touched paths filled in, and exits 2 without
pushing anything. It refuses a dirty tree or detached HEAD first, so the sha it
prints always holds the work it describes. It also refuses while a lint on built files has an
open finding in this tree: a build or `check --strict --scope arch` of one of the branch's commits
found it, and none has been clean since. The request names what nobody has judged for this commit.

The merge train `land` used to start (a queue under `$GIT_COMMON_DIR/vibeos-queue/`,
conducted by whichever lane found the land lock free, with batch splitting, base
checks and pipelined cars) was held from 2026-10-16 and retired on 2026-11-08: one
integrator gating every pending lane per batch, resolving conflicts itself, beat it
on queueing time and bounces. Its `HOLD.json` is deliberately left in place, since it
is what stops a lane still on an older commit from conducting with its old CLI.
Its design lives in git history (`tests/qemu/cli/queue.py` before the retirement).

### `land --direct [--cold] [--skip-lint] [--retries N] [--clean] [--no-push] [--dry-run] [--queue-timeout S]`
The integrator's landing: one serialized critical section under the fleet-wide
FIFO land lock, `fetch → merge origin/master → gate → push HEAD:master`.
The integrator runs it as `land --direct --cold --skip-lint`: the gate builds from
scratch and runs every lint itself, so the preflights below would only repeat it.
It refuses at once a commit whose lints on built files already have an open finding.
After a gated push, and with the land lock released, it publishes the i386 build for other
worktrees' `build --seed` (stage `seed:i386`). A failure there is a warning: the push stands.

### Warm receipts, and `land --cold`
Every successful `vibeos-cli build` records a receipt for the working tree's
content on that arch. `land --direct` without `--cold` refuses a tree with no
receipt on all three arches, since code no build has seen compiles from scratch
in the gate. The integrator always passes `--cold` (its batches are new trees by
construction); the check remains for anyone else landing directly.

### Why the land lock
Why it exists: the gate stamp is keyed to an exact **tree hash**, so gate-then-
push by hand is a race. Whoever pushes first wins; every other in-flight lane's
tree is now stale, its stamp is void, and it must merge and **re-gate** — and
that wasted gate was 3 builds + 4 boots of *fleet* load, which lengthens
everyone else's gate and widens the window that voided it. Past a couple of
active lanes it's a congestion collapse: "everyone is always waiting on the gate
and racing to finish". Holding the lock across gate+push removes the race
outright:

- a green gate **always** lands — nobody re-gates because someone else landed;
- the fleet spends exactly **one gate per landing**, not one per attempt;
- waiting is FIFO, bounded and visible (`land-status` / `host-status`) instead of
  a lottery the most patient lane keeps losing;
- the gate runs on the **final** tree — the one actually pushed.

Details:
- **Gate inside the lock; don't pre-gate.** A speculative gate is the thing that
  used to get thrown away. If a fresh (<24h) green full-arch stamp already covers
  the tree being pushed, `land` skips the gate, so the uncontended path is
  seconds.
- **Pushes `HEAD:master`** and never touches the local `master` ref — moving
  `master` from a worktree that doesn't have it checked out leaves that worktree's
  files at the old tree, i.e. a giant phantom staged revert (2026-07-25).
- Refuses a dirty tree or detached HEAD (a dirty tree can't be stamped).
- A conflicting merge is **aborted** and reported rather than resolved while
  holding the fleet's lock.
- The land lock **hard-fails** on timeout (`LandLockBusy`, naming the holder)
  instead of the soft "proceed unlocked" the CPU pools use — proceeding unlocked
  would reopen the very race. `VIBEOS_LAND_LOCK=0` opts out; the `pre-push` hook
  is still the backstop either way.

### `land-status [--json] [--tip SHA] [--set-queue FILE]`
Who holds the land lock and who waits on it, plus the integrator's current batch
(the shared `integration` branch) and its accepted queue. `--tip SHA` answers about
one commit: LANDED (on origin/master), IN BATCH (merged into `integration`, so gating
or about to), ACCEPTED (in the integrator's queue: its slot, state and what it waits
behind; exit 1 with "your N newer commits are NOT queued" when SHA descends from the
queued one), or NOT LANDED. The lock holder also appears in `host-status` as a
`LANDING :` line.

`--set-queue FILE` (`-` for stdin) is the integrator's: it replaces the WHOLE accepted
queue, `{"slots": [{"label", "state": gating|queued|held, "tips": [{"branch", "sha"}]}]}`
in gating order, in `$GIT_COMMON_DIR/vibeos-land-queue.json`, which every worktree reads.
A malformed queue or a sha that is not a commit here is refused whole. `land --direct`
drops the slots its push landed; a queue not rewritten for 6 h is reported STALE.

### `disk-status [--sizes] [--map [--since-hours N]]`

JSON report of filesystem headroom and live disk reservations. `--sizes` also
measures this lane's build/target directories and the shared compiler caches;
it reads metadata only and deletes nothing. A CLI build is charged `REQUESTS["build"]` at admission
(`tools/vibeos-build/src/diskspace.rs`; the host's pinned `policy.json` wins, and a build warns when
it is lower than the code's). It gives the space back as its remaining ninja edges shrink, and its
summary records what it wrote as `extra.disk`. Tooling runs reserve 4 GiB, leaving a 20 GiB headroom floor. Gate/land parents check headroom;
their children reserve independently. Host-wide policy lives at
`<HOSTLOCK_DIR>/disk/policy.json`; see the fleet migration plan for its schema.
Admission refusals are infrastructure failures, not code regressions. These are
cooperative estimates, not filesystem quotas: legacy lanes and other writers
remain unaccounted for. `retention --enable` can install bounded hourly cleanup
after a quiet-fleet compatibility check; `disk-status` reports timer activity.

`--map` answers who holds the disk. Files share blocks here (hard links, seeds, `prune --share`), so
`du` counts the same bytes many times; the map counts each block once, with everybody who uses it.
"Only here" is what deleting there would free, "new" what was written in the last N hours (24)
on blocks that no older file uses. Read-only, at the lowest priority, takes minutes; the whole
result is in `/tmp/vibeos-cli/disk-map.json`.

### `host-policy [--apply | --rollback | --pause | --resume]`

Fleet-operator control, not a per-lane tool: with no flag it previews a drained-fleet
build trial; `--apply`/`--rollback` switch between three and two concurrent builds after
the fleet drains, and `--pause`/`--resume` stop and restart CPU admission around a cutover.
Every lane on the host feels it — do not flip it to speed up your own build.

### `host-status [--json]`

Shows active and waiting compiler/linker jobs across worktrees, plus legacy
reservations, boot slots and build-directory owners. New builds reserve no CPU
capacity while waiting for their directory. Individual tools share the host's
execution slots, preferring interactive work with 120-second aging. Queue and
direct-land gates identify their children as integration work.

`--json` includes commands, job class, owning build PID, artifact directory and
submitting launcher. Detached integration work stays visible after its agent
pauses. The old FIFO/shadow display applies only to legacy reservations, not the
new enforced job priorities. See
[host job scheduling](../../../docs/engineering/build-system.md#host-job-scheduling).

### `boot --arch X --until M [--fail-on RE]`
Raw fast boot, **no staleness gate**, but reuses smoke's *exact* arch-config so
the fast path can't diverge from the real smoke (the q35-vs-pc misdiagnosis
class). Use it to watch a specific marker quickly; use `smoke` for verdicts.

### `check [--arch X] [--strict] [--update-baseline]`
Source lints with a **baseline-diff gate**: the bar is **zero NEW findings vs
the checked-in baseline** (`tools/lint-baseline/<tool>.txt`), *not* absolute
zero — the tree carries known pre-existing findings. Advisory by default;
`--strict` blocks on NEW. `--update-baseline` re-captures current findings as
accepted (review the diff before committing — you're declaring them OK).
Baselines are stored repo-relative so they match across worktrees.

The source registry runs through the single host Rust executable in
`tools/vibeos-lint/`, built automatically and cached by source digest. Use
`./vibeos-cli check`; new lint rules belong in its Rust plugin registry. To run a
selected rule directly, use `.cache/vibeos-lint/vibeos-lint --root . --rules NAME`
after the CLI has provisioned it. Python orchestration and generator/report APIs
remain supported. External-tool plugins still require their compiler/binutils;
`py-syntax` uses the same Python interpreter as the CLI.

Covers: `shellcheck`, `py-syntax`, `verify_ffi` (the ABI checker — `verify_abi`
was folded into it, T1, and no longer runs as a separate lint), `verify_constants`,
`lint_kernel` (source); `scan_ud2`, `sacred_primitives` (binary, needs a build —
`check --strict --arch X`).

The **binary** lints are judged by their `--check` **exit code**, not baseline-diff:
their output is arch-specific (so a single baseline can't match across arches) and
they already encode the correct per-arch verdict. `scan_ud2` is arch-aware — it
scans x86 `ud2` (LLVM UB trap) on i386/amd64, and **branch-to-self `b .` spins** on
arm64 (which has no UB trap: the captures(none)/UB class is *silent* in arm64
binaries and is caught at source by `lint_kernel` instead — the arm64 binary scan
only catches a function that regressed into an infinite loop, the "idle hang"
signature).

The old strict-check `cargo_link` PoC rebuilds have been retired: ntoskrnl,
ntdll and ntdll_vista are now normal Cargo-linked shipping targets. The regular
build, binary checks and three-architecture smoke gate exercise those links.
Strict lint retains committed-artifact drift checks and does not rebuild those
modules in a competing Cargo target directory.

### `install-smoke --arch amd64-bios`
**Setup, end to end.** Builds `bootcdregtest.iso`, installs it unattended onto a blank 4 GB
disk (usetup partitions, formats, copies, writes the hives and FreeLdr, reboots), then boots
that disk with no CD through the GUI second stage to Explorer. Nothing else runs the installer:
every other boot starts from the livecd. Drives `tests/qemu/test_install.py`; one verdict +
`summary.json`. A missing txtsetup.sif boot driver fails before booting; a bugcheck in either
stage fails within seconds, with the loader's debugcon tail and the serial attached. About six
minutes on a quiet host (2026-12-24). It is its own verb, not a gate stage.

**Setup's pages.** The test takes screenshots during text setup, reads their text back, and fails
when the screen stays blank or a page never appears. The pictures are in `<run>/pytest/install0/
pages/`, named by page. A plain `amd64-uefi` install also answers setup's questions by keyboard,
page by page (`VIBEOS_INSTALL_KEYBOARD=0` or `=1` decides it for any arch); the GUI stage is
always unattended. `VIBEOS_INSTALL_RESOLUTION=3840x2160` starts the UEFI firmware in that resolution.

**Disks that hold something.** `VIBEOS_INSTALL_PAGES=1` runs `tests/qemu/test_setup_answers.py`
instead: text setup by keyboard on a disk with an NTFS and a FAT32 partition with files, and on a
GPT disk. ENTER alone must keep every file, ESC on each page must leave the disk byte for byte as
it was, and L formats the chosen partition only. With several disks, setup writes to the one that the
user or the answer file chose, and asks first where the BIOS starts from another one; the other disks
are compared byte for byte, also after two unattended installs onto the second disk. `VIBEOS_INSTALL_NEIGHBOUR=1`
is a whole install (by keyboard) behind a partition with a file: setup must not change a byte of
it, and the installed system must leave the file whole. The payload `setupgui` asks the GUI setup.

**32-bit programs.** On amd64 every image in the installed `SysWOW64` must be x86, and the test
starts the 32-bit Command Prompt from the desktop and checks its program-folder variables there.

**Symbols of an installed system.** The CD's files carry no debug data; the symbols are in the
build tree that made the CD. Stripping moves nothing, so `module+offset` from a crash report is
resolved as for the live CD: `vibeos-cli sym --arch amd64 --module M.dll <offset>`, and `--arch
i386` for a program of `SysWOW64`, in a tree at the CD's commit. A 32-bit crash prints only `eip`:
subtract the module's base (for ntdll the `ntdll32 mapped at` line).

**The disk's folders.** After the last stage the test reads the finished disk's FAT16 or FAT32
volume and fails on a folder without a first cluster, one that does not begin with `.` and `..`
naming itself and its parent, a cluster in two files, or a broken chain. By hand, on any install
disk: `python tests/qemu/fat_folders.py DISK.qcow2` (it writes a raw copy beside the disk first).

**The real board's layout** (daily-driver plan D1): `--target nvme|usb` installs onto, and
boots, an NVMe disk (behind a PCI bridge, as on the board; see below) or a USB mass-storage
disk on its own qemu-xhci (`usb` is amd64-bios only); `--input xhci` takes the i8042 away and
gives the guest only a USB keyboard and tablet on a qemu-xhci, as on the OptiPlex 9020;
`--memory 32G --smp 8` sizes the guest. `VIBEOS_INSTALL_DISK_SIZE` (default 4G) sizes the
target. The CD stays on IDE: it is the installer's medium, not what is under test.
SeaBIOS trap: an NVMe on the root bus of a guest with RAM above 4 GiB gets its 64-bit BAR
mapped above 4 GiB, which SeaBIOS's NVMe driver refuses ("Can not map memory bar over
4Gig"), so it boots nothing. A bridge's non-prefetchable window is 32-bit, which keeps it low.

Iterating on the installed system (GUI setup, userenv, winlogon, ...) without replaying text
setup: a run with `--keep-disk` leaves the disk exactly as setup left it at `<basetemp>/install0/
install.qcow2` (copy it before the next run). Without it a run that passes removes its disk
images and CD copies and keeps its logs; a failed or pinned one keeps everything. `VIBEOS_INSTALL_STAGE1_DISK=<that copy>` starts
stage 2 from it, and `VIBEOS_INSTALL_REFRESH=syssetup.dll,winlogon.exe` first copies this
build's outputs for those names over every installed copy (CD files and reactos.cab files
alike), the kernel and drivers included. Only a change to text setup itself needs a full run.
Disks installed earlier are kept in `~/vibeos-install-disks` on the build machine, after text setup
and after the first desktop; its README names the commit each came from. They are read-only: copy
one or use it as a backing file, and never start a VM from it directly.

### `debug <verb> ...` — wraps the `qemu/` kernel-debugging toolkit
Run-id-scoped GDB-over-the-real-boot debugging. Verbs pass through to the proven
shell tools (`start` → `start.sh`, `inspect`/`bt`/`triage-bugcheck` →
`inspect.sh`, `run-until`, `wait-for`, `tail`, `status`, `stop`, `profile` →
`sample-pc.sh`). **`debug diff <runA> <runB>`** is CLI-native: a normalized
(hex/pid-masked) serial diff that surfaces arch-unique lines — built for
arch-only-bug differentials.

The standard kernel-bug recipe (now UEFI, mirroring smoke's boot path). NOTE:
`debug` verbs pass args **verbatim** to the wrapped `qemu/*.sh` tools, which take
a **positional** arch (`start.sh <arch>`), not `--arch`:
```bash
RUN=$(./vibeos-cli debug start amd64 --gdb | tail -1)
./vibeos-cli debug wait-for $RUN --pattern "ACPI Timer" --timeout 60
./vibeos-cli debug run-until $RUN --break KeBugCheckEx --timeout 180 --then triage-bugcheck
```

### `gdb <verb> ...` — GDB over the **windows-host** backend (native-Python engine)
The `debug` verbs above shell out to `qemu/*.sh`, which are **native-only** (Linux
qemu, KVM — where software breakpoints don't reliably fire). `gdb` is the full
Python port (`gdbengine.py`) that drives the **default windows-host TCG** QEMU,
where breakpoints DO fire. It reuses the same `qemu/gdb-helpers/*.py` verbs (they
run inside gdb, transport-agnostic); only the launch + gdb orchestration is
re-owned in Python. QemuVM emits the gdbstub bound `0.0.0.0` on the Windows stack
(`vm._gdb_args`), reached from WSL via `gdb_host = gateway_ip()` — the same
inbound path as a slirp hostfwd.

```bash
RUN=$(./vibeos-cli gdb start amd64 | grep run-id | awk '{print $3}')
./vibeos-cli gdb wait-for $RUN --pattern IoInitSystem --timeout 200
./vibeos-cli gdb run-until $RUN --break KeBugCheckEx --timeout 180 --then triage-bugcheck --then "bt 30"
./vibeos-cli gdb inspect $RUN bt 30      # one-shot verb (bt/triage-bugcheck/dump-trapframe/...)
./vibeos-cli gdb ps                      # list debug runs + liveness
./vibeos-cli gdb stop $RUN
```

**Breakpoint addresses on i386 come from `ntkrnlmp.exe`, not `ntoskrnl.exe`.** The fleet
boots the MP kernel (`[FLDR] load ...\ntkrnlmp.exe`) and the loader lists it under the
NAME `ntoskrnl.exe`, so `ntoskrnl.exe+RVA` in a banner is an ntkrnlmp RVA. Addresses taken
from `build-i386/ntoskrnl/ntoskrnl.exe` are a different link: the breakpoints are accepted
and silently never fire. Runtime address = `[KRNLBASE]` base + (nm address - 0x400000).
`gdb start`/`probe` attach the same `\TEMP` IDE disk smoke does (`vm.temp_disk_args`).

For MP debugging, prefix `gdb start` with `VIBEOS_QEMU_SMP=1` (or the desired
vCPU count). The launcher selects MP media, passes `-smp`, and records
`ntkrnlmp.exe` as the symbol image. One vCPU still selects the MP kernel.

For rare faults, `VIBEOS_QEMU_SMP=1 ./vibeos-cli gdb probe arm64 --script probe.py
--repeat 80 --timeout 150` starts a fresh VM at reset for each probe. The GDB Python
script gets `VIBEOS_PROBE_TIMEOUT` and `VIBEOS_PROBE_DIR`; it must use a bounded
continue and set `VIBEOS_PROBE_RESULT = {"hit": bool, "checks": positive_int}`.
Count actual probe coverage, not boots. Missing coverage or a script error stops
the soak with exit 2; a hit stops with exit 0; exhausted no-hit runs exit 1.
Each run retains the script, GDB output, kernel hash, result, and serial log under
`qemu/runs/<run-id>/`. Kernel or media changes stop the soak. `gdb stop` also
archives serial before removing VM staging.

**CRITICAL gotcha (baked into the engine):** connecting to QEMU's gdbstub *halts
the vCPUs*. So liveness (`status`/`ps`) checks the **Windows process + serial-file
growth**, NEVER a socket connect to the stub — a connect-probe freezes the guest
mid-boot (serial stuck at 0, PC parked in OVMF). Only `run-until`/`inspect` connect
(they intend to halt, then `detach` resumes). The detached QEMU persists across CLI
invocations (a separate Windows process); address it by run-id, kill by uid tag.

### `checkpoint {capture|run|inspect|verify}` — durable saved execution

Capture before a hot window, then rerun that window without booting again:

```sh
./vibeos-cli checkpoint capture --arch arm64 --smp 1 --name before-window \
  --until '[SMSS] _main entered'
./vibeos-cli checkpoint run before-window --repeat 100 --until 'shell ready'
./vibeos-cli checkpoint verify before-window --pause-seconds 5
```

Bundles live in `~/vibeos-checkpoints`, outside Windows temporary cleanup, with
pinned media and private writable attempt images. CPU topology is preserved.
`run --gdb` restores stopped for one debugger session. Failed windows preserve
logs, CPU state and a failure checkpoint when QEMU remains available. This is
checkpoint retry, not deterministic replay. Capture requires TCG and isolates
outside networking. See [the checkpoint guide](../../../docs/engineering/qemu-execution-layer.md#durable-checkpoints)
for supported configurations, verification and debugger limitations.

### `host-clock [--seconds 65] [--fix-wsl]` — clock-step evidence

Samples wall time against monotonic time and saves the raw readings. A step over
50 ms fails. `--fix-wsl` disables competing Linux NTP only after proving Hyper-V
implicit synchronization is active; it never changes a native host's time setup.
This measures clock stability, not UTC accuracy. See [host clock notes](../../../docs/engineering/host-setup.md#host-clock-stability-on-wsl).

### `rr {record|replay|verify|list|info}` — deterministic re-execution of one boot

`rr record --arch arm64` boots once under QEMU's instruction-counted record mode
and keeps a self-contained trace under `~/vibeos-rr/`; `rr replay latest` re-runs
that exact boot instruction-for-instruction. A 1-in-60 crash you have recorded
reproduces every time.

**Do not stop a replay from the debugger.** `stepi`, attaching mid-run and even
a breakpoint HIT all abort QEMU with `Playback shouldn't have to iowait`. Stop it
with QMP `replay-break` at an icount and attach gdb to the already-paused guest
— verified working (registers read, QEMU survives). `rr replay` does not wire
`replay-break` up yet; the recipe is in the "Replaying with gdb" section of
`docs/engineering/qemu-record-replay.md`.

`rr verify <trace>` is the tool's own oracle: it replays and diffs the replay's
serial against the recording's, so you learn that the guest ran *the same boot* —
not merely that a VM ran. Reach for it whenever you doubt a trace. Note the
asymmetry in cost: recording adds about 2x to a boot, but a replay waits out the
guest's idle intervals in real time and runs minutes to tens of minutes. Record
freely; spend replays deliberately.

The interesting flag is `--shift` (icount shift). It is not a tuning preference:
the virtual clock costs `2**N` ns per instruction, which fixes the guest's
apparent CPU at `2**-N` GHz, and firmware/bootloader watchdogs are denominated
in that same virtual time. Too large and a healthy guest times out; too small
and every firmware delay loop costs 16x the real seconds. `rr info` reports the
value a trace was recorded at, and replay re-uses it — replaying at a different
shift feeds the recorded input stream to a differently-clocked guest.

Record/replay refuses rather than producing a trace that silently diverges:
no KVM, no `-smp N>1`, no NIC, no pre-existing `-icount`, native backend only.
`--smp 1` IS accepted and is the interesting case (the MP kernel on one CPU).

`rr prune --keep N` is the only thing that reclaims traces — a kmtest capture is
~1.4GB and `vibeos-cli prune` does not know the trace root exists. Dry-run by
default; `--apply` to act; `--name <trace>` to drop a specific known-bad one.

`rr breaks <trace>` prints the icounts a replay of it can legally be stopped at.
A replay runs the guest in the instruction chunks the recording wrote down, and a
QMP `replay-break` landing part-way through a chunk aborts the whole replay with
`Playback shouldn't have to iowait`. Chunk sizes span 1 to 2^28 instructions in a
single boot, so there is no rounding rule — `--near <icount>` snaps a target to
the next legal one and says how far into a chunk the unsnapped value sat.

`rr record --sample SECS` fingerprints the guest (registers + per-MiB RAM hashes,
the bytes kept deduplicated in the trace) every SECS of wall time; `rr diverge
<trace>` replays it, breaks at each fingerprint, and reports the last icount where
replay and recording agreed and the first that differs, down to the byte. A wedge is
where a divergence becomes visible; this finds where it happened.

Design, gdb recipe and the divergence log: `docs/engineering/qemu-record-replay.md`.

### `ps [--json]`
Every QEMU running **across all worktrees** + slot-pool usage. Run it first when
you're unsure what's live or why KVM is contended.

### `kill --build [--arch X] [--dry-run]`
Stops **this worktree's** builds and nothing else: the front process, ninja and everything
under it, including cargo and rustc running in the broker. Their build-dir lock, disk lease
and CPU slots are released when the processes end. `--dry-run` lists what it would stop. It
cannot be combined with pids, `--stale`, `--overdue` or `--all`, which select QEMUs. A
process in this worktree's build mount that belongs to no build is reported and left alone.

### `prune [--apply] [--self] [--only WT...] [--exclude WT...] [--wait-minutes N] [--idle-hours N] [--retain-gib N] [--trim] [--share [--new | --nightly {install,remove,status,run}]]`
Reclaim disk by GC'ing **idle worktrees' build-`<arch>`/ + Rust target dirs**, the tools'
own cargo trees (`.cache/<tool>/{target,test-target}`, not vibeos-bench's) included.
Build trees are ephemeral scratch — the shared cache rehydrates a pruned tree
fast — so an idle lane's 26–42 G can be freed and regenerated on demand (measured
~150 G across worktrees, most of it idle). **Dry-run by default** — prints what
*would* be freed and why each tree is kept; deletes nothing without `--apply`.
Hard safety gates: never a worktree with a **live QEMU** (same lock files `ps`
reads), never one with a **running ninja/cargo/rustc/clang/lld**, never the
**current** worktree unless `--self`. `--idle-hours N` additionally protects any
tree touched in the last N hours (recommended — the live gates are instantaneous,
so an actively-worked lane that just isn't building *this second* otherwise looks
prunable). Only ever removes the build/target dirs, never source or the worktree.

Every build runs at the one canonical `/tmp/vibeos` bind mount, so "running build" is
attributed through the compiler's own `/proc/<pid>/mountinfo` (the bind source names the
real worktree); only a build whose mount cannot be read protects the whole fleet. Before
2026-10-12 every canonical build did, and one gate anywhere made all 816 G "in flight".
`--only vibeos-a vibeos-b` restricts the run to named worktrees (closed lanes, while live
ones keep their warm builds) and refuses an unknown name. `--exclude vibeos-x` keeps
named worktrees out of a full prune or `--trim` (a tree a standing rule says not to
touch), and refuses an unknown name too: a misspelt exclusion must stop the run, not
delete from the tree it was meant to protect. `--wait-minutes N` makes
`--apply` wait for the exclusive maintenance lock, which any running `vibeos-cli` command
blocks, instead of refusing at once.

`--retain-gib N` bounds reclamation: select eligible trees largest-first only
until retained private outputs fit N GiB. Its default idle window is 24 hours.
Protected trees can exceed the budget; they are never sacrificed to meet it.
Shared caches are outside this budget. Descendant mtimes count as recent activity.

Apply requires an exact pinned cleanup owner at `<HOSTLOCK_DIR>/maintenance-owner`.
`prune --pin-owner` sets it from the checkout that will run cleanup, after checking
that every lane's CLI honours the interlock (it does not need a quiet fleet), and
refuses to take a pin another checkout holds; `--unpin-owner` releases it. The pin
is in the host lock dir under `/tmp` on purpose: a reboot disarms `--apply`.
Creating `<HOSTLOCK_DIR>/maintenance-disabled` stops subsequent deletions.

Every artifact-consuming CLI command holds the host `maintenance.lock` shared and,
since `WORKTREE_LOCKS`, its own worktree's lock (`<HOSTLOCK_DIR>/worktrees/`) shared
too. A full `--apply` takes the host lock exclusive, so any running command blocks
it. `--only X --apply` takes only X's lock exclusive (plus the host lock shared, so
no full prune overlaps it): a closed lane can be pruned while the fleet works. If a
target's checked-out CLI predates `WORKTREE_LOCKS` it says so and locks the whole
host instead; merging master there fixes it. Raw builds and QEMUs, which hold no
lock, are rechecked before every directory either way.
See [storage/retention rollout](../../../docs/engineering/disk-optimization.md#reducing-private-build-output-retention-plan).

`--runs` drops CLI run dirs (`/tmp/vibeos-cli`, one per command, never deleted
before: 37 G / 5829 runs on 2026-11-22) older than `--max-age-days` (default 3,
at least 1). It keeps the newest run of each command+arch, any run whose
summary.json is still `incomplete` under a live pid, any run holding a `.pin` file,
and any run a kept run's summary.json names (a gate's per-arch children). Only
`<ts>-<tag>-<command>` dirs are candidates. A failed run stays 14 days. A kept smoke, install or gate
loses its disk images a day after it passed or a week after it failed; logs, screenshots and
summary stay. Need the disk? `vibeos-cli pin <run> "who and why" [--until YYYY-MM-DD]` keeps it
(the run's six random characters are enough; `pin` alone lists them, `--remove` takes one off);
`--keep-disk` keeps it 14 days. A note that names a run, in full or by those six characters,
keeps its logs, and the images only of a run that failed: an `.md` file, the docs, or anything in
`research/landings`, `handoff` or `analyst` of `~/vibeos-rust-staging`. Saved console output and
a pin without a reason keep the logs alone. Images go by themselves: the end of a build starts a
round at most once a day per host, never during a gate, an install smoke, a landing or a build
hold, and it removes nothing if more than 60 GiB or 500 runs would go. `images-removed.tsv`
beside the runs says which run lost its images when; `VIBEOS_TRIM=0` skips it for one build, the
`maintenance-disabled` file for the host. Whole runs go only with `--runs` or `--trim`. The
list the dry run writes says per run what would go and what names it. Failures that matter are already in the
durable farm (`preserve_failure`), so like `--trim` it needs no quiet fleet or pinned
owner; the kill switch still stops it. Dry-run unless `--apply`.

`--share` deletes nothing: byte-identical files from 16 KiB up use the same disk blocks from
then on, across the worktrees, the seeds and the artifact store (two trees: 17.8 GiB in 71 s,
2026-12-25). It finds them by content, and the kernel compares them again itself (FIDEDUPERANGE)
while it holds both, so a file being written is left alone; contents, dates and permissions stay,
and neither ninja nor cargo notices. Safe on live lanes; with `--apply` it refuses to start
while a gate, an install smoke or a landing runs. When one begins later it pauses, says so and goes on
afterwards (after 6 hours of that it ends), and it waits while the load is above 2 per CPU.
The trees in `tools/vibeos-build/src/off_limits.txt` are always left out. It prints the worktrees it leaves out, the savings by file size and place, and
writes every group of identical files to `/tmp/vibeos-cli/share-blocks.jsonl`. `--only` and
`--exclude` work as for `--trim`; with `--only`, the seeds and the store are left out too.
`--share --new` takes only groups with a file that changed since the last whole round began, which
is what a regular round needs; it looks at every file if that round left out a tree that is
looked at now. The largest files come
first, so a round that ends early has freed the most it could. A `BUILD-HOLD` pauses a round like a gate does. Each round with `--apply` adds a line
to `/tmp/vibeos-cli/share-blocks.history`: what it shared, the free space, how many files it read again.

`--share --nightly install` puts a systemd user timer in place that runs such a round every night
at 04:30; `status` shows the last nights and `remove` takes it away. The round makes way for the
integrator: it doesn't start while there is a BUILD-HOLD, while a gate or a landing runs or while
the integrator's worktree is busy or a seed is being published. When one of these begins later, it
pauses within seconds, in the middle of a large file too, and goes on afterwards with the files it
has found, as far as they and their worktrees are still as they were. While its threads read or
share files they hold a lock on `~/.local/state/vibeos/share.working`. To be sure that they stand
still, write the BUILD-HOLD and then wait for that lock, with a limit:
`flock -w 60 ~/.local/state/vibeos/share.working true` (exit 1: not within 60 s). With less than 8 GiB of memory available
it ends. It tries again every 15 minutes and is over by 06:00. Worktrees that build or install are
left out, and the integrator's while it isn't on `master`. Each night is
one line in `~/.local/state/vibeos/share-nightly.log`: what was shared, what was left out and why.
If a shared file ever reads back with other contents, no round starts any more, by hand neither, and
one that runs ends: the reason is in `share-nightly.stopped` beside the log and in the integrator's
handoff folder as `SHARE-STOPPED`. Either note is enough, so both must go before it shares again,
and anybody may write the second one to stop it. The timer runs a copy of the tool, so install again after changing it, and only
while the user's systemd is up (without lingering: while somebody is logged in).

A full prune and `--trim` leave the trees in `tools/vibeos-build/src/off_limits.txt` out, and
say so, unless started in that tree; naming one with `--only` from elsewhere is refused.

`--trim` is the other half: it cuts every tree's cargo target back to what its
build can still read, so a lane's target dir stops growing past its ~32 G fresh
size (weeks-old lanes measured 35–45 G). It removes **superseded units** (same
package, target, path, profile and features as a newer fingerprint: a rustc, dep
or flag change minted a new hash and cargo never deletes the old one) and **idle
ad-hoc trees** (`target/<triple>/`, `target/debug/` from hand-run `cargo
check/test`; the CMake build never writes there), plus the rustconv `port` staging
caches (`~/vibeos-rust-staging/port/<stem>/target-*`, one per module and arch, shared by
every lane; 50 G of them idle on 2026-10-12). Nothing younger than
`--idle-hours` (default 24, or 3 while the disk has under 150 GiB free) is touched. It needs no quiet fleet or pinned owner
and costs no lane a warm build, so it is safe on live lanes; the kill switch
still stops it. `vibeos-cli build` also trims its OWN tree (at most every
6 h, or every time under 200 G free) after a green
build (`VIBEOS_TRIM=0` opts out), so this is mostly for catching up. It also removes
a lane's `.cache/binary-facts-rust` and check-tooling's `cargo test` trees
(`.cache/vibeos-{lint,codegen}/test-target`, `.cache/vibeos-build/target/debug`) whole
once nothing in them was touched inside the window (84 G and 11 G in single idle lanes,
2026-11-29). In use, the facts cache bounds itself: a hit refreshes its record, and
an hourly sweep evicts records unused for `VIBEOS_BINARY_CACHE_DAYS` (7) and then the
oldest down to `VIBEOS_BINARY_CACHE_GIB` (16).

### `retention [--enable | --disable | --run]`

Install or run hourly generated-output retention from one pinned checkout.
Defaults: 100 GiB fleet-output budget, 150 GiB filesystem headroom, 24 idle hours.
`--enable` accepts `--retain-gib`, `--min-free-gib`, and `--idle-hours` and requires
an idle fleet with compatible maintenance admission in every registered worktree.
It includes idle integration scratch. Active and recent outputs remain protected,
so budgets may remain unmet. `--disable` stops scheduling and sets the global
maintenance kill switch. Plain `retention` prints its configured policy.
See [measurement and rollout](../../../docs/engineering/disk-optimization.md).

### `repro {report <pe>… | compare <a> <b> | diff-dirs <buildA> <buildB>}`
The reproducible-builds gauge (determinism lane, rung 0 —
`docs/engineering/archive/deterministic-builds-plan.md`). A self-contained PE parser (no
`pefile`/`diffoscope` dependency) answers *are two builds byte-identical, and if
not, where do they diverge?* — `report` dumps each artifact's COFF
`TimeDateStamp` (flags `← LEAK` when non-zero) + sha256; `compare` localizes a
mismatch to the timestamp and/or specific sections; `diff-dirs` runs `compare`
over the staged artifact set (ntoskrnl.exe, win32k.sys, kernel32.dll) across two
build trees — the build-twice-in-two-paths check in one command. `--diffoscope`
shells out for byte-level depth if it's installed (optional).

### Launch backend config (`native` vs `windows-host`)
The smoke/boot runner picks a QEMU **backend** from layered config — committed
`DEFAULTS` (in `config.py`) **<** a gitignored per-machine `<repo>/.vibeos-cli.local.json`
**<** env (`VIBEOS_QEMU_*`). **Default is now `windows-host`** (agents run on a Windows
host — escapes WSL2 nested-virt contention). `native` (local `qemu-system-*` + Unix-socket
QMP/serial + KVM/TCG) is the right choice on real Linux / CI — override via
`VIBEOS_QEMU_BACKEND=native` or a `.vibeos-cli.local.json`. **`windows-host`** (WSL2 only) launches the *Windows* QEMU.exe via interop to
escape WSL2 nested-virt contention (`docs/engineering/archive/windows-host-qemu-spike.md`):
media is staged to a Windows-visible dir, QMP+serial run over TCP (we listen on
`0.0.0.0`, the Windows QEMU dials back `127.0.0.1` via WSL2 localhost forwarding), and
the process is killed by a uid-scoped `Stop-Process`. To enable, copy
`.vibeos-cli.local.example.json` → `.vibeos-cli.local.json` and set
`qemu.backend="windows-host"` (+ `qemu.windows.{qemu_dir,staging_dir,accel,host_addr}`).
`accel` is `tcg` (works today, no reboot — already beats nested-KVM under concurrency)
or `whpx` (needs HypervisorPlatform + reboot; uses `qemu-system-x86_64.exe`). x86 only;
arm64 stays native TCG. Validated under TCG: **i386 + amd64** both boot to `shell ready`
(amd64 via `qemu-system-x86_64.exe`), and **QMP savevm/loadvm** (the snapshot fixture path)
round-trips over the TCP transport. The backend choice is read wherever a `QemuVM` is
constructed — the cli smoke path *and* every pytest path (the folded net stage,
`test_snapshot_apps`, a direct `test_smoke`) via `conftest.py`. The KVM-only idle-cpu gate
(`test_idle_cpu_not_spinning`) skips on windows-host (TCG, and `_proc.pid` is the WSL interop
shim — same reason it skips arm64). The **net suite also runs on windows-host** (`test_net.py`
11/11 validated): the slirp `hostfwd` binds `0.0.0.0` Windows-side and tests dial `vm.net_host`
(the WSL default-gateway IP, not `127.0.0.1` — WSL's loopback is its own VM's), and the
`guestfwd ...-cmd:cat` outbound echo (no `cat` on Windows) is redirected to a harness-run echo
server via a chardev. So a WSL2-no-KVM user on windows-host gets the full smoke — boot North Star
*and* the folded netstack suite.

### `winref {install|run|kmtest|apitest|maint|snapshot|restore|logs|status}` — real Windows 11 as the oracle

A Windows 11 VM on the **Windows host's** QEMU: a test built by our toolchain runs here
first, and what real Windows does is the expected result (the conformance oracle for the
Win10/11 surface; design and gotchas in `docs/engineering/winref.md`). Images live in
`D:\vibeos-winref` (`VIBEOS_WINREF_DIR`).

```bash
./vibeos-cli winref install --iso /mnt/d/.../Win11.iso   # ~2 h under TCG; once; auto-snapshots post-install
./vibeos-cli winref run <dir-with-run.cmd> --accel whpx # ~1.5 min: boot an overlay, run, power off
./vibeos-cli winref maint qemu/winref/maint-runner.ps1 --accel whpx   # change the BASE, ~1 min
./vibeos-cli winref snapshot <name> | restore <name>    # full copies; post-install is pristine
./vibeos-cli winref logs                                # Setup logs + C:\winref off a STOPPED disk
./vibeos-cli winref kmtest  --accel whpx [--write-baseline]   # the kmtest corpus on Windows 11
./vibeos-cli winref apitest --accel whpx [--write-baseline]   # the apitest corpus, ~5.5 min
./vibeos-cli winref apitest --regrade <run-dir>               # re-grade a finished run, no VM
./vibeos-cli winref kmtest --only ExPool2 EtwProvider         # a new test: Windows grades it first
```

`kmtest`/`apitest` are the conformance ratchet's **reference column**: the guest's own
binaries from this tree's `build-amd64` (`build --arch amd64 --kmtests --apitests
--no-wow64-stage`), the guest's markers, the guest's parser. They write `<suite>.txt` (the
ratchet's row format), `column.txt` (where Windows and the amd64 guest floor disagree:
guest bugs first, then tests whose expectation Windows 11 does not meet), and with
`--write-baseline` `tools/conformance-baseline/win11-amd64/<suite>.txt`. A row the harness
could not run (a driver or suite Windows will not load, a test the VM died under twice) is
NOT RUN, never a result; a run where NOTHING ran fails. kmtest drivers are test-signed in
the VM per run, and a kmtest sweep survives a Windows bugcheck and a lost VM (it resumes
from `C:\winref\kmtest-progress.txt` on the same overlay). Runs can go in parallel.

`run` writes `output.txt` (the payload's stdout) and `guest-console.log`; `summary.json`
carries `windows` (build), `payload_exit` and `output_lines`. Install under TCG (WHPX dies
mid-Setup on this AMD host); runs and maintenance boot an installed system and are fine
on WHPX.

### `check-tooling [--no-types] [--no-tests]`
The lint/type/test gate for **our own Python** — distinct from `check`, which
lints the *kernel* source. Runs, over the whole vibeos-cli tool surface
(`tools/rustconv` incl. semdiff, this `cli` package, and the standalone
`tools/*.py` scripts): **ruff** (lint, `E/F/I/UP/B/SIM/RUF`), **ruff
format --check**, **pyright** (basic), and **pytest**. One line per check, tails
the failing output, nonzero on any failure. `--no-types`/`--no-tests` for a fast
lint-only pass. Run it before handing off a change to the tooling. Config lives
per-package: `tools/rustconv/pyproject.toml`
(installable sub-pkg) carries its own `[tool.ruff]`/`[tool.pyright]`; the cli +
`tools/*.py` use the repo-root `pyproject.toml`. Policy is identical across all
four so the surface lints under one standard.

Each invocation writes `/tmp/vibeos-cli/<timestamp>-<id>-check-tooling-all/summary.json`
and `full.log`. The summary identifies the worktree, options, per-check exit codes,
durations, executed/reused results and receipt-validation failures. Full output is
retained beyond the console tail, with actual subprocess timings in `commands.jsonl`.
A retry gets a separate directory; runner exceptions and interrupts retain failed
summaries, and a killed run leaves the standard `INCOMPLETE` marker.

**Traced receipts.** A receipt that hashes every tool file is almost never valid twice
(195 of about 15,000 steps, 21-22 Dec 2026). `tools/vibeos-test/src/tooling_trace.rs` runs a listed check under
`test-infra read-trace`, which records at the kernel every file it reads, folder it lists and path it
does not find, and keys the receipt on those, the command and its environment. The check is given
only the variables listed for it there, so sessions share receipts and no other value is recorded. A lane
skips a check listed in `SKIPPED` (pyright on rustconv, so far) when a receipt matches; its line says whose
receipt, and `VIBEOS_TOOLING_CACHE=0` runs everything. The integrator's tree never skips. Each run adds a line to `<git common dir>/vibeos-tooling-receipts/traced/trial.jsonl` with `would_skip`,
`ok` and, when no receipt was kept, `not_kept`: why. A failing check that would have been skipped is
reported in its output; the receipt then misses an input, and no tree skips until someone has explained it
and removed `traced/skipping-off`.

### `difftest [--only NAME[,NAME]] [--case NAME ... --test-target T] [--arch host|i686|all]`
`--arch i686` grades the harnesses ported to 32-bit x86, i386 user mode (`i686 = true` in
their `[package.metadata.difftest]`; today cnt, msvcrt, msvcrt-scanf, musl-math, plus the
i686-only msvcrt-seh and ntpow), built with `--target i686-unknown-linux-gnu`. Stages are named
`<crate>@i686`, and an `i686-scope` stage names every harness it does not grade; `--only` on
an unported crate exits 2. `--arch all` runs host then i686, and is what `gate` runs.
The i386 ABI is where the bugs hide that x86-64 cannot see: stdcall, 4-byte va slots,
8-aligned `__int64` members, a 32-bit `size_t`. A harness ports by getting those right in its
own packing and stand-ins, then declaring `i686 = true`.
`--case` (repeatable, needs exactly one `--only` crate) runs only those exact cases, and
fails unless exactly that many were graded — only crates whose `main` honours `--exact`
(today `cnt-difftest`) support it. For code no crate covers, `rustconv difftest-contract`
generates the harness from a JSON contract instead (`tools/rustconv/data/difftest/README.md`).

Runs every **host differential harness** — the `*-difftest` crates, which compile
the genuine ReactOS C as a host TU with its public symbols renamed `ref_*`, link
that beside the shipping Rust, and fuzz the two for parity in one process. No
QEMU, no `build-<arch>`; ~20s for the whole set on a warm target dir. This is the
only oracle that grades a translation against *the code it replaced* rather than
against someone's reading of it, so `gate` runs it and it gates the push stamp.

Two invariants it enforces, both from real breakage:

- **One cargo invocation per crate.** `cnt-difftest` pulls `cnt-rust` with
  `features = ["cabi"]` and `msvcrt-difftest` deliberately does not (it grades
  msvcrt-crt-rust's own wrappers). In one shared build, cargo's feature
  unification switches `cabi` on for both and cnt-rust's 208 `#[no_mangle]`
  shims collide with the wrappers — `duplicate symbol: mbtowc`. **`cargo test
  --workspace` cannot run these and never could**; that is a large part of why
  nothing ran them.
- **Exit 0 with zero cases compared is a FAILURE.** Every crate emits
  `test result: ok. 0 passed` for its empty lib/doc-test targets, so a harness
  whose cases all vanished still exits 0. The stage reports `graded NOTHING` and
  fails: a suite that cannot fail is worse than no suite, because green stops
  anyone looking again.

Crates are discovered from the `[workspace] members` list, never hardcoded — add
`foo-difftest` to the workspace and it is covered. `--only` restricts the set and
**refuses an unknown name** rather than silently grading a subset.

**A harness may declare its own `--target`.** `msvcrt-seh-difftest` grades
`except_i386.c`, which lives inside `#ifdef __i386__` and whose Rust counterpart
is `#![cfg(target_arch = "x86")]`, so it only exists in a 32-bit binary; cargo
builds one crate for one target per invocation, so that crate says so in its own
manifest:

```toml
[package.metadata.difftest]
target = "i686-unknown-linux-gnu"
```

Read from the manifest for the same reason the crate set is: a driver carrying
the list would silently build the next such harness for the host, where every
`#[cfg]` in it compiles to nothing and it grades zero rows. It needs
`rustup target add i686-unknown-linux-gnu` and a 32-bit libc, and it fails loudly
without them rather than skipping.

**The `drift:*` stages run first, and they check the ORACLE'S OWN INPUTS.**
msvcrt-difftest force-includes seven generated headers — the derived CRT/Win32
constants, the two-compiler layout guardian, and a prototype set per reference TU
— and each has had a `--check` mode since the day it was written that nothing
ran. So a PSDK header that moved a constant, or a reference `.c` whose signature
changed, stayed silent until some row happened to reach it; and a row that
reaches a stale constant does not report "stale", it reports a **divergence in
the Rust**. Wrong file, hours later. These stages re-derive each artifact and
refuse a stale one with `DIFFTEST_STALE_ORACLE`, before the harnesses run, so the
failure names the header and the command that fixes it.

They live here rather than in `check` because re-derivation needs the pinned
cross-compiler *and* `build-amd64` — the prototypes come from the built object,
not the source text, since `_MSVCR_VER` opens and closes whole families. `check`
runs on a fresh worktree with no build dir; `difftest` already hard-requires one.
The artifact set is discovered from `refstub/msvcrt_*_protos.h`: **the header's
existence is the registration**, so a new reference TU is covered the moment it
lands. That set went three → five → seven in two months, once per TU.

`drift:layout:seh-i386` is the eighth and the only one keyed to `build-i386` —
so `difftest` now wants **both** build dirs, and says which is missing rather
than skipping. It
re-derives msvcrt-seh-difftest's transcription of the i386 exception structures
from the real headers. Everything that harness grades is a walk **by offset** —
32-bit SEH is a linked list plus a scope table indexed by trylevel — so a field
that moves does not fail there, it regrades correct Rust as wrong.

---

## The artifact contract (how to read results without flooding context)

Every run prints a bounded summary and writes a durable dir. **Read
`summary.json` for the machine-true verdict; grep `full.log` for detail.** Never
scrape stdout for the result — stdout is intentionally lossy.

```
/tmp/vibeos-cli/<ts>-<unique>-<cmd>-<arch>/
  summary.json     verdict, classification, per-stage status, salient lines, artifact paths
  full.log         raw stage output under === headers ===
  commands.jsonl   every subprocess invoked (cmd, cwd, exit, seconds)
  boot*/screen.ppm, serial tails, debugcon — on failure
```

The unique component prevents concurrent runs from sharing an artifact directory,
even when they start in the same second in different worktrees.

Exit code: `0` for OK/WARN, `1` for FAIL. Stdout glyphs: `✓` ok, `⚠` warn,
`✗` fail, `·` skip.

For performance, read `summary.json.command_timings`: each subprocess has a
`stage`, `start_seconds` offset from run start, `seconds`, and `exit`. The same
fields appear in `commands.jsonl`. These are command timings, not verdict-stage
timings; concurrent durations overlap and must not be summed as elapsed time.
They include subprocess-internal waits, but not fleet acquisition outside the
subprocess. Rust cache statistics also preserve `non_cacheable`,
`non_cacheable_reasons`, `cache_errors`, and `compilations`; zero requests is not
evidence of a cache miss. See [build reuse plan](../../../docs/engineering/build-system.md#build-reuse-and-invalidation-plan-2026-09)
for the remaining measurement and invalidation work.

---

## Typical loops

```bash
# targeted source-scanner investigation (explicitly partial; never a landing gate)
./vibeos-cli check --arch amd64 --strict --only scan_orphan_modules,verify_match_consts

# edit Rust → fast warm check it still boots
./vibeos-cli build  --arch amd64 && ./vibeos-cli smoke --arch amd64

# before believing green / handing off: cold build, all three
for a in i386 amd64 arm64; do ./vibeos-cli build --arch $a --clean; done
for a in amd64 arm64; do ./vibeos-cli smoke --arch $a; done

# chase a flake
./vibeos-cli smoke --arch amd64 --repeat 5

# a boot is hanging early — watch a specific marker, fail fast
./vibeos-cli boot --arch amd64 --until "KiSystemStartup" --fail-on "BugCheck"

# kernel BUGCHECK — gdb over the real (UEFI) boot (debug verbs take POSITIONAL arch)
RUN=$(./vibeos-cli debug start amd64 --gdb | tail -1)
./vibeos-cli debug run-until $RUN --break KeBugCheckEx --timeout 180 --then triage-bugcheck
```

---

## Relationship to `qemu/` (when to use which layer)

| Need | Use |
|------|-----|
| A pass/fail verdict that won't lie about stale media | `vibeos-cli smoke` |
| Build the right media for an arch (warm/cold, classified failures) | `vibeos-cli build` |
| Watch a specific boot marker fast | `vibeos-cli boot` |
| Lint gate (NEW-vs-baseline) + binary checks | `vibeos-cli check [--strict]` |
| Prove the bootcd still installs and the installed disk boots | `vibeos-cli install-smoke --arch amd64-bios` |
| Interactive/ad-hoc single GDB op on a live run-id | `qemu/inspect.sh` (or `vibeos-cli debug inspect`) |
| Raw interactive launcher (serial/GUI/`--debug`) | `qemu/run.sh` |
| What's live across worktrees | `vibeos-cli ps` (== `qemu/ps`) |

`qemu/README.md` indexes the shell toolkit; `docs/engineering/qemu-cli-port-plan.md`
is the design rationale and section references (`§N`) cited throughout the code.

---

## Gotchas worth internalizing

- **No default arch** — always pass `--arch`. Alias: `amd64` resolves to
  the UEFI boot config; `base_arch()` keys the build dir, `vm_arch()` keys the
  boot config.
- **Warm build flag is a warning, not a pass** — cargo incremental can mask a
  regression. `--clean` before you trust green.
- **`smoke` won't boot stale media** — that's the feature. `build`, or
  `--allow-stale` for a deliberate bisect.
- **arm64 must re-stage** — `build` does it; if you boot arm64 by hand without
  `mkramdisk --refresh`, you're testing the old kernel.
- **Read `summary.json`, not stdout** — the durable verdict is the file.
