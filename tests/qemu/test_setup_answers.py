"""Text setup on disks that hold something (VIBEOS_INSTALL_PAGES=1 vibeos-cli install-smoke).

Somebody who only presses ENTER must not lose a partition with files, and until the last question
is answered setup must not have written anything: the disk is compared with a copy from before,
byte for byte, after every ESC. Each test walks through setup's pages with the keys listed in it.
"""

from __future__ import annotations

import os
import shutil
import subprocess
from collections.abc import Callable
from pathlib import Path

import pytest

from tests.qemu import setupscreen
from tests.qemu import test_install as install

MIB = 2048  # sectors
WINDOWS, DATA = (1 * MIB, 1024 * MIB), (1025 * MIB, 512 * MIB)
# What comes before the list of partitions, whatever disks there are.
_BEFORE = {
    "language": ["ret"],
    "welcome": ["ret"],
    "version-status": ["ret"],
    "upgrade-repair": ["esc"],
    "device-settings": ["ret"],
}


class _Walked(RuntimeError):
    """The last step was taken. `_boot` turns a RuntimeError into its third result."""


class Walk:
    """Presses the keys for each step once its page shows, then runs the step's check, if any.
    Another page than the step's is an error, so an unexpected question is noticed."""

    def __init__(self, steps: list[tuple[str, list[str], Callable[[object], None] | None]]):
        self.steps, self.at, self.wrong, self.error = steps, 0, 0, ""
        self.last: str | None = None

    def act(self, vm, page: str | None) -> None:
        if self.at == 0 and page in _BEFORE and page != self.steps[0][0]:
            for key in _BEFORE[page]:
                install._press(vm, key)
            return
        want, keys, check = self.steps[self.at]
        # Pages are drawn piece by piece: only one seen twice in a row is complete
        settled, self.last = page == self.last, page
        if page == want and not settled:
            return
        if page != want:
            self.wrong += 1
            if self.wrong > (90 if self.at == 0 or page is None else 30):
                self.error = (
                    f"step {self.at + 1}: expected the page {want!r}, the screen shows {page!r}"
                )
                raise _Walked(self.error)
            return
        self.wrong = 0
        print(f"[setup-answers] step {self.at + 1}: {want}: {' '.join(keys) or 'look'}")
        if check is not None:
            try:
                check(vm)
            except AssertionError as exc:
                self.error = f"step {self.at + 1} ({want}): {exc}"
                raise _Walked(self.error) from None
        for key in keys:
            install._press(vm, key)
        self.at, self.last = self.at + 1, None
        if self.at == len(self.steps):
            raise _Walked("done")


def _run(arch: str, work: Path, disk: Path, walk: Walk) -> None:
    install._remaster(arch, work, "; answered by keyboard", ask=True)
    stage = install._stage(arch, disk, installed=False)
    watch = setupscreen.Watch(work / "pages")
    stage.watch = watch  # type: ignore[attr-defined]
    stage.operator = walk  # type: ignore[attr-defined]
    vm, serial, failure = install._boot(stage, work / "setup")
    vm.stop()
    shown = "\n".join(watch.rows)
    assert not walk.error and walk.at == len(walk.steps), (
        f"{walk.error or failure}\n{shown}\n{serial[-3000:]}"
    )


def _snapshot(vm, target: Path) -> Path:
    """The disk as setup has written it so far."""
    install._pause(vm)
    try:
        install._copy_disk(install._staged_disk(vm), target)
    finally:
        vm.qmp.execute("cont")
    return target


def _untouched(work: Path) -> Callable[[object], None]:
    def check(vm) -> None:
        now = _snapshot(vm, work / "now.qcow2")
        same = subprocess.run(
            ["qemu-img", "compare", str(work / "before.qcow2"), str(now)],
            capture_output=True,
            text=True,
        )
        assert same.returncode == 0, f"setup wrote to the disk: {same.stdout}{same.stderr}"
        print("[setup-answers] the disk is byte for byte as before")

    return check


def _says(work: Path, *wanted: str, never: str = "") -> Callable[[object], None]:
    def check(vm) -> None:
        watch = vm.config.watch
        text = " ".join(" ".join(watch.rows).split())
        for line in wanted:
            assert line in text, f"the page doesn't say {line!r}"
        assert not never or never not in text, f"the page offers {never!r}"

    return check


@pytest.fixture
def work(arch: str, tmp_path: Path) -> Path:
    if arch not in install.INSTALL_ARCHES:
        pytest.skip(f"text setup's test runs on {', '.join(install.INSTALL_ARCHES)}")
    subprocess.run(
        ["bash", str(install.PROJECT_DIR / "tools" / "canon-run.sh"), "ninja", "bootcdregtest"],
        cwd=install._build(arch),
        check=True,
        capture_output=True,
    )
    return tmp_path


