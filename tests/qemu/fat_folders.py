"""Whether the folders and files of an installed disk hang together (FAT16 and FAT32).

`problems(disk)` lists what does not: a folder without a first cluster, one that does not begin
with `.` and `..` naming itself and its parent, a cluster that two files share, a chain that
runs into a free cluster or is shorter than the file, two copies of the table that differ.
538's first install left a folder entry with no cluster behind it, and only the third boot
tripped over it (2026-12-27). By hand: `python tests/qemu/fat_folders.py DISK.qcow2`.
"""

from __future__ import annotations

import mmap
import struct
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

_FAT_PARTITIONS = (0x04, 0x06, 0x0B, 0x0C, 0x0E)
_DOT, _DOTDOT = b".          ", b"..         "
_VOLUME, _FOLDER = 0x08, 0x10  # a long name's entries carry the volume bit too


@dataclass
class Report:
    folders: int = 0
    files: int = 0
    lost: int = 0  # clusters in use that no name leads to
    problems: list[str] = field(default_factory=list)


def system_volume(disk: bytes | mmap.mmap) -> int | None:
    """Where the FAT volume starts that the system starts from: at 0 on a disk without partitions,
    else the active partition, or the first one if none is active."""
    if disk[82:87] == b"FAT32" or disk[54:59] == b"FAT16":
        return 0
    found = [at for at in range(0x1BE, 0x1FE, 16) if disk[at + 4] in _FAT_PARTITIONS]
    if not found:
        return None
    at = next((at for at in found if disk[at] == 0x80), found[0])
    return struct.unpack_from("<I", disk, at + 8)[0] * 512


def set_back_shutdown_marks(volume: bytearray) -> None:
    """Undo what the driver writes to a mounted FAT32 volume when the system shuts down, for a
    comparison with the volume before: the clean mark (the top four bits of entry 1, in each
    table) and the hint for the next free cluster. Every other byte stays as it is."""
    assert volume[82:87] == b"FAT32", "not a FAT32 volume"
    sector, _per_cluster, reserved, tables = struct.unpack_from("<HBHB", volume, 11)
    (table_sectors,) = struct.unpack_from("<I", volume, 36)
    (info,) = struct.unpack_from("<H", volume, 48)
    for n in range(tables):
        volume[(reserved + n * table_sectors) * sector + 7] &= 0x0F
    struct.pack_into("<I", volume, info * sector + 492, 0xFFFFFFFF)


