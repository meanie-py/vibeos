"""RULE_STATIC_INIT_UNSAFE: a `static` inside an `unsafe fn` does not inherit its unsafety.

quartz's DllRegisterServer keeps its REGFILTER2 tables as C function-local statics, and the
translated initialisers call `core::mem::zeroed()` and read sibling `static mut` arrays."""

from __future__ import annotations

from rustconv.crate_repair import RULE_STATIC_INIT_UNSAFE, propose_edits

SRC = (
    b'pub unsafe extern "system" fn reg() -> i32 {\n'
    b"    static mut pins: [u32; 1] = [0];\n"
    b"    static mut r: T = { let mut __lit: T = core::mem::zeroed(); "
    b"__lit.n = pins.len(); __lit };\n"
    b"    0\n}\n"
)


def _e0133(needle: bytes) -> dict:
    start = SRC.index(needle)
    span = {
        "file_name": "src/a.rs",
        "byte_start": start,
        "byte_end": start + len(needle),
        "line_start": 3,
        "line_end": 3,
        "column_start": 1,
        "column_end": 1,
        "is_primary": True,
        "text": [],
        "label": "call to unsafe function",
        "suggested_replacement": None,
        "suggestion_applicability": None,
        "expansion": None,
    }
    outer = dict(
        span, is_primary=False, label="items do not inherit unsafety from separate enclosing items"
    )
    return {
        "$message_type": "diagnostic",
        "message": "call to unsafe function is unsafe",
        "code": {"code": "E0133", "explanation": None},
        "level": "error",
        "spans": [span, outer],
        "children": [],
        "rendered": None,
    }


def _apply(edits) -> bytes:
    out = SRC
    for e in sorted(edits, key=lambda e: e.byte_start, reverse=True):
        out = out[: e.byte_start] + e.replacement.encode() + out[e.byte_end :]
    return out


def test_wraps_the_initialiser_once_for_several_errors() -> None:
    plan = propose_edits(
        [_e0133(b"core::mem::zeroed()"), _e0133(b"pins.len()")],
        lambda n: SRC if n == "src/a.rs" else None,
        target="amd64",
        rules=(RULE_STATIC_INIT_UNSAFE,),
    )
    edits = [e for e in plan.edits if e.rule == RULE_STATIC_INIT_UNSAFE]
    assert len(edits) == 2
    assert b"static mut r: T = unsafe { { let mut __lit" in _apply(edits)
    assert b"__lit } };\n" in _apply(edits)
