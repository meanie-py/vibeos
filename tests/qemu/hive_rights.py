"""What an ordinary user may do with each registry key of an installed disk.

Reads the hives straight off the disk, so it covers every key of every user, and the hives
that the installed system makes itself. `problems(disk)` lists what breaks the rules below;
`python -m tests.qemu.hive_rights DISK.qcow2 OUT.tsv` writes key, access and DACL for every key.
"""

from __future__ import annotations

import os
import struct
import subprocess
import sys
import tempfile
from collections.abc import Iterator
from pathlib import Path

from tests.qemu import fat_folders

# Who an ordinary user is: Users, Everyone, Authenticated Users, Interactive.
_WHO = {"S-1-5-32-545", "S-1-1-0", "S-1-5-11", "S-1-5-4"}
_ACCESS_ALLOWED, _ACCESS_DENIED = 0, 1
_INHERIT_ONLY = 0x08
_KEY_READ, _KEY_WRITE, _KEY_ALL = 0x20019, 0x20006, 0xF003F
_GENERIC = ((0x80000000, _KEY_READ), (0x40000000, _KEY_WRITE), (0x10000000, _KEY_ALL))
_READS = 0x01  # KEY_QUERY_VALUE
_WRITES = 0xD0026  # set value, create subkey, create link, DELETE, WRITE_DAC, WRITE_OWNER

_CONFIG = "ReactOS/system32/config/"
_MACHINE_HIVES = ("sam", "security", "software", "system", "default")
# Keys an ordinary user may not even read, and what is below them. As on Windows 11.
_CLOSED = (
    "SAM\\SAM",
    "SECURITY",
    "SYSTEM\\ControlSet001\\Services\\EventLog\\Security",
    "SYSTEM\\ControlSet001\\Services\\Schedule\\Jobs",
)


def _sid(b: bytes, at: int) -> str:
    subs = struct.unpack_from(f"<{b[at + 1]}I", b, at + 8)
    authority = int.from_bytes(b[at + 2 : at + 8], "big")
    return "-".join(["S-1", str(authority), *map(str, subs)])


def _rights(sd: bytes) -> tuple[int, str]:
    """An ordinary user's access mask, and the DACL as text."""
    control = struct.unpack_from("<H", sd, 2)[0]
    dacl = struct.unpack_from("<I", sd, 16)[0]
    if not control & 0x0004 or not dacl:  # SE_DACL_PRESENT
        return _KEY_ALL, "no DACL"
    allowed = denied = 0
    aces = []
    at = dacl + 8
    for _ in range(struct.unpack_from("<H", sd, dacl + 4)[0]):
        kind, flags, size, mask = struct.unpack_from("<BBHI", sd, at)
        who = _sid(sd, at + 8)
        aces.append(f"{kind}:{flags:x}:{mask:x}:{who}")
        if who in _WHO and not flags & _INHERIT_ONLY:
            for bit, means in _GENERIC:
                if mask & bit:
                    mask |= means
            if kind == _ACCESS_ALLOWED:
                allowed |= mask & ~denied
            elif kind == _ACCESS_DENIED:
                denied |= mask & ~allowed
        at += size
    return allowed, " ".join(aces)