def check(disk: bytes | mmap.mmap) -> Report:
    """The same for the bytes of a raw disk."""
    report = Report()
    bad = report.problems
    start = system_volume(disk)
    if start is None:
        bad.append("no FAT volume on the disk")
        return report
    sector, per_cluster, reserved, tables, root_entries, small_total = struct.unpack_from(
        "<HBHBHH", disk, start + 11
    )
    (table_sectors,) = struct.unpack_from("<H", disk, start + 22)
    fat16 = table_sectors != 0
    if (
        disk[start + 54 : start + 59] != b"FAT16"
        if fat16
        else disk[start + 82 : start + 87] != b"FAT32"
    ):
        bad.append("the volume is neither FAT16 nor FAT32")
        return report
    root = 0
    if not fat16:
        (table_sectors,) = struct.unpack_from("<I", disk, start + 36)
        (root,) = struct.unpack_from("<I", disk, start + 44)
    size = sector * per_cluster
    root_at = start + (reserved + tables * table_sectors) * sector
    data = root_at + root_entries * 32
    total = small_total or struct.unpack_from("<I", disk, start + 32)[0]
    width = 2 if fat16 else 4
    end = min(table_sectors * sector // width, (total * sector - (data - start)) // size + 2)
    copies = []
    for n in range(tables):
        at = start + (reserved + n * table_sectors) * sector
        copies.append(struct.unpack_from(f"<{end}{'H' if fat16 else 'I'}", disk, at))
    table = copies[0]
    mask, last = (0xFFFF, 0xFFF8) if fat16 else (0x0FFFFFFF, 0x0FFFFFF8)
    owner: dict[int, str] = {}

    def chain(first: int, name: str) -> list[int]:
        found: list[int] = []
        cluster = first
        while cluster < last:
            if not 2 <= cluster < end:
                bad.append(f"{name}: its chain leads to cluster {cluster}, which does not exist")
                break
            if cluster in owner:
                bad.append(f"{name}: cluster {cluster} also belongs to {owner[cluster]}")
                break
            owner[cluster] = name
            found.append(cluster)
            following = table[cluster] & mask
            if any(copy[cluster] & mask != following for copy in copies[1:]):
                bad.append(f"{name}: the copies of the table differ at cluster {cluster}")
            if following == 0:
                bad.append(f"{name}: its chain runs into a free cluster after {cluster}")
                break
            cluster = following
        return found

    def content(cluster: int) -> bytes:
        at = data + (cluster - 2) * size
        return disk[at : at + size]

    def first_cluster(entry: bytes) -> int:
        high = 0 if fat16 else struct.unpack_from("<H", entry, 20)[0]
        return high << 16 | struct.unpack_from("<H", entry, 26)[0]

    todo = [("", root, root)]
    while todo:
        path, first, parent = todo.pop()
        report.folders += 1
        if fat16 and not path:
            entries = disk[root_at:data]  # FAT16's root has a place of its own
        else:
            entries = b"".join(content(c) for c in chain(first, path or "/"))
        if path:
            up = 0 if parent == root else parent
            if entries[:11] != _DOT or entries[32:43] != _DOTDOT:
                bad.append(f"{path}: does not begin with . and .. (cluster {first})")
                continue  # whatever is there, it is no list of names
            if first_cluster(entries[:32]) != first or first_cluster(entries[32:64]) != up:
                bad.append(f"{path}: its . or .. names another folder")
        for at in range(0, len(entries), 32):
            entry = entries[at : at + 32]
            if entry[0] == 0:
                break
            kind = entry[11]
            if entry[0] in (0xE5, 0x2E) or kind & _VOLUME:
                continue
            base, extension = (entry[a:b].decode("latin-1").rstrip() for a, b in ((0, 8), (8, 11)))
            name = f"{path}/{base}" + (f".{extension}" if extension else "")
            cluster = first_cluster(entry)
            if kind & _FOLDER:
                if 2 <= cluster < end:
                    todo.append((name, cluster, first))
                else:
                    bad.append(f"{name}: a folder without a first cluster ({cluster})")
                continue
            report.files += 1
            (length,) = struct.unpack_from("<I", entry, 28)
            held = len(chain(cluster, name)) if cluster else 0
            if held * size < length:
                bad.append(f"{name}: {length} bytes, but only {held} clusters")
    for cluster in range(2, end):
        if table[cluster] & mask and cluster not in owner:
            report.lost += 1
            if content(cluster)[:11] == _DOT:
                bad.append(f"a folder no name leads to, at cluster {cluster}")
    return report


def check_image(image: Path) -> Report:
    """The same for a qcow2, by way of a raw copy beside it."""
    with tempfile.TemporaryDirectory(dir=image.parent) as tmp:
        raw = Path(tmp) / "disk.raw"
        subprocess.run(["qemu-img", "convert", "-O", "raw", str(image), str(raw)], check=True)
        with raw.open("rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as disk:
            return check(disk)


def problems(image: Path) -> list[str]:
    """What does not hang together on an installed disk; says how much it looked at."""
    report = check_image(image)
    print(
        f"[install] {image.name}: {report.folders} folders, {report.files} files, "
        f"{report.lost} lost clusters, {len(report.problems)} problems"
    )
    if not report.files and not report.problems:
        return ["no files on the disk"]
    return report.problems


if __name__ == "__main__":
    wrong = problems(Path(sys.argv[1]))
    print("\n".join(wrong))
    sys.exit(bool(wrong))
