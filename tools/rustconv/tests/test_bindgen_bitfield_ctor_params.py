"""bindgen_bitfield_ctor_params: d3dkmthk.h's `WaitAny` bitfield vs ntdll-sys's KWAIT_TYPE const."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bindgen_bitfield_ctor_params import const_names, rename

CTOR = """impl X {
    #[inline]
    pub fn new_bitfield_1(WaitAny: UINT, Reserved: UINT) -> __BindgenBitfieldUnit<[u8; 4usize]> {
        let mut u: __BindgenBitfieldUnit<[u8; 4usize]> = Default::default();
        u.set_const::<0usize, 1u8>({
            let WaitAny: u32 = unsafe { ::core::mem::transmute(WaitAny) };
            WaitAny as u64
        });
        u.set_const::<1usize, 31u8>({
            let Reserved: u32 = unsafe { ::core::mem::transmute(Reserved) };
            Reserved as u64
        });
        u
    }
    pub fn WaitAny(&self) -> UINT { 0 }
}
"""


def test_a_param_a_glob_const_names_is_renamed_and_nothing_else():
    consts = const_names(["pub const WaitAny: _WAIT_TYPE = _WAIT_TYPE_WaitAny;\n"])
    out, renamed = rename(CTOR, consts)
    assert renamed == ["WaitAny"]
    assert "new_bitfield_1(WaitAny_: UINT, Reserved: UINT)" in out
    assert "let WaitAny_: u32 = unsafe { ::core::mem::transmute(WaitAny_) };" in out
    assert "WaitAny_ as u64" in out
    # the accessor outside the constructor keeps its name
    assert "pub fn WaitAny(&self)" in out
    assert "let Reserved: u32" in out


def test_no_collision_leaves_the_island_byte_identical():
    out, renamed = rename(CTOR, {"SomethingElse"})
    assert out == CTOR and renamed == []
