"""Unattended-install smoke (amd64-bios, amd64-uefi): `bootcdregtest.iso`
installs onto a blank disk, and the installed disk then boots to the desktop with no CD
attached. Under BIOS setup writes FreeLdr's MBR and VBR; under UEFI it copies uefildr.efi
to the system partition's removable-media path (`\\EFI\\BOOT\\BOOT<arch>.EFI`), which the
firmware boots with no NVRAM entry, so stage 2 needs nothing from stage 1's firmware.

Nothing else runs the installer. Every other boot starts from the livecd, an image
that was laid down at build time, so setuplib's disk-writing half (partitioning,
formatting, the file copy, the hives, the boot loader) and usetup itself -- the
bootcd's smss.exe -- were all Rust that no gate had ever executed.

Two VMs over one disk image:

1. The CD and the blank disk. usetup reads the CD's `unattend.inf`, partitions,
   formats, copies, installs the boot loader, and reboots. `-no-reboot`
   turns that reboot into QEMU exiting, which is the end of the stage.
2. The disk alone. It boots FreeLdr from the MBR, runs the second (GUI) stage, reboots
   on its own, and comes up to Explorer. This VM allows reboots, so the stage is one
   serial stream across every boot, and the reboot count is checked.
3. Inside stage 2, a third boot (VIBEOS_INSTALL_PERSIST=0 skips it): the installed disk
   is the one place the registry outlives a boot, so it carries `sysfbprobe persist`.
   Between the stages the harness puts the probe
   in ReactOS\\bin and points regtest.cmd (which unattend.inf's [GuiRunOnce] runs on the
   first desktop) at it. The probe disables the idle root sysfb instance through setupapi
   and reboots cleanly; on the third boot the device must come up disabled
   (CM_PROB_DISABLED, CONFIGFLAG_DISABLED kept), and the probe enables it and reports.
   On by default since it first passed from a full install (2026-11-28,
   20261128-233912-8zudaB). Before that it found an installed system that never installed
   a device and a disable that lasted one boot (roadmap bug registry, "Installed system
   never installed a device").

The target disk and the input path are chosen by environment, which `vibeos-cli install-smoke`
sets from its options: VIBEOS_INSTALL_TARGET (`ide`, the default; `nvme`; `usb`, a USB mass-
storage disk on a qemu-xhci), VIBEOS_INSTALL_INPUT (`ps2`, the default; `xhci`, a USB keyboard
and tablet on a qemu-xhci with the i8042 switched off, which is how every input device on the
OptiPlex 9020 bench sits), VIBEOS_INSTALL_DECOY (`none`, the default; `nvme`: a random-filled
NVMe enumerated ahead of the target, standing in for the board's netboot NVMe -- the CD's
unattend.inf then gains `DestinationDiskBus = <target bus>`, setup must install onto the target
by its bus, and the decoy is hashed after each stage), VIBEOS_INSTALL_MEMORY (default 1G) and
VIBEOS_INSTALL_DISK_SIZE (default 4G); VIBEOS_INSTALL_CD boots a prepared stage-1 CD instead
(`tools/optiplex/netboot.sh build-setup`, the board's image); VIBEOS_INSTALL_DAMAGED=<file> says
that this CD is damaged there, so the run passes if setup names that file and stops;
VIBEOS_INSTALL_USER=1 has somebody who is not an administrator use the installed system (see
_USER). VIBEOS_INSTALL_NIC=rtl8139 gives the installed disk a network card that an NDIS driver
runs; each boot after the first must then get an address, and the run prints one line that starts
with "[install] network card" and ends with OK or FAIL. The CD stays on IDE in stage 1: it is
the installer's medium, not what is under test.
Daily-driver plan steps D1-D2
(docs/engineering/daily-driver-self-hosting-plan.md).

Media: a fresh `vibeos-cli build --arch <base arch>`. The test then builds `bootcdregtest`
itself (an mkisofs over the same build tree, a minute or two), so the CD can never be
older than the build it is checked against.
"""

from __future__ import annotations

import configparser
import errno
import fcntl
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
import time
from collections.abc import Callable
from pathlib import Path

import pytest
from PIL import Image, ImageChops

from tests.qemu import fat_folders, hive_rights, ovmf, restart_network, setupcab, setupscreen
from tests.qemu import vm as vm_mod
from tests.qemu.cli import config as cli_config
from tests.qemu.cli.archcfg import base_arch
from tests.qemu.cli.provenance import check_staleness
from tests.qemu.qmp_client import QmpError
from tests.qemu.test_smoke import _FATAL_MARKERS
from tests.qemu.vm import PROJECT_DIR, QEMU_DIR, ArchConfig, QemuVM, launch_with_retry

INSTALL_ARCHES = ("amd64-bios", "amd64-uefi")

# OVMF (code, vars template) per UEFI arch -- the same images their smoke configs boot.
_OVMF = {
    "amd64-uefi": (
        Path("/usr/share/OVMF/OVMF_CODE_4M.fd"),
        Path("/usr/share/OVMF/OVMF_VARS_4M.fd"),
    ),
}
# txtsetup.sif's per-arch [SourceDisksFiles.<arch>] section.
_SIF_ARCH = {"amd64": "amd64"}


def _build(arch: str) -> Path:
    return PROJECT_DIR / f"build-{base_arch(arch)}"


def _iso(arch: str) -> Path:
    return _build(arch) / "bootcdregtest.iso"


_DISK_NAME = "install.qcow2"
_DISK_SIZE = os.environ.get("VIBEOS_INSTALL_DISK_SIZE", "4G")
_TARGETS = ("ide", "nvme", "usb", "sata")
_INPUTS = ("ps2", "xhci")
_TARGET = os.environ.get("VIBEOS_INSTALL_TARGET", "ide")
_INPUT = os.environ.get("VIBEOS_INSTALL_INPUT", "ps2")
_MEMORY = os.environ.get("VIBEOS_INSTALL_MEMORY", "1G")
_DECOYS = ("none", "nvme")
_DECOY = os.environ.get("VIBEOS_INSTALL_DECOY", "none")
# usetup's unattended DestinationDiskBus (setuplib CheckUnattendedSetup) per target bus.
_TARGET_BUS = {"ide": "ata", "nvme": "nvme", "usb": "usb", "sata": "sata"}
_DECOY_DISK = "decoy.raw"
_SECOND_DECOY = "decoy2.raw"  # test_setup_answers.py
_DECOY_CD = "bootcd-bus.iso"
# A prepared stage-1 CD instead of bootcdregtest.iso: `tools/optiplex/netboot.sh build-setup`'s
# RAM-disk image, so the exact image staged for the board is what gets rehearsed. It already
# carries DestinationDiskBus, so --decoy does not remaster it.
_CD = os.environ.get("VIBEOS_INSTALL_CD", "")
_DAMAGED = os.environ.get("VIBEOS_INSTALL_DAMAGED", "")
# unattend.inf installs onto disk 0, and the harness's virtio-blk scratch disk can enumerate
# ahead of the target: USB mass storage always comes after it, and once boot drivers were
# told of devices enumerated before they loaded (IopSetServiceEnumData's Enum keys), it came
# ahead of the q35's AHCI disk too. The install needs no scratch disk: leave it unattached.
os.environ.setdefault("VIBEOS_QEMU_NO_SCRATCH", "1")

# usetup prints these (usetup-rust SuccessPage / QuitPage). The success line is the
# end of stage 1; the quit line means setup gave up and is about to reboot anyway.
_SETUP_DONE = "[USETUP] installation succeeded"
_SETUP_QUIT = "[USETUP] setup quit"
_SETUP_PAGE = "[USETUP] page "
# Setup goes on without a file that is not on the CD. No file of ours is optional: list one here,
# with its reason, if that changes.
_SKIPPED = re.compile(r"trying to copy file '([^']+)' \(error (0x[0-9a-f]+)\), skipping it")
_MAY_BE_SKIPPED: frozenset[str] = frozenset()
# The pages an unattended setup stays on long enough to be seen, whatever the host's speed.
_PAGES_SEEN = {"file-copy", "registry"}
# Pages that by keyboard are not reached with a blank disk, or pass too fast.
_PAGES_NOT_ASKED = {
    *("upgrade-repair", "check", "flush"),
    *("gpt-message", "delete", "change-system", "format-warning"),
    # test_setup_answers.py goes to these, on disks that hold something.
    *("answer-disk", "boot-disk-asks", "boot-disk-data", "disk-data"),
}
_SMSS = "[SMSS] _main entered"
_EXPLORER = "[EXPLORER] _tWinMain entered"
# The Command Prompt's icon on the installed desktop (1024x768), and what its start and end print.
# One that somebody opens has no arguments. The first logon runs others (`cmd /C ...`), whose ends
# may still be unread here.
_CMD_ICON = (36, 318)
_CMD_OPENED = "[CMD] _tmain entered, argc=1"
_CMD_READY = "[CMD] Initialize() done"
_CMD_ENDED = "[EXIT-THR] image=cmd.exe exit_status="
# Typed into the 32-bit Command Prompt: it ends with 3264 if its variables are those of a 32-bit
# program on 64-bit Windows, else with 1.
_IN_32_BIT = (
    "if /i %processor_architecture%%processor_architew6432%==x86amd64",
    'if "%programfiles%"=="%programfiles(x86)%"',
    'if not "%programfiles%"=="%programw6432%" exit 3264',
)
_IS_32_BIT = _CMD_ENDED + "0xcc0 "
# A fault that took the shell down, and one that user32 swallowed: the menu then never opens.
_SHELL_FAULTS = ("Unhandled exception", "Got exception in hooked DefWindowProc")
# winlogon's HandleLogon, once the shell runs in the user's token, and explorer once the desktop
# window exists. _EXPLORER alone passed an install whose Administrator was refused their own
# registry hive, so the desktop was never created (20261223-001503-Zq7ehd).
_LOGON = "[WINLOGON] logged on as Administrator, shell started"
_DESKTOP = "[EXPLORER] startup: shell window ready"
# msgina's logon screen: the Ctrl+Alt+Del notice, the dialog behind it, a refused attempt.
_LOGON_SCREEN = "[MSGINA] waiting for Ctrl+Alt+Del"
_LOGON_DIALOG = "[MSGINA] logon dialog up"
_LOGON_REFUSED = "[MSGINA] logon refused"
_NO_AUTO_LOGON = "AutoLogon with an Administrator password is not supported yet"
# sysfbprobe's persist mode (tools/payloads/sysfbprobe): the verdict line, printed on the third
# boot (or on the second, when it fails before rebooting).
_PERSIST_DONE = "[SYSFBPROBE] done VERDICT="
_PERSIST_PASS = "[SYSFBPROBE] done VERDICT=PASS"
_PERSIST_FAIL = "[SYSFBPROBE] done VERDICT=FAIL"
# Stage 3 runs unless VIBEOS_INSTALL_PERSIST=0: see the module docstring.
#
# VIBEOS_INSTALL_PASSWORD=1: the answer file sets an Administrator password. The second boot must
# then stop at the logon screen (setup says that AutoLogon, asked for too, is not supported),
# refuse a wrong and an empty password, and take the right one, and the password must not be on
# the finished disk in plain text, free space included. The persist probe runs from the first
# automatic desktop, so that stage is off.
_PASSWORD = os.environ.get("VIBEOS_INSTALL_PASSWORD", "0") == "1"
_TEST_PASSWORD = "vibetestpw7x3q"  # made up for this test
# VIBEOS_INSTALL_USER=1: somebody who is not an administrator uses the installed system.
# tools/payloads/userlogon makes the user on Administrator's desktop and reboots; the third boot
# logs the user on, and the same program then tries what a user does: printers, network settings,
# a program started as an administrator. It takes the persist probe's place.
_USER = os.environ.get("VIBEOS_INSTALL_USER", "0") == "1"
_USER_DONE = "[USERLOGON] done VERDICT="
_USER_FAIL = f"{_USER_DONE}FAIL"
_USER_LOGON = "[WINLOGON] logged on as vibeuser, shell started"
_USER_AS_ADMIN = "[USERLOGON] started as administrator: 1"
# What a service prints when it cannot act as its caller; an ordinary user can't be the cause.
_IMPERSONATION_FAILED = ("ImpersonateNamedPipeClient failed", "RpcImpersonateClient failed")
# VIBEOS_INSTALL_FAT16=1: onto an existing FAT16 partition of 2 GB, which setup keeps. Setup itself
# formats FAT16 only below 512 MB, less than the system needs, so nothing else installs onto it.
_FAT16 = os.environ.get("VIBEOS_INSTALL_FAT16", "0") == "1"
# VIBEOS_INSTALL_NIC=rtl8139: the installed disk boots with this network card, which an NDIS driver
# runs, and must have an address after each restart (restart_network.py).
_NIC = os.environ.get("VIBEOS_INSTALL_NIC", "")

