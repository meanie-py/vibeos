"""C++ bit-fields: packed into storage units with accessors, never one Rust field per bit.

browseui's ITBARSTATE (internettoolbar.cpp) is `UINT cbSize, Signature; UINT StdToolbar : 1,
Addressbar : 1, ..., Menubar : 1;` -- 12 bytes in C. Rendered one field per bit it was 28, and
CInternetToolbar::Save/Load persist exactly `sizeof(ITBARSTATE)` bytes to a stream.
"""

import shutil
import subprocess

import pytest

from rustconv import cpp_app
from rustconv.cpp_model import ClassModel, EnumModel, Field, ModuleModel, _bitfield_width


def _itbarstate() -> ModuleModel:
    c = ClassModel("ITBARSTATE", "ITBARSTATE", "struct", "dll/win32/browseui/internettoolbar.cpp")
    c.fields = [
        Field("cbSize", "UINT"),
        Field("Signature", "UINT"),
        *(Field(n, "UINT", bits=1) for n in ("StdToolbar", "Addressbar", "Linksbar", "Throbber")),
        Field("Menubar", "UINT", bits=1),
        Field("Wide", "INT", bits=3),
    ]
    m = ModuleModel()
    m.classes[c.qualified] = c
    return m


def test_a_run_of_bitfields_is_one_storage_unit_with_bindgen_accessors():
    rs = cpp_app.render_classes(_itbarstate())
    assert "pub cbSize: UINT,\n    pub Signature: UINT,\n    pub _bitfield_1: UINT,\n}" in rs
    for n in ("StdToolbar", "Menubar", "Wide"):
        assert f"pub fn {n}(&self)" in rs and f"pub fn set_{n}(&mut self" in rs
        assert f"pub {n}:" not in rs


def test_the_accessors_read_and_write_only_their_bits(tmp_path):
    """Compiled and run: the layout is C's 12 bytes, a set touches no neighbour, and a
    signed bit-field sign-extends as C's does."""
    rustc = shutil.which("rustc")
    if rustc is None:
        pytest.skip("no rustc")
    rs = cpp_app.render_classes(_itbarstate())
    lo = rs.index("#[derive(Clone, Copy)]\n#[repr(C)]\npub struct ITBARSTATE")
    hi = rs.index("pub static mut", lo) if "pub static mut" in rs[lo:] else len(rs)
    struct_and_impl = rs[lo:hi]
    impl_end = struct_and_impl.index("\n}\n", struct_and_impl.index("impl ITBARSTATE {")) + 3
    src = (
        "#![allow(non_snake_case, non_camel_case_types, dead_code)]\n"
        "type UINT = u32; type INT = i32;\n"
        + struct_and_impl[:impl_end]
        + """
fn main() {
    assert_eq!(core::mem::size_of::<ITBARSTATE>(), 12);
    let mut s: ITBARSTATE = unsafe { core::mem::zeroed() };
    s.set_Menubar(1);
    assert_eq!(s._bitfield_1, 0b10000);
    s.set_StdToolbar(3); // C truncates to the width: 1
    assert_eq!((s.StdToolbar(), s.Addressbar(), s.Menubar()), (1, 0, 1));
    s.set_Wide(-2);
    assert_eq!((s.Wide(), s.Menubar(), s._bitfield_1 >> 5), (-2, 1, 0b110));
    s.set_Wide(3);
    assert_eq!(s.Wide(), 3);
    s.set_Menubar(0);
    assert_eq!((s._bitfield_1, s.cbSize), (0b011_00001, 0));
}
"""
    )
    (tmp_path / "t.rs").write_text(src)
    exe = tmp_path / "t"
    build = subprocess.run(
        [rustc, "--edition", "2021", "-o", str(exe), str(tmp_path / "t.rs")],
        capture_output=True,
        text=True,
    )
    assert build.returncode == 0, build.stderr + src
    run = subprocess.run([str(exe)], capture_output=True, text=True)
    assert run.returncode == 0, run.stderr


def test_bitfields_past_the_unit_start_the_next_one():
    c = ClassModel("S", "S", "struct", "s.h")
    c.fields = [Field("a", "BYTE", bits=5), Field("b", "BYTE", bits=4), Field("c", "UINT")]
    lay = cpp_app.bitfield_layout(c)
    assert [(lay[n].unit, lay[n].offset) for n in ("a", "b")] == [(1, 0), (2, 0)]


def test_a_change_of_unit_size_inside_a_run_is_refused():
    """MS and Itanium lay `BYTE a : 3; UINT b : 1;` out differently: neither is guessed."""
    c = ClassModel("S", "S", "struct", "s.h")
    c.fields = [Field("a", "BYTE", bits=3), Field("b", "UINT", bits=1)]
    with pytest.raises(cpp_app.CppAppError, match="hand-port the layout"):
        cpp_app.bitfield_layout(c)
    c.fields = [Field("a", "MYENUM", bits=3)]
    with pytest.raises(cpp_app.CppAppError, match="does not know"):
        cpp_app.bitfield_layout(c)


def test_a_bitfield_width_comes_from_clangs_folded_constant():
    decl = {
        "kind": "FieldDecl",
        "name": "Menubar",
        "isBitfield": True,
        "inner": [{"kind": "ConstantExpr", "value": "1", "inner": []}],
    }
    assert _bitfield_width(decl) == 1


def test_an_enum_a_source_file_declares_is_marked_tu_private():
    """regtreeoptions.cpp's STATE_GROUP = 8 is not netsh's STATE_GROUP = 2."""
    m = ModuleModel()
    m.enums.append(EnumModel("", "int", [("STATE_GROUP", 8)], "dll/win32/browseui/x.cpp"))
    m.enums.append(EnumModel("", "int", [("HDR_ONLY", 1)], "dll/win32/browseui/x.h"))
    m.enums.append(EnumModel("", "int", [("BtnIdx_Back", 0)], "dll/win32/browseui/x.cpp"))
    rs = cpp_app.render_classes(m)
    assert "pub const BtnIdx_Back: i32 = 0;\n" in rs  # not a name the rule reads
    assert "pub const STATE_GROUP: i32 = 8; // nolint: const-contradiction (private to x.cpp)" in rs
    assert "pub const HDR_ONLY: i32 = 1;\n" in rs
