use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_ID2D1Layer(iface: *mut ID2D1Layer) -> *mut d2d_layer {
    return CONTAINING_RECORD!(iface, d2d_layer, ID2D1Layer_iface);
}
unsafe extern "system" fn d2d_layer_QueryInterface(iface: *mut ID2D1Layer, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Layer)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1Layer_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_layer_AddRef(iface: *mut ID2D1Layer) -> ULONG {
    let layer: *mut d2d_layer = impl_from_ID2D1Layer(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*layer).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}
unsafe extern "system" fn d2d_layer_Release(mut iface: *mut ID2D1Layer) -> ULONG {
    let mut layer: *mut d2d_layer = impl_from_ID2D1Layer(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*layer).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        ID2D1Factory_Release((*layer).factory);
        free(layer as *mut core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn d2d_layer_GetFactory(
    mut iface: *mut ID2D1Layer,
    mut factory: *mut *mut ID2D1Factory,
) {
    let mut layer: *mut d2d_layer = impl_from_ID2D1Layer(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*layer).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_layer_GetSize(
    mut iface: *mut ID2D1Layer,
    mut size: *mut D2D1_SIZE_F,
) -> *mut D2D1_SIZE_F {
    let mut layer: *mut d2d_layer = impl_from_ID2D1Layer(iface);
    WINE_TRACE!("iface %p, size %p.\n", iface, size);
    *size = (*layer).size;
    return size;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_layer_create(mut factory: *mut ID2D1Factory, mut size: *const D2D1_SIZE_F, mut layer: *mut *mut d2d_layer) -> HRESULT {
    *layer = calloc(1, core::mem::size_of::<d2d_layer>() as usize) as *mut d2d_layer;
    if (*layer).is_null() {
        return E_OUTOFMEMORY;
    }
    (**layer).ID2D1Layer_iface.lpVtbl = core::ptr::addr_of!(d2d_layer_vtbl) as *const ID2D1LayerVtbl;
    (**layer).refcount = 1 as LONG;
    (**layer).factory = factory;
    ID2D1Factory_AddRef((**layer).factory);
    if !size.is_null() {
        (**layer).size = *size;
    }
    if ((((*__wine_dbch___default).flags as ::core::ffi::c_int)
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0)
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/directx/wine/d2d1/layer.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d2d_layer_create\0" as *const u8 as *const ::core::ffi::c_char,
            112 as ::core::ffi::c_int,
            b"Created layer %p.\n\0" as *const u8 as *const ::core::ffi::c_char,
            *layer,
        );
    }
    return S_OK;
}

// COM vtable tables — generated from layer.c by vtbl_gen.py
/// layer.c:92 `static const ID2D1LayerVtbl d2d_layer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_layer_vtbl: ID2D1LayerVtbl = ID2D1LayerVtbl {
    QueryInterface: Some(d2d_layer_QueryInterface),
    AddRef: Some(d2d_layer_AddRef),
    Release: Some(d2d_layer_Release),
    GetFactory: Some(d2d_layer_GetFactory),
    GetSize: Some(d2d_layer_GetSize),
};
