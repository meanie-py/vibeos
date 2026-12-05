#!/usr/bin/env python3
"""Field accessors for the structs gen_driver_types.sh had to emit opaque.

A packed struct holding an over-aligned member (dbghelp.h's MINIDUMP_CALLBACK_INPUT, packed 4,
holding an amd64 CONTEXT, align 16) has no Rust spelling, so the island re-emits it as an
opaque blob at clang's size and alignment. That keeps every OTHER layout right, but leaves the
C's `cbin.ProcessId = ...` with nothing to name. This emits, per opaque type, one accessor per
TOP-LEVEL field. Each returns a raw pointer at the offset clang itself computed
(`-fdump-record-layouts` on the island's own wrapper and target), so no offset is ever written
by hand:

    impl _MINIDUMP_CALLBACK_INPUT {
        pub const ProcessHandle_OFFSET: usize = 4;
        #[inline] pub unsafe fn ProcessHandle(this: *mut Self) -> *mut HANDLE { ... }
    }

The fields of a packed struct are routinely misaligned (ProcessHandle at 4, Context at 28), so
callers MUST go through `ptr::read_unaligned` / `ptr::write_unaligned`, never a reference.
An anonymous member is named the way bindgen names it (`<Outer>__bindgen_ty_<N>`, counted in
declaration order). A bitfield, or a type this cannot spell, gets a comment rather than a
guessed accessor, so using it fails at compile time.

usage: bindgen_opaque_accessors.py <layout-dump> <Type>...   (Rust on stdout)
"""
from __future__ import annotations

import re
import sys

_ROW = re.compile(r"^\s*(\d+)(?::(\d+)-(\d+))? \| (\s*)(.*?)\s*$")
_PRIM = {
    "char": "::core::ffi::c_char", "signed char": "::core::ffi::c_schar",
    "unsigned char": "::core::ffi::c_uchar", "short": "::core::ffi::c_short",
    "unsigned short": "::core::ffi::c_ushort", "int": "::core::ffi::c_int",
    "unsigned int": "::core::ffi::c_uint", "long": "::core::ffi::c_long",
    "unsigned long": "::core::ffi::c_ulong", "long long": "::core::ffi::c_longlong",
    "unsigned long long": "::core::ffi::c_ulonglong", "float": "f32", "double": "f64",
    "void": "::core::ffi::c_void",
}
_IDENT = re.compile(r"^[A-Za-z_]\w*$")


def records(dump: str) -> dict[str, list[tuple[int, int, str]]]:
    """{type name: [(offset, depth, decl)]} for each `*** Dumping AST Record Layout` block."""
    out: dict[str, list[tuple[int, int, str]]] = {}
    cur: list[tuple[int, int, str]] | None = None
    for line in dump.splitlines():
        m = _ROW.match(line)
        if not m:
            if cur is not None and "sizeof=" in line:
                cur = None
            continue
        off, bit, _hi, indent, decl = m.groups()
        depth = len(indent) // 2
        if depth == 0:
            name = re.sub(r"^(struct|union|class) ", "", decl)
            cur = None if name in out else out.setdefault(name, [])
            continue
        if cur is not None:
            cur.append((int(off), depth, decl if bit is None else f"{decl} :bitfield"))
    return out


def rust_type(ctype: str, outer: str, anon: int) -> str | None:
    if "(anonymous at " in ctype or "(unnamed at " in ctype:
        return f"{outer}__bindgen_ty_{anon}"
    t = re.sub(r"\b(const|volatile)\b", "", ctype).strip()
    stars = t.count("*")
    t = re.sub(r"^(struct|union|enum) ", "", t.replace("*", "").strip()).strip()
    base = _PRIM.get(t) or (t if _IDENT.match(t) else None)
    if base is None:
        return None
    return "*mut " * stars + base


def _portable(decl: str) -> str:
    """clang names an anonymous record by its absolute source path: keep the island byte-identical
    across worktrees by dropping it."""
    return re.sub(r"\((?:anonymous|unnamed) at [^)]*\)", "(anonymous)", decl)


def emit(rec: list[tuple[int, int, str]], name: str) -> str:
    lines = [f"// clang -fdump-record-layouts: {name} is opaque here (packed + over-aligned member).",
             "// Read and write through these with ptr::read_unaligned / ptr::write_unaligned.",
             f"impl {name} {{"]
    anon = 0
    for off, depth, decl in rec:
        if depth != 1:
            continue
        if decl.endswith(":bitfield"):
            lines.append(f"    // no accessor: bitfield `{_portable(decl[:-10])}` at byte {off}")
            continue
        if "(anonymous at " in decl or "(unnamed at " in decl:
            anon += 1
        m = re.match(r"^(.*?)\s*(\w+)((?:\[\d+\])*)$", decl)
        if not m or not m.group(1):  # an anonymous member with no field name ends in `)`
            lines.append(f"    // no accessor: unnamed member `{_portable(decl)}` at byte {off}")
            continue
        ctype, field, dims = m.groups()
        ty = rust_type(ctype, name, anon)
        if ty is None:
            lines.append(f"    // no accessor: cannot spell `{_portable(ctype)}` ({field}) at byte {off}")
            continue
        for d in reversed(re.findall(r"\[(\d+)\]", dims)):
            ty = f"[{ty}; {d}]"
        lines.append(f"    pub const {field}_OFFSET: usize = {off};")
        lines.append(
            f"    #[inline] pub unsafe fn {field}(this: *mut Self) -> *mut {ty} "
            f"{{ unsafe {{ (this as *mut u8).add({off}) as *mut {ty} }} }}"
            # Each arch's types file is generated from THAT arch's layout, so the literal is
            # right by construction (amd64 12/1244, i386 12/724); scan_magic_offsets would
            # otherwise read it as a 64-bit fold.
            " // nolint: magic-offset -- per-arch bindgen layout"
        )
    lines.append("}")
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    recs = records(open(argv[1], encoding="utf-8", errors="replace").read())
    for name in argv[2:]:
        if name not in recs:
            print(f"bindgen_opaque_accessors: no layout for {name}", file=sys.stderr)
            return 1
        print(emit(recs[name], name))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
