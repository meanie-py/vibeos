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

pytestmark = pytest.mark.timeout(1800)  # a walk boots the CD and copies the disk at each check

MIB = 2048  # sectors
WINDOWS, DATA = (1 * MIB, 1024 * MIB), (1025 * MIB, 1024 * MIB)  # setup wants 800 MB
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


def _run(arch: str, work: Path, disk: Path, walk: Walk, answers: str = "") -> None:
    install._remaster(arch, work, answers or "; answered by keyboard", ask=not answers)
    stage = install._stage(arch, disk, installed=False)
    watch = setupscreen.Watch(work / "pages")
    stage.watch = watch  # type: ignore[attr-defined]
    stage.operator = walk  # type: ignore[attr-defined]
    stage.popups_answered = True  # type: ignore[attr-defined]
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


@pytest.fixture(autouse=True)
def restore_vm() -> None:
    """Each walk has a VM of its own: override conftest's autouse reset, which would boot the
    shared one and keep it running beside them."""


@pytest.fixture
def last(monkeypatch: pytest.MonkeyPatch) -> None:
    """The install disk on NVMe like the extra ones, after them: an IDE disk would be disk 0."""
    monkeypatch.setattr(install, "_TARGET", "nvme")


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


def _two_partitions(arch: str, work: Path) -> Path:
    """An active NTFS partition, as Windows leaves it, a FAT32 one, each with a file; free space.
    With a BIOS no partition is active: the test CD has no "press any key" and would start the
    disk instead of setup (isoboot.S)."""
    active = "bios" not in arch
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
    install.write_partitions(
        disk, work, [(7, *WINDOWS, windows, active), (0x0C, *DATA, data, False)]
    )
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
    disk = _two_partitions(arch, work)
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
            ("boot-loader", [], kept),
        ]
    )
    if "bios" in arch:  # no active partition, so setup doesn't ask about another one
        at = [step[0] for step in walk.steps].index("change-system")
        del walk.steps[at : at + 2]  # ESC there, and ENTER on the list again
        walk.steps = [step for step in walk.steps if step[0] != "change-system"]
    _run(arch, work, disk, walk)


def test_l_formats_the_chosen_partition_only(arch: str, work: Path) -> None:
    disk = _two_partitions(arch, work)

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
        ("boot-loader", [], formatted),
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


def _gpt(image: Path, size: int) -> None:
    with image.open("wb") as out:
        out.truncate(size)
    command = ["sgdisk", "-n", "1:2048:0", "-t", "1:0700", str(image)]
    subprocess.run(command, check=True, capture_output=True)


def _first_disk(work: Path, holds: str) -> Path:
    """A disk in front of the install disk (test_install attaches it)."""
    first = work / install._DECOY_DISK
    if holds == "gpt":
        _gpt(first, 64 << 20)
        with first.open("r+b") as out:
            out.seek(2 << 20)
            out.write(os.urandom(32 << 20))
    else:
        first.write_bytes(bytes(64 << 20) if holds == "nothing" else os.urandom(64 << 20))
    return first


def _unchanged(*disks: Path) -> Callable[[object], None]:
    """These disks still hold what they hold now."""
    wanted = [(disk, install._sha256(disk)) for disk in disks]

    def check(vm) -> None:
        running = vm._proc is not None and vm._proc.poll() is None
        if running:
            install._pause(vm)
        try:
            for disk, want in wanted:
                now = install.staged(vm, disk)
                assert install._sha256(now) == want, f"setup wrote to {now}"
                print(f"[setup-answers] {disk.name} is byte for byte as before ({now})")
        finally:
            if running:
                vm.qmp.execute("cont")

    return check


