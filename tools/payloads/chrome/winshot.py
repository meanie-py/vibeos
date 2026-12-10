#!/usr/bin/env python3
"""Rebuild winwatch's window picture from a serial log.

winwatch prints the matched window, 4x4-averaged, as `[WINWATCH-IMG] <row> <hex RGB332>` lines
after a `[WINWATCH-IMG] <w> <h>` header, since nothing else survives a smoke boot.
Usage: winshot.py <serial.log> <out.png>
"""
import re
import sys

from PIL import Image


def main():
    text = open(sys.argv[1], "rb").read().decode("latin-1")
    size = None
    rows = {}
    for m in re.finditer(r"\[WINWATCH-IMG\] (\d+) ([0-9a-f]+|\d+)\r?$", text, re.M):
        a, b = m.group(1), m.group(2)
        if size is None and b.isdigit() and len(b) < 6:
            size = (int(a), int(b))
            continue
        rows[int(a)] = bytes.fromhex(b)
    if not size:
        raise SystemExit("no [WINWATCH-IMG] header in the log")
    w, h = size
    img = Image.new("RGB", (w, h))
    for y in range(h):
        row = rows.get(y, b"")
        for x in range(min(w, len(row))):
            v = row[x]
            img.putpixel((x, y), ((v & 0xE0) | 0x10, ((v << 3) & 0xE0) | 0x10, ((v << 6) & 0xC0) | 0x20))
    img.resize((w * 4, h * 4), Image.NEAREST).save(sys.argv[2])
    print(f"{sys.argv[2]}: {w}x{h} blocks, {len(rows)} rows")


if __name__ == "__main__":
    main()
