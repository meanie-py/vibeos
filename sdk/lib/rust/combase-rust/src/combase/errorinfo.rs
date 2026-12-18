use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct error_info {
    pub IErrorInfo_iface: IErrorInfo,
    pub ICreateErrorInfo_iface: ICreateErrorInfo,
    pub ISupportErrorInfo_iface: ISupportErrorInfo,
    pub refcount: LONG,

    pub guid: GUID,
    pub source: *mut WCHAR,
    pub description: *mut WCHAR,
    pub help_file: *mut WCHAR,
    pub help_context: DWORD,
}

pub type Perror_info = *mut error_info;

pub const COBJMACROS: u32 = 1;
pub const WINOLEAUTAPI: u32 = 0;

unsafe extern "C" fn impl_from_IErrorInfo(iface: *mut IErrorInfo) -> *mut error_info {
    return CONTAINING_RECORD!(iface, error_info, IErrorInfo_iface);
}

unsafe extern "C" fn impl_from_ICreateErrorInfo(iface: *mut ICreateErrorInfo) -> *mut error_info {
    return CONTAINING_RECORD!(iface, error_info, ICreateErrorInfo_iface);
}

unsafe extern "C" fn impl_from_ISupportErrorInfo(iface: *mut ISupportErrorInfo) -> *mut error_info {
    return CONTAINING_RECORD!(iface, error_info, ISupportErrorInfo_iface);
}

unsafe extern "system" fn errorinfo_QueryInterface(iface: *mut IErrorInfo, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 || IsEqualIID!(riid, &raw const IID_IErrorInfo) != 0 {
        *obj = &raw mut (*error_info).IErrorInfo_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_ICreateErrorInfo) != 0 {
        *obj = &raw mut (*error_info).ICreateErrorInfo_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_ISupportErrorInfo) != 0 {
        *obj = &raw mut (*error_info).ISupportErrorInfo_iface as *mut core::ffi::c_void;
    }

    if !(*obj).is_null() {
        IUnknown_AddRef(*obj as *mut IUnknown);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn errorinfo_AddRef(iface: *mut IErrorInfo) -> ULONG {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*error_info).refcount as *mut ::core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn errorinfo_Release(iface: *mut IErrorInfo) -> ULONG {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*error_info).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        free((*error_info).source as *mut ::core::ffi::c_void);
        free((*error_info).description as *mut ::core::ffi::c_void);
        free((*error_info).help_file as *mut ::core::ffi::c_void);
        free(error_info as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn errorinfo_GetGUID(iface: *mut IErrorInfo, guid: *mut GUID) -> HRESULT {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);

    if guid.is_null() {
        return E_INVALIDARG;
    }
    *guid = (*error_info).guid;
    return S_OK;
}

unsafe extern "system" fn errorinfo_GetSource(iface: *mut IErrorInfo, source: *mut BSTR) -> HRESULT {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);

    if source.is_null() {
        return E_INVALIDARG;
    }
    *source = SysAllocString((*error_info).source);
    return S_OK;
}
unsafe extern "system" fn errorinfo_GetDescription(iface: *mut IErrorInfo, description: *mut BSTR) -> HRESULT {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);
    if !description.is_null() {
    } else {
        return E_INVALIDARG;
    }
    *description = SysAllocString((*error_info).description);
    return S_OK;
}

unsafe extern "system" fn errorinfo_GetHelpFile(iface: *mut IErrorInfo, helpfile: *mut BSTR) -> HRESULT {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);

    if helpfile.is_null() {
        return E_INVALIDARG;
    }
    *helpfile = SysAllocString((*error_info).help_file);
    return S_OK;
}

unsafe extern "system" fn errorinfo_GetHelpContext(iface: *mut IErrorInfo, help_context: *mut DWORD) -> HRESULT {
    let error_info: *mut error_info = impl_from_IErrorInfo(iface);

    if help_context.is_null() {
        return E_INVALIDARG;
    }
    *help_context = (*error_info).help_context;

    return S_OK;
}

