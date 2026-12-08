"""Local C types whose c2rust text differs across arches (jscript's dispex.c / jscript.c).

Both used to stop at "differs across arches; hand-port it" and left ~1,400 E0609 behind:
one only because c2rust numbers anonymous members per transpile, the other because its
layout really differs by pointer width.
"""

from __future__ import annotations

from rustconv.c2rust_anchor import _name_anonymous_members
from rustconv.port import _arch_gated_type

ITEMS = {
    "C2RustUnnamed_24": (
        "#[repr(C)]\npub union C2RustUnnamed_24 {\n    pub val: u32,\n"
        "    pub accessor: C2RustUnnamed_25,\n}"
    ),
    "C2RustUnnamed_25": "#[repr(C)]\npub struct C2RustUnnamed_25 {\n    pub getter: *mut u8,\n}",
}
PROP = "#[repr(C)]\npub struct prop {\n    pub u: C2RustUnnamed_24,\n    pub next: i32,\n}"


def test_anonymous_members_get_owner_field_names_recursively():
    out = _name_anonymous_members("prop", PROP, ITEMS)
    assert "pub u: prop__u," in out["prop"]
    assert "pub union prop__u {" in out["prop__u"]
    assert "pub accessor: prop__u__accessor," in out["prop__u"]
    assert "pub struct prop__u__accessor {" in out["prop__u__accessor"]
    assert not any("C2RustUnnamed" in t for t in out.values())


def test_the_same_layout_numbered_differently_is_the_same_text():
    other = {
        "C2RustUnnamed_20": ITEMS["C2RustUnnamed_24"]
        .replace("_24", "_20")
        .replace("C2RustUnnamed_25", "C2RustUnnamed_21"),
        "C2RustUnnamed_21": ITEMS["C2RustUnnamed_25"].replace("_25", "_21"),
    }
    a = _name_anonymous_members("prop", PROP, ITEMS)
    b = _name_anonymous_members("prop", PROP.replace("_24", "_20"), other)
    assert a == b


def test_a_pointer_width_layout_is_emitted_per_arch():
    s32 = "pub struct JScript {\n    pub p: IParse32,\n}"
    s64 = "pub struct JScript {\n    pub p: IParse64,\n}"
    out = _arch_gated_type("JScript", f"amd64:{s64}\0arm64:{s64}\0i386:{s32}")
    assert out is not None
    assert '#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]' in out
    assert '#[cfg(any(target_arch = "x86"))]' in out
    assert out.count("pub use __jscript_") == 2
    assert "IParse64" in out and "IParse32" in out


def test_a_missing_arch_still_asks_for_a_hand_port():
    s = "pub struct T {\n    pub p: usize,\n}"
    assert _arch_gated_type("T", f"amd64:{s}\0i386:{s.replace('usize', 'u32')}") is None


def test_crate_repair_takes_a_crate_directory(tmp_path):
    """`crate-repair sdk/lib/rust/jscript-rust` died in cargo on the `/` in a package name."""
    from rustconv.__main__ import _crate_package_name

    d = tmp_path / "jscript-rust"
    d.mkdir()
    (d / "Cargo.toml").write_text('# hdr\n[package]\nname = "jscript-rust"\nversion = "0.1.0"\n')
    assert _crate_package_name(str(d)) == "jscript-rust"
    assert _crate_package_name("wkssvc-rust") == "wkssvc-rust"


def test_an_arch_gated_type_survives_the_next_resolve(tmp_path):
    """The second resolve pass re-reads the block's names and wrote JScript out again."""
    from rustconv import prelude_resolve as pr

    p = tmp_path / "prelude.rs"
    p.write_text("// hand\n")
    gated = _arch_gated_type(
        "JScript",
        "amd64:pub struct JScript {\n    pub p: u64,\n}\0arm64:pub struct JScript {\n"
        "    pub p: u64,\n}\0i386:pub struct JScript {\n    pub p: u32,\n}",
    )
    assert gated is not None
    pr.write_local_types(p, {"JScript": (gated, "jscript.c")})
    assert "JScript" in pr.existing_local_types(p)


def test_integrate_swaps_a_com_sys_glob_for_the_prelude():
    """jscript's pre-re-port files kept `use com_sys::*;` / `use com_sys::tier1::*;`."""
    from rustconv.crate_integrate import SUBSTRATE_USE_RE

    src = "use com_sys::*;\nuse com_sys::tier1::*;\nuse com_sys::IUnknown;\nfn f() {}\n"
    assert SUBSTRATE_USE_RE.sub("", src) == "use com_sys::IUnknown;\nfn f() {}\n"


def test_an_address_u8_island_stub_is_opaque():
    """jscript's island writes forward-declared structs as `pub _address: u8`."""
    import re

    from rustconv.port import _OPAQUE_BODY

    isl = "pub struct RECharSet {\n    pub _address: u8,\n}\npub struct Real {\n    pub x: u8,\n}\n"
    stubs = set(re.findall(rf"^pub struct (\w+) \{{\n{_OPAQUE_BODY}\}}", isl, re.M))
    assert stubs == {"RECharSet"}


