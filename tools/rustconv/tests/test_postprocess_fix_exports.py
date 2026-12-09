from rustconv.postprocess import fix_exports
from rustconv.spec_parser import SpecEntry


def _entry(name, impl=None):
    return SpecEntry(
        name=name,
        convention="stdcall",
        params=["ptr"],
        arch_filter=None,
        forward_target=None,
        is_variable=False,
        ordinal=None,
        flags=[],
        is_stub=False,
        is_private=False,
        impl_symbol=impl,
        in_version=True,
    )


def test_an_export_under_a_decorated_name_marks_its_implementation_symbol():
    # mapi32.spec: `77 stdcall UlPropSize@4(ptr) UlPropSize` -- the Rust fn is UlPropSize.
    code = 'pub unsafe extern "system" fn UlPropSize(p: *mut u8) -> u32 {\n    0\n}\n'
    out = fix_exports(code, {"UlPropSize@4": _entry("UlPropSize@4", "UlPropSize")})
    assert out.startswith("#[no_mangle]\npub unsafe extern \"system\" fn UlPropSize(")


def test_an_already_marked_export_is_left_alone():
    code = '#[no_mangle]\npub unsafe extern "system" fn F() {}\n'
    assert fix_exports(code, {"F": _entry("F"), "F@0": _entry("F@0", "F")}) == code
