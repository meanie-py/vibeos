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


def test_a_winapi_function_pointer_static_gets_the_system_abi():
    from rustconv.__main__ import _c2rust_fnptr_static_abi

    c = "static HRESULT (WINAPI *pExtract)(SESSION*, LPCSTR);\nstatic int (*plain)(int);\n"
    rust = (
        "static mut pExtract: "
        'Option<unsafe extern "C" fn(*mut SESSION, LPCSTR) -> HRESULT> = None;\n'
        'static mut plain: Option<unsafe extern "C" fn(i32) -> i32> = None;'
    )
    out = _c2rust_fnptr_static_abi(rust, c)
    assert 'pExtract: Option<unsafe extern "system" fn' in out
    assert 'plain: Option<unsafe extern "C" fn' in out
