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
