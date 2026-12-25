#!/usr/bin/env python3
"""The host's half of idesum: make the disk, and check it without the guest's driver."""

import argparse
import re
import struct
import sys
import zlib
from pathlib import Path

REGION = 4 << 20
MASK = (1 << 64) - 1


def pattern(region: int) -> bytes:
    """Region `region` as idesum.c's word() has it."""
    out = []
    first = ((1 << 20) + region * REGION) // 8
    for i in range(first, first + REGION // 8):
        x = i + ((region + 1) << 40)
        x = ((x ^ (x >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        x = ((x ^ (x >> 27)) * 0x94D049BB133111EB) & MASK
        out.append(x ^ (x >> 31))
    return struct.pack(f"<{len(out)}Q", *out)


def new(disk: Path) -> int:
    with disk.open("wb") as f:
        f.write(struct.pack("<8sI", b"IDESUM01", 1))
        f.seek(1 << 20)
        f.write(pattern(0))
        f.truncate(64 << 20)
    return 0


def check(disk: Path, cd: Path | None, log: Path | None) -> int:
    bad = 0
    with disk.open("rb") as f:
        magic, regions = struct.unpack("<8sI", f.read(12))
        if magic != b"IDESUM01":
            print("no idesum header")
            return 1
        for g in range(regions):
            f.seek((1 << 20) + g * REGION)
            ok = f.read(REGION) == pattern(g)
            bad += not ok
            print(f"region {g}: {'ok' if ok else 'DIFFERS'}")
    if cd and log:
        rows = re.findall(
            r"\[IDESUM\] cd ([0-9a-f]+) len ([0-9a-f]+) crc ([0-9a-f]+)",
            log.read_text(errors="replace"),
        )
        bad += not rows
        with cd.open("rb") as f:
            for at, size, crc in rows:
                f.seek(int(at, 16))
                ok = zlib.crc32(f.read(int(size, 16))) == int(crc, 16)
                bad += not ok
                print(f"cd {at}: {'ok' if ok else 'DIFFERS'}")
        print(f"{len(rows)} CD ranges")
    return int(bad > 0)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("action", choices=["new", "check"])
    ap.add_argument("disk", type=Path)
    ap.add_argument("--cd", type=Path)
    ap.add_argument("--log", type=Path)
    a = ap.parse_args()
    return new(a.disk) if a.action == "new" else check(a.disk, a.cd, a.log)


if __name__ == "__main__":
    sys.exit(main())
