"""tests/qemu/setupcab.py: a cabinet's files are read right, and a wrong copy is noticed."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

import pytest

from tests.qemu import setupcab

FILES = [
    ("one.txt", b"first " * 9000),
    ("same.dll", b"64-bit"),
    ("empty.txt", b""),
    ("same.dll", b"32-bit twin"),
    ("noise.bin", bytes(i * i * 7919 >> 7 & 255 for i in range(70_000))),
]
INF = r"""[Directories]
1 = "\"
2 = system32
3 = SysWOW64 ; a comment
[SourceFiles]
One.txt=1
same.dll=2
empty.txt=2
same.dll=3
noise.bin=2
"""


def _cabinet(packed: bool, history: bool = False) -> bytes:
    """One folder of 32 KB blocks; with `history` each block is packed against the one before."""
    whole = b"".join(data for _, data in FILES)
    blocks, before = [], b""
    for at in range(0, len(whole), 32768):
        data = whole[at : at + 32768]
        body = data
        if packed:
            z = zlib.compressobj(6, zlib.DEFLATED, -15, zdict=before if history else b"")
            body = b"CK" + z.compress(data) + z.flush()
        blocks.append(struct.pack("<IHH", 0, len(body), len(data)) + body)
        before = data
    table, offset = b"", 0
    for name, data in FILES:
        table += struct.pack("<IIHHHH", len(data), offset, 0, 0, 0, 32) + name.encode() + b"\0"
        offset += len(data)
    start = 36 + 8 + len(table)
    head = struct.pack("<4sIIIIIBBHHHHH", b"MSCF", 0, 0, 0, 44, 0, 3, 1, 1, len(FILES), 0, 0, 0)
    return head + struct.pack("<IHH", start, len(blocks), int(packed)) + table + b"".join(blocks)


def _wanted(tmp_path: Path, cab: bytes) -> dict[str, setupcab.Digest]:
    (tmp_path / "reactos.cab").write_bytes(cab)
    (tmp_path / "reactos.inf").write_text(INF)
    return setupcab.installed_files(tmp_path / "reactos.cab", tmp_path / "reactos.inf")


def _install(root: Path) -> Path:
    for path, (_, data) in zip(
        ("One.txt", "system32/same.dll", "system32/empty.txt", "SysWOW64/same.dll",
         "system32/noise.bin"), FILES, strict=True,
    ):  # fmt: skip
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / path).write_bytes(data)
    return root


@pytest.mark.parametrize(("packed", "history"), [(False, False), (True, False), (True, True)])
def test_a_right_copy_has_no_differences(tmp_path: Path, packed: bool, history: bool) -> None:
    wanted = _wanted(tmp_path, _cabinet(packed, history))
    assert len(wanted) == 5
    assert setupcab.differences(wanted, _install(tmp_path / "disk")) == []


def test_each_kind_of_wrong_copy_is_named(tmp_path: Path) -> None:
    wanted = _wanted(tmp_path, _cabinet(True))
    root = _install(tmp_path / "disk")
    (root / "One.txt").unlink()
    (root / "system32/noise.bin").write_bytes(FILES[4][1][:-1])
    (root / "SysWOW64/same.dll").write_bytes(b"64-bit twin")
    assert setupcab.differences(wanted, root) == [
        "one.txt: missing",
        "syswow64/same.dll: 11 bytes, but other contents",
        "system32/noise.bin: 69999 bytes instead of 70000",
    ]


def test_a_cabinet_that_does_not_fit_its_list_is_refused(tmp_path: Path) -> None:
    (tmp_path / "reactos.cab").write_bytes(_cabinet(True))
    for inf, message in (
        (INF + "more.txt=1\n", "names more.txt"),
        (INF.replace("empty.txt=2\n", ""), "does not name"),
    ):
        (tmp_path / "reactos.inf").write_text(inf)
        with pytest.raises(AssertionError, match=message):
            setupcab.installed_files(tmp_path / "reactos.cab", tmp_path / "reactos.inf")
