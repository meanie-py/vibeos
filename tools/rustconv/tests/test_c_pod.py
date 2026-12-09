"""A module's own C structs get bindgen's Copy+Clone (d3d10 effect.c, 2026-12-06)."""

import subprocess

from rustconv.c_pod import derive_copy

_ISLAND = (
    "#[repr(C)]\n#[derive(Debug, Copy, Clone)]\npub struct island_t {\n    pub a: u32,\n}\n"
    "pub type UINT = u32;\n"
)

_RS = """#[repr(C)]
pub struct inner {
    pub v: *mut u8,
    pub n: UINT,
    pub i: island_t,
    pub tbl: [f32; 4],
}

#[repr(C)]
pub struct arm {
    pub x: inner,
}

#[repr(C)]
pub union u {
    pub a: core::mem::ManuallyDrop<arm>,
    pub b: u32,
}

#[repr(C)]
pub struct raii {
    pub p: *mut u8,
}
impl Drop for raii {
    fn drop(&mut self) {}
}

#[repr(C)]
pub struct holds_unknown {
    pub s: SomethingElse,
}
"""


def test_proven_types_get_copy_and_union_arms_unwrap():
    out, done = derive_copy(_RS, [_ISLAND])
    assert done == ["arm", "inner", "u"]
    assert "pub a: arm," in out
    assert "#[derive(Copy, Clone)]\npub struct raii" not in out
    assert "#[derive(Copy, Clone)]\npub struct holds_unknown" not in out
    assert derive_copy(out, [_ISLAND]) == (out, [])


def test_the_result_compiles_and_a_union_arm_is_assignable(tmp_path):
    out, _ = derive_copy(_RS.replace("    pub s: SomethingElse,\n", "    pub s: u8,\n"), [_ISLAND])
    src = tmp_path / "t.rs"
    src.write_text(
        _ISLAND
        + out
        + """
fn main() {
    let mut x = u { b: 0 };
    unsafe {
        x.a.x.n = 7;
        let y = x;
        assert_eq!(y.a.x.n, 7);
    }
}
"""
    )
    subprocess.run(
        ["rustc", "--edition", "2021", "-A", "warnings", "-o", str(tmp_path / "t"), str(src)],
        check=True,
    )
    subprocess.run([str(tmp_path / "t")], check=True)


def test_a_commented_field_is_still_checked():
    """A field line ending in `// ...` must count: skipped, a non-POD field hid behind it."""
    rs = (
        "#[repr(C)]\npub struct ok {\n    pub a: *const u16, // NULL ends the list\n}\n"
        "#[repr(C)]\npub struct bad {\n    pub a: u32,\n    pub b: NotCopy, // the one that matters\n}\n"
    )
    out, copied = derive_copy(rs, [])
    assert copied == ["ok"]
