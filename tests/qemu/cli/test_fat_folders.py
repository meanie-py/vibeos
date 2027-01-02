"""tests/qemu/fat_folders.py on small volumes, each broken in one way."""

import struct

import pytest

from tests.qemu import fat_folders

SECTOR, RESERVED, TABLE_SECTORS, CLUSTERS, ROOT_ENTRIES = 512, 4, 2, 40, 16
START = 8 * SECTOR
FOLDER = 0x10


class Volume:
    """\\ holds A.TXT (2 clusters) and SUB; SUB holds B.TXT and DEEP; DEEP is empty."""

    def __init__(self, bits: int) -> None:
        self.fat16 = bits == 16
        self.end = 0xFFFF if self.fat16 else 0x0FFFFFFF
        self.root = 0 if self.fat16 else 2
        self.tables = START + RESERVED * SECTOR
        self.root_at = self.tables + 2 * TABLE_SECTORS * SECTOR
        self.data = self.root_at + (ROOT_ENTRIES * 32 if self.fat16 else 0)
        self.disk = bytearray(self.data + CLUSTERS * SECTOR)
        self.disk[0x1BE + 4] = 0x0E if self.fat16 else 0x0C
        struct.pack_into("<I", self.disk, 0x1BE + 8, START // SECTOR)
        total = RESERVED + 2 * TABLE_SECTORS + (1 if self.fat16 else 0) + CLUSTERS
        entries, small = (ROOT_ENTRIES, TABLE_SECTORS) if self.fat16 else (0, 0)
        struct.pack_into(
            "<HBHBHHBH", self.disk, START + 11, SECTOR, 1, RESERVED, 2, entries, total, 0xF8, small
        )
        if self.fat16:
            self.disk[START + 54 : START + 62] = b"FAT16   "
        else:
            struct.pack_into("<I", self.disk, START + 36, TABLE_SECTORS)
            struct.pack_into("<I", self.disk, START + 44, self.root)
            self.disk[START + 82 : START + 90] = b"FAT32   "
            self.link(2, self.end)
        self.entry(self.root, 0, b"A       TXT", 0x20, 3, 700)
        self.link(3, 4)
        self.link(4, self.end)
        self.entry(self.root, 1, b"SUB        ", FOLDER, 5)
        self.folder(5, 0)
        self.entry(5, 2, b"B       TXT", 0x20, 6, 10)
        self.link(6, self.end)
        self.entry(5, 3, b"DEEP       ", FOLDER, 7)
        self.folder(7, 5)

    def link(self, cluster: int, following: int, copies: tuple[int, ...] = (0, 1)) -> None:
        for n in copies:
            at = self.tables + n * TABLE_SECTORS * SECTOR
            if self.fat16:
                struct.pack_into("<H", self.disk, at + 2 * cluster, following)
            else:
                struct.pack_into("<I", self.disk, at + 4 * cluster, following)

    def at(self, cluster: int) -> int:
        return self.data + (cluster - 2) * SECTOR if cluster else self.root_at

    def entry(
        self, where: int, n: int, name: bytes, kind: int, cluster: int, size: int = 0
    ) -> None:
        row = struct.pack("<11sB8xHHHHI", name, kind, cluster >> 16, 0, 0, cluster & 0xFFFF, size)
        at = self.at(where) + 32 * n
        self.disk[at : at + 32] = row

    def folder(self, cluster: int, parent: int) -> None:
        self.link(cluster, self.end)
        self.entry(cluster, 0, b".          ", FOLDER, cluster)
        self.entry(cluster, 1, b"..         ", FOLDER, parent)


@pytest.fixture(params=[16, 32])
def volume(request) -> Volume:
    return Volume(request.param)


def test_a_sound_volume_has_no_problems(volume):
    report = fat_folders.check(bytes(volume.disk))
    assert (report.folders, report.files, report.lost, report.problems) == (3, 2, 0, [])
    # And on a disk without partitions.
    whole = fat_folders.check(bytes(volume.disk[START:]))
    assert (whole.folders, whole.files, whole.problems) == (3, 2, [])


def _no_cluster(v):
    v.entry(5, 3, b"DEEP       ", FOLDER, 0)
    v.link(7, 0)


def _not_a_folder(v):
    v.disk[v.at(7) : v.at(7) + 64] = b"MZ" * 32


def _wrong_parent(v):
    v.entry(7, 1, b"..         ", FOLDER, 3)


def _shared(v):
    v.link(6, 3)


def _into_free(v):
    v.link(3, 9)


def _off_the_end(v):
    v.link(3, 5000)


def _short(v):
    v.link(3, v.end)
    v.link(4, 0)


def _copies_differ(v):
    v.link(6, 0, copies=(1,))


def _lost_folder(v):
    v.folder(20, 5)


@pytest.mark.parametrize(
    ("break_it", "says"),
    [
        (_no_cluster, "/SUB/DEEP: a folder without a first cluster (0)"),
        (_not_a_folder, "/SUB/DEEP: does not begin with . and .. (cluster 7)"),
        (_wrong_parent, "/SUB/DEEP: its . or .. names another folder"),
        (_shared, "cluster 3 also belongs to"),
        (_into_free, "/A.TXT: its chain runs into a free cluster after 9"),
        (_off_the_end, "/A.TXT: its chain leads to cluster 5000, which does not exist"),
        (_short, "/A.TXT: 700 bytes, but only 1 clusters"),
        (_copies_differ, "/SUB/B.TXT: the copies of the table differ at cluster 6"),
        (_lost_folder, "a folder no name leads to, at cluster 20"),
    ],
)
def test_each_break_is_named(volume, break_it, says):
    break_it(volume)
    found = fat_folders.check(bytes(volume.disk)).problems
    assert any(says in line for line in found), found


def test_a_disk_that_cannot_be_judged_is_a_problem(volume):
    assert fat_folders.check(bytes(64 * SECTOR)).problems == ["no FAT volume on the disk"]
    volume.disk[START + 54 : START + 90] = bytes(36)
    assert fat_folders.check(bytes(volume.disk)).problems


def test_the_system_is_on_the_active_partition():
    first = bytearray(512)
    for n, (active, kind, start) in enumerate([(0, 0x07, 1), (0, 0x0C, 2048), (0x80, 0x0C, 9000)]):
        at = 0x1BE + 16 * n
        first[at], first[at + 4] = active, kind
        struct.pack_into("<I", first, at + 8, start)
    assert fat_folders.system_volume(bytes(first)) == 9000 * 512
    first[0x1BE + 32] = 0  # none is active: the first that is FAT
    assert fat_folders.system_volume(bytes(first)) == 2048 * 512


def test_only_the_marks_of_a_shutdown_are_set_back():
    before = Volume(32).disk[START:]
    struct.pack_into("<H", before, 48, 1)
    for n in range(2):
        struct.pack_into("<I", before, (RESERVED + n * TABLE_SECTORS) * SECTOR + 4, 0x0FFFFFFF)
    struct.pack_into("<I", before, SECTOR + 492, 2)
    marks = [(RESERVED + n * TABLE_SECTORS) * SECTOR + 7 for n in range(2)]
    after = bytearray(before)
    for at in marks:
        after[at] = 0xFF
    struct.pack_into("<I", after, SECTOR + 492, 3)

    def settled(volume: bytearray) -> bytes:
        copy = bytearray(volume)
        fat_folders.set_back_shutdown_marks(copy)
        return bytes(copy)

    assert before != after and settled(before) == settled(after)
    # Any other byte still counts: the free clusters, the rest of entry 1, entry 2, a file.
    for at in (SECTOR + 488, marks[0] - 1, marks[1] + 1, len(after) - 1):
        changed = bytearray(after)
        changed[at] ^= 1
        assert settled(changed) != settled(before), at
