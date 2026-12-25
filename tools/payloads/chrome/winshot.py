#!/usr/bin/env python3
"""Rebuild winwatch's window picture from a serial log.

winwatch prints the matched window, 4x4-averaged, as `[WINWATCH-IMG] <row> <hex RGB332>` lines
after a `[WINWATCH-IMG] <w> <h>` header, since nothing else survives a smoke boot.
Usage: winshot.py <serial.log> <out.png> [marker]
`marker` picks one picture when a log holds several (default `WINWATCH-IMG`; shellprobe tags
each window it captures, e.g. `SHOT-dxdiag`).
"""

import re
import sys
from pathlib import Path

from PIL import Image


def main():
    text = Path(sys.argv[1]).read_bytes().decode("latin-1")
    # The sweep runner relays a child's stdout in chunks, each behind an `[APITEST:<command>] `
    # prefix and not on line boundaries, so drop the prefixes and line breaks and split on
    # the marker itself.
    text = re.sub(r"\[APITEST:[^\]]*\] ?", "", text).replace("\r", "").replace("\n", "")
    marker = sys.argv[3] if len(sys.argv) > 3 else "WINWATCH-IMG"
    size = None
    rows = {}
    for part in text.split(f"[{marker}] ")[1:]:
        m = re.match(r"(\d+) ([0-9a-f]+)", part)
        if not m:
            continue
        a, b = m.group(1), m.group(2)
        if size is None and len(b) < 6 and b.isdigit():
            size = (int(a), int(b))
            continue
        if size and len(b) >= 2 * size[0]:
            rows[int(a)] = bytes.fromhex(b[: 2 * size[0]])
    if not size:
        raise SystemExit(f"no [{marker}] header in the log")
    w, h = size
    img = Image.new("RGB", (w, h))
    for y in range(h):
        row = rows.get(y, b"")
        for x in range(min(w, len(row))):
            v = row[x]
            rgb = ((v & 0xE0) | 0x10, ((v << 3) & 0xE0) | 0x10, ((v << 6) & 0xC0) | 0x20)
            img.putpixel((x, y), rgb)
    img.resize((w * 4, h * 4), Image.NEAREST).save(sys.argv[2])
    print(f"{sys.argv[2]}: {w}x{h} blocks, {len(rows)} rows")


if __name__ == "__main__":
    main()
