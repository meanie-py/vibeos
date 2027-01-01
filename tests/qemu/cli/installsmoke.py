"""vibeos-cli install-smoke: install from the bootcd onto a blank disk, then boot the disk.

Every other boot starts from the livecd, an image laid down at build time, so setup itself
-- usetup (the bootcd's smss.exe), setuplib's partitioning, formatting, file copy, hive
creation and boot-loader install, and the fastfat/Cc/Cm write paths under them -- runs in no
other gate. This verb drives tests/qemu/test_install.py (two VMs over one disk image; see
its docstring) and reports one verdict + summary.json.

amd64-bios and amd64-uefi (`amd64` aliases to UEFI, as for smoke): setup installs FreeLdr's
boot sectors under BIOS and uefildr.efi under UEFI. arm64 has no IDE bus for the two-disk
layout yet, and i386 no longer boots (x64-primary-plan.md D1). Under TCG the install runs
10-60 minutes, so it is its own verb rather than a gate stage.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

from .archcfg import vm_arch
from .artifacts import Run, Stage

_TEST = "tests/qemu/test_install.py"
# With VIBEOS_INSTALL_PAGES=1: setup's questions on disks that already hold something
_PAGES_TEST = "tests/qemu/test_setup_answers.py"
# Two stages of up to an hour each (test_install.py's budgets) plus the ISO build.
_TIMEOUT = 2 * 3600 + 900


def _salient(stdout: str) -> list[str]:
    """The assertion lines and the live-serial pointers -- what says where it stopped."""
    keep = [ln.strip() for ln in stdout.splitlines() if ln.startswith("E  ") or "live serial" in ln]
    return keep[-8:]


def install_smoke(args, repo: Path) -> int:
    arch = vm_arch(args.arch)
    run = Run("install-smoke", arch)
    if arch not in ("amd64-bios", "amd64-uefi"):
        run.add(
            Stage(
                "install",
                status="fail",
                detail="amd64-bios or amd64-uefi (arm64 has no IDE bus for the disks)",
            )
        )
        return run.finalize(repo)
    # The target disk and input path (daily-driver plan D1): test_install.py reads them from
    # the environment, as the native door sets them.
    target = getattr(args, "target", "ide") or "ide"
    inp = getattr(args, "input", "ps2") or "ps2"
    decoy = getattr(args, "decoy", "none") or "none"
    memory = getattr(args, "memory", "1G") or "1G"
    smp = int(getattr(args, "smp", 0) or 0)
    if target in ("usb", "sata") and arch != "amd64-bios":
        run.add(
            Stage(
                "install",
                status="fail",
                detail=f"--target {target} is wired for amd64-bios only (the daily-driver layout)",
            )
        )
        return run.finalize(repo)
    if decoy == target:
        run.add(Stage("install", status="fail", detail="--decoy cannot share --target's bus"))
        return run.finalize(repo)
    env = dict(os.environ)
    env.update(
        VIBEOS_INSTALL_TARGET=target,
        VIBEOS_INSTALL_INPUT=inp,
        VIBEOS_INSTALL_MEMORY=memory,
        VIBEOS_INSTALL_DECOY=decoy,
    )
    if smp > 0:
        env["VIBEOS_QEMU_SMP"] = str(smp)
    pages = env.get("VIBEOS_INSTALL_PAGES") == "1"
    cmd = [
        sys.executable,
        "-m",
        "pytest",
        _PAGES_TEST if pages else _TEST,
        "--arch",
        arch,
        # The page tests don't build on each other: one failure doesn't hide the next.
        "--maxfail=99" if pages else "-x",
        "-s",
        "-p",
        "no:cacheprovider",
        "--skip-clean-build",
        f"--basetemp={run.dir / 'pytest'}",
    ]
    cp = run.run(cmd, cwd=repo, stage="install", timeout=_TIMEOUT, env=env)
    ok = cp.returncode == 0
    # The native door removes a passed run's disks here; this fallback leaves them to
    # `prune --runs`, which reads this.
    run.extra["keep_disk"] = bool(getattr(args, "keep_disk", False))
    run.add(
        Stage(
            "install",
            exit=cp.returncode,
            status="ok" if ok else "fail",
            detail="installed, rebooted, desktop reached" if ok else "install or first boot failed",
            salient=_salient(cp.stdout or ""),
        )
    )
    return run.finalize(repo)
