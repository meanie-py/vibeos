use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct ColorContext {
    pub IWICColorContext_iface: IWICColorContext,
    pub ref_: LONG,
    pub type_: WICColorContextType,
    pub profile: *mut BYTE,
    pub profile_len: UINT,
    pub exif_color_space: UINT,
}

#[allow(non_upper_case_globals)]
const WICColorContextUninitialized: u32 = 0;
#[allow(non_upper_case_globals)]
const WICColorContextExifColorSpace: u32 = 2;

unsafe extern "C" fn impl_from_IWICColorContext(iface: *mut IWICColorContext) -> *mut ColorContext {
    return CONTAINING_RECORD!(iface, ColorContext, IWICColorContext_iface);
}

unsafe extern "system" fn ColorContext_QueryInterface(
    iface: *mut IWICColorContext,
    iid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ColorContext = impl_from_IWICColorContext(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if ((IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid)) != 0)
        || ((IsEqualIID!(core::ptr::addr_of!(IID_IWICColorContext), iid)) != 0)
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICColorContext_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ColorContext_AddRef(iface: *mut IWICColorContext) -> ULONG {
    let This: *mut ColorContext = impl_from_IWICColorContext(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn ColorContext_Release(iface: *mut IWICColorContext) -> ULONG {
    let This: *mut ColorContext = impl_from_IWICColorContext(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        free((*This).profile as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "C" fn load_profile(filename: *const WCHAR, profile: *mut *mut BYTE, len: *mut UINT) -> HRESULT {
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut count: DWORD = 0;
    let mut size: LARGE_INTEGER = core::mem::zeroed();
    let mut ret: BOOL = 0;

    *len = 0;
    *profile = core::ptr::null_mut();
    handle = CreateFileW(filename, GENERIC_READ, 0, core::ptr::null_mut(), OPEN_EXISTING, 0, core::ptr::null_mut());
    if handle == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    if GetFileSizeEx(handle, core::ptr::addr_of_mut!(size)) == 0
    {
        CloseHandle(handle);
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    if size.u.HighPart != 0
    {
        WARN!("file too large\n");
        CloseHandle(handle);
        return E_FAIL;
    }
    *profile = malloc(size.u.LowPart as size_t) as *mut BYTE;
    if (*profile).is_null()
    {
        CloseHandle(handle);
        return E_OUTOFMEMORY;
    }
    ret = ReadFile(handle, *profile as PVOID, size.u.LowPart, core::ptr::addr_of_mut!(count), core::ptr::null_mut());
    CloseHandle(handle);
    if ret == 0 {
        free(*profile as *mut core::ffi::c_void);
        *profile = core::ptr::null_mut();
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    if count != size.u.LowPart {
        free(*profile as *mut core::ffi::c_void);
        *profile = core::ptr::null_mut();
        return E_FAIL;
    }
    *len = count;
    return S_OK;
}
unsafe extern "system" fn ColorContext_InitializeFromFilename(
    mut iface: *mut IWICColorContext,
    mut wzFilename: LPCWSTR,
) -> HRESULT {
    let mut This: *mut ColorContext = impl_from_IWICColorContext(iface);
    let mut profile: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut len: UINT = 0;
    let mut hr: HRESULT = 0;
    TRACE!("(%p,%s)\n", iface, debugstr_w(wzFilename as *const WCHAR));
    if (*This).type_ as core::ffi::c_uint
        != WICColorContextUninitialized as core::ffi::c_int as core::ffi::c_uint
        && (*This).type_ as core::ffi::c_uint
            != WICColorContextProfile as core::ffi::c_int as core::ffi::c_uint
    {
        return WINCODEC_ERR_WRONGSTATE;
    }
    if wzFilename.is_null() {
        return E_INVALIDARG;
    }
    hr = load_profile(wzFilename as *const WCHAR, &raw mut profile, &raw mut len);
    if hr < 0 {
        return hr;
    }
    free((*This).profile as *mut core::ffi::c_void);
    (*This).profile = profile;
    (*This).profile_len = len;
    (*This).type_ = WICColorContextProfile;
    return S_OK;
}
unsafe extern "system" fn ColorContext_InitializeFromMemory(
    iface: *mut IWICColorContext,
    pbBuffer: *const BYTE,
    cbBufferSize: UINT,
) -> HRESULT {
    let This: *mut ColorContext = impl_from_IWICColorContext(iface);
    let mut profile: *mut BYTE = core::ptr::null_mut();

    TRACE!("(%p,%p,%u)\n", iface, pbBuffer, cbBufferSize);

    if (*This).type_ as core::ffi::c_uint != WICColorContextUninitialized as core::ffi::c_uint
        && (*This).type_ as core::ffi::c_uint != WICColorContextProfile as core::ffi::c_uint
    {
        return WINCODEC_ERR_WRONGSTATE;
    }

    profile = malloc(cbBufferSize as usize) as *mut BYTE;
    if profile.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        profile as *mut core::ffi::c_void,
        pbBuffer as *const core::ffi::c_void,
        cbBufferSize as usize,
    );

    free((*This).profile as *mut core::ffi::c_void);
    (*This).profile = profile;
    (*This).profile_len = cbBufferSize;
    (*This).type_ = WICColorContextProfile;

    return S_OK;
}
unsafe extern "system" fn ColorContext_InitializeFromExifColorSpace(
    mut iface: *mut IWICColorContext,
    mut value: UINT,
) -> HRESULT {
    let mut This: *mut ColorContext = impl_from_IWICColorContext(iface);
    TRACE!("(%p,%u)\n", iface, value);
    if (*This).type_ as u32 != WICColorContextUninitialized
        && (*This).type_ as u32 != WICColorContextExifColorSpace
    {
        return WINCODEC_ERR_WRONGSTATE;
    }
    (*This).exif_color_space = value;
    (*This).type_ = WICColorContextExifColorSpace as _;
    return S_OK;
}

unsafe extern "system" fn ColorContext_GetType(
    mut iface: *mut IWICColorContext,
    mut pType: *mut WICColorContextType,
) -> HRESULT {
    let mut This: *mut ColorContext = impl_from_IWICColorContext(iface);
    WINE_TRACE!("(%p,%p)\n", iface, pType);
    if pType.is_null() {
        return E_INVALIDARG;
    }
    *pType = (*This).type_;
    return S_OK;
}

unsafe extern "system" fn ColorContext_GetProfileBytes(
    iface: *mut IWICColorContext,
    cbBuffer: UINT,
    pbBuffer: *mut BYTE,
    pcbActual: *mut UINT,
) -> HRESULT {
    let This: *mut ColorContext = impl_from_IWICColorContext(iface);
    TRACE!("(%p,%u,%p,%p)\n", iface, cbBuffer, pbBuffer, pcbActual);

    if (*This).type_ as u32 != WICColorContextProfile as u32 {
        return WINCODEC_ERR_NOTINITIALIZED;
    }

    if pcbActual.is_null() {
        return E_INVALIDARG;
    }

    if cbBuffer >= (*This).profile_len && !pbBuffer.is_null() {
        memcpy(
            pbBuffer as *mut core::ffi::c_void,
            (*This).profile as *const core::ffi::c_void,
            (*This).profile_len as usize,
        );
    }

    *pcbActual = (*This).profile_len;

    return S_OK;
}

unsafe extern "system" fn ColorContext_GetExifColorSpace(
    iface: *mut IWICColorContext,
    pValue: *mut UINT,
) -> HRESULT {
    let mut This: *mut ColorContext = impl_from_IWICColorContext(iface);

    if pValue.is_null() {
        return E_INVALIDARG;
    }

    *pValue = (*This).exif_color_space;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ColorContext_Create(colorcontext: *mut *mut IWICColorContext) -> HRESULT {
    let mut This: *mut ColorContext = core::ptr::null_mut();

    if colorcontext.is_null() {
        return E_INVALIDARG;
    }

    This = malloc(core::mem::size_of::<ColorContext>() as size_t) as *mut ColorContext;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICColorContext_iface.lpVtbl = core::ptr::addr_of!(ColorContext_Vtbl);
    (*This).ref_ = 1;
    (*This).type_ = 0;
    (*This).profile = core::ptr::null_mut();
    (*This).profile_len = 0;
    (*This).exif_color_space = !0;

    *colorcontext = core::ptr::addr_of_mut!((*This).IWICColorContext_iface);

    return S_OK;
}

// COM vtable tables — generated from colorcontext.c by vtbl_gen.py
/// colorcontext.c:244 `static const IWICColorContextVtbl ColorContext_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ColorContext_Vtbl: IWICColorContextVtbl = IWICColorContextVtbl {
    QueryInterface: Some(ColorContext_QueryInterface),
    AddRef: Some(ColorContext_AddRef),
    Release: Some(ColorContext_Release),
    InitializeFromFilename: Some(ColorContext_InitializeFromFilename),
    InitializeFromMemory: Some(ColorContext_InitializeFromMemory),
    InitializeFromExifColorSpace: Some(ColorContext_InitializeFromExifColorSpace),
    GetType: Some(ColorContext_GetType),
    GetProfileBytes: Some(ColorContext_GetProfileBytes),
    GetExifColorSpace: Some(ColorContext_GetExifColorSpace),
};
