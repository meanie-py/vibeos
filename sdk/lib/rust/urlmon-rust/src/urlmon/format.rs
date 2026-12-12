use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut wszEnumFORMATETC: [WCHAR; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
        *b"_\0E\0n\0u\0m\0F\0O\0R\0M\0A\0T\0E\0T\0C\0_\0\0\0",
    )
};

#[repr(C)]
pub struct EnumFORMATETC {
    pub IEnumFORMATETC_iface: IEnumFORMATETC,

    pub fetc: *mut FORMATETC,
    pub fetc_cnt: UINT,
    pub it: UINT,

    pub ref_: LONG,
}
unsafe extern "C" fn impl_from_IEnumFORMATETC(iface: *mut IEnumFORMATETC) -> *mut EnumFORMATETC {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(EnumFORMATETC, IEnumFORMATETC_iface)) as *mut EnumFORMATETC;
}
unsafe extern "system" fn EnumFORMATETC_QueryInterface(iface: *mut IEnumFORMATETC, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false || IsEqualGUID!(core::ptr::addr_of!(IID_IEnumFORMATETC), riid) != false {
        IEnumFORMATETC_AddRef(iface);
        *ppv = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("not supported interface %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn EnumFORMATETC_AddRef(iface: *mut IEnumFORMATETC) -> ULONG {
    let This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn EnumFORMATETC_Release(iface: *mut IEnumFORMATETC) -> ULONG {
    let This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_);

    if ref_ == 0 {
        free((*This).fetc as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn EnumFORMATETC_Next(
    iface: *mut IEnumFORMATETC,
    celt: ULONG,
    rgelt: *mut FORMATETC,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);
    let mut cnt: ULONG = 0;

    TRACE!("(%p)->(%ld %p %p)\n", This, celt, rgelt, pceltFetched);

    if rgelt.is_null() {
        return E_INVALIDARG;
    }

    if (*This).it >= (*This).fetc_cnt || celt == 0 {
        if !pceltFetched.is_null() {
            *pceltFetched = 0;
        }
        return if celt != 0 { S_FALSE } else { S_OK };
    }

    cnt = if (*This).fetc_cnt.wrapping_sub((*This).it) as ULONG > celt {
        celt
    } else {
        (*This).fetc_cnt.wrapping_sub((*This).it) as ULONG
    };

    memcpy(
        rgelt as *mut ::core::ffi::c_void,
        (*This).fetc.offset((*This).it as isize) as *const ::core::ffi::c_void,
        (cnt as usize).wrapping_mul(::core::mem::size_of::<FORMATETC>()),
    );
    (*This).it = ((*This).it as ULONG).wrapping_add(cnt) as UINT;

    if !pceltFetched.is_null() {
        *pceltFetched = cnt;
    }

    return if cnt == celt { S_OK } else { S_FALSE };
}
unsafe extern "system" fn EnumFORMATETC_Skip(iface: *mut IEnumFORMATETC, celt: ULONG) -> HRESULT {
    let mut This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);
    WINE_TRACE!("(%p)->(%ld)\n", This, celt);
    (*This).it = ((*This).it as ULONG).wrapping_add(celt) as UINT as UINT;
    return if (*This).it > (*This).fetc_cnt {
        S_FALSE
    } else {
        S_OK
    };
}

unsafe extern "system" fn EnumFORMATETC_Reset(iface: *mut IEnumFORMATETC) -> HRESULT {
    let mut This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (3 as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 3; // __WINE_DBCL_TRACE
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/urlmon/format.c\0".as_ptr() as *const i8,
            b"EnumFORMATETC_Reset\0".as_ptr() as *const i8,
            128 as i32,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    (*This).it = 0;
    return S_OK;
}

unsafe extern "system" fn EnumFORMATETC_Clone(
    mut iface: *mut IEnumFORMATETC,
    mut ppenum: *mut *mut IEnumFORMATETC,
) -> HRESULT {
    let mut This: *mut EnumFORMATETC = impl_from_IEnumFORMATETC(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ppenum);
    if ppenum.is_null() {
        return E_INVALIDARG;
    }
    *ppenum = EnumFORMATETC_Create((*This).fetc_cnt, (*This).fetc, (*This).it);
    return S_OK;
}

unsafe extern "C" fn EnumFORMATETC_Create(cfmtetc: UINT, rgfmtetc: *const FORMATETC, it: UINT) -> *mut IEnumFORMATETC {
    let ret: *mut EnumFORMATETC = malloc(core::mem::size_of::<EnumFORMATETC>() as size_t) as *mut EnumFORMATETC;

    URLMON_LockModule();

    (*ret).IEnumFORMATETC_iface.lpVtbl = core::ptr::addr_of!(EnumFORMATETCVtbl);
    (*ret).ref_ = 1;
    (*ret).it = it;
    (*ret).fetc_cnt = cfmtetc;

    (*ret).fetc = malloc((cfmtetc as size_t).wrapping_mul(core::mem::size_of::<FORMATETC>() as size_t)) as *mut FORMATETC;
    memcpy(
        (*ret).fetc as *mut ::core::ffi::c_void,
        rgfmtetc as *const ::core::ffi::c_void,
        (cfmtetc as size_t).wrapping_mul(core::mem::size_of::<FORMATETC>() as size_t),
    );

    return core::ptr::addr_of_mut!((*ret).IEnumFORMATETC_iface);
}

#[no_mangle]
pub unsafe extern "system" fn CreateFormatEnumerator(
    mut cfmtetc: UINT,
    mut rgfmtetc: *mut FORMATETC,
    mut ppenumfmtetc: *mut *mut IEnumFORMATETC,
) -> HRESULT {
    WINE_TRACE!("(%d %p %p)\n", cfmtetc, rgfmtetc, ppenumfmtetc);
    if ppenumfmtetc.is_null() {
        return E_INVALIDARG;
    }
    if cfmtetc == 0 {
        return E_FAIL;
    }
    *ppenumfmtetc = EnumFORMATETC_Create(cfmtetc, rgfmtetc, 0);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RegisterFormatEnumerator(
    pBC: LPBC,
    pEFetc: *mut IEnumFORMATETC,
    reserved: DWORD,
) -> HRESULT {
    if reserved != 0 {
        WARN!("reserved != 0\n");
    }

    if pBC.is_null() || pEFetc.is_null() {
        return E_INVALIDARG;
    }

    return IBindCtx_RegisterObjectParam(
        pBC,
        core::ptr::addr_of_mut!(wszEnumFORMATETC) as LPOLESTR,
        pEFetc as *mut IUnknown,
    );
}

#[no_mangle]
pub unsafe extern "system" fn RevokeFormatEnumerator(pbc: LPBC, pEFetc: *mut IEnumFORMATETC) -> HRESULT {
    if pbc.is_null() {
        return E_INVALIDARG;
    }
    return IBindCtx_RevokeObjectParam(pbc as *mut IBindCtx, core::ptr::addr_of_mut!(wszEnumFORMATETC) as LPOLESTR);
}

// COM vtable tables — generated from format.c by vtbl_gen.py
/// format.c:147 `static const IEnumFORMATETCVtbl EnumFORMATETCVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static EnumFORMATETCVtbl: IEnumFORMATETCVtbl = IEnumFORMATETCVtbl {
    QueryInterface: Some(EnumFORMATETC_QueryInterface),
    AddRef: Some(EnumFORMATETC_AddRef),
    Release: Some(EnumFORMATETC_Release),
    Next: Some(EnumFORMATETC_Next),
    Skip: Some(EnumFORMATETC_Skip),
    Reset: Some(EnumFORMATETC_Reset),
    Clone: Some(EnumFORMATETC_Clone),
};