def keys(hive: bytes, name: str) -> Iterator[tuple[str, int, str]]:
    """Every key of a hive file: path, an ordinary user's access mask, the DACL as text."""

    def cell(offset: int) -> int:
        return 4096 + offset + 4  # past the base block and the cell's size

    def subkeys(offset: int) -> list[int]:
        at = cell(offset)
        kind, count = hive[at : at + 2], struct.unpack_from("<H", hive, at + 2)[0]
        if kind in (b"lf", b"lh"):  # pairs of offset and hash
            return list(struct.unpack_from(f"<{count * 2}I", hive, at + 4)[::2])
        offsets = list(struct.unpack_from(f"<{count}I", hive, at + 4))
        return offsets if kind == b"li" else [k for o in offsets for k in subkeys(o)]

    rights: dict[int, tuple[int, str]] = {}
    stack = [(struct.unpack_from("<I", hive, 0x24)[0], name)]
    while stack:
        offset, path = stack.pop()
        at = cell(offset)
        if hive[at : at + 2] != b"nk":
            raise ValueError(f"{path}: not a key cell")
        count, security = (struct.unpack_from("<I", hive, at + o)[0] for o in (0x14, 0x2C))
        if security not in rights:
            sk = cell(security)
            if security == 0xFFFFFFFF or hive[sk : sk + 2] != b"sk":
                rights[security] = (_KEY_ALL, "no descriptor")
            else:
                length = struct.unpack_from("<I", hive, sk + 0x10)[0]
                rights[security] = _rights(hive[sk + 0x14 : sk + 0x14 + length])
        yield path, *rights[security]
        if not count:
            continue
        for sub in subkeys(struct.unpack_from("<I", hive, at + 0x1C)[0]):
            node = cell(sub)
            length = struct.unpack_from("<H", hive, node + 0x48)[0]
            raw = hive[node + 0x4C : node + 0x4C + length]
            packed = struct.unpack_from("<H", hive, node + 2)[0] & 0x20  # KEY_COMP_NAME
            stack.append((sub, path + "\\" + raw.decode("latin-1" if packed else "utf-16-le")))


def installed_keys(disk: Path) -> Iterator[tuple[str, int, str]]:
    """The same for every hive of an installed disk (qcow2, FAT32); users' are USER\\<name>."""
    env = {**os.environ, "MTOOLS_SKIP_CHECK": "1"}
    with tempfile.TemporaryDirectory(dir=disk.parent) as tmp:
        raw = Path(tmp) / "disk.raw"
        subprocess.run(["qemu-img", "convert", "-O", "raw", str(disk), str(raw)], check=True)
        with raw.open("rb") as f:
            boot = f.read(512)
        start = fat_folders.system_volume(boot)
        assert start is not None, f"{disk}: no FAT volume"
        image = f"{raw}@@{start}"

        def mtool(*args: str) -> subprocess.CompletedProcess[bytes]:
            return subprocess.run(args, env=env, capture_output=True, check=False)

        def read(path: str) -> bytes | None:
            out = Path(tmp) / "hive"
            if mtool("mcopy", "-n", "-o", "-i", image, f"::{path}", str(out)).returncode:
                return None
            return out.read_bytes()

        for name in _MACHINE_HIVES:
            hive = read(_CONFIG + name)
            if hive is None:
                raise FileNotFoundError(f"{disk}: no {_CONFIG}{name}")
            yield from keys(hive, name.upper())
        listing = mtool("mdir", "-b", "-i", image, "::Users")
        for line in listing.stdout.decode("latin-1").splitlines():
            user = line.strip().rstrip("/").rpartition("/")[2]
            hive = read(f"Users/{user}/ntuser.dat") if user else None
            if hive is not None:
                yield from keys(hive, f"USER\\{user}")


def problems(disk: Path) -> list[str]:
    """Keys that an ordinary user can write, and closed keys that one can read."""
    found = []
    for path, access, dacl in installed_keys(disk):
        # A real user's hive is that user's alone. "Default" is the template for new ones.
        private = path.startswith("USER\\") and path.split("\\")[1].lower() not in (
            "default",
            "default user",
        )
        closed = private or any(
            (path + "\\").lower().startswith((top + "\\").lower()) for top in _CLOSED
        )
        if access & _WRITES:
            found.append(f"writable: {path} ({dacl})")
        elif closed and access & _READS:
            found.append(f"readable: {path} ({dacl})")
    return found


if __name__ == "__main__":
    with open(sys.argv[2], "w", encoding="utf-8") as out:
        for path, access, dacl in sorted(installed_keys(Path(sys.argv[1]))):
            letters = ("r" if access & _READS else "") + ("w" if access & _WRITES else "")
            out.write(f"{path}\t{letters or '-'}\t{dacl}\n")
