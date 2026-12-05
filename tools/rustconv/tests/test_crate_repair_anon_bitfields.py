"""harvest_anon_unions routes a bitfield inside an anonymous member, like a field."""

from rustconv.crate_repair import harvest_anon_unions

# devmgr's _DEVADVPROP_INFO: `BOOL IsAdmin : 1` and friends in a union's anonymous struct.
_ISLAND = """
pub struct _INFO {
    pub hWnd: HWND,
    pub __bindgen_anon_1: _INFO__bindgen_ty_1,
}
pub union _INFO__bindgen_ty_1 {
    pub Flags: UINT,
    pub __bindgen_anon_1: _INFO__bindgen_ty_1__bindgen_ty_1,
}
pub struct _INFO__bindgen_ty_1__bindgen_ty_1 {
    pub _bitfield_align_1: [u32; 0],
    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 2usize]>,
}
impl _INFO__bindgen_ty_1__bindgen_ty_1 {
    #[inline]
    pub fn IsAdmin(&self) -> UINT {
        unsafe { ::core::mem::transmute(self._bitfield_1.get_const::<0usize, 1u8>() as u32) }
    }
    #[inline]
    pub fn set_IsAdmin(&mut self, val: UINT) {
    }
    #[inline]
    pub unsafe fn IsAdmin_raw(this: *const Self) -> UINT {
    }
    #[inline]
    pub fn hWnd(&self) -> UINT {
    }
}
impl _INFO {
    pub fn Helper(&self) -> UINT {
    }
}
"""


def test_a_bitfield_in_an_anonymous_struct_is_routed_to_its_getter():
    amap = harvest_anon_unions({"types_amd64.rs": _ISLAND.encode()})
    assert amap[("_INFO", "IsAdmin")] == "__bindgen_anon_1.__bindgen_anon_1.IsAdmin"
    assert amap[("_INFO", "Flags")] == "__bindgen_anon_1.Flags"
    # Setters and _raw are not names C spells; an outer field shadows a getter of its name.
    assert ("_INFO", "set_IsAdmin") not in amap
    assert ("_INFO", "IsAdmin_raw") not in amap
    assert ("_INFO", "hWnd") not in amap


def test_a_plain_impl_without_bitfield_storage_routes_nothing():
    amap = harvest_anon_unions({"types_amd64.rs": _ISLAND.encode()})
    assert ("_INFO", "Helper") not in amap