def test_a_sibling_import_of_a_prelude_name_is_dropped():
    """jscript's modules took DWORD/__wine_debug_channel from the old hand-ported decode.rs."""
    from rustconv.crate_integrate import drop_shadowing_crate_imports

    src = (
        "use crate::decode::DWORD;\nuse crate::decode::decode_source;\n"
        "use crate::prelude::DWORD;\nfn f() {}\n"
    )
    out, dropped = drop_shadowing_crate_imports(src, {"DWORD"})
    assert dropped == ["decode::DWORD"]
    assert out == "use crate::decode::decode_source;\nuse crate::prelude::DWORD;\nfn f() {}\n"


def test_an_unrelated_define_with_the_suffix_is_not_an_enum_twin(tmp_path, monkeypatch):
    """wininet's inflate.c enum (TYPE = 16191) lost to winsock's `SO_TYPE: u32 = 4104`."""
    from rustconv import port

    crate = tmp_path / "w-rust"
    (crate / "src").mkdir(parents=True)
    (crate / "src" / "types_i386.rs").write_text(
        "pub const SO_TYPE: u32 = 4104;\n"
        "pub type tagMODE = ::core::ffi::c_int;\n"
        "pub const tagMODE_DONE: tagMODE = 7;\n"
    )
    mod = crate / "src" / "inflate.rs"
    mod.write_text("pub const TYPE: i32 = 16191;\npub const DONE: i32 = 7;\nfn f() {}\n")
    monkeypatch.setattr(port, "_crate_dir", lambda state: crate)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [mod])
    assert port._drop_island_enum_twins({}) == ["DONE"]
    assert mod.read_text() == "pub const TYPE: i32 = 16191;\nfn f() {}\n"


def test_an_enum_value_differing_by_arch_still_drops_the_model_copy(tmp_path, monkeypatch):
    """jscript's JSV_UNDEFINED is `0x7ff90000|1` on i386 and 1 on 64-bit: the island is right."""
    from rustconv import port

    crate = tmp_path / "j-rust"
    (crate / "src").mkdir(parents=True)
    for arch, v in (("i386", "2147024897"), ("amd64", "1")):
        (crate / "src" / f"types_{arch}.rs").write_text(
            f"pub const jsval_type_t_JSV_UNDEFINED: jsval_type_t = {v};\n"
        )
    mod = crate / "src" / "jsval_h.rs"
    mod.write_text("pub const JSV_UNDEFINED: i32 = 0x7ff90000 | 1;\nfn f() {}\n")
    monkeypatch.setattr(port, "_crate_dir", lambda state: crate)
    monkeypatch.setattr(port, "_stem_sources", lambda state: [mod])
    assert port._drop_island_enum_twins({}) == ["JSV_UNDEFINED"]


def test_a_cargo_cells_shims_compile_speaks_for_the_ported_target(tmp_path, monkeypatch):
    """wininet's inflate.c: compiled by wininet_shims and a leftover wininet_inflate."""
    from rustconv import macro_authority as ma

    src = tmp_path / "dll/win32/wininet/inflate.c"
    src.parent.mkdir(parents=True)
    src.write_text("")
    entries = [
        {
            "output": "dll/win32/wininet/CMakeFiles/wininet_inflate.dir/inflate.c.obj",
            "command": "clang -DZ -c inflate.c",
        },
        {
            "output": "dll/win32/wininet/CMakeFiles/wininet_shims.dir/inflate.c.obj",
            "command": "clang -D_WINE -c inflate.c",
        },
    ]
    monkeypatch.setenv(ma._TARGET_ENV, "wininet")
    assert ma.pick_entry(entries, src, tmp_path) is entries[1]


def test_the_faithfulness_guard_ignores_a_panic_the_edit_only_copied():
    """option_fn_call wrapped wininet's `vtbl.as_ref().unwrap().drain_content` and aborted."""
    import pytest

    from rustconv.crate_repair import Edit, RepairError, assert_faithful

    copied = "(*s).vtbl.as_ref().unwrap().f"
    assert_faithful(
        Edit(
            file_name="h.rs",
            byte_start=0,
            byte_end=1,
            replacement=f"({copied}.unwrap_unchecked())",
            rule="option_fn_call",
            authority="",
            original=copied,
            line=1,
            column=1,
        )
    )
    with pytest.raises(RepairError):
        assert_faithful(
            Edit(
                file_name="h.rs",
                byte_start=0,
                byte_end=1,
                replacement="x.try_into().unwrap()",
                rule="r",
                authority="",
                original="x",
                line=1,
                column=1,
            )
        )


def test_c_int_and_char_pointers_become_ffi_types():
    """wininet's strdupAtoW took `*const char` (Rust's 4-byte char) and `int`."""
    from rustconv.port import _C_INT_TYPE, _CHAR_PTR

    t = "fn f(a: int, b: *const char) -> *mut char { let int_v = y as int; }"
    t = _CHAR_PTR.sub(r"*\1 ::core::ffi::c_char", _C_INT_TYPE.sub("::core::ffi::c_int", t))
    assert t == (
        "fn f(a: ::core::ffi::c_int, b: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char "
        "{ let int_v = y as ::core::ffi::c_int; }"
    )


