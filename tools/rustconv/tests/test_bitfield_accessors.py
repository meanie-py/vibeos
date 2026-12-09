"""A .c file's own bitfield struct gets bindgen's accessors (d3d10 effect.c, 2026-12-06)."""

import subprocess

from rustconv import bitfield_accessors as ba
from rustconv.bitfield_accessors import add_accessors, c_bitfield_structs

_C = """
struct preshader_instr
{
    unsigned int comp_count : 16;
    unsigned int reserved   :  4;
    unsigned int opcode     : 11;
    unsigned int scalar     :  1;
};
struct mixed { int a; unsigned b : 3; };
struct signed_bits { int lo : 4; int hi : 4; };
"""

_RS = """#[repr(C)]
pub struct preshader_instr {
    pub _bitfield_1: u32,
}
"""


def test_only_all_bitfield_structs_are_read():
    s = c_bitfield_structs(_C)
    assert s["preshader_instr"] == [
        ("comp_count", 16, False),
        ("reserved", 4, False),
        ("opcode", 11, False),
        ("scalar", 1, False),
    ]
    assert "mixed" not in s
    assert s["signed_bits"] == [("lo", 4, True), ("hi", 4, True)]


def test_accessors_are_written_once_and_refusals_reported():
    out, done, refused = add_accessors(_RS, _C)
    assert done == ["preshader_instr"] and not refused
    assert "pub fn comp_count(&self) -> u32" in out and "pub fn set_scalar(" in out
    assert "fn reserved(" not in out
    again, done2, _ = add_accessors(out, _C)
    assert again == out and not done2
    _, _, refused = add_accessors(_RS.replace("preshader_instr", "other"), _C)
    assert refused and "no all-bitfield" in refused[0]


def test_the_layout_is_lsb_first(tmp_path):
    """Compile the accessors and read a word clang packed: comp=0x1234, opcode=0x205,
    scalar=1 -> 0x1234 | 0x205 << 20 | 1 << 31."""
    out, _, _ = add_accessors(_RS, _C)
    signed, _, _ = add_accessors(
        "#[repr(C)]\npub struct signed_bits {\n    pub _bitfield_1: u8,\n}\n", _C
    )
    word = 0x1234 | (0x205 << 20) | (1 << 31)
    main = f"""{out}
{signed}
fn main() {{
    let mut p = preshader_instr {{ _bitfield_1: {word:#x} }};
    assert_eq!((p.comp_count(), p.opcode(), p.scalar()), (0x1234, 0x205, 1));
    p.set_opcode(0x7ff);
    assert_eq!((p.comp_count(), p.opcode(), p.scalar()), (0x1234, 0x7ff, 1));
    p.set_comp_count(0x1_0001);
    assert_eq!(p.comp_count(), 1);
    let s = signed_bits {{ _bitfield_1: 0xf7 }};
    assert_eq!((s.lo(), s.hi()), (7, -1));
}}
"""
    src = tmp_path / "t.rs"
    src.write_text(main)
    exe = tmp_path / "t"
    subprocess.run(
        ["rustc", "--edition", "2021", "-A", "warnings", "-o", str(exe), str(src)], check=True
    )
    subprocess.run([str(exe)], check=True)


def test_fixed_width_typedefs_carry_their_signedness():
    s = c_bitfield_structs("struct n { uint32_t a : 3; int32_t b : 5; };")
    assert s["n"] == [("a", 3, False), ("b", 5, True)]


C_TRAILING = """
struct lookup
{
    unsigned short index;
    unsigned int flags;
    unsigned int auto_zwnj : 1;
    unsigned int auto_zwj : 1;
};
struct mixed { unsigned int a : 1; int b; unsigned int c : 1; };
struct narrow { int x; unsigned char f : 1; };
"""


def _rs(name: str, ty: str = "u32") -> str:
    return (
        f"#[repr(C)]\npub struct {name} {{\n    pub index: u16,\n    pub _bitfield_1: {ty},\n}}\n"
    )


def test_a_trailing_run_gets_lsb_first_accessors():
    rust, done, refused = ba.add_accessors(_rs("lookup"), C_TRAILING)
    assert done == ["lookup"] and not refused
    assert "pub fn auto_zwnj(&self) -> u32 {\n        (self._bitfield_1 >> 0) & 0x1" in rust
    assert "pub fn set_auto_zwj(&mut self, val: u32)" in rust
    assert "(self._bitfield_1 >> 1) & 0x1" in rust


def test_a_run_that_is_not_trailing_or_not_the_storage_width_is_refused():
    for name, ty in (("mixed", "u32"), ("narrow", "u32"), ("lookup", "u8")):
        rust, done, refused = ba.add_accessors(_rs(name, ty), C_TRAILING)
        assert not done and len(refused) == 1 and "impl" not in rust