def _disk(work: Path) -> Path:
    disk = work / install._DISK_NAME
    subprocess.run(
        ["qemu-img", "create", "-f", "qcow2", str(disk), "4G"], check=True, capture_output=True
    )
    return disk


def _two_partitions(work: Path) -> Path:
    """An active NTFS partition, as Windows leaves it, a FAT32 one, each with a file; free space."""
    disk, file = _disk(work), work / "FILE.BIN"
    file.write_bytes(os.urandom(4 << 20))
    windows, data = work / "windows.img", work / "data.img"
    for image, (_start, count) in ((windows, WINDOWS), (data, DATA)):
        with image.open("wb") as out:
            out.truncate(count * 512)
    for command in (
        ["mkfs.ntfs", "-F", "-Q", "-q", "-s", "512", "-p", str(WINDOWS[0]), str(windows)],
        ["ntfscp", "-q", str(windows), str(file), "FILE.BIN"],
        ["mkfs.fat", "-F", "32", "-h", str(DATA[0]), str(data)],
        ["mcopy", "-i", str(data), str(file), "::"],
    ):
        subprocess.run(command, check=True, capture_output=True)
    install.write_partitions(disk, work, [(7, *WINDOWS, windows, True), (0x0C, *DATA, data, False)])
    windows.unlink()
    data.unlink()
    shutil.copyfile(disk, work / "before.qcow2")
    return disk


def _same_partition(work: Path, now: Path, which: tuple[int, int]) -> bool:
    return install.partition_sha256(
        work / "before.qcow2", work, *which
    ) == install.partition_sha256(now, work, *which)


def _data_file(work: Path, now: Path) -> bytes:
    image = work / "data-now.img"
    install.copy_partition(now, image, *DATA)
    return subprocess.run(
        ["mcopy", "-i", str(image), "::FILE.BIN", "-"],
        capture_output=True,
        env={**os.environ, "MTOOLS_SKIP_CHECK": "1"},
    ).stdout


def test_enter_and_escape_keep_every_file(arch: str, work: Path) -> None:
    disk = _two_partitions(work)
    same = _untouched(work)
    warning = _says(
        work,
        "WARNING: All data on this partition will be lost!",
        "Press L to format the partition.",
    )
    no_keep = _says(work, "Format partition as FAT", never="Keep current file system")

    def kept(vm) -> None:
        now = _snapshot(vm, work / "now.qcow2")
        assert _same_partition(work, now, WINDOWS), "the NTFS partition changed"
        assert _data_file(work, now) == (work / "FILE.BIN").read_bytes(), "the FAT file changed"
        print("[setup-answers] ENTER alone: NTFS partition and the file on FAT unchanged")

    walk = Walk(
        [
            # NTFS: ENTER does nothing on the warning
            ("partitions", ["ret"], None),
            ("file-system", ["esc"], no_keep),
            ("partitions", ["ret"], same),
            ("file-system", ["ret"], None),
            ("format-warning", ["ret"], warning),
            ("format-warning", ["ret", "spc", "ret"], None),
            ("format-warning", ["esc"], same),
            # The free space: setup makes a partition, and ESC takes it back
            ("partitions", ["down", "down", "ret"], same),
            ("change-system", ["esc"], None),
            ("partitions", ["ret"], same),
            ("change-system", ["ret"], None),
            ("file-system", ["esc"], None),
            ("partitions", ["ret"], same),
            ("change-system", ["ret"], None),
            ("file-system", ["ret"], None),
            ("format", ["esc"], None),
            ("partitions", ["up", "ret"], same),
            # FAT: "Keep current file system" is where the bar stands, so no format page follows
            ("change-system", ["ret"], None),
            ("file-system", ["esc"], _says(work, "Keep current file system")),
            ("partitions", ["ret"], same),
            ("change-system", ["ret"], None),
            ("file-system", ["ret"], None),
            ("directory", [], kept),
        ]
    )
    _run(arch, work, disk, walk)