# VIBEOS_INSTALL_RESOLUTION=3840x2160: the resolution the UEFI firmware starts in.
_RESOLUTION = os.environ.get("VIBEOS_INSTALL_RESOLUTION", "")

# Text setup asks its questions, and the test answers them by reading the screen and pressing keys;
# the second (GUI) half still takes its answers from the file. The default for a plain UEFI install,
# so that a gate, which also installs under BIOS, runs setup both ways. VIBEOS_INSTALL_KEYBOARD=0/1
# decides it for any arch.
_KEYBOARD_SET = os.environ.get("VIBEOS_INSTALL_KEYBOARD")


# VIBEOS_INSTALL_NEIGHBOUR=1: the disk already has a partition with a file on it, as a PC with
# another system or with data has, and setup installs into the free space behind it. By keyboard,
# because the answer file names partition 1. Setup must not change a byte of that partition, and
# the installed system must leave the file as it was.
_NEIGHBOUR = os.environ.get("VIBEOS_INSTALL_NEIGHBOUR", "0") == "1"
_NEIGHBOUR_START, _NEIGHBOUR_SIZE = 2048, 1 << 20  # sectors: 512 MiB from 1 MiB on
_NEIGHBOUR_FILE = "NEIGHBOR.BIN"


def _by_keyboard(arch: str) -> bool:
    if _KEYBOARD_SET is not None:
        return _KEYBOARD_SET == "1"
    return (
        arch == "amd64-uefi" and _TARGET == "ide" and _DECOY == "none" and not _CD and not _PASSWORD
    )


# VIBEOS_QEMU_IDENODMA=1: setup and the installed system boot with /IDENODMA, as somebody would
# whose disk fails with DMA. Both stages must then say that they keep the drives in PIO.
_IDE_NO_DMA = os.environ.get("VIBEOS_QEMU_IDENODMA", "0") == "1"
_IDE_NO_DMA_MARKER = "[UNIATA] /IDENODMA"
_PERSIST = os.environ.get("VIBEOS_INSTALL_PERSIST", "1") != "0" and not _PASSWORD and not _USER
_INSTALLED_BOOTS = 3 if _PERSIST or _USER else 2


def _firmware_args(arch: str, work_dir: Path) -> list[str]:
    """OVMF pflash for the UEFI arches (a fresh VARS per stage), nothing for SeaBIOS."""
    if arch not in _OVMF:
        return []
    code, template = _OVMF[arch]
    if code.parent == QEMU_DIR:
        # Our firmware is not in git; provision it from the pinned store (qemu/firmware.sh).
        for blob in (code, template):
            subprocess.run(
                [
                    "bash",
                    "-c",
                    'source "$1" && ensure_firmware "$2"',
                    "_",
                    str(QEMU_DIR / "firmware.sh"),
                    blob.name,
                ],
                check=True,
            )
    raw, vars_ = work_dir / "ovmf_vars.fd", work_dir / "ovmf_vars.qcow2"
    shutil.copy2(template, raw)
    if _RESOLUTION:
        ovmf.set_resolution(raw, *map(int, _RESOLUTION.split("x")))
    subprocess.run(
        ["qemu-img", "convert", "-f", "raw", "-O", "qcow2", str(raw), str(vars_)],
        check=True,
        capture_output=True,
    )
    raw.unlink()
    return [
        "-drive",
        f"if=pflash,format=raw,file={code},readonly=on",
        "-drive",
        f"if=pflash,format=qcow2,file={vars_}",
    ]


def _target_args(disk: Path, boot: bool) -> list[str]:
    """The install disk on the chosen bus; `boot` makes it the firmware's first choice."""
    if _TARGET not in _TARGETS:
        raise ValueError(
            f"VIBEOS_INSTALL_TARGET={_TARGET!r}: expected one of {', '.join(_TARGETS)}"
        )
    index = ",bootindex=0" if boot else ""
    drive = ["-drive", f"file={disk},format=qcow2,if=none,id=inst"]
    if _TARGET == "nvme":
        # Behind a PCI bridge, as on the board (a root port): a bridge's non-prefetchable
        # window is 32-bit, so the NVMe's BAR stays below 4 GiB. On the root bus SeaBIOS maps
        # that 64-bit BAR high once the guest has RAM above 4 GiB, then refuses it ("Can not
        # map memory bar over 4Gig") and boots nothing: `-m 32G` got "No bootable device".
        return [
            *drive,
            "-device",
            "pci-bridge,id=instbr,chassis_nr=1",
            "-device",
            f"nvme,serial=VIBEOSINST0,drive=inst,bus=instbr,addr=1{index}",
        ]
    if _TARGET == "usb":
        # Its own controller, apart from the input one: a stick in a back port and the
        # keyboard on another are separate root ports on the board, too. removable=on because
        # real sticks set the SCSI RMB bit, so the disk reports RemovableMedia: with
        # removable=off (FixedMedia) vfatlib's "FixedMedia means hard disk" test passed here
        # while on the OptiPlex 9020 it formatted the stick's partition as a superfloppy with
        # BIOS drive 0x00, and the installed stick's boot sector printed "Disk error".
        return [
            *drive,
            "-device",
            "qemu-xhci,id=instxhci",
            "-device",
            f"usb-storage,bus=instxhci.0,drive=inst,removable=on{index}",
        ]
    # "ide" is the i440fx's PIIX IDE, "sata" the q35's ICH9 AHCI (see _machine): both name
    # their first port ide.0.
    return [*drive, "-device", f"ide-hd,drive=inst,bus=ide.0,unit=0{index}"]


# QEMU's log of what arrives at the disk. The guest's own answer proves nothing here: uniata
# used to report every flush as done and send none.
_DISK_TRACE = {
    "ide": ["ide_bus_exec_cmd"],
    "sata": ["ide_bus_exec_cmd"],
    "nvme": ["pci_nvme_write", "pci_nvme_flush_ns"],
    "usb": ["scsi_req_parsed"],
}


def _trace_args() -> list[str]:
    return [a for event in _DISK_TRACE[_TARGET] for a in ("-trace", event)]


def _writes_and_flushes(log: str) -> str:
    """One letter for each write (w) and flush (f) that QEMU logged, in order."""
    if _TARGET == "nvme":
        return "".join(
            "f" if "pci_nvme_flush_ns" in line else "w"
            for line in log.splitlines()
            if "pci_nvme_flush_ns" in line or "pci_nvme_write" in line
        )
    if _TARGET == "usb":  # SCSI: WRITE(6/10/16), SYNCHRONIZE CACHE(10/16)
        kinds = {0x0A: "w", 0x2A: "w", 0x8A: "w", 0x35: "f", 0x91: "f"}
        codes = [int(c) for c in re.findall(r"scsi_req_parsed .*?command (\d+)", log)]
    else:  # ATA: WRITE SECTORS/MULTIPLE/DMA, each with its 48-bit form, FLUSH CACHE (EXT)
        kinds = {c: "w" for c in (0x30, 0x34, 0xC5, 0x39, 0xCA, 0x35, 0x3D, 0x61)}
        kinds |= {0xE7: "f", 0xEA: "f"}
        codes = [int(c, 16) for c in re.findall(r"ide_bus_exec_cmd .*?cmd (0x\w+)", log)]
    return "".join(kinds.get(c, "") for c in codes)


def _check_flushes(arch: str, work: Path, stage: str, one_shutdown: bool) -> list[str]:
    """Flushes reach the disk while the stage works, and one follows its last write."""
    seen = _writes_and_flushes((work / f"{arch}_qemu.stderr.log").read_text(errors="replace"))
    print(f"[install] {stage}: {seen.count('w')} writes and {seen.count('f')} flushes at the disk")
    if "w" not in seen:
        return [f"{stage}: QEMU's trace {_DISK_TRACE[_TARGET]} shows no write: check its format"]
    if one_shutdown and "fw" not in seen:
        return [f"{stage}: text setup sent no flush while it ran"]
    if one_shutdown and not seen.endswith("f"):
        return [f"{stage}: the last write was not flushed"]
    return []


def _machine(args: list[str]) -> list[str]:
    """The harness machine, made a q35 for the "sata" target.

    The board's disks are on an ICH9-class AHCI whose INTx the ACPI _PRT routes to an I/O
    APIC input (16-23) its Interrupt Line register (the BIOS's 8259 number) does not name.
    The i440fx hides that class of bug: its IDE uses ISA IRQs 14/15, and its PIRQ links land
    on the very inputs the Interrupt Line names, so a driver that connects the Interrupt Line
    still works. q35 behaves as the board does: setup that connects AHCI before pci.sys has
    routed it waits forever, as the OptiPlex 9020 did.
    """
    if _TARGET != "sata":
        return args
    out = list(args)
    for i, a in enumerate(out[:-1]):
        if a in ("-M", "-machine") and out[i + 1].split(",")[0] == "pc":
            out[i + 1] = "q35" + out[i + 1][2:]
            return out
    raise ValueError(f"VIBEOS_INSTALL_TARGET=sata: no '-M pc' to make a q35 in {args}")


def _decoy_args(work: Path) -> list[str]:
    """The board's NVMe stand-in: random bytes on an NVMe that enumerates before the target,
    so it is NT disk 0 and BIOS disk 80h, as the bench NVMe (its GRUB/iPXE chain) is. Setup
    must install by bus and leave it byte-identical; the test hashes it after each stage."""
    args: list[str] = []
    for number, name in enumerate((_DECOY_DISK, _SECOND_DECOY)):
        decoy, suffix = work / name, number or ""
        if decoy.is_file():
            args += [
                "-drive",
                f"file={decoy},format=raw,if=none,id=decoy{suffix}",
                "-device",
                f"pci-bridge,id=decoybr{suffix},chassis_nr={2 + number}",
                "-device",
                f"nvme,serial=VIBEOSDECOY{number},drive=decoy{suffix},bus=decoybr{suffix},addr=1",
            ]
    return args


def _remaster(arch: str, work: Path, setting: str, ask: bool = False) -> None:
    """A copy of the CD (_DECOY_CD) whose unattend.inf also has `setting`, or with `ask` one that
    text setup doesn't follow (_answer_gui_setup)."""
    unattend = work / "unattend.inf"
    subprocess.run(
        [
            "xorriso",
            "-osirrox",
            "on",
            "-indev",
            str(_iso(arch)),
            "-extract",
            "/reactos/unattend.inf",
            str(unattend),
        ],
        check=True,
        capture_output=True,
    )
    unattend.chmod(0o644)
    text = unattend.read_text("latin-1")
    marker = "[Unattend]"
    assert marker in text, f"{_iso(arch)}: unattend.inf has no {marker} section"
    if ask:
        text, changed = re.subn(r"(?mi)^(UnattendSetupEnabled\s*=\s*)yes", r"\1no", text)
        assert changed == 1, f"{_iso(arch)}: unattend.inf has {changed} UnattendSetupEnabled lines"
    # One line per key: the CD's own one goes.
    key = re.escape(setting.split("=")[0].strip())
    text = re.sub(rf"(?mi)^{key}[ \t]*=.*\r?\n", "", text)
    unattend.write_text(text.replace(marker, f"{marker}\r\n{setting}", 1), "latin-1")
    subprocess.run(
        [
            "xorriso",
            "-indev",
            str(_iso(arch)),
            "-outdev",
            str(work / _DECOY_CD),
            "-boot_image",
            "any",
            "replay",
            "-map",
            str(unattend),
            "/reactos/unattend.inf",
        ],
        check=True,
        capture_output=True,
    )


