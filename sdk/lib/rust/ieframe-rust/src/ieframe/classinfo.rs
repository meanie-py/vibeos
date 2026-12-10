use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IProvideClassInfo2(iface: *mut IProvideClassInfo2) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IProvideClassInfo2_iface);
}
unsafe extern "system" fn ProvideClassInfo_QueryInterface(
    iface: *mut IProvideClassInfo2,
    riid: *const GUID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IProvideClassInfo2(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppobj);
}

unsafe extern "system" fn ProvideClassInfo_AddRef(iface: *mut IProvideClassInfo2) -> ULONG {
    let This: *mut WebBrowser = impl_from_IProvideClassInfo2(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn ProvideClassInfo_Release(iface: *mut IProvideClassInfo2) -> ULONG {
    let This: *mut WebBrowser = impl_from_IProvideClassInfo2(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}
unsafe extern "system" fn ProvideClassInfo_GetClassInfo(iface: *mut IProvideClassInfo2, ppTI: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IProvideClassInfo2(iface);
    TRACE!("(%p)->(%p)\n", This, ppTI);
    let mut hres: HRESULT;

    hres = get_typeinfo(if (*This).version > 1 { WebBrowser_tid } else { WebBrowser_V1_tid }, ppTI);
    if ((hres) < 0) {
        return hres;
    }

    ITypeInfo_AddRef(*ppTI);
    return S_OK;
}

unsafe extern "system" fn ProvideClassInfo_GetGUID(
    iface: *mut IProvideClassInfo2,
    dwGuidKind: DWORD,
    pGUID: *mut GUID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IProvideClassInfo2(iface);
    TRACE!("(%p)->(%ld %p)\n", This, dwGuidKind, pGUID);

    if pGUID.is_null() {
        return E_POINTER;
    }

    if dwGuidKind != GUIDKIND_DEFAULT_SOURCE_DISP_IID {
        WARN!("Wrong GUID type: %ld\n", dwGuidKind);
        *pGUID = IID_NULL;
        return E_FAIL;
    }

    memcpy(
        pGUID as *mut core::ffi::c_void,
        if (*This).version == 1 {
            &raw const DIID_DWebBrowserEvents
        } else {
            &raw const DIID_DWebBrowserEvents2
        } as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn WebBrowser_ClassInfo_Init(This: *mut WebBrowser) {
    (*This).IProvideClassInfo2_iface.lpVtbl = core::ptr::addr_of!(ProvideClassInfoVtbl);
}

// COM vtable tables — generated from classinfo.c by vtbl_gen.py
/// classinfo.c:91 `static const IProvideClassInfo2Vtbl ProvideClassInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ProvideClassInfoVtbl: IProvideClassInfo2Vtbl = IProvideClassInfo2Vtbl {
    QueryInterface: Some(ProvideClassInfo_QueryInterface),
    AddRef: Some(ProvideClassInfo_AddRef),
    Release: Some(ProvideClassInfo_Release),
    GetClassInfo: Some(ProvideClassInfo_GetClassInfo),
    GetGUID: Some(ProvideClassInfo_GetGUID),
};
