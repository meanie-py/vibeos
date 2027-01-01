#!/usr/bin/env python3
"""Write a 300-sector ISO 9660 volume: emptycd's disc, with an empty root directory, and cdchange's two.

--file NAME puts one file of 2048 bytes in the root, filled with the first letter of its name.
"""

import argparse
import struct

SECTORS = 300


def both(fmt: str, value: int) -> bytes:
    return struct.pack("<" + fmt, value) + struct.pack(">" + fmt, value)


def dir_record(name: bytes, sector: int = 20, flags: int = 2) -> bytes:
    body = both("I", sector) + both("I", 2048) + bytes([126, 1, 1, 0, 0, 0, 0])
    body += bytes([flags, 0, 0]) + both("H", 1) + bytes([len(name)]) + name
    body += b"\0" * (len(body) % 2)
    return bytes([len(body) + 2, 0]) + body


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out")
    parser.add_argument("--label", default="EMPTYCD")
    parser.add_argument("--file", default="")
    args = parser.parse_args()
    pvd = bytearray(2048)
    pvd[0:7] = b"\x01CD001\x01"
    pvd[8:72] = b"VIBEOS".ljust(32) + args.label.encode().ljust(32)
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
    if args.file:
        root += dir_record(args.file.encode() + b";1", 21, 0)
        disc[21 * 2048 : 22 * 2048] = args.file[:1].encode() * 2048
    for sector, data in (
        (16, bytes(pvd)),
        (17, b"\xffCD001\x01"),
        (18, b"\x01\0" + struct.pack("<IH", 20, 1) + b"\0\0"),
        (19, b"\x01\0" + struct.pack(">IH", 20, 1) + b"\0\0"),
        (20, root),
    ):
        disc[sector * 2048 : sector * 2048 + len(data)] = data
    with open(args.out, "wb") as out:
        out.write(disc)


if __name__ == "__main__":
    main()