def _arm_decoy(arch: str, work: Path) -> str:
    """Create the decoy disk and a copy of the CD whose unattend.inf picks the target by
    bus; returns the decoy's SHA-256."""
    if _DECOY not in _DECOYS:
        raise ValueError(f"VIBEOS_INSTALL_DECOY={_DECOY!r}: expected one of {', '.join(_DECOYS)}")
    if _TARGET == _DECOY:
        raise ValueError(f"the decoy ({_DECOY}) cannot share the target's bus ({_TARGET})")
    decoy = work / _DECOY_DISK
    with decoy.open("wb") as out:
        out.write(os.urandom(64 << 20))
    if not _CD:
        _remaster(arch, work, f"DestinationDiskBus = {_TARGET_BUS[_TARGET]}")
    return _sha256(decoy)


def _sha256(path: Path) -> str:
    import hashlib

    digest = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def _input_args() -> list[str]:
    """xHCI-only input: no i8042 at all, a USB keyboard and tablet on a qemu-xhci."""
    if _INPUT not in _INPUTS:
        raise ValueError(f"VIBEOS_INSTALL_INPUT={_INPUT!r}: expected one of {', '.join(_INPUTS)}")
    if _INPUT == "ps2":
        return []
    return [
        "-machine",
        "i8042=off",
        "-device",
        "qemu-xhci,id=inxhci",
        "-device",
        "usb-kbd,bus=inxhci.0",
        "-device",
        "usb-tablet,bus=inxhci.0",
    ]


def _vga_args() -> list[str]:
    # The default 16 MB of video memory do not hold a 4K picture.
    return ["-vga", "std", *(["-global", "VGA.vgamem_mb=64"] if _RESOLUTION else [])]


def _setup_args(self, work_dir: Path) -> list[str]:
    """Stage 1: boot the regtest CD with the blank install disk attached."""
    cd = Path(_CD) if _CD else self.disk.parent / _DECOY_CD
    return [
        *_machine(self.machine_args),
        "-m",
        self.memory,
        *_firmware_args(self.arch, work_dir),
        *_decoy_args(self.disk.parent),
        *_target_args(self.disk, boot=False),
        *_input_args(),
        *_trace_args(),
        "-drive",
        f"id=cd0,if=none,format=raw,file={cd if cd.is_file() else _iso(self.arch)},readonly=on",
        "-device",
        "ide-cd,drive=cd0,bus=ide.1,unit=0,bootindex=0",
        *_vga_args(),
        "-display",
        "none",
        "-no-reboot",
    ]


def _installed_args(self, work_dir: Path) -> list[str]:
    """Stage 2: the installed disk alone, reboots allowed (GUI setup reboots once)."""
    return [
        *_machine(self.machine_args),
        "-m",
        self.memory,
        *_firmware_args(self.arch, work_dir),
        *_decoy_args(self.disk.parent),
        *_target_args(self.disk, boot=True),
        *restart_network.qemu_args(_NIC),
        *_input_args(),
        *_trace_args(),
        *_vga_args(),
        "-display",
        "none",
    ]


def _stage(arch: str, disk: Path, installed: bool) -> ArchConfig:
    """The arch's smoke config with the install stage's media, marker and budgets."""
    base = vm_mod.ARCH_CONFIGS[arch]
    assert isinstance(base, type), f"{arch}: ARCH_CONFIGS entry is not a config class"
    cls = type(
        f"_{'Installed' if installed else 'Setup'}Stage",
        (base,),
        {"qemu_args": _installed_args if installed else _setup_args},
    )
    config = cls()
    config.disk = disk  # type: ignore[attr-defined]
    # Partition, format, ~1000 files out of a cabinet and the hive import, under TCG: the
    # registry page alone runs 20+ minutes. A crash still ends the stage at once (fatal
    # markers are polled), so the budget only bounds a genuine stall.
    config.boot_timeout = 3600.0
    config.hang_silence_seconds = 600.0
    config.memory = _MEMORY
    config.temp_disk = False  # the install disk must be disk 0 (unattend.inf)
    if installed:
        config.boot_marker = (
            _PERSIST_DONE
            if _PERSIST
            else _USER_DONE
            if _USER
            else _LOGON_SCREEN
            if _PASSWORD
            else _EXPLORER
        )
        config.desktop_settle_seconds = 0.0 if _PERSIST or _PASSWORD or _USER else 15.0
        if not (_PERSIST or _PASSWORD or _USER):
            config.then_marker = _DESKTOP  # type: ignore[attr-defined]
        # GUI setup runs on the first boot -- with Explorer already up beside it (winlogon
        # spawns the shell without waiting for setup) -- and reboots when it finishes; the
        # marker that counts is the desktop of the SECOND boot -- or, with the persist stage,
        # the second boot's desktop runs `sysfbprobe persist`, which reboots once more, and
        # the marker is the probe's verdict on the THIRD boot.
        config.boots_required = _INSTALLED_BOOTS  # type: ignore[attr-defined]
    else:
        config.boot_marker = _SETUP_DONE
        config.desktop_settle_seconds = 0.0
    return config


def _missing_boot_drivers(arch: str) -> list[str]:
    """txtsetup.sif's boot drivers (media 'x') that the CD does not carry.

    setupldr loads each one, and on BIOS a missing one stops the boot at a "Cannot load
    boot driver" message box that waits for a key: an unattended run then sits silent
    until its timeout. The fork pruned sacdrv, isapnp and floppy and left their rows, and
    that is exactly what the first run of this test found, 30 minutes later.
    """
    listing = (_build(arch) / "boot" / "bootcdregtest.stripped.lst").read_text().lower()
    on_cd = set(re.findall(r"/([^/=\n]+)=", listing))
    sections = ("sourcedisksfiles", f"sourcedisksfiles.{_SIF_ARCH[base_arch(arch)]}")
    section, missing = "", []
    for raw in (
        (PROJECT_DIR / "boot" / "bootdata" / "txtsetup.sif").read_text("latin-1").splitlines()
    ):
        line = raw.split(";")[0].strip()
        if line.startswith("["):
            section = line.strip("[]").lower()
            continue
        if section not in sections or "=" not in line:
            continue
        name, fields = (part.strip() for part in line.split("=", 1))
        media = fields.split(",")[6].strip() if fields.count(",") >= 6 else ""
        if media == "x" and name.lower() not in on_cd:
            missing.append(name)
    return missing


def _missing_computer_files(arch: str) -> list[str]:
    """[Files.<computer>] rows, for every computer type this arch offers, naming a source the
    CD does not carry. Setup picks the type by hardware detection and copies that row's
    kernel and HAL; a missing source is logged and skipped, so the install "succeeds" with
    no hal.dll (the retired i386 rows named upstream's halacpi/halapic flavors, which this
    tree never built) and the installed disk cannot boot.
    """
    listing = (_build(arch) / "boot" / "bootcdregtest.stripped.lst").read_text().lower()
    on_cd = set(re.findall(r"/([^/=\n]+)=", listing))
    nt = {"amd64": "ntamd64"}[base_arch(arch)]
    section, types, files = "", set(), {}
    for raw in (
        (PROJECT_DIR / "boot" / "bootdata" / "txtsetup.sif").read_text("latin-1").splitlines()
    ):
        line = raw.split(";")[0].strip()
        if line.startswith("["):
            section = line.strip("[]").lower()
        elif "=" in line and section == f"computer.{nt}":
            types.add(line.split("=", 1)[0].strip().lower())
        elif "=" in line and section.startswith("files."):
            files.setdefault(section[len("files.") :], []).append(line.split("=", 1)[0].strip())
    return sorted(
        f"{kind}: {name}"
        for kind in types
        for name in files.get(kind, [])
        if name.lower() not in on_cd
    )


def _inf_text(path: Path) -> str:
    """An INF as text: the build writes registry.inf as UTF-16 with a BOM, the sources latin-1."""
    raw = path.read_bytes()
    return raw.decode("utf-16") if raw[:2] in (b"\xff\xfe", b"\xfe\xff") else raw.decode("latin-1")


def _uninstalled_service_images(arch: str) -> list[str]:
    """hivesys.inf services whose image the CD carries but setup never copies to the disk.

    Setup copies reactos.cab plus txtsetup.sif's [SourceDisksFiles]; a NO_CAB driver with no
    row there exists on the CD and nowhere on the installed system. For a boot-start one,
    FreeLdr then stops the installed disk's first boot at a "Cannot load boot driver"
    message box (usbxhci). A boot-start image missing from the CD too is reported as well.
    """
    bootdata = PROJECT_DIR / "boot" / "bootdata"
    build = _build(arch)
    sections = ("sourcedisksfiles", f"sourcedisksfiles.{_SIF_ARCH[base_arch(arch)]}")
    listing = (build / "boot" / "bootcdregtest.stripped.lst").read_text().lower()
    on_cd = set(re.findall(r"/([^/=\n]+)=", listing))
    # reactos.dff.<config>.dyn: the cab manifest with generator expressions resolved.
    dyn = max(
        (build / "boot" / "bootdata" / "packages").glob("reactos.dff.*.dyn"),
        key=lambda f: f.stat().st_mtime,
    )
    in_cab = set(re.findall(r'[/\\]([^/\\"\s]+)"?\s+\d+\s*$', dyn.read_text().lower(), re.M))
    section, copied = "", set()
    for raw in bootdata.joinpath("txtsetup.sif").read_text("latin-1").splitlines():
        line = raw.split(";")[0].strip()
        if line.startswith("["):
            section = line.strip("[]").lower()
        elif section in sections and "=" in line:
            copied.add(line.split("=", 1)[0].strip().lower())
    services: dict[str, dict[str, str]] = {}
    # hivesys.inf, and the build's registry.inf: every driver's add_registry_inf fragment
    # concatenated (ucx01000's boot-start service lives only there, and went uncopied).
    hives = [bootdata / "hivesys.inf", build / "boot" / "bootdata" / "registry.inf"]
    for m in re.finditer(
        r'HKLM,"SYSTEM\\CurrentControlSet\\Services\\([^"\\]+)","(ImagePath|Start)",0x[0-9a-f]+,(.*)',
        "\n".join(_inf_text(h) for h in hives),
        re.I,
    ):
        services.setdefault(m.group(1), {})[m.group(2)] = m.group(3).strip().strip('"')
    # GUI setup's PnP pass installs services from the INFs, after text setup: a boot-start one
    # whose binary setup never copied stops the NEXT boot at FreeLdr's "Cannot load boot
    # driver" box (machine.inf's isapnp for the PIIX3 ISA bridge; hdc.inf's atapi).
    for inf in sorted((PROJECT_DIR / "media" / "inf").glob("*.inf")):
        text = inf.read_text("latin-1", errors="replace")
        for m in re.finditer(r"\[(\w+_Service_Inst)\](.*?)(?=^\[)", text, re.S | re.M):
            body = m.group(2)
            start = re.search(r"StartType\s*=\s*(\d+)", body)
            binary = re.search(r"ServiceBinary\s*=\s*%1[02]%\\(?:\S*\\)?([\w.]+)", body, re.I)
            if start and binary and int(start.group(1)) == 0:
                services.setdefault(f"{inf.name}:{m.group(1)}", {}).update(
                    {"ImagePath": binary.group(1), "Start": "0x0"}
                )
    missing = []
    for name, values in sorted(services.items()):
        image = values.get("ImagePath", "").split()[0:1]
        if not image:
            continue
        file = image[0].replace("\\", "/").rsplit("/", 1)[-1].lower()
        if file in in_cab or file in copied:
            continue
        if file in on_cd or int(values.get("Start", "0x3"), 16) == 0:
            missing.append(f"{name} ({file})")
    return missing