def test_setup_never_goes_on_to_a_third_disk(arch: str, work: Path, last: None) -> None:
    """Disk 0 is a GPT disk, disk 1 has an MBR and a partition with a file, and the user chooses
    the blank disk 2. With UEFI, setup writes to that one only."""
    if "bios" in arch:
        pytest.skip("a PC with a BIOS starts from the first disk")
    first, second = _first_disk(work, "gpt"), work / install._SECOND_DECOY
    count = (256 << 20) // 512 - 1 * MIB
    volume, table = work / "volume.img", work / "second.qcow2"
    with volume.open("wb") as out:
        out.truncate(count * 512)
    (work / "FILE.BIN").write_bytes(os.urandom(4 << 20))
    for command in (
        ["qemu-img", "create", "-f", "qcow2", str(table), "256M"],
        ["mkfs.fat", "-F", "32", "-h", str(MIB), str(volume)],
        ["mcopy", "-i", str(volume), str(work / "FILE.BIN"), "::"],
    ):
        subprocess.run(command, check=True, capture_output=True)
    install.write_partitions(table, work, [(0x0C, MIB, count, volume, True)])
    convert = ["qemu-img", "convert", "-f", "qcow2", "-O", "raw", str(table), str(second)]
    subprocess.run(convert, check=True, capture_output=True)
    disk = _disk(work)
    shutil.copyfile(disk, work / "before.qcow2")
    others = _unchanged(first, second)

    def formatted(vm) -> None:
        others(vm)
        now = _snapshot(vm, work / "now.qcow2")
        compare = ["qemu-img", "compare", str(work / "before.qcow2"), str(now)]
        same = subprocess.run(compare, capture_output=True)
        assert same.returncode == 1, "setup did not write to the chosen disk"

    steps: list = [
        ("partitions", ["down", "down", "ret"], None),
        ("file-system", ["ret"], _untouched(work)),
        ("format", ["ret"], others),
        ("boot-loader", [], formatted),
    ]
    _run(arch, work, disk, Walk(steps))


def test_the_bios_disk_is_asked_about(arch: str, work: Path, last: None) -> None:
    """The BIOS starts from the blank disk 0 and the user chooses disk 1: the files that start
    ReactOS have to go to disk 0, so setup asks first."""
    if "bios" not in arch:
        pytest.skip("UEFI starts from any disk")
    first = _first_disk(work, "nothing")
    disk = _disk(work)
    shutil.copyfile(disk, work / "before.qcow2")
    same, unchanged = _untouched(work), _unchanged(first)
    says = _says(
        work,
        "Setup has to write the files that start ReactOS to this disk.",
        "Press L to use this disk.",
    )
    steps: list = [
        ("partitions", ["down", "ret"], None),
        ("boot-disk-asks", ["ret", "spc"], says),
        ("boot-disk-asks", ["esc"], None),
        ("partitions", [], same),
        ("partitions", ["ret"], unchanged),
        ("boot-disk-asks", ["l"], None),
        ("file-system", ["esc"], same),
        ("partitions", [], unchanged),
    ]
    _run(arch, work, disk, Walk(steps))


def test_an_unusable_answer_leaves_the_questions(arch: str, work: Path) -> None:
    """The answer file names a partition that isn't there, on a disk that holds data without a
    partition table. Setup says so, and whoever then chooses by hand is still warned."""
    disk = _disk(work)
    _write(disk, 4096, 512)
    shutil.copyfile(disk, work / "before.qcow2")
    same = _untouched(work)
    warning = _says(work, "WARNING: All data on this disk will be lost!")
    steps: list = [
        ("answer-disk", ["ret"], same),
        ("partitions", ["ret"], None),
        ("disk-data", ["ret", "esc"], warning),
        ("partitions", [], same),
    ]
    _run(arch, work, disk, Walk(steps), answers="AutoPartition = 0")


@pytest.mark.timeout(7200)
@pytest.mark.parametrize("chosen", ["bus-data", "bus-gpt", "number-data"])
def test_an_answer_file_names_the_second_disk(
    arch: str, work: Path, monkeypatch: pytest.MonkeyPatch, last: None, chosen: str
) -> None:
    """Unattended, with an internal first disk that holds something and the install disk named by
    its bus or its number. Setup installs there and never writes to the first disk; where the BIOS
    starts from the first one, it stops and says why."""
    by, holds = chosen.split("-")
    first = _first_disk(work, holds)
    disk = _disk(work)
    if by == "bus":
        monkeypatch.setattr(install, "_TARGET", "usb")
        install._partition_like_a_retail_stick(disk, work)
    shutil.copyfile(disk, work / "before.qcow2")
    setting = "DestinationDiskBus = usb" if by == "bus" else "DestinationDiskNumber = 1"
    install._remaster(arch, work, setting)
    unchanged, same = _unchanged(first), _untouched(work)
    stage = install._stage(arch, disk, installed=False)
    stage.watch = setupscreen.Watch(work / "pages")  # type: ignore[attr-defined]
    vm, serial, failure = install._boot(stage, work / "setup")
    try:
        unchanged(vm)
        if by == "number" and "bios" in arch:
            assert failure and install._SETUP_POPUP in serial, f"{failure}\n{serial[-3000:]}"
            assert "Your computer starts from another disk" in serial, serial[-3000:]
            same(vm)
            print("[setup-answers] unattended: setup stopped and wrote to no disk")
        else:
            assert failure is None, f"{failure}\n{serial[-3000:]}"
            print(f"[setup-answers] unattended, {chosen}: installed onto the named disk")
    finally:
        vm.stop()


