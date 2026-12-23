#!/usr/bin/env python3
"""Write a 300-sector ISO 9660 volume with an empty root directory: emptycd's disc."""

import struct
import sys

SECTORS = 300


def both(fmt: str, value: int) -> bytes:
    return struct.pack("<" + fmt, value) + struct.pack(">" + fmt, value)


def dir_record(name: bytes) -> bytes:
    body = both("I", 20) + both("I", 2048) + bytes([126, 1, 1, 0, 0, 0, 0])
    body += bytes([2, 0, 0]) + both("H", 1) + bytes([1]) + name
    return bytes([34, 0]) + body


def main() -> None:
    pvd = bytearray(2048)
    pvd[0:7] = b"\x01CD001\x01"
    pvd[8:72] = b"VIBEOS".ljust(32) + b"EMPTYCD".ljust(32)
    pvd[80:88] = both("I", SECTORS)
    pvd[120:132] = both("H", 1) + both("H", 1) + both("H", 2048)
    pvd[132:140] = both("I", 10)
    pvd[140:144] = struct.pack("<I", 18)
    pvd[148:152] = struct.pack(">I", 19)
    pvd[156:190] = dir_record(b"\0")
    pvd[190:813] = b" " * 623
    pvd[813:881] = (b"0" * 16 + b"\0") * 4
    pvd[881] = 1

    disc = bytearray(SECTORS * 2048)
    root = dir_record(b"\0") + dir_record(b"\1")
    for sector, data in (
        (16, bytes(pvd)),
        (17, b"\xffCD001\x01"),
        (18, b"\x01\0" + struct.pack("<IH", 20, 1) + b"\0\0"),
        (19, b"\x01\0" + struct.pack(">IH", 20, 1) + b"\0\0"),
        (20, root),
    ):
        disc[sector * 2048 : sector * 2048 + len(data)] = data
    with open(sys.argv[1], "wb") as out:
        out.write(disc)


if __name__ == "__main__":
    main()