def _missing_display_services() -> list[str]:
    """txtsetup.sif [Display] services with no key in hivesys.inf.

    Setup sets the chosen display's `Services\\<service>` Start value and its `Device0` mode;
    a service the tree no longer ships stops the install at "Setup failed to update display
    registry settings" -- the VGA miniports were pruned and the rows still named them.
    """
    bootdata = PROJECT_DIR / "boot" / "bootdata"
    hive = bootdata.joinpath("hivesys.inf").read_text("latin-1").lower()
    section, missing = "", set()
    for raw in bootdata.joinpath("txtsetup.sif").read_text("latin-1").splitlines():
        line = raw.split(";")[0].strip()
        if line.startswith("["):
            section = line.strip("[]").lower()
            continue
        if section != "display" or "=" not in line:
            continue
        fields = [f.strip() for f in line.split("=", 1)[1].split(",")]
        if len(fields) > 2 and fields[2]:
            svc = fields[2].lower()
            if f"services\\{svc}\\device0" not in hive:
                missing.add(fields[2])
    return sorted(missing)


@pytest.fixture(autouse=True)
def restore_vm() -> None:
    """Overrides conftest's: that one depends on the shared livecd `vm` fixture, and
    would boot (and clean-rebuild) a whole desktop before this test ran."""


@pytest.fixture(scope="module")
def install_disk(arch: str, tmp_path_factory: pytest.TempPathFactory) -> Path:
    if arch not in INSTALL_ARCHES:
        pytest.skip(f"the install smoke runs on {', '.join(INSTALL_ARCHES)}")
    restart_network.check_card(_NIC)
    freshness = check_staleness(PROJECT_DIR, base_arch(arch))
    assert freshness.fresh, f"vibeos-cli build --arch {base_arch(arch)}: {freshness.reasons}"
    # One ninja per build dir: two install-smokes of one arch (usb + sata in parallel) both
    # ran it against a stale bootcdregtest once, and one failed (20261219-144833-sTKTeL).
    with open(_build(arch) / ".install-smoke-ninja.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        built = subprocess.run(
            ["bash", str(PROJECT_DIR / "tools" / "canon-run.sh"), "ninja", "bootcdregtest"],
            cwd=_build(arch),
            capture_output=True,
            text=True,
        )
    # ninja's own FAILED/error lines, not just the tail: cargo's target lists fill the tail.
    errors = [
        line
        for line in (built.stdout + built.stderr).splitlines()
        if line.startswith("FAILED:") or "error" in line.lower()
    ]
    assert built.returncode == 0 and _iso(arch).is_file(), (
        f"ninja bootcdregtest failed ({built.returncode}):\n"
        + "\n".join(errors[:40])
        + f"\n--- tail ---\n{built.stdout[-2000:]}{built.stderr[-2000:]}"
    )
    missing = _missing_boot_drivers(arch)
    assert not missing, f"txtsetup.sif lists boot drivers the CD does not carry: {missing}"
    computer = _missing_computer_files(arch)
    assert not computer, f"txtsetup.sif computer types name files the CD lacks: {computer}"
    images = _uninstalled_service_images(arch)
    assert not images, f"hive services whose image setup never installs: {images}"
    services = _missing_display_services()
    assert not services, f"txtsetup.sif [Display] names services hivesys.inf lacks: {services}"
    work = tmp_path_factory.mktemp("install")
    disk = work / _DISK_NAME
    resume = os.environ.get("VIBEOS_INSTALL_STAGE1_DISK")
    if resume:
        # Iterate on the installed system without replaying text setup (12-15 min under TCG):
        # start from a disk a previous run left right after stage 1 (<basetemp>/install0/
        # install.qcow2), with the named binaries refreshed from this build first.
        shutil.copyfile(resume, disk)
        refresh = [n for n in os.environ.get("VIBEOS_INSTALL_REFRESH", "").split(",") if n]
        _refresh_installed_files(arch, disk, refresh)
        (work / "stage1-resumed").write_text(f"{resume}\nrefreshed: {refresh}\n")
        return disk
    subprocess.run(
        ["qemu-img", "create", "-f", "qcow2", str(disk), _DISK_SIZE],
        check=True,
        capture_output=True,
    )
    if _TARGET == "usb":
        _partition_like_a_retail_stick(disk, work)
    if _FAT16:
        plain = _TARGET != "usb" and _DECOY == "none" and not (_CD or _PASSWORD)
        assert plain, "VIBEOS_INSTALL_FAT16 is alone"
        _lay_out_fat16(disk, work)
        _remaster(arch, work, "FormatPartition = 0")
    if _NEIGHBOUR:
        alone = _TARGET != "usb" and _DECOY == "none" and not (_CD or _PASSWORD or _FAT16)
        assert alone and _by_keyboard(arch), "VIBEOS_INSTALL_NEIGHBOUR: plain disk, by keyboard"
        _lay_out_neighbour(disk, work)
    if _DECOY != "none":
        (work / "decoy.sha256").write_text(_arm_decoy(arch, work))
    if _PASSWORD:
        assert _DECOY == "none" and not _CD, "VIBEOS_INSTALL_PASSWORD remasters the plain CD"
        _remaster(arch, work, f"AdminPassword = {_TEST_PASSWORD}\r\nAutoLogon = yes")
    if _by_keyboard(arch):
        assert _DECOY == "none" and not _CD and not _PASSWORD, "VIBEOS_INSTALL_KEYBOARD is alone"
        _remaster(arch, work, "; answered by keyboard", ask=True)
    if _IDE_NO_DMA and not _CD:
        cd = work / _DECOY_CD
        data = (cd if cd.is_file() else _iso(arch)).read_bytes()
        old, option = b"/BAUDRATE=115200", b"/IDENODMA"  # in place, as media.rs does
        assert old in data, f"{_iso(arch)}: no loader entry has {old.decode()}"
        cd.write_bytes(data.replace(old, option.ljust(len(old))))
    return disk


def _partition_like_a_retail_stick(disk: Path, work: Path) -> None:
    """Give the blank stick the layout sticks ship with: an MBR holding one FAT32-LBA (0x0C)
    partition from 1 MiB to the end, not formatted (setup formats it). A blank removable disk
    instead reads as a superfloppy (no partition table), which setup installs onto but FreeLdr
    cannot boot (DiskGetBootPartitionEntry has no RAW case, in the C as well: see the roadmap);
    the OptiPlex 9020's stick, like any bought one, had an MBR."""
    size = int(
        json.loads(
            subprocess.run(
                ["qemu-img", "info", "--output=json", str(disk)],
                check=True,
                capture_output=True,
                text=True,
            ).stdout
        )["virtual-size"]
    )
    start, count = 2048, size // 512 - 2048
    entry = bytes([0x00, 0xFE, 0xFF, 0xFF, 0x0C, 0xFE, 0xFF, 0xFF])
    entry += start.to_bytes(4, "little") + count.to_bytes(4, "little")
    mbr = bytearray(512)
    mbr[440:444] = b"VBOS"  # disk signature
    mbr[446:462] = entry
    mbr[510:512] = b"\x55\xaa"
    (work / "mbr.bin").write_bytes(bytes(mbr))
    subprocess.run(
        ["qemu-io", "-f", "qcow2", "-c", f"write -s {work / 'mbr.bin'} 0 512", str(disk)],
        check=True,
        capture_output=True,
    )


def write_partitions(
    disk: Path, work: Path, entries: list[tuple[int, int, int, Path, bool]]
) -> None:
    """Write an MBR and the partitions' contents to a blank qcow2. An entry is the partition's type,
    its first sector, its sectors, an image of its contents, and whether it is the active one."""
    mbr = bytearray(512)
    mbr[440:444] = b"VBNB"  # disk signature
    for index, (kind, start, count, _image, active) in enumerate(entries):
        entry = bytes([0x80 if active else 0, 0xFE, 0xFF, 0xFF, kind, 0xFE, 0xFF, 0xFF])
        entry += start.to_bytes(4, "little") + count.to_bytes(4, "little")
        mbr[446 + 16 * index : 462 + 16 * index] = entry
    mbr[510:512] = b"\x55\xaa"
    table, raw = work / "mbr.bin", work / "partitioned.img"
    table.write_bytes(bytes(mbr))
    size = json.loads(
        subprocess.run(
            ["qemu-img", "info", "--output=json", str(disk)],
            check=True,
            capture_output=True,
        ).stdout
    )["virtual-size"]
    with raw.open("wb") as file:
        file.write(bytes(mbr))
        file.truncate(size)
    for _kind, start, _count, image, _active in entries:
        place = ["dd", f"if={image}", f"of={raw}", "bs=1M", f"seek={start // 2048}"]
        subprocess.run([*place, "conv=notrunc,sparse"], check=True, capture_output=True)
    convert = ["qemu-img", "convert", "-f", "raw", "-O", "qcow2", str(raw), str(disk)]
    subprocess.run(convert, check=True, capture_output=True)
    raw.unlink()


def copy_partition(disk: Path, part: Path, start: int, count: int) -> None:
    """`count` sectors of a qcow2 from sector `start` on, as a raw image."""
    place = f"driver=raw,offset={start * 512},size={count * 512}"
    source = f"{place},file.driver=qcow2,file.file.driver=file,file.file.filename={disk}"
    subprocess.run(
        ["qemu-img", "convert", "-O", "raw", "--image-opts", source, str(part)],
        check=True,
        capture_output=True,
    )


def partition_sha256(disk: Path, work: Path, start: int, count: int) -> str:
    part = work / "partition.raw"
    copy_partition(disk, part, start, count)
    digest = _sha256(part)
    part.unlink()
    return digest


def _lay_out_neighbour(disk: Path, work: Path) -> None:
    volume, file = work / "neighbour.img", work / _NEIGHBOUR_FILE
    file.write_bytes(os.urandom(8 << 20))
    with volume.open("wb") as out:
        out.truncate(_NEIGHBOUR_SIZE * 512)
    subprocess.run(
        ["mkfs.fat", "-F", "32", "-h", str(_NEIGHBOUR_START), str(volume)],
        check=True,
        capture_output=True,
    )
    subprocess.run(["mcopy", "-i", str(volume), str(file), "::"], check=True, capture_output=True)
    # Not active: a CD started by a BIOS would then start the disk.
    write_partitions(disk, work, [(0x0C, _NEIGHBOUR_START, _NEIGHBOUR_SIZE, volume, False)])
    volume.unlink()
    (work / "neighbour.sha256").write_text(_neighbour_sha256(disk, work))


def _neighbour_sha256(disk: Path, work: Path) -> str:
    """Of the whole partition, without the marks of a shutdown."""
    part = work / "partition.raw"
    copy_partition(disk, part, _NEIGHBOUR_START, _NEIGHBOUR_SIZE)
    volume = bytearray(part.read_bytes())
    part.unlink()
    fat_folders.set_back_shutdown_marks(volume)
    return hashlib.sha256(volume).hexdigest()


def _check_neighbour(disk: Path, work: Path, stage: str, whole: bool) -> list[str]:
    """The partition that was there first: every byte after setup, which has no business there (only
    its shutdown marks the volume as clean), and the file after the installed system, which mounts
    the volume."""
    if whole:
        what = f"the {_NEIGHBOUR_SIZE // 2048} MiB of the partition"
        good = (work / "neighbour.sha256").read_text() == _neighbour_sha256(disk, work)
    else:
        what, part = _NEIGHBOUR_FILE, work / "neighbour-after.img"
        copy_partition(disk, part, _NEIGHBOUR_START, _NEIGHBOUR_SIZE)
        # A volume that was mounted at the end is marked dirty, which mtools refuses by default
        read = subprocess.run(
            ["mcopy", "-i", str(part), f"::{_NEIGHBOUR_FILE}", "-"],
            capture_output=True,
            env={**os.environ, "MTOOLS_SKIP_CHECK": "1"},
        )
        good = read.stdout == (work / _NEIGHBOUR_FILE).read_bytes()
        part.unlink()
    print(
        f"[install] neighbour partition after {stage}: {what} {'unchanged' if good else 'CHANGED'}"
    )
    return [] if good else [f"{stage} changed {what} in front of the install partition"]


