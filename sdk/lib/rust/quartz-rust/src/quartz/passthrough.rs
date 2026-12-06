use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(quartz);
// Debug channel declaration; diagnostics are emitted through the DPRINT*/ERR!/WARN! macros.

#[repr(C)]
pub struct seeking_passthrough {
    pub passthrough: strmbase_passthrough,
    pub IUnknown_inner: IUnknown,
    pub outer_unk: *mut IUnknown,
    pub refcount: LONG,
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut seeking_passthrough {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(seeking_passthrough, IUnknown_inner)) as *mut seeking_passthrough;
}

unsafe extern "system" fn seeking_passthrough_QueryInterface(iface: *mut IUnknown, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let passthrough: *mut seeking_passthrough = impl_from_IUnknown(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *out = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaPosition)) != false {
        *out = core::ptr::addr_of_mut!((*passthrough).passthrough.IMediaPosition_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IMediaSeeking)) != false {
        *out = core::ptr::addr_of_mut!((*passthrough).passthrough.IMediaSeeking_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ISeekingPassThru)) != false {
        *out = core::ptr::addr_of_mut!((*passthrough).passthrough.ISeekingPassThru_iface) as *mut core::ffi::c_void;
    } else {
        *out = core::ptr::null_mut();
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn seeking_passthrough_AddRef(iface: *mut IUnknown) -> ULONG {
    let passthrough: *mut seeking_passthrough = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*passthrough).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn seeking_passthrough_Release(iface: *mut IUnknown) -> ULONG {
    let passthrough: *mut seeking_passthrough = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*passthrough).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        strmbase_passthrough_cleanup(core::ptr::addr_of_mut!((*passthrough).passthrough));
        free(passthrough as *mut core::ffi::c_void);
    }
    return refcount;
}
#[no_mangle]
pub unsafe extern "C" fn seeking_passthrough_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut seeking_passthrough = core::ptr::null_mut::<seeking_passthrough>();
    object = calloc(1, (core::mem::size_of::<seeking_passthrough>()) as _) as *mut seeking_passthrough;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IUnknown_inner.lpVtbl = &raw const seeking_passthrough_vtbl;
    (*object).outer_unk = if !outer.is_null() {
        outer
    } else {
        &raw mut (*object).IUnknown_inner
    };
    (*object).refcount = 1;

    strmbase_passthrough_init(&raw mut (*object).passthrough, (*object).outer_unk);

    *out = &raw mut (*object).IUnknown_inner;
    return S_OK;
}

// COM vtable tables — generated from passthrough.c by vtbl_gen.py
/// passthrough.c:87 `static const IUnknownVtbl seeking_passthrough_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static seeking_passthrough_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(seeking_passthrough_QueryInterface),
    AddRef: Some(seeking_passthrough_AddRef),
    Release: Some(seeking_passthrough_Release),
};