def test_l_formats_the_chosen_partition_only(arch: str, work: Path) -> None:
    disk = _two_partitions(work)

    def formatted(vm) -> None:
        now = _snapshot(vm, work / "now.qcow2")
        assert _same_partition(work, now, DATA), "the other partition changed"
        image = work / "windows-now.img"
        install.copy_partition(now, image, *WINDOWS)
        with image.open("rb") as volume:
            boot = volume.read(512)
        assert b"FAT" in boot and b"NTFS" not in boot, "the chosen partition was not formatted"
        print("[setup-answers] L: the chosen partition is formatted, the other one unchanged")

    steps = [
        ("partitions", ["ret"], None),
        ("file-system", ["ret"], None),
        ("format-warning", ["l"], _untouched(work)),
        ("directory", [], formatted),
    ]
    _run(arch, work, disk, Walk(steps))


def _write(disk: Path, offset: int, size: int) -> None:
    command = ["qemu-io", "-f", "qcow2", "-c", f"write -P 0x5a {offset} {size}", str(disk)]
    subprocess.run(command, check=True, capture_output=True)


@pytest.mark.parametrize("where", ["start", "end"])
def test_a_disk_used_without_partitions_asks(arch: str, work: Path, where: str) -> None:
    """Encrypted volumes, RAID members and file systems can take up a whole disk. The mark at the
    end is in the last sector, which the size from cylinders, heads and sectors leaves out."""
    disk = _disk(work)
    _write(disk, 4096 if where == "start" else (4 << 30) - 512, 512)
    shutil.copyfile(disk, work / "before.qcow2")
    same = _untouched(work)
    warning = _says(
        work,
        "This disk has no partition table, but it isn't empty.",
        "WARNING: All data on this disk will be lost!",
        "Press L to use this disk.",
    )
    steps: list = []
    for key in ("ret", "c", "e"):
        steps += [
            ("partitions", [key], same),
            ("disk-data", ["ret", "spc"], warning),
            ("disk-data", ["esc"], None),
        ]
    steps += [
        ("partitions", ["ret"], same),
        ("disk-data", ["l"], None),
        ("file-system", ["esc"], same),
        ("partitions", ["ret"], same),
        ("disk-data", ["esc"], None),
        ("partitions", [], same),
    ]
    _run(arch, work, disk, Walk(steps))


def test_the_first_disk_is_left_alone(arch: str, work: Path) -> None:
    """Disk 0 holds something without a partition table, and the user installs onto the blank
    disk 1. UEFI starts from any disk; the BIOS starts from disk 0, so there setup has to stop."""
    first = work / install._DECOY_DISK  # test_install attaches it in front of the install disk
    first.write_bytes(os.urandom(64 << 20))
    want = install._sha256(first)
    disk = _disk(work)
    shutil.copyfile(disk, work / "before.qcow2")

    def unchanged(vm) -> None:
        staging = getattr(vm, "_win_staging", None)
        now = first if staging is None else staging / first.name
        install._pause(vm)
        try:
            got = install._sha256(now)
        finally:
            vm.qmp.execute("cont")
        assert got == want, f"setup wrote to the first disk ({now})"
        print(f"[setup-answers] the first disk is byte for byte as before ({now})")

    steps: list = [("partitions", ["down", "ret"], None)]
    if "bios" in arch:
        says = _says(work, "put it first in the boot order", "Nothing has been written")
        steps += [
            ("boot-disk-data", ["ret"], says),
            ("partitions", [], _untouched(work)),
            ("partitions", [], unchanged),
        ]
    else:
        steps += [
            ("file-system", ["ret"], _untouched(work)),
            ("format", ["ret"], unchanged),
            ("directory", [], unchanged),
        ]
    _run(arch, work, disk, Walk(steps))


def test_a_blank_disk_asks_nothing_more(arch: str, work: Path) -> None:
    disk = _disk(work)
    shutil.copyfile(disk, work / "before.qcow2")
    same = _untouched(work)
    steps: list = [("partitions", ["ret"], same), ("file-system", ["ret"], same)]
    _run(arch, work, disk, Walk([*steps, ("format", [], same)]))


def test_a_gpt_disk_gets_a_message(arch: str, work: Path) -> None:
    disk = _disk(work)
    raw = work / "gpt.img"
    with raw.open("wb") as out:
        out.truncate(4 << 30)
    subprocess.run(
        ["sgdisk", "-n", "1:2048:+1G", "-t", "1:0700", str(raw)], check=True, capture_output=True
    )
    convert = ["qemu-img", "convert", "-f", "raw", "-O", "qcow2", str(raw), str(disk)]
    subprocess.run(convert, check=True, capture_output=True)
    raw.unlink()
    shutil.copyfile(disk, work / "before.qcow2")
    steps: list = []
    for key in ("ret", "c", "e", "d"):
        steps += [("partitions", [key], None), ("gpt-message", ["ret"], None)]
    _run(arch, work, disk, Walk([*steps, ("partitions", [], _untouched(work))]))
