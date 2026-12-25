"""Per-arch BUILD/media facts — the single source of truth for how each arch
compiles and packages its boot media. (Runtime/boot config lives in vm.py's
ArchConfig; this is the build side.)

Keeping this here, not scattered through shell, is what prevents the
"x86 is ninja-livecd but arm64 needs mkramdisk --refresh" footgun and the
q35-vs-pc class of divergence.
"""

from __future__ import annotations

import os
from dataclasses import dataclass, replace
from pathlib import PurePosixPath

ARCHES = ("i386", "amd64", "arm64")  # base arches (build side)

# Boot-command --arch choices. Plain amd64 is an ALIAS that resolves to the UEFI config;
# amd64-bios is the legacy-BIOS boot of the same build (restored 2026-10-05). i386 is a
# build arch only (x64-primary-plan.md D1): it has no kernel, so it is no boot choice.
ACCEPTED_ARCHES = ("amd64", "amd64-uefi", "amd64-bios", "arm64")

I386_NO_BOOT = (
    "i386 no longer boots (native i386 retired, x64-primary-plan.md D1): build it with "
    "`build --arch i386 --usermode` and run its programs under WoW64 on amd64"
)


def base_arch(arch: str) -> str:
    """Build-side arch: build-<base>, ninja, stamp. Strips every smoke-variant
    suffix (firmware/test/net) so all variants map to their base build tree —
    e.g. 'amd64-uefi-net' → 'amd64'. Strip '-net' before '-uefi' so the compound
    'amd64-uefi-net' doesn't leave a stray '-net'. This is THE base-arch mapping;
    conftest imports it rather than keeping a private copy (T2 one-source dedup)."""
    return arch.replace("-net", "").replace("-uefi", "").replace("-bios", "").replace("-test", "")


def vm_arch(arch: str) -> str:
    """Runtime/boot config name as registered in vm.py:ARCH_CONFIGS. amd64 boots
    UEFI by default, so amd64 resolves to amd64-uefi; the legacy-BIOS boot is asked
    for by name. i386 refuses: it no longer boots."""
    if arch == "amd64-bios":
        return arch
    if base_arch(arch) == "i386":
        raise ValueError(I386_NO_BOOT)
    return {"amd64": "amd64-uefi", "arm64": "arm64"}[base_arch(arch)]


@dataclass(frozen=True)
class ArchBuild:
    arch: str
    # ninja targets to build (in order). For x86 the single `livecd` target's
    # DAG pulls in everything and re-rolls the iso; arm64 builds the staged set
    # then re-stages via mkramdisk (see needs_mkramdisk).
    ninja_targets: tuple[str, ...]
    # Best-effort targets — absent on some branches; don't fail the build if
    # ninja can't find them.
    ninja_targets_optional: tuple[str, ...] = ()
    needs_mkramdisk: bool = False
    # boot media path, relative to repo root. For arm64 this lives under qemu/,
    # not build-<arch>/. Empty: this arch makes none (i386, whose `livecd` target is
    # its user-mode files).
    boot_media_rel: str = ""
    # Built binaries that get packaged into the boot media; their mtimes are
    # compared against boot media mtime (arm64 re-stage trap). Relative to
    # build-<arch>/. Empty on x86 (ninja's livecd DAG already tracks this).
    staged_bins_rel: tuple[str, ...] = ()


_CFGS = {
    "i386": ArchBuild(
        arch="i386",
        ninja_targets=("livecd",),
    ),
    "amd64": ArchBuild(
        arch="amd64",
        ninja_targets=("livecd",),
        boot_media_rel="build-amd64/livecd.iso",
    ),
    "arm64": ArchBuild(
        arch="arm64",
        # The same `livecd` DAG as x86: every add_cd_file(... FOR livecd) target,
        # which is exactly the set mkramdisk.sh stages (it lays out the livecd list).
        # This was a hand-picked list of ~45 targets for most of arm64's life, and
        # each file missing from it shipped STALE on the ramdisk -- fastfat,
        # ramdisk.sys, pl011, gdi32, user32, advapi32, shell32, explorer and winlogon
        # were all found that way, one false-green at a time. On arm64 `livecd`
        # builds the files and no ISO (boot/boot_images.cmake).
        ninja_targets=("livecd",),
        needs_mkramdisk=True,
        boot_media_rel="qemu/boot.img",
        staged_bins_rel=(
            "ntoskrnl/ntoskrnl.exe",
            "hal/halarm64/hal.dll",
            "boot/freeldr/uefildr/uefildr.efi",
            "win32ss/win32k.sys",
            "dll/win32/kernel32/kernel32.dll",
            "win32ss/gdi/gdi32/gdi32.dll",
            "win32ss/user/user32/user32.dll",
            "dll/win32/advapi32/advapi32.dll",
            "dll/win32/shell32/shell32.dll",
            "drivers/filesystems/fastfat/fastfat.sys",
            "drivers/storage/class/ramdisk/ramdisk.sys",
            "drivers/serial/pl011/pl011.sys",
            "drivers/input/arm64input/arm64input.sys",
            "drivers/video/sysfb/sysfb.sys",
            "drivers/network/netstack/netstack.sys",
            "drivers/network/afd/afd.sys",
            "dll/win32/msafd/msafd.dll",
            "dll/win32/mswsock/mswsock.dll",
            "base/applications/network/nettest/nettest.exe",
            "boot/bootdata/system",
        ),
    ),
}


ARM64_MEDIA_DIR_ENV = "VIBEOS_ARM64_MEDIA_DIR"


class MediaDirError(RuntimeError):
    """A bad VIBEOS_ARM64_MEDIA_DIR. Not a ValueError: callers that treat ValueError as
    "unknown arch" would otherwise drop the override and fall back to plain qemu/."""


def arm64_media_dir() -> str:
    """arm64's media directory: qemu/ unless VIBEOS_ARM64_MEDIA_DIR names another,
    repo-relative (tools/vibeos-build/src/arm64_media.rs is the same rule, and every
    reader of the media goes through one of the two)."""
    raw = os.environ.get(ARM64_MEDIA_DIR_ENV, "").strip()
    if not raw:
        return "qemu"
    p = PurePosixPath(raw)
    if p.is_absolute() or ".." in p.parts:
        raise MediaDirError(
            f"{ARM64_MEDIA_DIR_ENV}={raw!r} must be a directory relative to the repo root, "
            "inside it"
        )
    return raw.rstrip("/")


def arch_build(arch: str) -> ArchBuild:
    b = base_arch(arch)
    if b not in _CFGS:
        raise ValueError(f"unknown arch {arch!r}; choose from {ACCEPTED_ARCHES}")
    if b == "arm64":
        return replace(_CFGS[b], boot_media_rel=f"{arm64_media_dir()}/boot.img")
    return _CFGS[b]


# Rust workspace source root (one hash of this answers "did any rust source
# change since the build").
RUST_SRC_DIRS = ("sdk/lib/rust",)
