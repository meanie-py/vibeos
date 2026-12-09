"""`#[derive(Copy, Clone)]` for a module's own C structs, as bindgen gives the island's.

A struct the .c file defines reaches the crate through the PREAMBLE, and the model writes
it without bindgen's derives. That is not cosmetic: a `union` whose arms are not `Copy` must
wrap them in `ManuallyDrop`, and C's `dep->var.v = x` then fails to compile ("not
automatically applying DerefMut on ManuallyDrop union field"); C's `*dst = *src` struct copy
fails as a move out of a raw pointer (E0507). d3d10's effect.c `d3d10_effect_prop_dependency`
hit both, 18 errors (2026-12-06).

Every C struct is plain data, so `Copy` is what it means -- but only derived where it is
PROVEN: each field type is a primitive, a raw pointer, an `Option` of a fn pointer, an array
of a provable type, a type already `Copy` in the island (bindgen's own derive), or another
type this pass proves (to a fixpoint). A type with an `impl Drop` (a RAII lowering) is never
touched. Then a union arm `ManuallyDrop<T>` whose `T` is now `Copy` is unwrapped to `T`.
"""

from __future__ import annotations

import re

_PRIMS = {
    *(f"{s}{n}" for s in "iu" for n in (8, 16, 32, 64, 128, "size")),
    "f32",
    "f64",
    "bool",
    "char",
    "c_char",
    "c_schar",
    "c_uchar",
    "c_short",
    "c_ushort",
    "c_int",
    "c_uint",
    "c_long",
    "c_ulong",
    "c_longlong",
    "c_ulonglong",
    "c_float",
    "c_double",
}

_ITEM = re.compile(
    r"^(?P<attrs>(?:#\[[^\n]*\]\n)*)pub (?P<kind>struct|union) (?P<name>\w+) \{\n(?P<body>.*?)^\}",
    re.M | re.S,
)
_FIELD = re.compile(r"^\s*pub (?:r#)?\w+: (?P<ty>.+?),\s*$", re.M)


def _alias_targets(text: str) -> dict[str, str]:
    return dict(re.findall(r"^pub type (\w+) = ([^;]+);", text, re.M))


def _is_pod(ty: str, known: set[str], aliases: dict[str, str], depth: int = 0) -> bool:
    ty = ty.strip()
    if depth > 8:
        return False
    if ty.startswith(("*mut ", "*const ")):
        return True
    if re.fullmatch(
        r"(?:::)?(?:core::)?(?:option::)?Option<\s*(?:unsafe\s+)?(?:extern\s+\"\w+\"\s+)?fn\b.*>",
        ty,
        re.S,
    ):
        return True
    m = re.fullmatch(r"\[(.+);\s*[^;\]]+\]", ty, re.S)
    if m:
        return _is_pod(m.group(1), known, aliases, depth + 1)
    base = ty.split("::")[-1]
    if base in _PRIMS:
        return True
    if base in aliases:
        return _is_pod(aliases[base], known, aliases, depth + 1)
    return base in known


def derive_copy(rust: str, island_texts: list[str]) -> tuple[str, list[str]]:
    """(new rust, types given Copy+Clone)."""
    known: set[str] = set()
    aliases: dict[str, str] = {}
    for t in island_texts:
        known |= {m.group("name") for m in _ITEM.finditer(t) if "Copy" in m.group("attrs")}
        aliases |= _alias_targets(t)
    aliases |= _alias_targets(rust)
    dropping = set(re.findall(r"\bimpl(?:<[^>]*>)?\s+(?:core::ops::)?Drop\s+for\s+(\w+)", rust))
    items = {m.group("name"): m for m in _ITEM.finditer(rust)}
    known |= {n for n, m in items.items() if "Copy" in m.group("attrs")}
    candidates = {
        n
        for n, m in items.items()
        if "#[repr(C" in m.group("attrs") and "Copy" not in m.group("attrs") and n not in dropping
    }

    def unwrap(ty: str) -> str:
        mm = re.fullmatch(r"(?:::)?(?:core::)?(?:mem::)?ManuallyDrop<(.+)>", ty.strip(), re.S)
        return mm.group(1) if mm else ty

    proven: set[str] = set()
    changed = True
    while changed:
        changed = False
        for n in sorted(candidates - proven):
            # A trailing `// ...` on a field line must not hide the field: unmatched, a
            # non-POD field with a comment would be SKIPPED and the struct proven Copy anyway
            # (dwrite's `name_pattern` lost both its fields to their comments).
            body = re.sub(r"//[^\n]*", "", items[n].group("body"))
            fields = [unwrap(f) for f in _FIELD.findall(body)]
            if fields and all(_is_pod(f, known | proven, aliases) for f in fields):
                proven.add(n)
                changed = True
    if not proven:
        return rust, []
    out, pos = [], 0
    for m in _ITEM.finditer(rust):
        name = m.group("name")
        if name not in proven:
            continue
        body = m.group("body")
        if m.group("kind") == "union":
            body = re.sub(
                r"(?m)^(\s*pub (?:r#)?\w+: )(?:::)?(?:core::)?(?:mem::)?ManuallyDrop<(.+)>,\s*$",
                lambda f: (
                    f"{f.group(1)}{f.group(2)},"
                    if _is_pod(f.group(2), known | proven, aliases)
                    else f.group(0)
                ),
                body,
            )
        out.append(rust[pos : m.start()])
        out.append(
            f"{m.group('attrs')}#[derive(Copy, Clone)]\npub {m.group('kind')} {name} {{\n{body}}}"
        )
        pos = m.end()
    out.append(rust[pos:])
    return "".join(out), sorted(proven)