def test_a_crate_whose_macros_stage_never_ran_is_refused(monkeypatch):
    """jscript/wininet sat at 729 E0425 on S_OK because `port macros` was skipped."""
    import pytest

    from rustconv import port

    stages = {"stages": [{"stage": "integrate"}]}
    monkeypatch.setattr(port, "load_state", lambda stem: stages)
    with pytest.raises(port.PortError, match="port macros js"):
        port._require_macros("js", False, "fix")
    with pytest.raises(port.PortError, match="resolve finished, but"):
        port._require_macros("js", False, "resolve", after=True)
    port._require_macros("js", True, "fix")  # the escape hatch
    stages["stages"].append({"stage": "macros", "ported": 0})
    port._require_macros("js", False, "fix")


def test_a_macro_body_uses_bindgens_keyword_field_name():
    """wininet's req_file_addref wrote `(*req_file).r#ref`; the island field is `ref_`."""
    from rustconv.local_macros import bindgen_field_names

    assert bindgen_field_names("f(&mut (*p).r#ref); (*p).r#foo") == "f(&mut (*p).ref_); (*p).r#foo"


def test_consensus_const_copies_are_checked_against_clang(monkeypatch):
    """A neighbour's transcription is checked against this module's own compile."""
    from types import SimpleNamespace

    from rustconv import port, sdk_facts
    from rustconv.prelude_resolve import Item

    def fact(name, value, c_type):
        return SimpleNamespace(name=name, value=value, c_type=c_type, literal=None)

    facts = [
        fact("WRONG", 5, "int"),
        fact("MEVT_TEMPO", 1, "BYTE|unsigned char"),
        fact("VT_UI1", 17, "int"),
        fact("S_OK", 0, "HRESULT|long"),
    ]
    monkeypatch.setattr(
        sdk_facts, "resolve", lambda repo, tu, names: SimpleNamespace(facts=facts, unresolved={})
    )
    copied = {
        "WRONG": Item("const", "pub const WRONG: u32 = 4;", None, "a-rust/src/prelude.rs"),
        "MEVT_TEMPO": Item("const", "pub const MEVT_TEMPO: u32 = 1;", None, "b"),
        "VT_UI1": Item("const", "pub const VT_UI1: VARTYPE = 17;", None, "c"),
        "S_OK": Item("const", "pub const S_OK: HRESULT = ((0) as HRESULT);", None, "d"),
    }
    bad = port._clang_check_copied({"tus": ["x.c"]}, copied)
    assert sorted(bad) == ["MEVT_TEMPO", "WRONG"]


def test_a_macro_wide_literal_becomes_utf16le_bytes():
    """jscript's JS_ReportErrorNumber (L"") came back `wide_bytes!("")`, a &str."""
    from rustconv.local_macros import bindgen_field_names

    assert bindgen_field_names('f(wide_bytes!(""))') == 'f(wide_bytes!(b"\\0\\0"))'
    assert bindgen_field_names('wide_bytes!("ab")') == 'wide_bytes!(b"a\\0b\\0\\0\\0")'
    assert bindgen_field_names('wide_bytes!("\\n")') == 'wide_bytes!("\\n")'


def test_a_c2rust_com_vtbl_gets_system_slots():
    """c2rust drops __stdcall; urlmon's IMarshalVtbl came back with `extern "C"` slots."""
    from rustconv.port import _com_vtbl_system_abi

    vt = (
        "pub struct IMarshalVtbl {\n"
        '    pub AddRef: Option<unsafe extern "C" fn(*mut IMarshal) -> ULONG>,\n}\n'
    )
    assert 'extern "system" fn' in _com_vtbl_system_abi("IMarshalVtbl", vt)
    other = 'pub struct cmp_t {\n    pub f: Option<unsafe extern "C" fn(i32) -> i32>,\n}\n'
    assert _com_vtbl_system_abi("cmp_t", other) == other


def test_guid_c_exclusion_defines_are_partial():
    """avifil32's guid.c defines _INC_WINDOWS/COM_NO_WINDOWS_H; api.c does not."""
    from rustconv.profile_derive import partial_exclusions

    guid = ["#define _INC_WINDOWS", "#define COM_NO_WINDOWS_H", "#define WIN32_NO_STATUS"]
    api = ["#include <windows.h>"]
    # WIN32_NO_STATUS is the ntstatus.h pairing, not an exclusion: it stays.
    assert partial_exclusions([guid, api]) == {"_INC_WINDOWS", "COM_NO_WINDOWS_H"}


def test_a_qualified_option_fn_pointer_spells_void_star():
    """avifil32 AVISaveA: AVISAVECALLBACK = ::core::option::Option<fn> stuck the trampoline."""
    from rustconv.variadic_shim import c_primitive

    maps = [
        {"AVISAVECALLBACK": '::core::option::Option<unsafe extern "system" fn(arg1: INT) -> BOOL>'}
    ]
    assert c_primitive("AVISAVECALLBACK", maps) == "void *"
