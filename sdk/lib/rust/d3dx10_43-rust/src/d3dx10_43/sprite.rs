use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const D3DERR_INVALIDCALL: u32 = 0x8876086c;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx10_sprite {
    pub ID3DX10Sprite_iface: ID3DX10Sprite,
    pub refcount: LONG,
    pub projection: D3DXMATRIX,
    pub device: *mut ID3D10Device,
}
pub type Pd3dx10_sprite = *mut d3dx10_sprite;

unsafe extern "C" fn impl_from_ID3DX10Sprite(iface: *mut ID3DX10Sprite) -> *mut d3dx10_sprite {
    return CONTAINING_RECORD!(iface, d3dx10_sprite, ID3DX10Sprite_iface);
}
unsafe extern "system" fn d3dx10_sprite_QueryInterface(iface: *mut ID3DX10Sprite, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DX10Sprite))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        IUnknown_AddRef(iface as *mut _);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx10_sprite_AddRef(iface: *mut ID3DX10Sprite) -> ULONG {
    let sprite: *mut d3dx10_sprite = impl_from_ID3DX10Sprite(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*sprite).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn d3dx10_sprite_Release(iface: *mut ID3DX10Sprite) -> ULONG {
    let sprite: *mut d3dx10_sprite = impl_from_ID3DX10Sprite(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*sprite).refcount) as *mut LONG) as ULONG;

    if refcount == 0 {
        ID3D10Device_Release((*sprite).device);
        free(sprite as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3dx10_sprite_Begin(
    iface: *mut ID3DX10Sprite,
    flags: UINT,
) -> HRESULT {
    FIXME!("iface %p, flags %#x stub!\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_DrawSpritesBuffered(
    iface: *mut ID3DX10Sprite,
    sprites: *mut D3DX10_SPRITE,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, sprites %p, count %u stub!\n", iface, sprites, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_Flush(iface: *mut ID3DX10Sprite) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_DrawSpritesImmediate(
    iface: *mut ID3DX10Sprite,
    sprites: *mut D3DX10_SPRITE,
    count: UINT,
    size: UINT,
    flags: UINT,
) -> HRESULT {
    FIXME!("iface %p, sprites %p, count %u, size %u, flags %#x stub!\n", iface, sprites, count, size, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_End(iface: *mut ID3DX10Sprite) -> HRESULT {
    FIXME!("iface %p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_GetViewTransform(
    iface: *mut ID3DX10Sprite,
    transform: *mut D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, transform %p stub!\n", iface, transform);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_SetViewTransform(
    iface: *mut ID3DX10Sprite,
    transform: *mut D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, transform %p stub!\n", iface, transform);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx10_sprite_GetProjectionTransform(
    iface: *mut ID3DX10Sprite,
    transform: *mut D3DXMATRIX,
) -> HRESULT {
    let sprite: *mut d3dx10_sprite = impl_from_ID3DX10Sprite(iface);

    if transform.is_null() {
        return E_FAIL;
    }

    *transform = (*sprite).projection;

    return S_OK;
}

unsafe extern "system" fn d3dx10_sprite_SetProjectionTransform(iface: *mut ID3DX10Sprite, transform: *mut D3DXMATRIX) -> HRESULT {
    let sprite: *mut d3dx10_sprite = impl_from_ID3DX10Sprite(iface);

    if transform.is_null() {
        return E_FAIL;
    }

    (*sprite).projection = *transform;

    return S_OK;
}

unsafe extern "system" fn d3dx10_sprite_GetDevice(iface: *mut ID3DX10Sprite, device: *mut *mut ID3D10Device) -> HRESULT {
    let sprite: *mut d3dx10_sprite = impl_from_ID3DX10Sprite(iface);

    if device.is_null() {
        return E_FAIL;
    }

    *device = (*sprite).device;
    ID3D10Device_AddRef(*device);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateSprite(
    device: *mut ID3D10Device,
    size: UINT,
    sprite: *mut *mut ID3DX10Sprite,
) -> HRESULT {
    let mut object: *mut d3dx10_sprite = core::ptr::null_mut();

    if device.is_null() || sprite.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *sprite = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<d3dx10_sprite>()) as _)
        as *mut d3dx10_sprite;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10Sprite_iface.lpVtbl = &raw const d3dx10_sprite_vtbl as *const ID3DX10SpriteVtbl;
    (*object).refcount = 1;
    (*object).device = device;
    ID3D10Device_AddRef(device);
    (*object).projection.__bindgen_anon_1.__bindgen_anon_1._11 = 1.0f32;
    (*object).projection.__bindgen_anon_1.__bindgen_anon_1._22 = 1.0f32;
    (*object).projection.__bindgen_anon_1.__bindgen_anon_1._33 = 1.0f32;
    (*object).projection.__bindgen_anon_1.__bindgen_anon_1._44 = 1.0f32;

    *sprite = &raw mut (*object).ID3DX10Sprite_iface;

    return S_OK;
}

// COM vtable tables — generated from sprite.c by vtbl_gen.py
/// sprite.c:183 `static const ID3DX10SpriteVtbl d3dx10_sprite_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx10_sprite_vtbl: ID3DX10SpriteVtbl = ID3DX10SpriteVtbl {
    QueryInterface: Some(d3dx10_sprite_QueryInterface),
    AddRef: Some(d3dx10_sprite_AddRef),
    Release: Some(d3dx10_sprite_Release),
    Begin: Some(d3dx10_sprite_Begin),
    DrawSpritesBuffered: Some(d3dx10_sprite_DrawSpritesBuffered),
    Flush: Some(d3dx10_sprite_Flush),
    DrawSpritesImmediate: Some(d3dx10_sprite_DrawSpritesImmediate),
    End: Some(d3dx10_sprite_End),
    GetViewTransform: Some(d3dx10_sprite_GetViewTransform),
    SetViewTransform: Some(d3dx10_sprite_SetViewTransform),
    GetProjectionTransform: Some(d3dx10_sprite_GetProjectionTransform),
    SetProjectionTransform: Some(d3dx10_sprite_SetProjectionTransform),
    GetDevice: Some(d3dx10_sprite_GetDevice),
};
