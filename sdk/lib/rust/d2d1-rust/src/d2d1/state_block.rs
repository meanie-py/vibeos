use crate::prelude::*;
use core::ffi::c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub m11: ::core::ffi::c_float,
    pub m12: ::core::ffi::c_float,
    pub m21: ::core::ffi::c_float,
    pub m22: ::core::ffi::c_float,
    pub dx: ::core::ffi::c_float,
    pub dy: ::core::ffi::c_float,
}

unsafe extern "C" fn impl_from_ID2D1DrawingStateBlock1(mut iface: *mut ID2D1DrawingStateBlock1) -> *mut d2d_state_block {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_state_block, ID2D1DrawingStateBlock1_iface)) as *mut d2d_state_block;
}
unsafe extern "system" fn d2d_state_block_QueryInterface(iface: *mut ID2D1DrawingStateBlock1, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DrawingStateBlock1))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DrawingStateBlock))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1DrawingStateBlock1_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_state_block_AddRef(iface: *mut ID2D1DrawingStateBlock1) -> ULONG {
    let state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*state_block).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn d2d_state_block_Release(iface: *mut ID2D1DrawingStateBlock1) -> ULONG {
    let mut state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*state_block).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        if !(*state_block).text_rendering_params.is_null() {
            IDWriteRenderingParams_Release((*state_block).text_rendering_params);
        }
        ID2D1Factory_Release((*state_block).factory);
        free(state_block as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_state_block_GetFactory(
    mut iface: *mut ID2D1DrawingStateBlock1,
    mut factory: *mut *mut ID2D1Factory,
) {
    let mut state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*state_block).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_state_block_GetDescription(
    mut iface: *mut ID2D1DrawingStateBlock1,
    mut desc: *mut D2D1_DRAWING_STATE_DESCRIPTION,
) {
    let mut state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);
    WINE_TRACE!("iface %p, desc %p.\n", iface, desc);
    memcpy(
        desc as *mut ::core::ffi::c_void,
        &raw mut (*state_block).drawing_state as *const ::core::ffi::c_void,
        ::core::mem::size_of::<D2D1_DRAWING_STATE_DESCRIPTION>() as size_t,
    );
}

unsafe extern "system" fn d2d_state_block_SetDescription(iface: *mut ID2D1DrawingStateBlock1, desc: *const D2D1_DRAWING_STATE_DESCRIPTION) {
    let mut state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);

    memcpy(
        core::ptr::addr_of_mut!((*state_block).drawing_state) as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        core::mem::size_of::<D2D1_DRAWING_STATE_DESCRIPTION>() as usize,
    );
}
unsafe extern "system" fn d2d_state_block_SetTextRenderingParams(
    mut iface: *mut ID2D1DrawingStateBlock1,
    mut text_rendering_params: *mut IDWriteRenderingParams,
) {
    let mut state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);
    WINE_TRACE!("iface %p, text_rendering_params %p.\n", iface, text_rendering_params);
    if !text_rendering_params.is_null() {
        IDWriteRenderingParams_AddRef(text_rendering_params);
    }
    if !(*state_block).text_rendering_params.is_null() {
        IDWriteRenderingParams_Release((*state_block).text_rendering_params);
    }
    (*state_block).text_rendering_params = text_rendering_params;
}
unsafe extern "system" fn d2d_state_block_GetTextRenderingParams(
    iface: *mut ID2D1DrawingStateBlock1,
    text_rendering_params: *mut *mut IDWriteRenderingParams,
) {
    let state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);

    *text_rendering_params = (*state_block).text_rendering_params;
    if !(*text_rendering_params).is_null() {
        IDWriteRenderingParams_AddRef(*text_rendering_params);
    }
}
unsafe extern "system" fn d2d_state_block_GetDescription1(
    iface: *mut ID2D1DrawingStateBlock1,
    desc: *mut D2D1_DRAWING_STATE_DESCRIPTION1,
) {
    let state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);

    *desc = (*state_block).drawing_state;
}
unsafe extern "system" fn d2d_state_block_SetDescription1(iface: *mut ID2D1DrawingStateBlock1, desc: *const D2D1_DRAWING_STATE_DESCRIPTION1) {
    let state_block: *mut d2d_state_block = impl_from_ID2D1DrawingStateBlock1(iface);

    (*state_block).drawing_state = *desc;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_state_block_init(
    state_block: *mut d2d_state_block,
    factory: *mut ID2D1Factory,
    desc: *const D2D1_DRAWING_STATE_DESCRIPTION1,
    text_rendering_params: *mut IDWriteRenderingParams,
) {
    static mut identity: D2D1_MATRIX_3X2_F = D2D_MATRIX_3X2_F {
        __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1 { __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1__bindgen_ty_1 {
                m11: 1.0f32,
                m12: 0.0f32,
                m21: 0.0f32,
                m22: 1.0f32,
                dx: 0.0f32,
                dy: 0.0f32,
            },
        },
    };

    (*state_block).ID2D1DrawingStateBlock1_iface.lpVtbl =
        core::ptr::addr_of!(d2d_state_block_vtbl) as *const ID2D1DrawingStateBlock1Vtbl;
    (*state_block).refcount = 1 as LONG;
    (*state_block).factory = factory;
    ID2D1Factory_AddRef((*state_block).factory);
    if !desc.is_null() {
        (*state_block).drawing_state = *desc;
    } else {
        (*state_block).drawing_state.transform = identity;
    }
    (*state_block).text_rendering_params = text_rendering_params;
    if !(*state_block).text_rendering_params.is_null() {
        IDWriteRenderingParams_AddRef((*state_block).text_rendering_params);
    }
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1DrawingStateBlock(iface: *mut ID2D1DrawingStateBlock) -> *mut d2d_state_block {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    if (*iface).lpVtbl != core::ptr::addr_of!(d2d_state_block_vtbl) as *mut ID2D1DrawingStateBlockVtbl as *const ID2D1DrawingStateBlockVtbl {
        WARN!("Unexpected state block vtbl %p.\n", (*iface).lpVtbl);
        return core::ptr::null_mut();
    }
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_state_block, ID2D1DrawingStateBlock1_iface)) as *mut d2d_state_block;
}

// COM vtable tables — generated from state_block.c by vtbl_gen.py
/// state_block.c:150 `static const ID2D1DrawingStateBlock1Vtbl d2d_state_block_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_state_block_vtbl: ID2D1DrawingStateBlock1Vtbl = ID2D1DrawingStateBlock1Vtbl {
    QueryInterface: Some(d2d_state_block_QueryInterface),
    AddRef: Some(d2d_state_block_AddRef),
    Release: Some(d2d_state_block_Release),
    GetFactory: Some(d2d_state_block_GetFactory),
    GetDescription: Some(d2d_state_block_GetDescription),
    SetDescription: Some(d2d_state_block_SetDescription),
    SetTextRenderingParams: Some(d2d_state_block_SetTextRenderingParams),
    GetTextRenderingParams: Some(d2d_state_block_GetTextRenderingParams),
    ID2D1DrawingStateBlock1_GetDescription: Some(d2d_state_block_GetDescription1),
    ID2D1DrawingStateBlock1_SetDescription: Some(d2d_state_block_SetDescription1),
};
