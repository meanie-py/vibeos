#!/usr/bin/env python3
"""The pictures wiczlib.c opens, as C arrays: one PNG and two TIFFs of the same pixels, packed
by the host's own zlib. wiczlib.c computes the pixels again."""

import struct
import zlib

W, H = 320, 200


def pixel(x: int, y: int, c: int) -> int:
    return (x * (c + 1) + y * 2 + ((x ^ y) >> 3)) & 255


ROWS = [bytes(pixel(x, y, c) for x in range(W) for c in range(3)) for y in range(H)]


def png() -> bytes:
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    raw = bytearray()
    for y, row in enumerate(ROWS):
        if y % 2:  # Sub
            raw += b"\1" + bytes(
                (b - (row[i - 3] if i >= 3 else 0)) & 255 for i, b in enumerate(row)
            )
        else:
            raw += b"\0" + row
    packed = zlib.compress(bytes(raw), 9)
    half = len(packed) // 2  # IDAT may be cut anywhere
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", packed[:half])
        + chunk(b"IDAT", packed[half:])
        + chunk(b"IEND", b"")
    )


def tiff(predictor: int) -> bytes:
    rows_per_strip = 64
    strips = []
    for top in range(0, H, rows_per_strip):
        raw = b"".join(ROWS[top : top + rows_per_strip])
        if predictor == 2:
            line = W * 3
            raw = bytes((b - (raw[i - 3] if i % line >= 3 else 0)) & 255 for i, b in enumerate(raw))
        strips.append(zlib.compress(raw))
    n, tags = len(strips), 12
    after = 8 + 2 + tags * 12 + 4
    bits, offsets, counts, data = after, after + 6, after + 6 + 4 * n, after + 6 + 8 * n
    at = [data + sum(map(len, strips[:i])) for i in range(n)]
    entries = [
        (256, 4, 1, W), (257, 4, 1, H), (258, 3, 3, bits), (259, 3, 1, 8), (262, 3, 1, 2),
        (273, 4, n, offsets), (277, 3, 1, 3), (278, 4, 1, rows_per_strip), (279, 4, n, counts),
        (284, 3, 1, 1), (317, 3, 1, predictor), (339, 3, 1, 1),
    ]  # fmt: skip
    return (
        struct.pack("<2sHIH", b"II", 42, 8, tags)
        + b"".join(struct.pack("<HHII", *e) for e in entries)
        + struct.pack("<I", 0)
        + struct.pack("<3H", 8, 8, 8)
        + struct.pack(f"<{n}I", *at)
        + struct.pack(f"<{n}I", *map(len, strips))
        + b"".join(strips)
    )


print(f"#define W {W}\n#define H {H}")
for name, data in [("png", png()), ("tiff", tiff(1)), ("tiff_predictor", tiff(2))]:
    print(f"static const unsigned char {name}[] = {{{','.join(map(str, data))}}};")
