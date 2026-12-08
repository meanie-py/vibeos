use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLScreen_iface_tids: [tid_t; 2] = [IHTMLScreen_tid, NULL_tid];

static mut HTMLScreen_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLScreen_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLScreen_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLScreen {
    pub dispex: DispatchEx,
    pub IHTMLScreen_iface: IHTMLScreen,
    pub ref_: LONG,
}

unsafe extern "system" fn HTMLScreen_QueryInterface(iface: *mut IHTMLScreen, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLScreen_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLScreen), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLScreen_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLScreen_AddRef(iface: *mut IHTMLScreen) -> ULONG {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    if (*__wine_dbch___default).flags as i32
        & (1i32 << __WINE_DBCL_TRACE as i32)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscreen.c\0"
                as *const u8 as *const i8,
            b"HTMLScreen_AddRef\0" as *const u8 as *const i8,
            60i32,
            b"(%p) ref=%d\n\0" as *const u8 as *const i8,
            This,
            ref_0,
        );
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLScreen_Release(iface: *mut IHTMLScreen) -> ULONG {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn HTMLScreen_GetTypeInfoCount(iface: *mut IHTMLScreen, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLScreen_GetTypeInfo(iface: *mut IHTMLScreen, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLScreen_GetIDsOfNames(iface: *mut IHTMLScreen, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLScreen_Invoke(iface: *mut IHTMLScreen, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    return IDispatchEx_Invoke(&raw mut (*This).dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLScreen_get_colorDepth(
    mut iface: *mut IHTMLScreen,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscreen.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLScreen_get_colorDepth\0" as *const u8 as *const ::core::ffi::c_char,
            114 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    *p = GetDeviceCaps(get_display_dc(), BITSPIXEL) as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLScreen_put_bufferDepth(iface: *mut IHTMLScreen, v: LONG) -> HRESULT {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScreen_get_bufferDepth(iface: *mut IHTMLScreen, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScreen_get_width(iface: *mut IHTMLScreen, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);

    *p = GetDeviceCaps(get_display_dc(), HORZRES) as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLScreen_get_height(iface: *mut IHTMLScreen, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);

    *p = GetDeviceCaps(get_display_dc(), VERTRES) as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLScreen_put_updateInterval(iface: *mut IHTMLScreen, v: LONG) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    TRACE!("(%p)->(%d)\n", This, v);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScreen_get_updateInterval(iface: *mut IHTMLScreen, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscreen.c\0"
                as *const u8 as *const i8,
            b"HTMLScreen_get_updateInterval\0" as *const u8 as *const i8,
            164i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScreen_get_availHeight(iface: *mut IHTMLScreen, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    let mut work_area: RECT = core::mem::zeroed();
    if SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        core::ptr::addr_of_mut!(work_area) as PVOID,
        0,
    ) == 0
    {
        return E_FAIL;
    }
    *p = work_area.bottom - work_area.top;
    return S_OK;
}

unsafe extern "system" fn HTMLScreen_get_availWidth(iface: *mut IHTMLScreen, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    let mut work_area: RECT = core::mem::zeroed();

    if SystemParametersInfoW(SPI_GETWORKAREA as UINT, 0 as UINT, core::ptr::addr_of_mut!(work_area) as PVOID, 0 as UINT) == 0 {
        return E_FAIL;
    }

    *p = work_area.right - work_area.left;
    return S_OK;
}
unsafe extern "system" fn HTMLScreen_get_fontSmoothingEnabled(
    mut iface: *mut IHTMLScreen,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLScreen = impl_from_IHTMLScreen(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscreen.c\0"
                as *const u8 as *const i8,
            b"HTMLScreen_get_fontSmoothingEnabled\0" as *const u8 as *const i8,
            199 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLScreen_Create(ret: *mut *mut IHTMLScreen) -> HRESULT {
    let mut screen: *mut HTMLScreen;

    screen = heap_alloc_zero(core::mem::size_of::<HTMLScreen>() as size_t) as *mut HTMLScreen;
    if screen.is_null() {
        return E_OUTOFMEMORY;
    }

    (*screen).IHTMLScreen_iface.lpVtbl = core::ptr::addr_of!(HTMLSreenVtbl);
    (*screen).ref_ = 1 as LONG;

    init_dispex(
        core::ptr::addr_of_mut!((*screen).dispex),
        core::ptr::addr_of_mut!((*screen).IHTMLScreen_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLScreen_dispex),
    );

    *ret = core::ptr::addr_of_mut!((*screen).IHTMLScreen_iface);
    return S_OK;
}

// COM vtable tables — generated from htmlscreen.c by vtbl_gen.py
/// htmlscreen.c:203 `static const IHTMLScreenVtbl HTMLSreenVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLSreenVtbl: IHTMLScreenVtbl = IHTMLScreenVtbl {
    QueryInterface: Some(HTMLScreen_QueryInterface),
    AddRef: Some(HTMLScreen_AddRef),
    Release: Some(HTMLScreen_Release),
    GetTypeInfoCount: Some(HTMLScreen_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLScreen_GetTypeInfo),
    GetIDsOfNames: Some(HTMLScreen_GetIDsOfNames),
    Invoke: Some(HTMLScreen_Invoke),
    get_colorDepth: Some(HTMLScreen_get_colorDepth),
    put_bufferDepth: Some(HTMLScreen_put_bufferDepth),
    get_bufferDepth: Some(HTMLScreen_get_bufferDepth),
    get_width: Some(HTMLScreen_get_width),
    get_height: Some(HTMLScreen_get_height),
    put_updateInterval: Some(HTMLScreen_put_updateInterval),
    get_updateInterval: Some(HTMLScreen_get_updateInterval),
    get_availHeight: Some(HTMLScreen_get_availHeight),
    get_availWidth: Some(HTMLScreen_get_availWidth),
    get_fontSmoothingEnabled: Some(HTMLScreen_get_fontSmoothingEnabled),
};
