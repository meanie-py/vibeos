"""What text setup must have unpacked: reactos.cab read with Python's zlib, by install path."""

from __future__ import annotations

import hashlib
import struct
import zlib
from collections import defaultdict
from collections.abc import Iterator
from pathlib import Path

Digest = tuple[int, str]  # size, SHA-256


def _blocks(cab: bytes, at: int, count: int, reserved: int, kind: int) -> Iterator[bytes]:
    """The unpacked data blocks of one folder. MSZIP blocks may refer to the block before."""
    before = b""
    for _ in range(count):
        packed, size = struct.unpack_from("<HH", cab, at + 4)
        start = at + 8 + reserved
        data = cab[start : start + packed]
        at = start + packed
        if kind == 1:
            assert data[:2] == b"CK", f"no MSZIP block at {start}"
            data = zlib.decompressobj(-15, zdict=before).decompress(data[2:])
        assert len(data) == size, f"block at {start}: {len(data)} bytes instead of {size}"
        before = data
        yield data


def cabinet_files(cab: bytes) -> list[tuple[str, Digest]]:
    """Every file of the cabinet, in its order. A name may occur more than once."""
    assert cab[:4] == b"MSCF", "not a cabinet"
    (table,) = struct.unpack_from("<I", cab, 16)
    folder_count, file_count, flags = struct.unpack_from("<HHH", cab, 26)
    assert not flags & 3, "the cabinet is one of a set"
    at, folder_reserved, data_reserved = 36, 0, 0
    if flags & 4:
        header_reserved, folder_reserved, data_reserved = struct.unpack_from("<HBB", cab, 36)
        at = 40 + header_reserved
    folders = []
    for _ in range(folder_count):
        folders.append(struct.unpack_from("<IHH", cab, at))
        at += 8 + folder_reserved
    names, members = [], defaultdict(list)
    at = table
    for index in range(file_count):
        size, offset, folder = struct.unpack_from("<IIH", cab, at)
        end = cab.index(0, at + 16)
        names.append(cab[at + 16 : end].decode("latin-1"))
        members[folder].append((offset, size, index))
        at = end + 1
    digests: dict[int, Digest] = {}
    for folder, files in members.items():
        first, count, kind = folders[folder]
        blocks = _blocks(cab, first, count, data_reserved, kind & 15)
        held, base = bytearray(), 0  # the bytes unpacked so far, from offset `base`
        for offset, size, index in sorted(files):
            while base + len(held) < offset + size:
                held += next(blocks)
            digests[index] = (size, hashlib.sha256(held[offset - base :][:size]).hexdigest())
            del held[: offset - base]
            base = offset
    return [(name, digests[i]) for i, name in enumerate(names)]


def installed_files(cab: Path, inf: Path) -> dict[str, Digest]:
    """Install path (lower case, `/`) -> contents, for each [SourceFiles] row of reactos.inf.
    A name in several folders is several rows and several cabinet entries, in the same order."""
    entries: dict[str, list[Digest]] = defaultdict(list)
    for name, digest in cabinet_files(cab.read_bytes()):
        entries[name.lower()].append(digest)
    section, folders, wanted = "", {}, {}
    for raw in inf.read_text("latin-1").splitlines():
        line = raw.split(";")[0].strip()
        if line.startswith("["):
            section = line.strip("[]").lower()
        elif "=" in line and section in ("directories", "sourcefiles"):
            key, value = (part.strip().strip('"') for part in line.split("=", 1))
            if section == "directories":
                folders[key] = value.replace("\\", "/").strip("/").lower()
            elif entries[key.lower()]:
                path = f"{folders[value]}/{key.lower()}".lstrip("/")
                wanted[path] = entries[key.lower()].pop(0)
            else:
                raise AssertionError(f"{inf.name} names {key}, which {cab.name} lacks")
    left = [name for name, digests in entries.items() if digests]
    assert not left, f"{cab.name} holds files {inf.name} does not name: {left[:10]}"
    return wanted


def differences(wanted: dict[str, Digest], root: Path) -> list[str]:
    """The wanted files that are missing under `root` or hold something else."""
    found = {p.relative_to(root).as_posix().lower(): p for p in root.rglob("*") if p.is_file()}
    wrong = []
    for path, (size, digest) in wanted.items():
        if (file := found.get(path)) is None:
            wrong.append(f"{path}: missing")
        elif file.stat().st_size != size:
            wrong.append(f"{path}: {file.stat().st_size} bytes instead of {size}")
        elif hashlib.sha256(file.read_bytes()).hexdigest() != digest:
            wrong.append(f"{path}: {size} bytes, but other contents")
    return wrong


def machines(root: Path, folder: str) -> dict[str, int]:
    """The machine type of every PE image directly or deeper in `folder`, by lower-case name."""
    found = {}
    for top in (d for d in root.iterdir() if d.name.lower() == folder):
        for file in (p for p in top.rglob("*") if p.is_file()):
            data = file.read_bytes()
            if data[:2] != b"MZ" or len(data) < 64:
                continue
            (at,) = struct.unpack_from("<I", data, 60)
            if data[at : at + 4] == b"PE\0\0":
                name = file.relative_to(top).as_posix().lower()
                found[name] = struct.unpack_from("<H", data, at + 4)[0]
    return found
