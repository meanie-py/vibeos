#!/usr/bin/env python3
"""Point a test exe at a renamed DLL: the C oracle's same-length rename (crypt32 -> crypt3c).

A module the tree loads as a KnownDLL (crypt32, shlwapi) cannot be shadowed by a copy beside
the exe, so the oracle payloads (`*winetestc`) ship the pre-flip C under a same-length name
and patch every way the exe names the module. Every way, not just `name.dll`: Wine's suites
also call `GetModuleHandleA("crypt32")` / `GetModuleHandleA("shlwapi")` and look functions
up through that handle. Renaming only `.dll` strings sent those lookups to the shipping Rust,
so part of each "C" run graded the Rust against itself (crypt32 store.c, shlwapi string.c).

Renamed, case-insensitively, in ASCII and UTF-16LE:
- `name.dll` anywhere (the import table, LoadLibrary/GetModuleHandle strings);
- bare `name` as a whole NUL-terminated string (not inside a longer identifier or path);
- EXCEPT a bare `name` the exe stores a POINTER to in a non-executable section: that is
  winetest's testlist entry naming the SUITE, not a module lookup (code references
  GetModuleHandle strings from .text). usp10's one suite is named `usp10`: renamed, the
  C exe answers `test 'usp10' does not exist` and grades nothing. It survived on x86 only
  by luck (a float constant, not a NUL, sat before it, so the whole-string match missed it);
- an export FORWARDER `name.Export` (ASCII, a whole NUL-terminated string): msxml4/msxml6
  export DllGetClassObject as `msxml3.DllGetClassObject`, so their copies in msxml3's
  oracle must forward to the renamed C, not the shipping Rust.

Usage: rename_module_refs.py [--allow-none] IN.exe OUT.exe OLD NEW   (OLD/NEW the same length)

No reference to rename is an error (the oracle would test the shipping module), except with
--allow-none: a COM pair's suite reaches its module only through CoCreateInstance and may
never name it (itss, msxml3), so OUT is then IN unchanged.
"""

from __future__ import annotations

import re
import struct
import sys
from pathlib import Path


def _data_pointed_offsets(data: bytes) -> set[int] | None:
    """File offsets of strings a non-executable PE section holds an absolute pointer to.

    None when `data` is not a PE (synthetic test data): then nothing is spared."""
    if data[:2] != b"MZ" or len(data) < 0x40:
        return None
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe : pe + 4] != b"PE\x00\x00":
        return None
    nsec, opt_size = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    opt = pe + 24
    wide = struct.unpack_from("<H", data, opt)[0] == 0x20B
    base = struct.unpack_from("<Q", data, opt + 24)[0] if wide else struct.unpack_from("<I", data, opt + 28)[0]
    secs = []
    for i in range(nsec):
        o = opt + opt_size + 40 * i
        vsize, va, rsize, raw = struct.unpack_from("<IIII", data, o + 8)
        chars = struct.unpack_from("<I", data, o + 36)[0]
        secs.append((va, max(vsize, rsize), raw, rsize, chars))

    def rva_to_off(rva: int) -> int | None:
        for va, size, raw, rsize, _ in secs:
            if va <= rva < va + min(size, rsize):
                return raw + rva - va
        return None

    fmt, step = ("<Q", 8) if wide else ("<I", 4)
    out: set[int] = set()
    for va, _size, raw, rsize, chars in secs:
        if chars & 0x20000000:  # IMAGE_SCN_MEM_EXECUTE: code, not a table
            continue
        for off in range(raw, raw + rsize - step + 1, step):
            ptr = struct.unpack_from(fmt, data, off)[0]
            if ptr > base:
                target = rva_to_off(ptr - base)
                if target is not None:
                    out.add(target)
    return out


def _ci(text: str, wide: bool) -> bytes:
    """A case-insensitive byte pattern for `text`, ASCII or UTF-16LE."""
    out = b""
    for ch in text:
        alts = {ch.lower(), ch.upper()}
        if wide:
            body = b"|".join(re.escape(a.encode("utf-16le")) for a in sorted(alts))
            out += b"(?:" + body + b")"
        else:
            out += b"[" + b"".join(re.escape(a.encode()) for a in sorted(alts)) + b"]"
    return out


def rename(data: bytes, old: str, new: str) -> tuple[bytes, dict[str, int]]:
    if len(old) != len(new):
        raise ValueError(f"{old!r} -> {new!r}: the rename must keep the length")
    counts: dict[str, int] = {}
    for wide in (False, True):
        nul = b"\x00\x00" if wide else b"\x00"
        enc = "utf-16le" if wide else "ascii"
        dll = _ci(old + ".dll", wide)
        bare = _ci(old, wide)
        # Bare: a whole string. Before it, a NUL (the previous string's terminator or
        # padding) or the start of the data; after it, the terminator.
        bare_rx = re.compile(rb"(?:(?<=" + nul + rb")|^)" + bare + rb"(?=" + nul + rb")")
        # `.dll` ends the name: case-insensitively it is also the start of `.DllGetClassObject`
        # (a forwarder, handled below), which must not count as `name.dll`.
        tail = rb"(?![A-Za-z0-9_]\x00)" if wide else rb"(?![A-Za-z0-9_])"
        dll_rx = re.compile(dll + tail)
        kind = "utf16" if wide else "ascii"
        pre, head = new.encode(enc), len(old.encode(enc))
        data, n_dll = dll_rx.subn(lambda m, pre=pre, head=head: pre + m.group(0)[head:], data)
        spare = _data_pointed_offsets(data) if not wide else None
        n_bare = n_spared = 0
        buf = bytearray(data)
        for m in list(bare_rx.finditer(data)):
            if spare is not None and m.start() in spare:
                n_spared += 1
                continue
            buf[m.start() : m.end()] = new.encode(enc)
            n_bare += 1
        data = bytes(buf)
        if n_spared:
            counts[f"{kind} {old} spared (a data-referenced string: the suite name)"] = n_spared
        counts[f"{kind} {old}.dll"] = n_dll
        counts[f"{kind} {old}"] = n_bare
        if not wide:
            # i386's linker writes the forwarder decorated: `_msxml3.DllGetClassObject`.
            fwd_rx = re.compile(rb"(?:(?<=\x00)|(?<=\x00_)|^)" + bare + rb"(?=\.[A-Za-z_]\w*\x00)")
            data, n_fwd = fwd_rx.subn(new.encode(enc), data)
            counts[f"forwarder {old}.*"] = n_fwd
    return data, counts


def main(argv: list[str]) -> int:
    allow_none = "--allow-none" in argv[1:2]
    args = argv[2:] if allow_none else argv[1:]
    if len(args) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    src, dst, old, new = args
    data, counts = rename(Path(src).read_bytes(), old, new)
    if not any(counts.values()) and allow_none:
        Path(dst).write_bytes(data)
        print(f"[rename_module_refs] no {old} reference; copied unchanged (--allow-none)")
        return 0
    if not any(counts.values()):
        print(
            f"[rename_module_refs] no {old} reference to rename; "
            "the oracle would test the shipping module",
            file=sys.stderr,
        )
        return 1
    Path(dst).write_bytes(data)
    print("[rename_module_refs] " + ", ".join(f"{k}: {v}" for k, v in counts.items() if v))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
