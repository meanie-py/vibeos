"""bitfield_inits: c2rust's bitfield-struct initializer becomes bindgen's storage, or is left alone."""

from rustconv import bitfield_inits as bi

ISLAND = """pub struct P {
    pub code: u32,
    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 4usize]>,
}
impl P {
    pub fn a(&self) -> u32 {
        unsafe { ::core::mem::transmute(self._bitfield_1.get_const::<0usize, 1u8>() as u32) }
    }
    pub fn b(&self) -> u32 {
        unsafe { ::core::mem::transmute(self._bitfield_1.get_const::<1usize, 9u8>() as u32) }
    }
}
"""

SRC = """static T: P = {
    let mut init = P {
        a_b: [0; 4],
        code: 7 as u32,
    };
    init.set_a(1 as u32);
    init.set_b(0x101);
    init
};"""


def test_storage_is_computed_little_endian():
    out, n, refused = bi.fold(SRC, [ISLAND, ISLAND])
    assert n == 1 and not refused
    # a=1 at bit 0, b=0x101 at bit 1 -> 0x203
    assert "_bitfield_1: __BindgenBitfieldUnit::new([0x03, 0x02, 0x00, 0x00])" in out
    assert "code: 7 as u32" in out and "init" not in out


def test_an_unset_field_a_too_wide_value_or_differing_islands_refuse():
    for src, islands in (
        (SRC.replace("    init.set_b(0x101);\n", ""), [ISLAND]),
        (SRC.replace("0x101", "0x400"), [ISLAND]),
        (SRC, [ISLAND, ISLAND.replace("1usize, 9u8", "2usize, 9u8")]),
    ):
        out, n, refused = bi.fold(src, islands)
        assert n == 0 and out == src and len(refused) == 1
