"""Bitfield accessors for a struct the C file defines itself.

A struct from the module's own headers reaches the crate through bindgen, which writes one
storage unit plus a getter/setter pair per field (`fn comp_count(&self) -> c_uint`,
`fn set_comp_count(&mut self, v)`), and the translated bodies are written against that API.
A struct defined in the .c file reaches the crate through the PREAMBLE instead, which keeps
the storage (`pub _bitfield_1: u32`) and drops the accessors: d3d10's effect.c
`struct preshader_instr { unsigned comp_count:16, reserved:4, opcode:11, scalar:1; }` left
80 calls to methods that did not exist.

This writes the same accessors bindgen would, from the C declaration. Only the shape it can
prove: every member is `<type> name : bits;` of one 8/16/32/64-bit storage type, they fit the
single storage field the Rust struct has, and the Rust struct is exactly that field. Bits are
allocated LSB-first in declaration order -- clang's layout for a single storage unit on all
three of our targets (and c2rust_bitfields'). Anything else is reported, never guessed.
"""

from __future__ import annotations

import re

_C_STRUCT = re.compile(r"\bstruct\s+(\w+)\s*\{([^{}]*)\}", re.S)
_C_MEMBER = re.compile(r"^\s*((?:\w+\s+)*?\w+)\s+(\w+)\s*:\s*(\d+)\s*$")
_RS_STRUCT = re.compile(
    r"^(?P<head>(?:#\[[^\]]*\]\s*\n)*pub struct (?P<name>\w+) \{\s*\n"
    r"\s*pub _bitfield_1: (?P<ty>u8|u16|u32|u64),\s*\n\})",
    re.M,
)

_UNSIGNED = {"unsigned", "UINT", "ULONG", "DWORD", "WORD", "BYTE", "UCHAR", "USHORT", "BOOLEAN"}
_UNSIGNED |= {"uint8_t", "uint16_t", "uint32_t", "uint64_t", "UINT8", "UINT16", "UINT32", "UINT64"}
_SIGNED_TYPES = {"int", "signed", "INT", "LONG", "BOOL", "char", "short", "long"}
_SIGNED_TYPES |= {"int8_t", "int16_t", "int32_t", "int64_t", "INT8", "INT16", "INT32", "INT64"}
_WIDTH = {"u8": 8, "u16": 16, "u32": 32, "u64": 64}
# Base types whose width is the same on i386, amd64 and arm64 (LLP64: long is 32 bits).
_BASE_WIDTH = {
    "char": 8,
    "BYTE": 8,
    "UCHAR": 8,
    "BOOLEAN": 8,
    "uint8_t": 8,
    "int8_t": 8,
    "UINT8": 8,
    "INT8": 8,
    "short": 16,
    "WORD": 16,
    "USHORT": 16,
    "uint16_t": 16,
    "int16_t": 16,
    "UINT16": 16,
    "INT16": 16,
    "int": 32,
    "unsigned": 32,
    "long": 32,
    "UINT": 32,
    "ULONG": 32,
    "DWORD": 32,
    "INT": 32,
    "LONG": 32,
    "BOOL": 32,
    "uint32_t": 32,
    "int32_t": 32,
    "UINT32": 32,
    "INT32": 32,
    "uint64_t": 64,
    "int64_t": 64,
    "UINT64": 64,
    "INT64": 64,
}
_RS_TRAILING = re.compile(
    r"^(?P<head>(?:#\[[^\]]*\]\s*\n)*pub struct (?P<name>\w+) \{\s*\n"
    r"(?:[^{}]*?\n)?\s*pub _bitfield_1: (?P<ty>u8|u16|u32|u64),\s*\n\})",
    re.M,
)


def _base_width(type_words: str) -> int | None:
    words = type_words.split()
    if words.count("long") == 2:
        return 64
    for w in reversed(words):
        if w in _BASE_WIDTH:
            return _BASE_WIDTH[w]
    return None


def c_trailing_bitfield_runs(c_text: str) -> dict[str, tuple[int, list[tuple[str, int, bool]]]]:
    """{struct: (base width, [(field, bits, signed)])} for structs that END in one bitfield run
    after at least one ordinary member, with no bitfield earlier and one base width throughout."""
    out: dict[str, tuple[int, list[tuple[str, int, bool]]]] = {}
    for m in _C_STRUCT.finditer(_strip_comments(c_text)):
        members = [s.strip() for s in m.group(2).split(";") if s.strip()]
        run: list[tuple[str, int, bool]] = []
        widths: set[int | None] = set()
        ok = True
        for member in members:
            mm = _C_MEMBER.match(member)
            if mm:
                words = set(mm.group(1).split())
                signed = not (words & _UNSIGNED) and bool(words & _SIGNED_TYPES)
                run.append((mm.group(2), int(mm.group(3)), signed))
                widths.add(_base_width(mm.group(1)))
            elif run or ":" in member:
                ok = False
                break
        width = widths.pop() if len(widths) == 1 else None
        if ok and run and len(run) < len(members) and width is not None:
            out[m.group(1)] = (width, run)
    return out