@pytest.mark.timeout(7200)
def test_an_answer_file_names_a_disk_that_holds_data(arch: str, work: Path) -> None:
    """The only disk holds data without a partition table and the answer file names it, so setup
    installs there without a question."""
    disk = _disk(work)
    _write(disk, 4096, 512)
    install._remaster(arch, work, "DestinationDiskNumber = 0")
    stage = install._stage(arch, disk, installed=False)
    stage.watch = setupscreen.Watch(work / "pages")  # type: ignore[attr-defined]
    vm, serial, failure = install._boot(stage, work / "setup")
    vm.stop()
    assert failure is None, f"{failure}\n{serial[-3000:]}"
    print("[setup-answers] unattended: installed onto the named disk, which held data")


def test_the_first_disk_is_left_alone(arch: str, work: Path, last: None) -> None:
    """Disk 0 holds something without a partition table, and the user installs onto the blank
    disk 1. UEFI starts from any disk; the BIOS starts from disk 0, so there setup has to stop."""
    unchanged = _unchanged(_first_disk(work, "data"))
    disk = _disk(work)
    shutil.copyfile(disk, work / "before.qcow2")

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
            ("boot-loader", [], unchanged),
        ]
    _run(arch, work, disk, Walk(steps))


# The German pages' own lines, by the names in setupscreen.PAGES
_GERMAN = {
    "disk-data": "Sie enthält anscheinend Daten",
    "format-warning": "Alle Daten auf dieser Partition werden gelöscht",
    "german": "Bitte wählen Sie die Sprache",
    "language": "Please choose the language used for the installation",
    "welcome": "Willkommen zum ReactOS-Setup",
    "version-status": "befindet sich noch im Alpha Stadium",
    "device-settings": "zeigt die derzeitigen Geräteeinstellungen",
    "partitions": "Diese Liste zeigt die existierenden Partitionen",
    "file-system": "Wählen Sie ein Dateisystem",
    "format": "Die gewünschte Partition wird nun formatiert",
}


def test_the_warnings_in_german(
    arch: str, work: Path, monkeypatch: pytest.MonkeyPatch, last: None
) -> None:
    """Disk 0 holds data without a partition table, disk 1 an NTFS partition. Both warnings show
    in the language that was chosen on the first page, umlauts included."""
    if "bios" in arch:
        pytest.skip("the same texts; a PC with a BIOS can't use its second disk here")
    monkeypatch.setattr(setupscreen, "PAGES", _GERMAN)
    with (work / install._DECOY_DISK).open("wb") as first:
        first.truncate(1 << 30)
        first.seek(4096)
        first.write(os.urandom(4096))
    disk = _two_partitions(arch, work)
    same = _untouched(work)
    disk_data = _says(
        work,
        "Diese Festplatte hat keine Partitionstabelle, ist aber nicht leer.",
        "Sie enthält anscheinend Daten, die Setup nicht lesen kann.",
        "Warnung: Alle Daten auf dieser Festplatte werden gelöscht!",
        "Drücken Sie L, um diese Festplatte zu verwenden.",
        "L = Festplatte verwenden",
    )
    # The line that names the disk, whole
    named = "auf 4095 MB Festplatte 1 (Port=1, Bus=0, Id=0) [MBR]."
    partition_data = _says(
        work,
        "Warnung: Alle Daten auf dieser Partition werden gelöscht!",
        "Drücken Sie L, um die Partition zu formatieren.",
        "L = Partition formatieren",
        named,
    )
    steps: list = [
        ("language", ["g", "g"], None),  # Galician, then German (Germany)
        ("german", ["ret"], None),
        ("welcome", ["ret"], None),
        ("version-status", ["ret"], None),
        ("device-settings", ["ret"], None),
        ("partitions", ["ret"], None),
        ("disk-data", ["ret", "esc"], disk_data),
        ("partitions", ["down", "ret"], same),
        ("file-system", ["ret"], None),
        ("format-warning", ["ret", "esc"], partition_data),
        # The space behind both partitions: a new one is formatted without a warning.
        ("partitions", ["down", "down", "ret"], same),
        ("file-system", ["ret"], None),
        ("format", ["esc"], _says(work, named, "Drücken Sie ENTER, um fortzusetzen.")),
        ("partitions", [], same),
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
