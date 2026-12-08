"""c2rust's vtable statics are dropped WITH their attributes (d3d10 effect.c, 2026-12-06)."""

from rustconv.__main__ import _strip_vtbl_statics


def test_the_attribute_goes_with_the_static():
    src = (
        "static mut keep: u32 = 0;\n"
        "#[no_mangle]\n"
        "pub static mut d3d10_effect_vtbl: ID3D10EffectVtbl = ID3D10EffectVtbl {\n"
        "    QueryInterface: Some(f),\n"
        "};\n"
    )
    assert _strip_vtbl_statics(src) == "static mut keep: u32 = 0;"