def _lay_out_fat16(disk: Path, work: Path) -> None:
    """An MBR disk with one FAT16 partition of just under 2 GiB from 1 MiB on, formatted."""
    start, count = 2048, 2047 * 2048
    volume, raw = work / "fat16.img", work / "fat16-disk.img"
    with volume.open("wb") as file:
        file.truncate(count * 512)
    subprocess.run(
        [
            "mkfs.fat",
            "-F",
            "16",
            "-s",
            "64",
            "-h",
            str(start),
            "-g",
            "255/63",
            "-D",
            "0x80",
            volume,
        ],
        check=True,
        capture_output=True,
    )
    mbr = bytearray(512)
    mbr[440:444] = b"VB16"  # disk signature
    # Not active: from a disk with an active partition the CD starts the disk. Setup makes it so.
    mbr[446:454] = bytes([0x00, 0xFE, 0xFF, 0xFF, 0x06, 0xFE, 0xFF, 0xFF])
    mbr[454:462] = start.to_bytes(4, "little") + count.to_bytes(4, "little")
    mbr[510:512] = b"\x55\xaa"
    raw.write_bytes(bytes(mbr))
    with raw.open("r+b") as file:
        file.truncate((start + count + 2048) * 512)
    place = ["dd", f"if={volume}", f"of={raw}", "bs=1M", "seek=1", "conv=notrunc,sparse"]
    subprocess.run(place, check=True, capture_output=True)
    convert = ["qemu-img", "convert", "-f", "raw", "-O", "qcow2", raw, disk]
    subprocess.run(convert, check=True, capture_output=True)
    volume.unlink()
    raw.unlink()


def _refresh_installed_files(arch: str, disk: Path, names: list[str]) -> None:
    """Copy this build's outputs for `names` over every installed copy, in place.

    A name's build output comes from the CD's file list (bootcdregtest.stripped.lst) or the
    cab manifest (reactos.dff.<config>.dyn), both of which name outputs at the canonical
    mount. Its installed copies are found on the disk itself, by name, under ReactOS/:
    reactos.cab files land in directories the manifest only numbers. Through a raw image
    and mtools on the FAT partition, so the qcow2 is rewritten whole.
    """
    if not names:
        return
    wanted = {n.lower() for n in names}
    outputs: dict[str, str] = {}
    lst = (_build(arch) / "boot" / "bootcdregtest.stripped.lst").read_text().splitlines()
    for row in lst:
        dest, _, src = row.partition("=")
        if dest.rsplit("/", 1)[-1].lower() in wanted:
            outputs.setdefault(dest.rsplit("/", 1)[-1].lower(), src)
    dyn = max(
        (_build(arch) / "boot" / "bootdata" / "packages").glob("reactos.dff.*.dyn"),
        key=lambda f: f.stat().st_mtime,
    )
    for row in dyn.read_text().splitlines():
        m = re.match(r'"([^"]+)"', row)
        if m and m.group(1).rsplit("/", 1)[-1].lower() in wanted:
            outputs.setdefault(m.group(1).rsplit("/", 1)[-1].lower(), m.group(1))
    missing = sorted(wanted - set(outputs))
    assert not missing, f"VIBEOS_INSTALL_REFRESH: not built for the CD: {missing}"
    tree = _mtools(
        disk,
        lambda image, env: subprocess.run(
            ["mdir", "-/", "-b", "-i", image, "::/ReactOS"], capture_output=True, text=True, env=env
        ).stdout.splitlines(),
        write=False,
    )
    copies: list[tuple[str, str]] = []
    for name, src in outputs.items():
        # The build lists outputs at the canonical mount (tools/canon-run.sh).
        local = src.replace("/tmp/vibeos/", f"{PROJECT_DIR}/")
        targets = [t for t in tree if t.rsplit("/", 1)[-1].lower() == name]
        assert targets, f"VIBEOS_INSTALL_REFRESH: {name} is not installed on the disk"
        copies += [(local, target) for target in targets]
    _mcopy_into(disk, copies)


def _mtools(disk: Path, run, write: bool):
    """Run `run(image, env)` against the installed disk's FAT partition through a raw copy
    (mtools cannot read qcow2); with `write`, the raw image replaces the qcow2 afterwards."""
    raw = disk.with_suffix(".raw")
    subprocess.run(["qemu-img", "convert", "-O", "raw", str(disk), str(raw)], check=True)
    try:
        with raw.open("rb") as f:
            image = f"{raw}@@{_system_volume_lba(f.read(512)) * 512}"
        result = run(image, {**os.environ, "MTOOLS_SKIP_CHECK": "1"})
        if write:
            subprocess.run(["qemu-img", "convert", "-O", "qcow2", str(raw), str(disk)], check=True)
        return result
    finally:
        raw.unlink()


def _mcopy_into(disk: Path, copies: list[tuple[str, str]]) -> None:
    """Copy (local file, ::/target) pairs onto the installed disk, overwriting."""

    def run(image: str, env: dict[str, str]) -> None:
        for local, target in copies:
            subprocess.run(["mcopy", "-o", "-i", image, local, target], check=True, env=env)

    _mtools(disk, run, write=True)


def _answer_gui_setup(disk: Path, work: Path) -> None:
    """Have GUI setup take its answers from the answer file after a text setup by keyboard.

    Text setup leaves $winnt$.inf: a section of its own, which says where the CD is, then the
    answer file from the CD. Only the two switches change."""
    target, local = "::/ReactOS/system32/$winnt$.inf", work / "winnt.inf"

    def fetch(image: str, env: dict[str, str]) -> None:
        subprocess.run(["mcopy", "-n", "-i", image, target, str(local)], check=True, env=env)

    _mtools(disk, fetch, write=False)
    text = local.read_bytes().decode("latin-1")
    for switch in ("UnattendedInstall", "UnattendSetupEnabled"):
        text, changed = re.subn(rf'(?mi)^({switch}\s*=\s*"?)no\b', r"\1yes", text)
        assert changed == 1, f"$winnt$.inf has {changed} lines '{switch} = no':\n{text}"
    local.write_bytes(text.encode("latin-1"))
    _mcopy_into(disk, [(str(local), target)])


def _arm_probe(arch: str, disk: Path, work: Path, name: str, mode: str) -> None:
    """Stage 3's setup: `sysfbprobe persist`, or `userlogon setup`, in ReactOS\\bin, started by
    regtest.cmd.

    unattend.inf's [GuiRunOnce] runs regtest.cmd on the first desktop. Its stock body only
    queues rosautotest, which the install image does not carry, so replacing it costs nothing.
    The probe is built here, as the CD is, so it can never be older than this tree.
    """
    built = subprocess.run(
        [
            "bash",
            str(PROJECT_DIR / "tools" / "payloads" / name / "build.sh"),
            base_arch(arch),
        ],
        capture_output=True,
        text=True,
    )
    probe = PROJECT_DIR / "tools" / "payloads" / name / f"{name}-{base_arch(arch)}.exe"
    assert built.returncode == 0 and probe.is_file(), (
        f"building {name} failed:\n{built.stdout[-2000:]}{built.stderr[-2000:]}"
    )
    script = work / "regtest.cmd"
    script.write_bytes(f'@echo off\r\n"%WINDIR%\\bin\\{name}.exe" {mode}\r\n'.encode())
    _mcopy_into(
        disk,
        [
            (str(probe), f"::/ReactOS/bin/{name}.exe"),
            (str(script), "::/ReactOS/bin/regtest.cmd"),
        ],
    )


def _check_boot_entries(disk: Path, work: Path) -> list[str]:
    """The installed system starts with the boot logo; "ReactOS (Debug)" keeps the text (/SOS)."""
    ini = work / "installed-freeldr.ini"

    def run(image: str, env: dict[str, str]) -> None:
        subprocess.run(
            ["mcopy", "-n", "-i", image, "::/freeldr.ini", str(ini)], check=True, env=env
        )

    _mtools(disk, run, write=False)
    sections = configparser.ConfigParser(interpolation=None, strict=False, allow_no_value=True)
    sections.read_string(ini.read_text("latin-1"))
    problems = []
    if (default := sections.get("FREELOADER", "DefaultOS", fallback=None)) != "ReactOS":
        problems.append(f"stage 1: the installed system starts {default!r} by default")
    for entry, text in (("ReactOS", False), ("ReactOS_Debug", True)):
        options = sections.get(entry, "Options", fallback="").split()
        if not options or ("/SOS" in options) != text:
            problems.append(f"stage 1: the boot entry {entry} has the options {options}")
    return problems


def _add_boot_option(disk: Path, work: Path, option: str) -> None:
    """Add `option` to every entry of the installed disk's freeldr.ini."""
    ini = work / "freeldr.ini"

    def run(image: str, env: dict[str, str]) -> None:
        subprocess.run(
            ["mcopy", "-n", "-i", image, "::/freeldr.ini", str(ini)], check=True, env=env
        )
        text = ini.read_bytes()
        entries, count = re.subn(rb"(?m)^(Options=[^\r\n]*)", rb"\1 " + option.encode(), text)
        assert count, f"the installed freeldr.ini has no Options= line:\n{text!r}"
        ini.write_bytes(entries)
        subprocess.run(
            ["mcopy", "-o", "-i", image, str(ini), "::/freeldr.ini"], check=True, env=env
        )

    _mtools(disk, run, write=True)


def _boot(config: ArchConfig, work: Path) -> tuple[QemuVM, str, str | None]:
    """Launch, wait for the stage's marker. Returns (vm, serial, failure-or-None)."""
    # The same override every other boot honours (vm.get_arch_config); these configs are
    # built here, not through it.
    mem = os.environ.get("VIBEOS_QEMU_MEMORY", "").strip()
    if mem:
        config.memory = mem
    cli_cfg = cli_config.load(PROJECT_DIR)
    # The fleet's 30-minute QEMU lifetime cap is below a TCG install's stage-1 time (run 22
    # was killed mid-registry-page). Raise it for THIS VM only, as vm.py asks of a long run:
    # The native owner binds this budget to the VM and its guardian deadline.
    lifetime = max(
        int(os.environ.get("VIBEOS_QEMU_MAX_LIFETIME", "1800")), int(config.boot_timeout) + 900
    )
    # Every gated boot launches through the shared retry: a QEMU that never connects its
    # serial socket under host load is the HOST, and run 5 of this test died of exactly that.
    started, _attempts, launch_exc = launch_with_retry(
        lambda: QemuVM(
            config,
            work,
            backend=cli_cfg.get("qemu.backend", "native"),
            windows=cli_cfg.get("qemu.windows", {}),
            serial_log=work / f"{work.name}_serial.log",
            max_lifetime=lifetime,
            # The guardian deletes windows-host staging the moment QEMU exits; stage 1 exits
            # by rebooting and then copies the disk it wrote OUT of staging, which was gone:
            # FileNotFoundError on install.qcow2 after a successful text setup (2026-11-06).
            retain_staging=True,
        ),
        {},
        lambda msg: print(f"[install] {msg}"),
        "launch",
    )
    if launch_exc is not None:
        raise launch_exc
    assert started is not None
    vm = started
    print(f"\n[install] live serial: tail -f {vm.live_log_path}")
    try:
        return vm, _wait_marker(vm), None
    except (TimeoutError, ConnectionError, RuntimeError) as exc:
        # The loaders print nothing to serial before the kernel: a FreeLdr panic is only
        # on debugcon (`!!FREELDR-RUST-PANIC@file:line`), so carry its tail with the failure.
        raw = vm.read_debugcon() or b""
        tail = raw[-600:].decode("latin-1", "replace")
        return (
            vm,
            vm._boot_output or vm.serial.partial_output,
            f"{type(exc).__name__}: {exc}\ndebugcon tail: {tail!r}",
        )


