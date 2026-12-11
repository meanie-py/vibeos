# Spike: hosting the smoke QEMU on the Windows host (escape WSL2 nested virt)

> **ARCHIVED 2026-07-10 — spike concluded and SHIPPED.** The windows-host backend it
> proposed is the *default* smoke backend today (TCG all arches; see AGENTS.md § Target
> Hardware and `tests/qemu/cli/README.md` for the as-built). Its "one blocker" era and the
> dual-backend sketch are history; the WHPX acceleration follow-on lives in
> [windows-host-qemu-whpx-spike.md](../qemu-execution-layer.md#whpx-bring-up-status) (also landed,
> opt-in). Kept for the nested-virt contention analysis, which remains the definitive
> writeup of WHY we left nested KVM.


Status: **spike complete, 2026-06-21** (build-cache lane). Goal: learn whether running QEMU on
the *Windows host* (instead of nested KVM inside WSL2) is feasible, to escape the nested-virt
timing contention that produces false `HANG_TIMEOUT`s (see the contention analysis below). This
doc records what the spike proved, the one blocker, and a sketch for a dual-backend smoke runner.

## Why (the problem being escaped)

Smoke boots use `-accel kvm` inside WSL2. WSL2 is itself a Hyper-V VM, so that KVM is **nested**
(L2-on-L1). Boots are 1-vCPU on a 32-core host, so the observed 3.5× same-arch stall
(103s→361s) is **not** CPU starvation — it's nested-virt **timing/VM-exit amplification**: timer
reads / interrupt injection / I/O exits trap up through L1 Hyper-V, and under contention the
guest's *sense of time* jitters, so timer-driven boot waits balloon past the hang timeout. The
per-arch QEMU cap fixes correctness but not the structural cost, and does NOT cover build↔boot
contention (a 32-core `ninja` starving a concurrent boot's timing).

A Windows-host QEMU with `-accel whpx` (Windows Hypervisor Platform) runs as an **L1 sibling
partition on Hyper-V — not nested** → cheap exits + stable timing. That's the structural fix.

## What the spike PROVED (integration plumbing — the hard part)

Ran the *installed* Windows QEMU (`C:\Program Files\qemu\qemu-system-i386.exe`, v11.0.50) on our
real i386 `livecd.iso`, driven from WSL2 via interop. **End-to-end success:**

- **WSL→Windows path translation works.** Staged `livecd.iso` + `OVMF32_CODE.fd` + a writable
  `OVMF32_VARS` copy to `/mnt/c/temp/vibeos-spike` (437 MB ISO copy ≈ 12 s), launched QEMU with
  `C:/temp/...` forward-slash paths.
- **The OS actually boots on the Windows-host QEMU.** UEFI (OVMF32) → found the DVD → freeldr ran
  every init stage → `Switching stack...` → ntoskrnl → smss → csrss → win32k → **user32 usermode
  init** (mpr/user32 DllMain). 49 KB of serial — essentially the whole boot short of explorer.
- **Serial capture across the boundary works.** `-serial file:C:/temp/.../serial.log`, polled
  from WSL via `/mnt/c/...` — clean, complete stream. (TCP serial would be the cleaner production
  transport; file-poll is proven.)
- **Process control works.** Launch via WSL interop; `powershell.exe Stop-Process -Name
  qemu-system-i386 -Force` to kill. No stray procs after.

This was under **pure TCG** (slow) and it *still* reached usermode — so the plumbing is sound
independent of the accelerator. The accelerator is a one-flag swap.

## The ONE blocker (the speed payoff)

The installed QEMU build is **TCG-only — WHPX is not compiled in** (`-accel whpx: invalid
accelerator`; `-accel help` lists only `tcg`). To get the L1-acceleration win we need:

1. **A WHPX-capable Windows QEMU build.** The official builds at <https://qemu.weilnetz.de/>
   include WHPX. Install (admin): `winget install qemu` may pull a whpx build, or download the
   weilnetz installer. Verify with `qemu-system-i386.exe -accel help` → must list `whpx`.
2. **The "Windows Hypervisor Platform" optional feature enabled** (admin; separate from Hyper-V):
   `Enable-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform` (couldn't query state
   in the spike — needs elevation). WHPX needs this even though Hyper-V is on for WSL2.

Both are **host/admin actions** the agent can't self-serve. Once done, re-run the exact spike with
`-accel whpx` and **measure boot time vs WSL-KVM, single and concurrent** — that number decides
whether the architecture work is worth it. (Caveat: WHPX is less per-exit-optimized than KVM, and
WHPX↔WSL2 coexistence should be confirmed; structurally it should still beat nested-KVM under
contention, but measure — don't assume.)

## Architecture sketch — dual-backend smoke runner (keep the simple cases simple)

Principle: **the default path stays exactly as today** (native `qemu-system-*` + KVM — works on
real Linux AND in WSL2-nested). Windows-host QEMU is an **opt-in backend** so a plain Linux/WSL
user gains nothing to configure.

Seam: a QEMU *backend* in `tests/qemu/vm.py` parameterizing the differences:

| concern | Linux/KVM (default) | Windows/WHPX (opt-in) |
|---|---|---|
| binary | `qemu-system-<arch>` (PATH) | `/mnt/c/Program Files/qemu/qemu-system-<arch>.exe` (interop) |
| media paths | native | stage to `/mnt/c/...`, pass `C:/...` (stage-once + reuse) |
| accel | `-accel kvm -cpu host` | `-accel whpx` (different `-cpu` handling) |
| serial | Unix socket (`serial_client`) | TCP (`-serial tcp:...`) — or proven file-poll fallback |
| QMP/monitor | Unix socket (`qmp_client`) | TCP (`-qmp tcp:127.0.0.1:PORT`) over WSL2 localhost |
| screenshot | QMP screendump → native path | screendump → Windows path, read via `/mnt/c` |
| process kill | PID/signal | `powershell Stop-Process` |

The bulk of the work is the **transport abstraction** (Unix-socket → TCP) in
`serial_client.py`/`qmp_client.py`; path-staging, accel flags, and process control are
straightforward. Select via `VIBEOS_QEMU_BACKEND=windows` / `--host-qemu`. arm64 runs the
*same* windows-host backend (TCG either way) — it escapes WSL2's whole-host build↔boot
contention even though it never had KVM to lose (see the arm64 follow-up below).

## ⚡ Timing results (2026-06-21) — TCG-on-Windows-host WINS; WHPX not needed

Measured i386 livecd boot → `[WIN32K] shell ready` on the Windows-host QEMU (TCG), vs the
nested-KVM-in-WSL2 smoke baseline:

| scenario | boot → shell-ready |
|---|---|
| nested-KVM (WSL2), single | ~112 s |
| nested-KVM (WSL2), 2× same-arch contended | ~361 s (**the false-hang**) |
| **Windows-host TCG, single** | **~36 s** |
| **Windows-host TCG, 2× concurrent** | **39 s + 39 s (flat)** |

**Conclusion: TCG on the Windows host both eliminates the contention AND runs ~3× faster than
nested-KVM — no reboot, no WHPX required.** Two concurrent boots stayed flat (+8%) where
nested-KVM ballooned 3.5×. Reason: each TCG boot is a CPU-bound, *independent* Windows userspace
process (1 vCPU on 32 cores) with **zero VM-exits to a hypervisor** — the nested round-trips that
crippled KVM simply don't exist. The Ryzen is fast enough that block-cached TCG beats nested-virt.

So WHPX (the original spike target) is now a **maybe-later micro-optimization**, not the fix.
The contention/token-burn problem is solved by TCG-on-Windows-host today. (WHPX lives only in
`qemu-system-x86_64.exe`, not the i386 binary; if pursued, the Windows backend would use the
x86_64 emulator for both arches. HypervisorPlatform is currently **disabled** — InstallState 2 —
so WHPX needs an enable + reboot anyway. Not worth it unless single-boot latency ever matters
more than concurrency, which on 32 cores it doesn't.)

Caveats (honest): n=1 per cell (but 39/39 flat is unambiguous); i386 only (amd64 = same via
x86_64 TCG; arm64 already TCG); validate full desktop + the smoke static checks under TCG, not
just shell-ready, before trusting it as the gate runner (shell-ready *is* the north-star marker,
so this is the real signal). Could probe higher concurrency (4×/8×) to find the 32-core
saturation point, but 2×-flat already covers typical agent load.

## Decision / next step

- ✅ **IMPLEMENTED 2026-06-21** (build-cache lane, `cc982b61c93`/`a4ae25d688f`/`733ff79c3e3`):
  layered config (`.vibeos-cli.local.json`) + TCP transport (serial+QMP) + `windows-host` backend
  in `vm.py`/`backend.py`, selected by `qemu.backend`. Native path unchanged. Validated: native
  i386 boot OK; windows-host i386 boots the full desktop chain + screenshot under TCG (~1m31s).
  Usage: `tests/qemu/cli/README.md` → "Launch backend config". Two bring-up gotchas baked into
  the code + commit msg: **listen on `0.0.0.0`** (WSL2 localhost relay ignores 127.0.0.1-bound
  listeners; the WSL-VM IP is unreachable under NAT) and **`reconnect-ms=1000`** (Windows QEMU
  11.x dropped `reconnect=N`).
- ✅ **Follow-ups resolved 2026-06-21** (build-cache lane):
  - **amd64-uefi validated** — boots via `qemu-system-x86_64.exe` under TCG (binary-select +
    accel-rewrite drop `-cpu host` + OVMF_CODE_4M/vars path-staging all work unchanged for amd64),
    reaches `shell ready` ×3 (full desktop chain) in ~1m36s.
  - **QMP savevm/loadvm over TCP validated** — boot → HMP `savevm ready` → `loadvm ready`
    round-trips clean over the TCP QMP transport on windows-host i386 (the snapshot path the
    `restore_vm` fixture / `test_snapshot_apps` rely on). Same channel `screendump` already used.
  - **cpu%-pathology check** (`test_idle_cpu_not_spinning`) now **explicitly skips** on
    windows-host. It was doubly invalid there: `vm._proc.pid` is the WSL *interop shim* (not the
    Windows QEMU) so `/proc/<pid>/task` measures the shim (~0%), and the backend runs TCG not KVM
    so the HLT-idle baseline doesn't apply — same reasoning as the existing arm64 skip. An honest
    skip beats silently reading the shim and reporting a meaningless "pass".
  - **net suite made backend-aware** — `conftest.py`'s `vm` fixture now reads the same layered
    launch-backend config the cli smoke path uses, so EVERY pytest QEMU path (the net suite folded
    into smoke, `test_snapshot_apps`, a direct `test_smoke` run) honors `qemu.backend`. Before, the
    net stage spawned a plain pytest that always launched native KVM — a WSL2-no-KVM user on the
    windows-host backend got a working boot stage but a net stage that failed on KVM.
- ✅ **net suite over windows-host — DONE 2026-06-21** (`tests/qemu/test_net.py` **11/11** under
  the windows-host backend, ~118s). Two boundary adaptations, mirror images of each other, both
  backend-gated (native path byte-for-byte unchanged):
  - **Inbound (hostfwd, host dials the guest)** — `hostfwd=tcp:127.0.0.1:PORT` → `tcp:0.0.0.0:PORT`
    (a 127.0.0.1 hostfwd binds only the Windows loopback, invisible from WSL), and the test client
    dials `QemuVM.net_host` = the **WSL default-gateway IP** (`ip route show default`, e.g.
    `172.26.176.1`), not `127.0.0.1`. WSL→Windows on `127.0.0.1` is *refused* (WSL's loopback is its
    own VM's); the gateway IP reaches a Windows-side `0.0.0.0` listener. Mirror of the inbound
    `0.0.0.0` rule for serial/QMP.
  - **Outbound (guestfwd, guest dials an echo)** — the slirp `guestfwd=...-cmd:cat` runs a *Unix*
    program on the QEMU host, which under windows-host is Windows (no `cat`). Redirected to
    `-chardev:gf0` backed by a tiny harness-run TCP echo server (bound `0.0.0.0`; the Windows QEMU
    chardev dials it back over WSL2 localhost forwarding). Drives `outbound_tcp_client`,
    `tdi_selftest_roundtrip`, and the usermode `winsock_roundtrip` echo.
  Implementation: `backend.rewrite_netdev_for_windows` + `backend.gateway_ip` +
  `vm._start_echo_server` + `QemuVM.net_host`, wired in `_build_windows_cmd`. The cli `_net_stage`
  inherits it automatically now that `conftest.py` is backend-aware. So a WSL2-no-KVM user on the
  windows-host backend gets the **full** smoke: boot North Star *and* the folded netstack suite.
- ✅ **arm64 over windows-host — DONE 2026-06-21** (`tests/qemu/vm.py` `_build_windows_cmd`). The
  backend previously hard-rejected arm64 (`raise RuntimeError("windows-host backend supports x86
  only")`); arm64 emulates via TCG either way, but routing it through the windows-host backend
  escapes WSL2's whole-host build↔boot contention (a 32-core `ninja` starving a concurrent
  in-WSL TCG boot's timing) — the same structural win, minus the never-had KVM. Three
  arm64-specific adaptations, all backend-gated (native + x86 paths byte-for-byte unchanged):
  - **Keep arm64's machine args verbatim — do NOT call `rewrite_accel`.** That helper is an x86
    concept (swap `-accel kvm`→tcg/whpx and drop the KVM-only `-cpu host`); on arm64 it would
    DROP the required `-cpu cortex-a72` *model* and flatten `-accel tcg,thread=multi`→`tcg`.
    arm64 already specifies exactly what the Windows QEMU wants, so it passes through untouched.
  - **Skip `-debugcon`** (bochs ISA port 0xE9) — absent on the arm64 `virt` machine; mirrors the
    native path's existing arm64 skip.
  - **Media staging is already generic** — arm64's pflash (`QEMU_EFI.fd` + writable `efivars.qcow2`)
    and the virtio `-drive ...,file.locking=off` boot.img all carry `file=/abs` tokens that
    `stage_media_paths` rewrites to `C:/...`; the `qemu-system-aarch64.exe` resolves via
    `windows_qemu_bin` with no special-casing.
  Validated end-to-end: `qemu-system-aarch64.exe` launched on the Windows host, serial captured
  over TCP, the staged Jun-20 boot.img booted UEFI → freeldr (`Switching stack...`) → kernel
  (`KiSystemStartup entered`) → full MM init (`MmArmInitSystem returning TRUE`) before hitting a
  BUGCHECK 0x1E. **That 0x1E is an OS/stale-media issue, not a backend one** — this worktree has
  no `build-arm64`, so the boot.img predates current mainline's arm64 IRP/IO_STACK_LOCATION ABI
  (the fastfat merge + filesystems leaf cluster); a `ninja -C build-arm64` + `mkramdisk --refresh`
  is the prerequisite for a clean desktop boot (arm64 is flake-tolerant per the gate policy). The
  reaching-deep-into-kernel-MM-init proves the plumbing (launch + args + TCP serial + staging) is
  sound. Unit coverage: `test_backend_stage_media_paths_arm64_drives` (pflash/virtio + the
  `file.locking=off` regex edge) + `test_backend_rewrite_accel_would_break_arm64` (documents WHY
  rewrite_accel is skipped) in `test_cli_units.py`.
- **Spike outcome (original): build a `windows-host` TCG backend for WSL2.** Proven feasible *and*
  measured to fix the contention (+8% under 2× concurrency) while being ~3× faster than nested-KVM.
  WHPX is NOT on the critical path — skip the reboot.
- **Recommended backend selection** (keep simple cases simple):
  - real Linux → native `qemu-system-*` + KVM (default, unchanged).
  - WSL2 → opt-in (or auto-detect WSL) `windows-host` backend: `qemu-system-i386.exe` (TCG) +
    staged media on `/mnt/c` + serial capture. Falls back to native nested-KVM if unset.
- **MVP is small** (serial-file-poll already works): binary path, media staging, `-serial file:`,
  `Stop-Process` kill. The only heavier piece is QMP-dependent features (snapshot/screenshot/mouse)
  → move that transport to **TCP** when needed; basic boot+marker smoke doesn't need it.
- **Before trusting it as the gate runner:** confirm a full *desktop* boot + the smoke static
  checks pass under TCG-on-Windows (shell-ready already does), and spot-check amd64.
- This also moots the WHPX admin steps unless single-boot latency ever beats concurrency as the
  constraint (it doesn't on 32 cores).
