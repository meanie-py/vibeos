"""vtbl_gen decides `#if NAME op N` slots from the module's -D (d3dx9's ID3DXEffect)."""

from rustconv.vtbl_gen import _resolve_reactos_conditionals, int_defines

TABLE = (
    "static const ID3DXEffectVtbl v = {\n"
    "    a,\n"
    "#if D3DX_SDK_VERSION >= 26\n"
    "    b,\n"
    "#endif\n"
    "    c,\n"
    "#if D3DX_SDK_VERSION >= 27\n"
    "    d\n"
    "#endif\n"
    "};\n"
)


def test_int_defines_reads_both_spellings():
    assert int_defines(["-DD3DX_SDK_VERSION=36", "FOO=2", "-DBAR", "X=abc"]) == {
        "D3DX_SDK_VERSION": 36,
        "FOO": 2,
    }


def test_version_slots_are_decided_and_line_count_kept():
    out = _resolve_reactos_conditionals(TABLE, {"D3DX_SDK_VERSION": 26})
    assert "#if" not in out and "#endif" not in out
    kept = [ln.strip() for ln in out.splitlines() if ln.strip() in ("a,", "b,", "c,", "d")]
    assert kept == ["a,", "b,", "c,"]
    assert out.count("\n") == TABLE.count("\n")


def test_an_unknown_macro_stays_undecided():
    out = _resolve_reactos_conditionals(TABLE, {"OTHER": 1})
    assert "#if D3DX_SDK_VERSION >= 26" in out
    assert _resolve_reactos_conditionals(TABLE) == TABLE