unsafe extern "system" fn create_errorinfo_QueryInterface(
    iface: *mut ICreateErrorInfo,
    riid: *const GUID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);
    return IErrorInfo_QueryInterface(core::ptr::addr_of_mut!((*error_info).IErrorInfo_iface), riid, obj);
}

unsafe extern "system" fn create_errorinfo_AddRef(iface: *mut ICreateErrorInfo) -> ULONG {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);
    return IErrorInfo_AddRef(core::ptr::addr_of_mut!((*error_info).IErrorInfo_iface));
}

unsafe extern "system" fn create_errorinfo_Release(iface: *mut ICreateErrorInfo) -> ULONG {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);
    return IErrorInfo_Release(core::ptr::addr_of_mut!((*error_info).IErrorInfo_iface));
}

unsafe extern "system" fn create_errorinfo_SetGUID(iface: *mut ICreateErrorInfo, guid: REFGUID) -> HRESULT {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);

    (*error_info).guid = *guid;

    S_OK
}

unsafe extern "system" fn create_errorinfo_SetSource(iface: *mut ICreateErrorInfo, source: LPOLESTR) -> HRESULT {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);

    free((*error_info).source as *mut core::ffi::c_void);
    (*error_info).source = wcsdup(source as *const WCHAR) as *mut WCHAR;

    return S_OK;
}

unsafe extern "system" fn create_errorinfo_SetDescription(iface: *mut ICreateErrorInfo, description: LPOLESTR) -> HRESULT {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);

    free((*error_info).description as *mut core::ffi::c_void);
    (*error_info).description = wcsdup(description as *const WCHAR) as *mut WCHAR;

    return S_OK;
}
unsafe extern "system" fn create_errorinfo_SetHelpFile(iface: *mut ICreateErrorInfo, helpfile: LPOLESTR) -> HRESULT {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);

    free((*error_info).help_file as *mut core::ffi::c_void);
    (*error_info).help_file = wcsdup(helpfile as *const WCHAR) as *mut WCHAR;

    S_OK
}
unsafe extern "system" fn create_errorinfo_SetHelpContext(iface: *mut ICreateErrorInfo, help_context: DWORD) -> HRESULT {
    let error_info: *mut error_info = impl_from_ICreateErrorInfo(iface);

    (*error_info).help_context = help_context;

    return S_OK;
}

unsafe extern "system" fn support_errorinfo_QueryInterface(
    iface: *mut ISupportErrorInfo,
    riid: *const GUID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let error_info: *mut error_info = impl_from_ISupportErrorInfo(iface);
    return IErrorInfo_QueryInterface(core::ptr::addr_of_mut!((*error_info).IErrorInfo_iface), riid, obj);
}

unsafe extern "system" fn support_errorinfo_AddRef(iface: *mut ISupportErrorInfo) -> ULONG {
    let error_info: *mut error_info = impl_from_ISupportErrorInfo(iface);
    return IErrorInfo_AddRef(core::ptr::addr_of_mut!((*error_info).IErrorInfo_iface));
}
unsafe extern "system" fn support_errorinfo_Release(iface: *mut ISupportErrorInfo) -> ULONG {
    let error_info: *mut error_info = impl_from_ISupportErrorInfo(iface);
    return IErrorInfo_Release(core::ptr::addr_of_mut!((*error_info).IErrorInfo_iface));
}

unsafe extern "system" fn support_errorinfo_InterfaceSupportsErrorInfo(iface: *mut ISupportErrorInfo, riid: REFIID) -> HRESULT {
    let error_info: *mut error_info = impl_from_ISupportErrorInfo(iface);

    if IsEqualIID!(riid, &raw mut (*error_info).guid) != 0 { S_OK } else { S_FALSE }
}

