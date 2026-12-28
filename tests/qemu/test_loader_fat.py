"""FreeLdr boots from a FAT12, a FAT16 and a FAT32 hard disk (VIBEOS_QEMU_LOADER_FAT=1, amd64-bios).

The smokes boot from CD and the installations from FAT32, so nothing else runs fat.S with
fathelp.inc, nor FreeLdr's FAT12 and FAT16 code. The disk holds the loader and a menu whose
entry says which disk it came from; the test reads that entry from the text screen's memory.
"""

from __future__ import annotations

import os
import shutil
import struct
import subprocess
import time
from pathlib import Path

import pytest

from tests.qemu.cli.provenance import check_staleness
from tests.qemu.vm import PROJECT_DIR

SECTOR = 512
HEADS, TRACK = 16, 63
_INI = """[FREELOADER]
DefaultOS=none
TimeOut=-1
[Display]
TitleText=FAT
[Operating Systems]
none="{entry}"
[none]
BootType=Windows2003
SystemPath=\\none
"""


def _partition(path: Path, fat: int, mib: int, heads: int, entry: str, loader: Path) -> bytes:
    """A FAT volume for a disk of `heads`, with the tree's boot sector, FreeLdr and its menu."""
    with path.open("wb") as file:
        file.truncate(mib << 20)
    geometry = ["-h", str(TRACK), "-g", f"{heads}/{TRACK}", "-D", "0x80"]
    subprocess.run(
        ["mkfs.fat", "-F", str(fat), "-s", "1" if fat == 32 else "4", *geometry, path], check=True
    )
    image = bytearray(path.read_bytes())
    boot = (loader / "bootsect" / ("fat32.bin" if fat == 32 else "fat.bin")).read_bytes()
    # The formatter's parameters (from 3 up to the code) stay; the code around them is ours.
    code = 90 if fat == 32 else 62
    image[:3], image[code:SECTOR] = boot[:3], boot[code:SECTOR]
    if fat == 32:  # Its second half goes where setup puts it, and the first half looks for it.
        image[14 * SECTOR : 15 * SECTOR] = boot[SECTOR : 2 * SECTOR]
    path.write_bytes(image)
    ini = path.with_suffix(".ini")
    ini.write_text(_INI.format(entry=entry), newline="\r\n")
    for source, name in (
        (loader / "freeldr/freeldr.sys", "freeldr.sys"),
        (loader / "freeldr/rosload.exe", "rosload.exe"),
        (ini, "freeldr.ini"),
    ):
        subprocess.run(["mcopy", "-i", path, source, f"::/{name}"], check=True)
    return path.read_bytes()


def _disk(volume: bytes, loader: Path) -> bytes:
    """An MBR disk with `volume` as its active partition, one track in."""
    mbr = bytearray((loader / "bootsect/dosmbr.bin").read_bytes()[:440].ljust(SECTOR, b"\0"))
    # QEMU takes the disk's geometry from the end head.
    mbr[446:462] = struct.pack(
        "<B3sB3sII",
        0x80,
        b"\1\1\0",
        6,
        bytes([HEADS - 1, 0xFF, 0xFF]),
        TRACK,
        len(volume) // SECTOR,
    )
    mbr[510:] = b"\x55\xaa"
    return bytes(mbr) + bytes((TRACK - 1) * SECTOR) + volume + bytes(1 << 20)


def _screen_after_boot(disk: Path, wanted: str, seconds: float) -> str:
    """The text screen, once it shows `wanted` or the time is up."""
    dump = disk.with_suffix(".screen")
    qemu = subprocess.Popen(
        [
            *(
                "qemu-system-x86_64",
                "-accel",
                "tcg",
                "-m",
                "512",
                "-display",
                "none",
                "-vga",
                "std",
            ),
            *("-net", "none", "-serial", "none", "-monitor", "stdio"),
            *("-drive", f"if=none,id=d,format=raw,file={disk}", "-device", "ide-hd,drive=d"),
        ],
        stdin=subprocess.PIPE,
        stdout=subprocess.DEVNULL,
        text=True,
    )
    assert qemu.stdin is not None
    text = ""
    try:
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline and wanted not in text:
            time.sleep(0.1)
            assert qemu.poll() is None, f"QEMU ended with {qemu.returncode}"
            qemu.stdin.write(f'pmemsave 0xb8000 4000 "{dump}"\n')
            qemu.stdin.flush()
            time.sleep(0.1)
            if dump.exists():
                cells = dump.read_bytes()[::2].decode("cp437").replace("\0", " ")
                text = "\n".join(cells[i : i + 80].rstrip() for i in range(0, len(cells), 80))
        return text
    finally:
        qemu.kill()
        qemu.wait()


@pytest.fixture(autouse=True)
def restore_vm() -> None:
    """In place of conftest's, which would boot the live CD: these tests start their own QEMU."""


# The last volume was formatted for 255 heads, as setup does it, and its BIOS counts 16.
@pytest.mark.parametrize(
    ("fat", "mib", "heads"), [(12, 8, HEADS), (16, 64, HEADS), (32, 64, HEADS), (16, 64, 255)]
)
def test_loader_shows_its_menu(fat: int, mib: int, heads: int, tmp_path: Path) -> None:
    if os.environ.get("VIBEOS_QEMU_LOADER_FAT") != "1":
        pytest.skip("boots its own disks (VIBEOS_QEMU_LOADER_FAT=1)")
    for tool, package in (("mkfs.fat", "dosfstools"), ("mcopy", "mtools")):
        assert shutil.which(tool), f"{tool} not found: install {package}"
    build = Path(os.environ.get("VIBEOS_LOADER_BUILD", PROJECT_DIR / "build-amd64"))
    if "VIBEOS_LOADER_BUILD" not in os.environ:
        freshness = check_staleness(PROJECT_DIR, "amd64")
        assert freshness.fresh, f"Rebuild amd64: {freshness.reasons}"
    loader = build / "boot/freeldr"
    entry = f"FAT{fat} disk with {heads} heads works"
    disk = tmp_path / "disk.img"
    volume = _partition(tmp_path / "part.img", fat, mib, heads, entry, loader)
    disk.write_bytes(_disk(volume, loader))
    screen = _screen_after_boot(disk, entry, 60)
    kept = Path(os.environ.get("VIBEOS_ARTIFACT_DIR", tmp_path))
    (kept / f"screen-fat{fat}-{heads}.txt").write_text(screen)
    assert entry in screen, f"no menu entry {entry!r}; the screen shows:\n{screen.strip()}"