# A stage whose serial port is still empty after this long isn't slow: the disk or the CD didn't
# start (20261227-192505-re2bDa sat out its hour behind a boot sector that hung).
_SILENT_SECONDS = 600


def _wait_marker(vm: QemuVM) -> str:
    """The stage's marker, or fail as soon as a fatal marker shows.

    Not `wait_for_boot`: that waits for the marker or a timeout, and a bugchecked stage
    prints nothing more -- run 4 sat on 0x71 for ten minutes. Polling in slices lets a
    fatal marker end the stage within seconds.
    """
    config = vm.config
    began = time.monotonic()
    deadline = began + config.boot_timeout
    need = getattr(config, "boots_required", 0)  # the CD stage runs usetup, not [SMSS]
    seen = ""  # markers already consumed from boots before the one that counts
    watch = getattr(config, "watch", None)
    while True:
        try:
            out = seen + vm.serial.read_until(config.boot_marker, timeout=2 if watch else 20)
            # The marker may be a verdict prefix ("... VERDICT="): read the rest of its line,
            # so the caller sees PASS or FAIL, and so a verdict of failure ends the stage on
            # whichever boot printed it -- a persist probe that fails before its reboot leaves
            # no further boot to wait for.
            try:
                out += vm.serial.read_until("\n", timeout=10)
            except (TimeoutError, ConnectionError):
                pass
            if out.count(_SMSS) < need and _PERSIST_FAIL not in out and _USER_FAIL not in out:
                seen = out
                continue
        except TimeoutError:
            window = seen + vm.serial.partial_output
            vm._boot_output = window
            if watch and _SETUP_PAGE in window:
                page = watch.look(vm)
                if operator := getattr(config, "operator", None):
                    operator.act(vm, page)
            fatal = _fatal(window)
            if fatal == _SETUP_POPUP and getattr(config, "popups_answered", False):
                fatal = None  # test_setup_answers.py presses the key that setup asks for
            if fatal is not None:
                # Let the bugcheck banner and flight recorder finish printing.
                try:
                    vm._boot_output = vm.serial.read_until_idle(
                        idle_seconds=5, timeout=30, min_bytes=0
                    )
                except TimeoutError:
                    pass
                raise RuntimeError(
                    f"fatal marker {fatal!r} before {config.boot_marker!r}"
                ) from None
            silent = not window and time.monotonic() - began >= _SILENT_SECONDS
            if silent or time.monotonic() >= deadline:
                # The guest is alive and silent: where every vCPU is parked is the only
                # evidence a quiet wedge leaves, and it is only reachable before teardown.
                phase = f"install stage timeout waiting for {config.boot_marker!r}"
                note = vm.save_hang_state(phase)
                if note:
                    print(note)
                raise
            continue
        if watch and getattr(config, "operator", None):
            _see_the_end(vm, watch)
        # `_missing_logons` wants the desktop, which a loaded host reached after the settle time
        # had ended (20261223-222018-wNbscC). Its own bound, so a desktop that never comes costs
        # five minutes and not the stage's hour.
        then = getattr(config, "then_marker", None)
        if then and then not in out.split(_SMSS)[-1]:
            try:
                out += vm.serial.read_until(then, timeout=300)
            except (TimeoutError, ConnectionError):
                pass  # `_missing_logons` says so
        if config.desktop_settle_seconds > 0:
            try:
                out += vm.serial.read_until_idle(
                    idle_seconds=config.desktop_settle_seconds,
                    timeout=config.desktop_settle_seconds + 10,
                    min_bytes=0,
                )
            except (TimeoutError, ConnectionError):
                # The marker is in hand. Setup reboots right after its marker, and under
                # -no-reboot that closes the serial socket: the expected next step, not a
                # failure (it read as one once the reboot stopped hanging).
                pass
        vm._boot_output = out
        return out


def _see_the_end(vm: QemuVM, watch: setupscreen.Watch) -> None:
    """Setup prints its marker while it shows its last page, and that page stays for 15 seconds
    when nobody presses a key."""
    end = time.monotonic() + 12
    while time.monotonic() < end and ("success" not in watch.pages or watch.fresh):
        try:
            watch.look(vm)
        except (TimeoutError, ConnectionError, RuntimeError, OSError, QmpError):
            return  # setup has rebooted; the missing page is reported with the others
        time.sleep(0.5)


def _pause(vm: QemuVM) -> None:
    """Pause a running VM before its disk is copied: vm_stop drains and flushes every block
    device, so the qcow2 carries the clusters QEMU had allocated but not yet written back."""
    try:
        vm.qmp.execute("stop")
    except Exception:
        pass


def staged(vm: QemuVM, file: Path) -> Path:
    """Where QEMU actually wrote a disk: windows-host stages a copy."""
    staging = getattr(vm, "_win_staging", None)
    return staging / file.name if staging is not None else file


def _staged_disk(vm: QemuVM) -> Path:
    return staged(vm, vm.config.disk)  # type: ignore[attr-defined]


