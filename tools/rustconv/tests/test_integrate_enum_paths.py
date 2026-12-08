"""integrate: C++ scoped-enum paths (`E::X`) resolve to the constant the crate defines.

ucx01000's `UcxUrbHandler::GetSetDescriptor` reached Rust as written: UcxUrbHandler is a
type alias of UCHAR there (cppapp renders a module enum as `pub type E = ..;` + bare consts),
so every use was E0599 -- 74 of them. An island enum is bindgen's `E_X` instead."""

from rustconv import crate_integrate as ci


def _crate(tmp_path, cpp_classes: str, island: str):
    src = tmp_path / "src"
    (src / "mod").mkdir(parents=True)
    (src / "mod" / "cpp_classes.rs").write_text(cpp_classes)
    (src / "types_amd64.rs").write_text(island)
    return tmp_path


def test_a_module_enum_path_becomes_the_bare_const_and_an_island_one_the_prefixed(tmp_path):
    crate = _crate(
        tmp_path,
        "pub type UcxUrbHandler = UCHAR;\npub const NotSupported: UcxUrbHandler = 0;\n"
        "pub const GetSetDescriptor: UcxUrbHandler = 6;\n",
        "pub type CrEvent = UCHAR;\npub const CrEvent_ControllerLost: CrEvent = 0;\n",
    )
    consts = ci.crate_enum_consts(crate)
    src = (
        "match h { UcxUrbHandler::GetSetDescriptor => 1, _ => 0 }\n"
        "if e == CrEvent::ControllerLost { f(UcxUrbHandler::NotSupported) }\n"
        "let x = UcxUsbDevice::FromHandle(h); let y = UcxUrbHandler::Nope;\n"
        "let z = mod_a::UcxUrbHandler::NotSupported;\n"
    )
    out, done = ci.resolve_enum_paths(src, consts)
    assert "match h { GetSetDescriptor => 1" in out
    assert "if e == CrEvent_ControllerLost { f(NotSupported) }" in out
    # A class's associated fn, an unknown member and a qualified path are not enum constants.
    assert "UcxUsbDevice::FromHandle(h)" in out and "UcxUrbHandler::Nope" in out
    assert "mod_a::UcxUrbHandler::NotSupported" in out
    assert done == [
        "CrEvent::ControllerLost",
        "UcxUrbHandler::GetSetDescriptor",
        "UcxUrbHandler::NotSupported",
    ]


def test_no_enums_no_change(tmp_path):
    assert ci.resolve_enum_paths("A::B", {}) == ("A::B", [])


def test_a_kmdf_driver_is_recognised_by_its_module_type():
    from types import SimpleNamespace

    from rustconv import profile_derive as pd

    assert pd.is_kmdf(SimpleNamespace(module_type="kmdfdriver"))
    assert not pd.is_kmdf(SimpleNamespace(module_type="wdmdriver"))


def test_an_empty_fn_named_like_a_prelude_macro_goes_and_a_real_fn_stays():
    src = (
        "pub unsafe fn UNREFERENCED_PARAMETER<T>(_p: T) {}\n"
        "fn f() { UNREFERENCED_PARAMETER(x); }\n"
        "pub unsafe fn UNREFERENCED_PARAMETER<T>(_x: T) {}\n"
        "pub fn ARRAYSIZE(n: usize) -> usize { n }\n"
        "pub fn helper(_a: u32) {}\n"
    )
    out, dropped = ci.drop_noop_macro_fns(src, {"UNREFERENCED_PARAMETER", "ARRAYSIZE"})
    assert dropped == ["UNREFERENCED_PARAMETER"]
    assert "fn UNREFERENCED_PARAMETER" not in out
    assert "pub fn ARRAYSIZE(n: usize) -> usize { n }" in out  # a body: real code
    assert "pub fn helper(_a: u32) {}" in out  # not a macro name