#[no_mangle]
pub unsafe extern "system" fn CreateErrorInfo(ret: *mut *mut ICreateErrorInfo) -> HRESULT {
    let mut error_info: *mut error_info = core::ptr::null_mut::<error_info>();

    if ret.is_null() { return E_INVALIDARG; }

    error_info = malloc(core::mem::size_of::<error_info>() as size_t) as *mut error_info;
    if error_info.is_null() {
        return E_OUTOFMEMORY;
    }

    (*error_info).IErrorInfo_iface.lpVtbl = &raw const errorinfo_vtbl;
    (*error_info).ICreateErrorInfo_iface.lpVtbl = &raw const create_errorinfo_vtbl;
    (*error_info).ISupportErrorInfo_iface.lpVtbl = &raw const support_errorinfo_vtbl;
    (*error_info).refcount = 1;
    (*error_info).source = core::ptr::null_mut::<WCHAR>();
    (*error_info).description = core::ptr::null_mut::<WCHAR>();
    (*error_info).help_file = core::ptr::null_mut::<WCHAR>();
    (*error_info).help_context = 0;

    *ret = &raw mut (*error_info).ICreateErrorInfo_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn GetErrorInfo(reserved: ULONG, error_info: *mut *mut IErrorInfo) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut hr: HRESULT;

    if reserved != 0 || error_info.is_null() {
        return E_INVALIDARG;
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if (*tlsdata).errorinfo.is_null() {
        *error_info = core::ptr::null_mut();
        return S_FALSE;
    }

    *error_info = (*tlsdata).errorinfo;
    (*tlsdata).errorinfo = core::ptr::null_mut();

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn SetErrorInfo(reserved: ULONG, error_info: *mut IErrorInfo) -> HRESULT {
    let mut tlsdata: *mut tlsdata = core::ptr::null_mut();
    let mut hr: HRESULT;

    if reserved != 0 {
        return E_INVALIDARG;
    }

    hr = com_get_tlsdata(&mut tlsdata);
    if hr < 0 {
        return hr;
    }

    if !(*tlsdata).errorinfo.is_null() {
        IErrorInfo_Release((*tlsdata).errorinfo);
    }

    (*tlsdata).errorinfo = error_info;
    if !error_info.is_null() {
        IErrorInfo_AddRef(error_info);
    }

    return S_OK;
}

// COM vtable tables — generated from errorinfo.c by vtbl_gen.py
/// errorinfo.c:180 `static const IErrorInfoVtbl errorinfo_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static errorinfo_vtbl: IErrorInfoVtbl = IErrorInfoVtbl {
    QueryInterface: Some(errorinfo_QueryInterface),
    AddRef: Some(errorinfo_AddRef),
    Release: Some(errorinfo_Release),
    GetGUID: Some(errorinfo_GetGUID),
    GetSource: Some(errorinfo_GetSource),
    GetDescription: Some(errorinfo_GetDescription),
    GetHelpFile: Some(errorinfo_GetHelpFile),
    GetHelpContext: Some(errorinfo_GetHelpContext),
};

/// errorinfo.c:268 `static const ICreateErrorInfoVtbl create_errorinfo_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static create_errorinfo_vtbl: ICreateErrorInfoVtbl = ICreateErrorInfoVtbl {
    QueryInterface: Some(create_errorinfo_QueryInterface),
    AddRef: Some(create_errorinfo_AddRef),
    Release: Some(create_errorinfo_Release),
    SetGUID: Some(create_errorinfo_SetGUID),
    SetSource: Some(create_errorinfo_SetSource),
    SetDescription: Some(create_errorinfo_SetDescription),
    SetHelpFile: Some(create_errorinfo_SetHelpFile),
    SetHelpContext: Some(create_errorinfo_SetHelpContext),
};

/// errorinfo.c:307 `static const ISupportErrorInfoVtbl support_errorinfo_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static support_errorinfo_vtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(support_errorinfo_QueryInterface),
    AddRef: Some(support_errorinfo_AddRef),
    Release: Some(support_errorinfo_Release),
    InterfaceSupportsErrorInfo: Some(support_errorinfo_InterfaceSupportsErrorInfo),
};