def _copy_disk(source: Path, target: Path) -> None:
    """Copies a disk in blocks. A Windows drive refuses a read with ENOMEM when memory is short
    (even one of 4 MiB: 20261228-002206-5V2WtX), so a refused one is repeated, and smaller."""
    size, refused = 1 << 20, 0
    with source.open("rb", buffering=0) as disk, target.open("wb") as copy:
        while True:
            try:
                block = disk.read(size)
            except OSError as exc:
                refused += 1
                if exc.errno != errno.ENOMEM or refused > 30:
                    raise
                size = max(size // 2, 64 << 10)
                time.sleep(1)
                continue
            refused = 0
            if not block:
                return
            copy.write(block)


# usetup prints every popup (usetup-rust PopupError). Unattended, a popup that waits for
# ENTER is a hang with the reason on screen only, so it ends the stage like a bugcheck.
_SETUP_POPUP = "[USETUP] error popup:"


def _fatal(serial: str) -> str | None:
    for marker in (*_FATAL_MARKERS, _SETUP_POPUP):
        if marker in serial:
            return marker
    return None


def _stopped_at(serial: str, name: str) -> bool:
    """True if setup's one popup says that `name` is damaged and no page came after it."""
    said = re.escape(f"{_SETUP_POPUP} Setup cannot copy {name}:")
    said += r"\s+its source on the installation medium is damaged\."
    return (
        serial.count(_SETUP_POPUP) == 1
        and re.search(said + rf"(?!.*{re.escape(_SETUP_PAGE)})", serial, re.DOTALL) is not None
        and _SETUP_DONE not in serial
    )


def _wait_reboot(vm: QemuVM, timeout: float) -> bool:
    """True once QEMU exits (`-no-reboot` turns the guest's reboot into an exit). False on
    a fatal marker -- a bugcheck in the shutdown leaves QEMU up and printing nothing more --
    or on the timeout."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if _wait_exit(vm, 5) is not None:
            return True
        try:
            vm.serial.read_until("\x00never\x00", timeout=1)
        except (TimeoutError, ConnectionError):
            pass
        if _fatal(vm.serial.partial_output) is not None:
            time.sleep(5)  # let the bugcheck report finish
            try:
                vm.serial.read_until("\x00never\x00", timeout=1)
            except (TimeoutError, ConnectionError):
                pass
            return False
    return False


def _check_decoy(vm: QemuVM, root: Path, stage: str) -> list[str]:
    """The decoy disk must leave every stage byte-identical: setup wrote nothing to it. Called
    before the VM is stopped, because its staged copy goes with it."""
    want = root / "decoy.sha256"
    if not want.is_file():
        return []
    if vm._proc is not None and vm._proc.poll() is None:
        _pause(vm)
    now = staged(vm, root / _DECOY_DISK)
    got = _sha256(now)
    if got != want.read_text():
        return [f"{stage} wrote to the decoy {_DECOY} disk ({got})"]
    print(f"[install] the decoy disk after {stage}: unchanged ({now})")
    return []


def _system_volume_lba(first: bytes) -> int:
    """The LBA of the installed system volume's boot sector, given the disk's first sector: the
    MBR's one active partition, or 0 when setup laid a blank removable disk out as a
    superfloppy (a FAT boot sector at LBA 0, no partition table)."""
    if first[54:59] in (b"FAT12", b"FAT16") or first[82:87] == b"FAT32":
        return 0
    active = [
        first[446 + 16 * i : 446 + 16 * (i + 1)] for i in range(4) if first[446 + 16 * i] == 0x80
    ]
    assert len(active) == 1, f"the installed MBR has {len(active)} active partitions"
    return int.from_bytes(active[0][8:12], "little")


def _check_computer_type(serial: str) -> list[str]:
    """Setup installs the multiprocessor kernel and HAL, and says which computer type it took."""
    chosen = re.findall(r"\[SETUPLIB\] computer type: (\w+)", serial)
    print(f"[install] computer type: {', '.join(chosen) or 'not named'}")
    problems = [] if chosen == ["x64_mp"] else [f"stage 1: computer type {chosen}, not x64_mp"]
    if "[SETUPLIB] no computer type for" in serial:
        problems.append("stage 1: no computer type matched this machine")
    return problems


def _check_processors(serial: str, boots: int) -> list[str]:
    """Every installed boot runs the multiprocessor kernel, named ntoskrnl.exe there, and brings up
    all the processors that VIBEOS_QEMU_SMP asked for."""
    smp = int(os.environ.get("VIBEOS_QEMU_SMP", "").strip() or 1)
    online = [len(re.findall(rf"\[SMP\] processor {n} online", serial)) for n in range(1, smp)]
    print(f"[install] {smp} processor(s), {boots} boots; further ones online: {online}")
    kernels = re.findall(r"\[KRNLBASE\] this kernel is (\S+)", serial)
    print(f"[install] installed kernel: {', '.join(sorted(set(kernels))) or 'not named'}")
    problems = [
        f"stage 2: processor {n} came online in {count} of {boots} boots"
        for n, count in enumerate(online, 1)
        if count != boots
    ]
    if kernels != ["ntkrnlmp.exe"] * boots:
        problems.append(f"stage 2: {boots} boots ran the kernels {kernels}, not ntkrnlmp.exe each")
    return problems


def _check_skipped_files(serial: str) -> list[str]:
    """The files text setup did not find and went on without."""
    skipped = [(path.rsplit("\\", 1)[-1].lower(), why) for path, why in _SKIPPED.findall(serial)]
    print(f"[install] files setup skipped: {', '.join(f'{n} ({w})' for n, w in skipped) or 'none'}")
    wrong = [f"{name} ({why})" for name, why in skipped if name not in _MAY_BE_SKIPPED]
    return [f"stage 1: setup skipped {', '.join(wrong)}"] if wrong else []


def _check_copied_files(arch: str, disk: Path, work: Path) -> list[str]:
    """Every file text setup unpacked from reactos.cab, against the cabinet, by size and hash."""
    build = _build(arch)
    inf = build / "boot" / "bootdata" / "packages" / "reactos.inf"
    wanted = setupcab.installed_files(build / "reactos.cab", inf)
    with tempfile.TemporaryDirectory(dir=work) as tmp:

        def fetch(image: str, env: dict[str, str]) -> None:
            args = ["mcopy", "-s", "-n", "-Q", "-i", image, "::/ReactOS", tmp]
            subprocess.run(args, check=True, env=env, stdout=subprocess.DEVNULL)

        _mtools(disk, fetch, write=False)
        wrong = setupcab.differences(wanted, Path(tmp) / "ReactOS")
        machines = setupcab.machines(Path(tmp) / "ReactOS", "syswow64")
    print(f"[install] {len(wanted) - len(wrong)} of {len(wanted)} files are as in reactos.cab")
    if base_arch(arch) == "amd64":
        other = sorted(name for name, machine in machines.items() if machine != 0x14C)
        print(f"[install] {len(machines) - len(other)} of {len(machines)} SysWOW64 images are x86")
        if other or "kernel32.dll" not in machines:
            wrong.append(f"SysWOW64 has {len(machines)} images, not x86 are {other[:10]}")
    if not wrong:
        return []
    return [f"stage 1: {len(wrong)} of {len(wanted)} files differ from reactos.cab: {wrong[:20]}"]


def _check_vbr(arch: str, disk: Path) -> None:
    """A BIOS install boots a FAT boot sector, which reads with the BPB's BIOS drive number (it
    ignores DL unless that byte is 0xFF) relative to its HiddenSectors. Both must say "a hard
    disk, this volume": vfatlib once formatted a stick's partition (RemovableMedia) as a
    superfloppy with drive 0x00 and no hidden sectors, so the installed OptiPlex 9020 stick
    printed "Disk error" before FreeLdr. The volume is the MBR's active partition, or the whole
    disk when setup laid a blank removable disk out as a superfloppy (boot sector at LBA 0).
    Checked on the disk, not by booting it, so it fails the same way whatever the firmware
    forgives."""
    if not arch.endswith("-bios"):
        return

    def sector(lba: int) -> bytes:
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "sector"
            subprocess.run(
                [
                    "qemu-img",
                    "dd",
                    "-f",
                    "qcow2",
                    "-O",
                    "raw",
                    f"if={disk}",
                    f"of={out}",
                    "bs=512",
                    f"skip={lba}",
                    # qemu-img dd counts the skipped blocks too.
                    f"count={lba + 1}",
                ],
                check=True,
                capture_output=True,
            )
            return out.read_bytes()

    start = _system_volume_lba(sector(0))
    vbr = sector(start)
    if vbr[82:87] == b"FAT32":
        drive = vbr[64]
    else:
        assert vbr[54:59] in (b"FAT12", b"FAT16"), (
            f"stage 1: the system volume at LBA {start} has no FAT boot sector"
        )
        drive = vbr[36]
    assert not _FAT16 or vbr[54:59] == b"FAT16", "stage 1: setup didn't keep the FAT16 volume"
    hidden = int.from_bytes(vbr[28:32], "little")
    assert drive in (0x80, 0xFF), (
        f"stage 1: the boot sector's BIOS drive is {drive:#04x}, not a hard disk's 0x80: "
        'it reads another drive at boot ("Disk error")'
    )
    assert hidden == start, (
        f"stage 1: the boot sector's hidden sectors are {hidden}, but the partition starts at "
        f"LBA {start}: it reads the wrong sectors at boot"
    )


def _check_intx(serial: str, stage: str) -> None:
    """On the q35 ("sata"), every storage interrupt is a PCI INTx, which the ICH9 delivers on
    I/O APIC inputs 16-23 only. A connect below 16 took the BIOS's 8259 Interrupt Line instead
    of the ACPI _PRT's route: the bug that hung setup on the OptiPlex 9020 (UNIATA's ScsiPort
    scan ran before pci.sys had added the PCI root). QEMU's AHCI limps on without its interrupt,
    so the install itself passes; this is the check that fails."""
    if _TARGET != "sata":
        return
    wrong = [
        line
        for line in re.findall(r"\[SCSIPORT\] connect intr: level=(\d+)[^\n]*", serial)
        if int(line) < 16
    ]
    assert not wrong, (
        f"{stage}: a storage miniport connected I/O APIC input(s) {wrong}, which no PCI INTx "
        "reaches on a q35 (16-23): it took the Interrupt Line before pci.sys routed it"
    )


def _check_one_storage_owner(serial: str, stage: str) -> None:
    """A boot that starts uniata and also gives a PCI storage controller to pciide has two drivers
    on one controller: pciide owns the PCI function and uniata, finding no PnP device, probes the
    same registers by a legacy ScsiPort scan. GUI setup did that when hdc.inf bound the
    controllers to pciide (the new ATA stack) in a uniata build; on AHCI the installed disk's
    second boot never got past starting the disk."""
    for n, boot in enumerate(serial.split("[FLDR] phase: system hive load begin")[1:], 1):
        if "IopInitializeBuiltinDriver: uniata.sys" not in boot:
            continue
        taken = re.findall(r"\[DA\] AddDevice (PCI\\[^ ]+) \(drv \\Driver\\pciide\)", boot)
        assert not taken, (
            f"{stage}, boot {n}: uniata started while pciide took {taken}: two drivers on one "
            "storage controller (media/inf/hdc.inf must install the default stack's driver)"
        )


# US-layout keys of the characters that aren't their own qcode.
_KEYS = {
    " ": ("spc",),
    "\\": ("backslash",),
    '"': ("shift", "apostrophe"),
    "%": ("shift", "5"),
    "(": ("shift", "9"),
    ")": ("shift", "0"),
    "=": ("equal",),
    "/": ("slash",),
    "_": ("shift", "minus"),
}


def _type(vm: QemuVM, text: str) -> None:
    for c in text:
        _press(vm, *_KEYS.get(c, (c,)))


def _press(vm: QemuVM, *keys: str) -> None:
    """Press the keys together (QMP qcodes), then release them."""
    for down in (True, False):
        for key in keys if down else reversed(keys):
            data = {"down": down, "key": {"type": "qcode", "data": key}}
            reply = vm.qmp.execute("input-send-event", events=[{"type": "key", "data": data}])
            assert "error" not in reply, f"QMP input-send-event {key}: {reply}"
        time.sleep(0.05)


def _input(vm: QemuVM, *events: dict) -> None:
    reply = vm.qmp.execute("input-send-event", events=list(events))
    assert "error" not in reply, f"QMP input-send-event: {reply}"
    time.sleep(0.03)


def _point_at(vm: QemuVM, x: int, y: int, size: tuple[int, int]) -> None:
    """Put the pointer at (x, y) of a screen of this size, with the mouse or the tablet it has."""

    def move(kind: str, dx: int, dy: int) -> None:
        axes = (("x", dx), ("y", dy))
        _input(vm, *({"type": kind, "data": {"axis": a, "value": v}} for a, v in axes))

    if any(m["current"] and m["absolute"] for m in vm.qmp.execute("query-mice")["return"]):
        move("abs", x * 0x7FFF // size[0], y * 0x7FFF // size[1])
        return
    # A mouse only moves by steps, and Windows accelerates large ones: the corner, then small ones.
    for _ in range(60):
        move("rel", -40, -40)
    for _ in range(x // 2):
        move("rel", 2, 0)
    for _ in range(y // 2):
        move("rel", 0, 2)


def _click(vm: QemuVM, button: str, times: int = 1) -> None:
    for _ in range(times):
        for down in (True, False):
            _input(vm, {"type": "btn", "data": {"down": down, "button": button}})


def _difference(a: Image.Image, b: Image.Image) -> int:
    """How many pixels differ."""
    return sum(ImageChops.difference(a, b).convert("L").histogram()[1:])


def _wait_for_picture(vm: QemuVM, path: Path, done: Callable[[Image.Image], bool]) -> bool:
    """Take pictures until `done` accepts one and the screen has settled (but for a clock
    or a blinking cursor). The last one is in `path`."""
    end, last = time.monotonic() + 120, None
    while time.monotonic() < end:
        vm.screendump(path)
        with Image.open(path) as picture:
            now = picture.convert("RGB")
        if last is not None and done(now) and _difference(last, now) < 500:
            return True
        last = now
        time.sleep(1)
    return False


def _use_desktop(vm: QemuVM, root: Path) -> tuple[str, list[str]]:
    """Open an icon's menu, then start its program with a double-click and end that. Every other
    check stops when the desktop appears, and a desktop that died at the first click passed them
    all. Returns the serial output and what went wrong."""
    x, y = _CMD_ICON
    icon = (x - 16, y - 16, x + 16, y + 16)
    beside = (x + 40, y, x + 200, y + 200)  # the desktop, until a menu or a window covers it

    def changed(picture: Image.Image) -> bool:
        return _difference(plain.crop(beside), picture.crop(beside)) > 5000

    # The icons come after the shell's marker.
    if not _wait_for_picture(
        vm, root / "icons.ppm", lambda p: len(p.crop(icon).getcolors(1024) or []) > 8
    ):
        return "", [f"no icon at {_CMD_ICON} of the desktop: {root}/icons.ppm"]
    with Image.open(root / "icons.ppm") as picture:
        plain = picture.convert("RGB")
    _point_at(vm, x, y, plain.size)
    time.sleep(0.5)
    problems = []
    _click(vm, "right")
    if not _wait_for_picture(vm, root / "icon-menu.ppm", changed):
        problems.append("a right-click on the Command Prompt icon opened no menu")
    _press(vm, "esc")
    if not _wait_for_picture(vm, root / "icon-menu-closed.ppm", lambda p: not changed(p)):
        problems.append("Esc did not close the icon's menu")
    _click(vm, "left", times=2)
    if not _wait_for_picture(vm, root / "icon-opened.ppm", changed):
        problems.append("a double-click on the Command Prompt icon opened no window")
    serial = ""

    # A busy host takes many times as long as an idle one: the limit only ends a run that hangs.
    def command_prompt(marker: str, typed: str | None = None) -> bool:
        """Type a line, if any, then wait for the Command Prompt to print `marker`."""
        nonlocal serial
        if typed is not None:
            _type(vm, typed)
            _press(vm, "ret")
        try:
            serial += vm.serial.read_until(marker, timeout=180)
            serial += vm.serial.read_until("\n", timeout=10)
        except TimeoutError:
            serial += vm.serial.partial_output
            return False
        return True

    # Each line waits for its own Command Prompt: the 64-bit one would answer the 32-bit test.
    if not (
        command_prompt(_CMD_OPENED)
        and command_prompt(_CMD_READY)
        and command_prompt(_CMD_OPENED, "%windir%\\syswow64\\cmd")
        and command_prompt(_CMD_READY)
        and command_prompt(_IS_32_BIT, " ".join(_IN_32_BIT))
    ):
        vm.screendump(root / "icon-32-bit.ppm")
        problems.append("no 32-bit Command Prompt with a 32-bit program's variables ran")
        _type(vm, "exit")
        _press(vm, "ret")
    if not command_prompt(_CMD_ENDED, "exit"):
        problems.append("the Command Prompt did not end at `exit`")
    problems += [f"using the desktop: {f!r}" for f in _SHELL_FAULTS if f in serial]
    if problems:
        problems.append(f"screenshots: {root}/icon*.ppm\n{serial[-3000:]}")
    return serial, problems


def _log_on_by_password(vm: QemuVM) -> tuple[str, list[str]]:
    """From the Ctrl+Alt+Del notice: a wrong password and an empty one are refused, the right
    one logs on. Returns the serial output and what went wrong."""
    serial = ""

    def expect(marker: str, step: str) -> None:
        nonlocal serial
        try:
            serial += vm.serial.read_until(marker, timeout=180)
        except TimeoutError:
            serial += vm.serial.partial_output
            raise AssertionError(f"{step}: no {marker!r}") from None
        time.sleep(3)

    try:
        time.sleep(3)
        _press(vm, "ctrl", "alt", "delete")
        expect(_LOGON_DIALOG, "Ctrl+Alt+Del")
        for name, text in (("a wrong password", "wrongpw1"), ("an empty password", "")):
            _type(vm, text)
            _press(vm, "ret")
            expect(_LOGON_REFUSED, name)
            assert _LOGON not in serial, f"{name} logged on"
            _press(vm, "ret")  # the message box
            time.sleep(3)
        _type(vm, _TEST_PASSWORD)
        _press(vm, "ret")
        expect(_LOGON, "the right password")
        expect(_DESKTOP, "the right password")
    except AssertionError as exc:
        return serial, [f"logon screen: {exc}\n{serial[-3000:]}"]
    return serial, []


def _plain_text_copies(disk: Path, work: Path) -> list[str]:
    """Where the test password stands on the whole disk, ASCII or UTF-16, in any case."""
    raw = work / "search.raw"
    subprocess.run(["qemu-img", "convert", "-O", "raw", str(disk), str(raw)], check=True)
    forms = {
        f"{kind} {name}": form.encode(kind)
        for kind in ("ascii", "utf-16-le")
        for name, form in (("as given", _TEST_PASSWORD), ("upper case", _TEST_PASSWORD.upper()))
    }
    # So that finding nothing means something: the same search must find a text setup wrote.
    control = "Administrator".encode("utf-16-le")
    found, seen_control = [], False
    chunk, tail, base = 64 << 20, b"", 0
    with raw.open("rb") as disk_bytes:
        while data := disk_bytes.read(chunk):
            window = tail + data
            seen_control = seen_control or control in window
            for name, form in forms.items():
                at = window.find(form)
                while at >= 0:
                    if at + len(form) > len(tail):
                        found.append(f"{name} at byte {base - len(tail) + at}")
                    at = window.find(form, at + 1)
            base += len(data)
            tail = window[-64:]
    raw.unlink()
    assert seen_control, f"the search of {disk} finds nothing at all"
    return found


def _user_problems(serial: str) -> list[str]:
    """What went wrong on the user's desktop, and which services could not act as the user."""
    said = [ln for ln in serial.splitlines() if "[USERLOGON]" in ln]
    problems = []
    if f"{_USER_DONE}PASS" not in serial:
        problems.append("stage 3: userlogon did not pass:\n" + "\n".join(said))
    if _USER_LOGON not in serial:
        problems.append(f"stage 3: no {_USER_LOGON!r}")
    # By CreateProcessWithLogon. runas.exe would be the second, but its password prompt never
    # gets the password so far (roadmap).
    if _USER_AS_ADMIN not in serial:
        problems.append("stage 3: no program ran as the administrator")
    for text in _IMPERSONATION_FAILED:
        lines = [ln for ln in serial.splitlines() if text in ln]
        print(f"[install] {len(lines)} x {text!r}")
        if lines:
            problems.append(f"{len(lines)} x {text!r}:\n" + "\n".join(lines[:20]))
    return problems


