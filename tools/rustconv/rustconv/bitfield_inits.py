"""Fold c2rust's bitfield-struct initializers into a const struct literal over bindgen's storage.

c2rust writes a static of a struct with C bitfields as a block expression:
`{ let mut init = T { <merged_name>: [0; N], f: v, ... }; init.set_a(1); init.set_b(0); init }`
-- the merged field is c2rust's own layout, which bindgen's `T` does not have, so every such
static fails to compile (dwrite's 171-row script table). bindgen's accessors carry each
bitfield's (offset, width) as `get_const::<OFF, W>()`, and `__BindgenBitfieldUnit::new` is a
`const fn`, so the storage is computed here instead: little-endian (every target is), every
setter value a literal that fits its width, every bitfield set exactly once, the storage as
wide as the island says, and the layout identical in every island. Anything else is left as
it was and reported, never guessed.
"""

from __future__ import annotations

import re


def bitfield_layout(island: str, ty: str) -> tuple[int, dict[str, tuple[int, int]]] | None:
    """(storage bytes, {field: (bit offset, width)}) for bindgen's `T`, or None."""
    st = re.search(rf"^pub struct {re.escape(ty)} \{{(.*?)^\}}", island, re.M | re.S)
    if not st:
        return None
    units = re.findall(r"_bitfield_1: __BindgenBitfieldUnit<\[u8; (\d+)usize\]>", st.group(1))
    if len(units) != 1 or "_bitfield_2" in st.group(1):
        return None
    impl = re.search(rf"^impl {re.escape(ty)} \{{(.*?)^\}}", island, re.M | re.S)
    if not impl:
        return None
    fields = {
        m.group(1): (int(m.group(2)), int(m.group(3)))
        for m in re.finditer(
            r"pub fn (\w+)\(&self\) -> \w+ \{\s*unsafe \{ ::core::mem::transmute\(self\._bitfield_1"
            r"\.get_const::<(\d+)usize, (\d+)u8>\(\)",
            impl.group(1),
        )
    }
    return (int(units[0]), fields) if fields else None


_BLOCK = re.compile(
    r"\{\s*let mut init = (?P<ty>\w+) \{\s*"
    r"(?P<merged>\w+): \[0; (?P<n>\d+)\],(?P<rest>[^{}]*?)\};\s*"
    r"(?P<sets>(?:init\.set_\w+\([^;]*\);\s*)+)init\s*\}",
    re.S,
)
_LIT = re.compile(r"\(?\s*(0x[0-9a-fA-F]+|\d+)\s*\)?(?:\s+as\s+\w+)*")


def fold(rust: str, islands: list[str]) -> tuple[str, int, list[str]]:
    """(new rust, initializers folded, refusals)."""
    refused: list[str] = []
    count = 0

    def one(m: re.Match[str]) -> str:
        nonlocal count
        ty = m.group("ty")
        layouts = {repr(bitfield_layout(i, ty)) for i in islands}
        layout = bitfield_layout(islands[0], ty) if islands else None
        if layout is None or len(layouts) != 1:
            refused.append(f"{ty}: no single bindgen bitfield layout across the islands")
            return m.group(0)
        nbytes, fields = layout
        if int(m.group("n")) != nbytes:
            refused.append(f"{ty}: c2rust storage {m.group('n')} bytes, bindgen {nbytes}")
            return m.group(0)
        bits, seen = 0, set()
        for s in re.finditer(r"init\.set_(\w+)\((.*?)\);", m.group("sets"), re.S):
            name, lit = s.group(1), _LIT.fullmatch(s.group(2).strip())
            if name not in fields or name in seen or lit is None:
                refused.append(f"{ty}.{name}: unknown, repeated or non-literal")
                return m.group(0)
            off, width = fields[name]
            val = int(lit.group(1), 0)
            if val >= 1 << width:
                refused.append(f"{ty}.{name}: {val} does not fit {width} bits")
                return m.group(0)
            seen.add(name)
            bits |= val << off
        if seen != set(fields):
            refused.append(f"{ty}: bitfields never set: {sorted(set(fields) - seen)}")
            return m.group(0)
        count += 1
        rest = m.group("rest").rstrip().rstrip(",")
        storage = ", ".join(f"{(bits >> (8 * i)) & 0xFF:#04x}" for i in range(nbytes))
        return f"{ty} {{{rest},\n    _bitfield_1: __BindgenBitfieldUnit::new([{storage}]),\n}}"

    out = _BLOCK.sub(one, rust)
    return out, count, refused