def _strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    return re.sub(r"//[^\n]*", " ", text)


def c_bitfield_structs(c_text: str) -> dict[str, list[tuple[str, int, bool]]]:
    """{struct name: [(field, bits, signed)]} for structs made ONLY of bitfield members."""
    out: dict[str, list[tuple[str, int, bool]]] = {}
    for m in _C_STRUCT.finditer(_strip_comments(c_text)):
        members = [s for s in m.group(2).split(";") if s.strip()]
        fields: list[tuple[str, int, bool]] = []
        for member in members:
            mm = _C_MEMBER.match(member.strip())
            if not mm:
                fields = []
                break
            words = set(mm.group(1).split())
            signed = not (words & _UNSIGNED) and bool(words & _SIGNED_TYPES)
            fields.append((mm.group(2), int(mm.group(3)), signed))
        if fields:
            out[m.group(1)] = fields
    return out


def _accessors(name: str, ty: str, fields: list[tuple[str, int, bool]]) -> str:
    width = _WIDTH[ty]
    lines = [f"impl {name} {{"]
    offset = 0
    for field, bits, signed in fields:
        mask = (1 << bits) - 1
        if field.startswith("reserved") or field.startswith("_"):
            offset += bits
            continue
        ret = f"i{width}" if signed else ty
        if signed:
            # sign-extend: move the field to the top of the unit, arithmetic-shift back down
            get = f"((self._bitfield_1 << {width - offset - bits}) as i{width}) >> {width - bits}"
        else:
            get = f"(self._bitfield_1 >> {offset}) & {mask:#x}"
        lines += [
            "    #[inline]",
            f"    pub fn {field}(&self) -> {ret} {{",
            f"        {get}",
            "    }",
            "    #[inline]",
            f"    pub fn set_{field}(&mut self, val: {ret}) {{",
            f"        self._bitfield_1 = (self._bitfield_1 & !({mask:#x} << {offset}))"
            f" | (((val as {ty}) & {mask:#x}) << {offset});",
            "    }",
        ]
        offset += bits
    lines.append("}")
    return "\n".join(lines)


def add_accessors(rust: str, c_text: str) -> tuple[str, list[str], list[str]]:
    """(new rust, structs given accessors, structs refused with why)."""
    c_structs = c_bitfield_structs(c_text)
    done: list[str] = []
    refused: list[str] = []
    storage_only = {m.group("name") for m in _RS_STRUCT.finditer(rust)}
    for m in reversed(list(_RS_STRUCT.finditer(rust))):
        name, ty = m.group("name"), m.group("ty")
        if re.search(rf"^impl {re.escape(name)} \{{", rust, re.M):
            continue
        fields = c_structs.get(name)
        if fields is None:
            refused.append(f"{name}: no all-bitfield `struct {name}` in the C")
            continue
        total = sum(b for _, b, _ in fields)
        if total > _WIDTH[ty]:
            refused.append(f"{name}: {total} bits do not fit `_bitfield_1: {ty}`")
            continue
        rust = rust[: m.end()] + "\n" + _accessors(name, ty, fields) + rust[m.end() :]
        done.append(name)
    runs = c_trailing_bitfield_runs(c_text)
    for m in reversed(list(_RS_TRAILING.finditer(rust))):
        name, ty = m.group("name"), m.group("ty")
        # A struct that is ONLY the storage field is the first shape's, already decided.
        if name in storage_only or re.search(rf"^impl {re.escape(name)} \{{", rust, re.M):
            continue
        if name not in runs:
            refused.append(f"{name}: no `struct {name}` ending in one bitfield run in the C")
            continue
        width, fields = runs[name]
        total = sum(b for _, b, _ in fields)
        if width != _WIDTH[ty] or total > width:
            refused.append(f"{name}: a {width}-bit run of {total} bits is not `_bitfield_1: {ty}`")
            continue
        rust = rust[: m.end()] + "\n" + _accessors(name, ty, fields) + rust[m.end() :]
        done.append(name)
    return rust, sorted(done), sorted(refused)