def _missing_logons(serial: str) -> list[str]:
    """What the boots after GUI setup lack: a logon as Administrator on each, and a desktop on
    the last. Explorer reports the desktop after the RunOnce programs, and on the boot before
    the last that is the persist probe, which reboots instead of ending."""
    boots = serial.split(_SMSS)[1:]
    missing = [f"boot {n}: no {_LOGON!r}" for n, b in enumerate(boots[1:], 2) if _LOGON not in b]
    if _DESKTOP not in boots[-1]:
        missing.append(f"boot {len(boots)}: no {_DESKTOP!r}")
    return missing


def _wait_exit(vm: QemuVM, timeout: float) -> int | None:
    proc = vm._proc
    deadline = time.monotonic() + timeout
    while proc is not None and proc.poll() is None and time.monotonic() < deadline:
        time.sleep(1)
    return proc.poll() if proc is not None else None


@pytest.mark.timeout(7200)
def test_unattended_install_then_boot(arch: str, install_disk: Path) -> None:
    root = install_disk.parent
    problems: list[str] = []

    # VIBEOS_INSTALL_STAGE1_DISK: the disk already holds text setup's result (see the fixture).
    if not (root / "stage1-resumed").is_file():
        # --- stage 1: text-mode setup from the CD ------------------------------------------
        stage = _stage(arch, install_disk, installed=False)
        watch = setupscreen.Watch(root / "pages")
        stage.watch = watch  # type: ignore[attr-defined]
        if _by_keyboard(arch):
            operator = setupscreen.Operator(_press)
            if _NEIGHBOUR:
                # The list starts on the partition that is there; the free space comes after it.
                operator.keys["partitions"] = [["down", "ret"]]
            stage.operator = operator  # type: ignore[attr-defined]
        vm, serial, failure = _boot(stage, root / "setup")
        installed = failure is None
        try:
            # usetup flushes and calls NtShutdownSystem(ShutdownReboot) next.
            if installed and not _wait_reboot(vm, 300):
                tail = serial + vm.serial.partial_output
                problems.append(
                    "stage 1: setup reported success but the VM never rebooted "
                    f"(fatal={_fatal(tail)}):\n{tail[-3000:]}"
                )
            # Once setup has said it succeeded, its hives are flushed and the boot code written,
            # so the installed disk is worth booting even if the shutdown after it crashed:
            # one run then reports both, rather than hiding stage 2 behind the reboot.
            written = _staged_disk(vm)
            if installed and written != install_disk:
                if vm._proc is not None and vm._proc.poll() is None:
                    # Still running (it crashed instead of rebooting).
                    _pause(vm)
                shutil.copyfile(written, install_disk)
            if installed:
                problems += _check_decoy(vm, root, "stage 1 (text setup)")
        finally:
            vm.stop()
        pages = re.findall(r"\[USETUP\] page (\d+)", serial)
        if _DAMAGED:
            assert _CD, "VIBEOS_INSTALL_DAMAGED needs the damaged CD in VIBEOS_INSTALL_CD"
            assert _stopped_at(serial, _DAMAGED), (
                f"setup did not name {_DAMAGED} as damaged and stop: {failure}\n{serial[-6000:]}"
            )
            print(f"[install] setup named {_DAMAGED} as damaged and stopped")
            return
        assert installed, (
            f"stage 1 (text setup) failed: {failure}\nfatal={_fatal(serial)} pages={pages}\n"
            f"{serial[-6000:]}"
        )
        print(f"[install] setup pages seen: {', '.join(watch.pages) or 'none'}")
        # Without this an unattended install passes while nobody could install by hand: both
        # loaders' graphics modes hid text setup for months.
        expected = set(setupscreen.PAGES) - _PAGES_NOT_ASKED if _by_keyboard(arch) else _PAGES_SEEN
        if missing := expected - set(watch.pages):
            problems.append(
                f"stage 1: setup's {' and '.join(sorted(missing))} page never showed on the screen "
                f"in {watch.looks} screenshots; the last one read:\n" + "\n".join(watch.rows)
            )
        elif watch.most_blank > 3:
            problems.append(f"stage 1: {watch.most_blank} screenshots in a row showed no text")
        assert _SETUP_QUIT not in serial, f"setup quit instead of installing: pages={pages}"
        if _IDE_NO_DMA and _IDE_NO_DMA_MARKER not in serial:
            problems.append("stage 1: setup did not boot with /IDENODMA")
        if _NEIGHBOUR:
            problems += _check_neighbour(install_disk, root, "stage 1 (text setup)", True)
        _check_intx(serial, "stage 1 (text setup)")
        problems += _check_flushes(arch, root / "setup", "stage 1 (text setup)", True)
        _check_vbr(arch, install_disk)
        problems += _check_computer_type(serial)
        problems += _check_skipped_files(serial)
        problems += _check_copied_files(arch, install_disk, root)
        problems += _check_boot_entries(install_disk, root)
        if _by_keyboard(arch):
            _answer_gui_setup(install_disk, root)

    # --- stage 2: the installed disk, GUI setup, the desktop, then the persist reboot -----
    if _PERSIST:
        _arm_probe(arch, install_disk, root, "sysfbprobe", "persist")
    if _USER:
        assert not _PASSWORD, "VIBEOS_INSTALL_USER and VIBEOS_INSTALL_PASSWORD exclude each other"
        _arm_probe(arch, install_disk, root, "userlogon", "setup")
    if _IDE_NO_DMA:
        _add_boot_option(install_disk, root, "/IDENODMA")
    vm, serial, failure = _boot(_stage(arch, install_disk, installed=True), root / "installed")
    try:
        if failure is not None:
            try:
                vm.screendump(root / "fail.ppm")
                Image.open(root / "fail.ppm").save(
                    PROJECT_DIR / "qemu" / f"{arch}_install.png", "PNG"
                )
            except Exception:
                pass
        elif _PASSWORD:
            more, refused = _log_on_by_password(vm)
            serial += more
            problems += refused
        if failure is None and _USER:
            vm.screendump(root / "user.ppm")  # the pages the user opened
        elif failure is None:
            more, broken = _use_desktop(vm, root)
            serial += more
            problems += broken
        if failure is None and _NIC and not restart_network.has_address(serial):
            try:
                serial += vm.serial.read_until(restart_network.LEASE, timeout=60)
            except (TimeoutError, ConnectionError):
                pass  # the check below says so
        # What the installed system wrote is evidence (its registry, its logs), and a
        # windows-host boot runs on a staged copy that goes with the VM.
        _pause(vm)
        _copy_disk(_staged_disk(vm), root / "finished.qcow2")
        problems += _check_decoy(vm, root, "stage 2 (installed boots)")
    finally:
        vm.stop()
    # Whatever became of the boots: a broken folder is what may have ended them.
    broken_folders = fat_folders.problems(root / "finished.qcow2")
    if broken_folders:
        problems.append(
            f"stage 2: the disk's folders do not hang together, {len(broken_folders)} problems:\n"
            + "\n".join(broken_folders[:20])
        )
    boots = serial.count(_SMSS)
    problems += _check_processors(serial, boots)
    if _NIC:
        network = restart_network.problems(serial, _INSTALLED_BOOTS)
        problems += network
        print(restart_network.verdict(_NIC, network, _INSTALLED_BOOTS))
    if _IDE_NO_DMA and serial.count(_IDE_NO_DMA_MARKER) < boots:
        problems.append("stage 2: an installed boot ran without /IDENODMA")
    if _NEIGHBOUR:
        problems += _check_neighbour(
            root / "finished.qcow2", root, "stage 2 (installed boots)", False
        )
    _check_intx(serial, "stage 2 (installed boots)")
    problems += _check_flushes(arch, root / "installed", "stage 2 (installed boots)", False)
    _check_one_storage_owner(serial, "stage 2 (installed boots)")
    if failure is not None:
        problems.append(
            f"stage 2 (installed disk) failed after {boots} boot(s): {failure}\n"
            f"fatal={_fatal(serial)}\n{serial[-6000:]}"
        )
    elif _fatal(serial) is not None:
        problems.append(f"stage 2: fatal marker {_fatal(serial)!r} in the installed boot")
    elif _EXPLORER not in serial:
        problems.append("stage 2: the installed system never reached Explorer")
    elif _PERSIST and _PERSIST_PASS not in serial:
        verdict = serial[serial.rfind(_PERSIST_DONE) :].split("\n", 1)[0]
        probe = "\n".join(ln for ln in serial.splitlines() if "[SYSFBPROBE]" in ln)
        problems.append(f"stage 3: the persist probe reported {verdict!r}:\n{probe}")
    elif _USER and (wrong := _user_problems(serial)):
        problems += wrong
    elif boots != _INSTALLED_BOOTS:
        # GUI setup on the first boot, the desktop and the probe's disable on the second,
        # its verdict on the third. Fewer means a stage never ran (the hive still said setup
        # was done, or the probe never rebooted); more is a reboot loop.
        stages = "GUI setup, desktop + disable, persist check" if _PERSIST else "GUI setup, desktop"
        problems.append(f"stage 2: expected {_INSTALLED_BOOTS} boots ({stages}), saw {boots}")
    elif not _USER and (missing := _missing_logons(serial)):
        problems.append("stage 2: the installed system did not log on: " + "; ".join(missing))
    if failure is None and _PASSWORD:
        if _NO_AUTO_LOGON not in serial:
            problems.append(f"setup did not say {_NO_AUTO_LOGON!r}")
        copies = _plain_text_copies(root / "finished.qcow2", root)
        if copies:
            problems.append("the Administrator password is on the disk: " + "; ".join(copies))
    if failure is None:
        open_keys = hive_rights.problems(root / "finished.qcow2")
        if open_keys:
            problems.append(
                f"stage 2: {len(open_keys)} registry keys are open to ordinary users:\n"
                + "\n".join(open_keys[:20])
            )
    assert not problems, "\n\n".join(problems)
