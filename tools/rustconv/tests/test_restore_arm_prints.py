"""`restore_arm_prints`: the print of a C error arm, `if (...) { FIXME(...); return E; }`, put
back into the bought Rust's bare `{ return E; }` (d3dx9 dropped ~60 of them)."""

from rustconv.crate_integrate import _C_SOURCE_BANNER, restore_arm_prints

MACROS = {"TRACE", "WARN", "FIXME", "ERR"}

C = """HRESULT fill(T *t, D3DSURFACE_DESC desc)
{
    if (!t)
        return E_FAIL;
    if (bad(desc.Format))
    {
        FIXME("Unsupported format %#x\\n", desc.Format);
        return E_FAIL;
    }
    return S_OK;
}
"""


def _file(rust: str, c: str = C) -> str:
    return rust + _C_SOURCE_BANNER + "\n" + "".join(f"// {ln}\n" for ln in c.splitlines())


def _head(src: str) -> str:
    return src[: src.find(_C_SOURCE_BANNER)]


RUST = """unsafe fn fill(t: *mut T, desc: D3DSURFACE_DESC) -> HRESULT {
    if t.is_null() {
        return E_FAIL;
    }
    if bad(desc.Format) != 0 {
        return E_FAIL;
    }
    S_OK
}
"""


def test_the_ith_return_of_a_value_gets_the_ith_arms_print() -> None:
    out, n = restore_arm_prints(_file(RUST), MACROS)
    assert n == 1
    head = _head(out)
    # The SECOND `return E_FAIL` carries the print; the first (no print in C) does not.
    assert head.index("FIXME!") > head.index("t.is_null()")
    assert (
        '        FIXME!("Unsupported format %#x\\n", desc.Format);\n        return E_FAIL;' in head
    )
    # Idempotent: the arm now prints, so a second pass changes nothing.
    assert restore_arm_prints(out, MACROS) == (out, 0)


def test_a_count_mismatch_restores_nothing() -> None:
    """The Rust folded the two checks into one: no way to know which return is which."""
    rust = RUST.replace(
        "    if t.is_null() {\n        return E_FAIL;\n    }\n    if bad(desc.Format) != 0 {",
        "    if t.is_null() || bad(desc.Format) != 0 {",
    )
    src = _file(rust)
    assert restore_arm_prints(src, MACROS) == (src, 0)


def test_a_shadow_renamed_name_or_pointer_arithmetic_is_refused() -> None:
    renamed = _file(RUST.replace("    S_OK\n", "    let desc_0 = 1;\n    S_OK\n"))
    assert restore_arm_prints(renamed, MACROS) == (renamed, 0)
    arith = _file(RUST, C.replace("desc.Format);", "ptr + 4);"))
    assert restore_arm_prints(arith, MACROS) == (arith, 0)
