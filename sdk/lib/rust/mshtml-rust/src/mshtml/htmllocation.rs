use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLLocation_iface_tids: [tid_t; 2] = [IHTMLLocation_tid, NULL_tid];

static mut HTMLLocation_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLLocation_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLLocation_iface_tids as *const tid_t,
    }
};

static HTMLLocation_put_hostname_dbg_file: [u8; 0] = [];

static formatW: [WCHAR; 3] = [0x0025u16, 0x0075, 0x0000];
unsafe extern "C" fn get_url(mut This: *mut HTMLLocation, mut ret: *mut *const WCHAR) -> HRESULT {
    if (*This).window.is_null()
        || (*(*This).window).base.outer_window.is_null()
        || (*(*(*This).window).base.outer_window).url.is_null()
    {
        return E_NOTIMPL;
    }

    *ret = (*(*(*This).window).base.outer_window).url as *const WCHAR;
    return S_OK;
}

unsafe extern "C" fn get_uri(This: *mut HTMLLocation) -> *mut IUri {
    if (*This).window.is_null() || (*(*This).window).base.outer_window.is_null() {
        return core::ptr::null_mut();
    }
    return (*(*(*This).window).base.outer_window).uri;
}

unsafe extern "C" fn get_url_components(This: *mut HTMLLocation, url: *mut URL_COMPONENTSW) -> HRESULT {
    let mut doc_url: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hres: HRESULT = 0;
    hres = get_url(This, core::ptr::addr_of_mut!(doc_url));
    if hres < 0 {
        return hres;
    }
    if InternetCrackUrlW(
        doc_url as LPCWSTR,
        0 as DWORD,
        0 as DWORD,
        url as LPURL_COMPONENTSW,
    ) == 0
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmllocation.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"get_url_components\0" as *const u8 as *const ::core::ffi::c_char,
                49 as ::core::ffi::c_int,
                b"InternetCrackUrlW failed: 0x%08x\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                GetLastError(),
            );
        }
        SetLastError(0 as DWORD);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLLocation(
    iface: *mut IHTMLLocation,
) -> *mut HTMLLocation {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLocation, IHTMLLocation_iface)) as *mut HTMLLocation
}

unsafe extern "system" fn HTMLLocation_QueryInterface(iface: *mut IHTMLLocation, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLLocation_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLLocation), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLLocation_iface) as *mut core::ffi::c_void;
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
unsafe extern "system" fn HTMLLocation_AddRef(iface: *mut IHTMLLocation) -> ULONG {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLLocation_Release(iface: *mut IHTMLLocation) -> ULONG {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).window.is_null() {
            (*(*This).window).location = core::ptr::null_mut();
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLLocation_GetTypeInfoCount(iface: *mut IHTMLLocation, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLLocation_GetTypeInfo(
    iface: *mut IHTMLLocation,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLLocation_GetIDsOfNames(
    iface: *mut IHTMLLocation,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLLocation_Invoke(
    iface: *mut IHTMLLocation,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn HTMLLocation_put_href(iface: *mut IHTMLLocation, v: BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);

    if (*This).window.is_null() || (*(*This).window).base.outer_window.is_null() {
        return E_FAIL;
    }

    return navigate_url(
        (*(*This).window).base.outer_window,
        v,
        (*(*(*This).window).base.outer_window).uri,
        BINDING_NAVIGATED as DWORD,
    );
}

unsafe extern "system" fn HTMLLocation_get_href(iface: *mut IHTMLLocation, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut url: URL_COMPONENTSW = core::mem::zeroed();
    url.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    let mut buf: *mut WCHAR = core::ptr::null_mut();
    let mut url_path: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut ret: HRESULT = 0;
    let mut len: DWORD = 0;
    let mut i: i32;

    if p.is_null() {
        return E_POINTER;
    }

    url.dwSchemeLength = 1;
    url.dwHostNameLength = 1;
    url.dwUrlPathLength = 1;
    url.dwExtraInfoLength = 1;
    hres = get_url_components(This, core::ptr::addr_of_mut!(url));
    if hres < 0 {
        return hres;
    }

    'quit: {
        match url.nScheme as i32 {
            INTERNET_SCHEME_FILE => {
                /* prepend a slash */
                url_path = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    (url.dwUrlPathLength.wrapping_add(1) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                ) as *mut WCHAR;
                if url_path.is_null() {
                    return E_OUTOFMEMORY;
                }
                *url_path.offset(0 as isize) = '/' as i32 as WCHAR;
                memcpy(
                    url_path.offset(1 as isize) as *mut core::ffi::c_void,
                    url.lpszUrlPath as *const core::ffi::c_void,
                    (url.dwUrlPathLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                );
                url.lpszUrlPath = url_path as LPWSTR;
                url.dwUrlPathLength = url.dwUrlPathLength.wrapping_add(1);
            }

            INTERNET_SCHEME_HTTP | INTERNET_SCHEME_HTTPS | INTERNET_SCHEME_FTP => {
                if url.dwUrlPathLength == 0 {
                    /* add a slash if it's blank */
                    url.lpszUrlPath = HeapAlloc(
                        GetProcessHeap(),
                        0,
                        (1 as SIZE_T)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                    ) as LPWSTR;
                    url_path = url.lpszUrlPath as *mut WCHAR;
                    if url.lpszUrlPath.is_null() {
                        return E_OUTOFMEMORY;
                    }
                    *url.lpszUrlPath.offset(0 as isize) = '/' as i32 as WCHAR;
                    url.dwUrlPathLength = 1;
                }
            }

            _ => {}
        }

        /* replace \ with / */
        i = 0;
        while (i as DWORD) < url.dwUrlPathLength {
            if *url.lpszUrlPath.offset(i as isize) as i32 == '\\' as i32 {
                *url.lpszUrlPath.offset(i as isize) = '/' as i32 as WCHAR;
            }
            i += 1;
        }

        if InternetCreateUrlW(
            core::ptr::addr_of_mut!(url),
            ICU_ESCAPE,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(len),
        ) != 0
        {
            /* InternetCreateUrl succeeded with NULL buffer? */
            ret = E_FAIL;
            break 'quit;
        }

        if GetLastError() != ERROR_INSUFFICIENT_BUFFER {
            /* InternetCreateUrl failed with error */
            SetLastError(0);
            ret = E_FAIL;
            break 'quit;
        }
        SetLastError(0);

        buf = HeapAlloc(
            GetProcessHeap(),
            0,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if buf.is_null() {
            ret = E_OUTOFMEMORY;
            break 'quit;
        }

        if InternetCreateUrlW(
            core::ptr::addr_of_mut!(url),
            ICU_ESCAPE,
            buf,
            core::ptr::addr_of_mut!(len),
        ) == 0
        {
            /* InternetCreateUrl failed with error */
            SetLastError(0);
            ret = E_FAIL;
            break 'quit;
        }

        *p = SysAllocStringLen(buf, len as UINT);
        if (*p).is_null() {
            ret = E_OUTOFMEMORY;
            break 'quit;
        }

        ret = S_OK;
    }

    // cleanup:
    HeapFree(GetProcessHeap(), 0, buf as PVOID);
    HeapFree(GetProcessHeap(), 0, url_path as PVOID);

    return ret;
}

unsafe extern "system" fn HTMLLocation_put_protocol(iface: *mut IHTMLLocation, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if (*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0".as_ptr() as *const i8,
            b"HTMLLocation_put_protocol\0".as_ptr() as *const i8,
            259i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_get_protocol(iface: *mut IHTMLLocation, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut protocol: BSTR = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut len: u32;
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if p.is_null() {
        return E_POINTER;
    }

    uri = get_uri(This);
    if uri.is_null() {
        return E_NOTIMPL;
    }

    hres = IUri_GetSchemeName(uri, core::ptr::addr_of_mut!(protocol));
    if hres < 0 {
        return hres;
    }
    if hres == S_FALSE {
        SysFreeString(protocol);
        *p = core::ptr::null_mut();
        return S_OK;
    }

    len = SysStringLen(protocol);
    ret = SysAllocStringLen(protocol as *const OLECHAR, (len as UINT).wrapping_add(1));
    SysFreeString(protocol);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    *ret.add(len as usize) = ':' as OLECHAR;
    *p = ret;
    return S_OK;
}

unsafe extern "system" fn HTMLLocation_put_host(iface: *mut IHTMLLocation, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_put_host\0" as *const u8 as *const ::core::ffi::c_char,
            304 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_get_host(iface: *mut IHTMLLocation, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut url: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: core::mem::size_of::<URL_COMPONENTSW>() as DWORD,
        lpszScheme: core::ptr::null_mut::<WCHAR>(),
        dwSchemeLength: 0,
        nScheme: INTERNET_SCHEME_DEFAULT,
        lpszHostName: core::ptr::null_mut::<WCHAR>(),
        dwHostNameLength: 0,
        nPort: 0,
        lpszUserName: core::ptr::null_mut::<WCHAR>(),
        dwUserNameLength: 0,
        lpszPassword: core::ptr::null_mut::<WCHAR>(),
        dwPasswordLength: 0,
        lpszUrlPath: core::ptr::null_mut::<WCHAR>(),
        dwUrlPathLength: 0,
        lpszExtraInfo: core::ptr::null_mut::<WCHAR>(),
        dwExtraInfoLength: 0,
    };
    let mut hres: HRESULT = 0;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_get_host\0" as *const u8 as *const ::core::ffi::c_char,
            314 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }

    if p.is_null() {
        return E_POINTER;
    }

    url.dwHostNameLength = 1;
    hres = get_url_components(This, core::ptr::addr_of_mut!(url));
    if hres < 0 {
        return hres;
    }

    if url.dwHostNameLength == 0 {
        *p = core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }

    if url.nPort != 0 {
        /* <hostname>:<port> */
        let format: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
        let mut len: DWORD = url.dwHostNameLength + 1 + 5;
        let mut buf: *mut WCHAR;

        buf = SysAllocStringLen(core::ptr::null(), len as UINT);
        *p = buf;
        memcpy(
            buf as *mut ::core::ffi::c_void,
            url.lpszHostName as *const ::core::ffi::c_void,
            (url.dwHostNameLength as usize) * core::mem::size_of::<WCHAR>(),
        );
        *buf.offset(url.dwHostNameLength as isize) = ':' as WCHAR;
        snprintfW(
            buf.offset(url.dwHostNameLength as isize + 1 as isize),
            6,
            format.as_ptr(),
            url.nPort as ::core::ffi::c_int,
        );
    } else {
        *p = SysAllocStringLen(url.lpszHostName, url.dwHostNameLength as UINT);
    }

    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLLocation_put_hostname(
    mut iface: *mut IHTMLLocation,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const i8,
            b"HTMLLocation_put_hostname\0" as *const u8 as *const i8,
            350 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_get_hostname(
    mut iface: *mut IHTMLLocation,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut hostname: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_get_hostname\0" as *const u8 as *const ::core::ffi::c_char,
            361 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    uri = get_uri(This);
    if uri.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmllocation.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLLocation_get_hostname\0" as *const u8
                    as *const ::core::ffi::c_char,
                367 as ::core::ffi::c_int,
                b"No current URI\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_NOTIMPL;
    }
    hres = IUri_GetHost(uri, core::ptr::addr_of_mut!(hostname));
    if hres == S_OK {
        *p = hostname;
    } else if hres == S_FALSE {
        SysFreeString(hostname);
        *p = core::ptr::null_mut::<OLECHAR>();
    } else {
        return hres;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLLocation_put_port(iface: *mut IHTMLLocation, v: BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0".as_ptr() as *const i8,
            b"HTMLLocation_put_port\0".as_ptr() as *const i8,
            387i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_get_port(iface: *mut IHTMLLocation, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut port: DWORD = 0;
    let mut uri: *mut IUri;
    let mut hres: HRESULT;

    if p.is_null() {
        return E_POINTER;
    }

    uri = get_uri(This);
    if uri.is_null() {
        return E_NOTIMPL;
    }

    hres = IUri_GetPort(uri, core::ptr::addr_of_mut!(port));
    if hres < 0 {
        return hres;
    }

    if hres == S_OK {
        let mut buf: [WCHAR; 12] = [0; 12];

        sprintfW(buf.as_mut_ptr(), formatW.as_ptr(), port);
        *p = SysAllocString(buf.as_ptr());
    } else {
        *p = SysAllocStringLen(core::ptr::null(), 0);
    }

    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLLocation_put_pathname(
    mut iface: *mut IHTMLLocation,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const i8,
            b"HTMLLocation_put_pathname\0" as *const u8 as *const i8,
            430 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_get_pathname(iface: *mut IHTMLLocation, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut url: URL_COMPONENTSW = core::mem::zeroed();
    url.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    let mut hres: HRESULT;

    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const i8,
            b"HTMLLocation_get_pathname\0" as *const u8 as *const i8,
            440 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }

    if p.is_null() {
        return E_POINTER;
    }

    url.dwUrlPathLength = 1 as DWORD;
    url.dwExtraInfoLength = 1 as DWORD;
    hres = get_url_components(This, core::ptr::addr_of_mut!(url));
    if hres < 0 as HRESULT {
        return hres;
    }

    if url.dwUrlPathLength != 0
        && *url.lpszUrlPath.offset(0 as isize) as i32 == '/' as i32
    {
        *p = SysAllocStringLen(
            url.lpszUrlPath.offset(1 as isize) as *const OLECHAR,
            (url.dwUrlPathLength as UINT).wrapping_sub(1 as UINT),
        );
    } else {
        *p = SysAllocStringLen(
            url.lpszUrlPath as *const OLECHAR,
            url.dwUrlPathLength as UINT,
        );
    }

    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLLocation_put_search(
    mut iface: *mut IHTMLLocation,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_put_search\0" as *const u8 as *const ::core::ffi::c_char,
            464 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_get_search(
    iface: *mut IHTMLLocation,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut query: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_get_search\0" as *const u8 as *const ::core::ffi::c_char,
            475 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    uri = get_uri(This);
    if uri.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmllocation.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLLocation_get_search\0" as *const u8 as *const ::core::ffi::c_char,
                481 as ::core::ffi::c_int,
                b"No current URI\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_NOTIMPL;
    }
    hres = IUri_GetQuery(uri, &raw mut query);
    if hres == S_OK {
        *p = query;
    } else if hres == S_FALSE {
        SysFreeString(query);
        *p = core::ptr::null_mut::<OLECHAR>();
    } else {
        return hres;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLLocation_put_hash(iface: *mut IHTMLLocation, v: BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);

    if (*This).window.is_null() || (*(*This).window).base.outer_window.is_null() {
        return E_FAIL;
    }

    return navigate_url(
        (*(*This).window).base.outer_window,
        v,
        (*(*(*This).window).base.outer_window).uri,
        0,
    );
}

unsafe extern "system" fn HTMLLocation_get_hash(
    iface: *mut IHTMLLocation,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    let mut hash: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const i8,
            b"HTMLLocation_get_hash\0" as *const u8 as *const i8,
            519 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    uri = get_uri(This);
    if uri.is_null() {
        if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmllocation.c\0"
                    as *const u8 as *const i8,
                b"HTMLLocation_get_hash\0" as *const u8 as *const i8,
                525 as i32,
                b"No current URI\n\0" as *const u8 as *const i8,
            );
        }
        return E_NOTIMPL;
    }
    hres = IUri_GetFragment(uri, core::ptr::addr_of_mut!(hash));
    if hres == S_OK {
        *p = hash;
    } else if hres == S_FALSE {
        SysFreeString(hash);
        *p = core::ptr::null_mut::<OLECHAR>();
    } else {
        return hres;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLLocation_reload(
    mut iface: *mut IHTMLLocation,
    mut flag: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_reload\0" as *const u8 as *const ::core::ffi::c_char,
            545 as ::core::ffi::c_int,
            b"(%p)->(%x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            flag as ::core::ffi::c_int,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLocation_replace(iface: *mut IHTMLLocation, bstr: BSTR) -> HRESULT {
    let This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);

    if (*This).window.is_null() || (*(*This).window).base.outer_window.is_null() {
        return E_FAIL;
    }

    return navigate_url(
        (*(*This).window).base.outer_window,
        bstr,
        (*(*(*This).window).base.outer_window).uri,
        (BINDING_NAVIGATED | BINDING_REPLACE) as DWORD,
    );
}
unsafe extern "system" fn HTMLLocation_assign(mut iface: *mut IHTMLLocation, mut bstr: BSTR) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllocation.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLocation_assign\0" as *const u8 as *const ::core::ffi::c_char,
            567 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstr as *const WCHAR),
        );
    }
    return IHTMLLocation_put_href(iface, bstr);
}

unsafe extern "system" fn HTMLLocation_toString(iface: *mut IHTMLLocation, String: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLLocation = impl_from_IHTMLLocation(iface);

    return IHTMLLocation_get_href(core::ptr::addr_of_mut!((*This).IHTMLLocation_iface), String);
}

#[no_mangle]
pub unsafe extern "C" fn HTMLLocation_Create(window: *mut HTMLInnerWindow, ret: *mut *mut HTMLLocation) -> HRESULT {
    let mut location: *mut HTMLLocation = core::ptr::null_mut();

    location = heap_alloc(core::mem::size_of::<HTMLLocation>() as size_t) as *mut HTMLLocation;
    if location.is_null() {
        return E_OUTOFMEMORY;
    }

    (*location).IHTMLLocation_iface.lpVtbl = core::ptr::addr_of!(HTMLLocationVtbl);
    (*location).ref_ = 1;
    (*location).window = window;

    init_dispex(
        core::ptr::addr_of_mut!((*location).dispex),
        core::ptr::addr_of_mut!((*location).IHTMLLocation_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLLocation_dispex),
    );

    *ret = location;
    return S_OK;
}

// COM vtable tables — generated from htmllocation.c by vtbl_gen.py
/// htmllocation.c:580 `static const IHTMLLocationVtbl HTMLLocationVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLLocationVtbl: IHTMLLocationVtbl = IHTMLLocationVtbl {
    QueryInterface: Some(HTMLLocation_QueryInterface),
    AddRef: Some(HTMLLocation_AddRef),
    Release: Some(HTMLLocation_Release),
    GetTypeInfoCount: Some(HTMLLocation_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLLocation_GetTypeInfo),
    GetIDsOfNames: Some(HTMLLocation_GetIDsOfNames),
    Invoke: Some(HTMLLocation_Invoke),
    put_href: Some(HTMLLocation_put_href),
    get_href: Some(HTMLLocation_get_href),
    put_protocol: Some(HTMLLocation_put_protocol),
    get_protocol: Some(HTMLLocation_get_protocol),
    put_host: Some(HTMLLocation_put_host),
    get_host: Some(HTMLLocation_get_host),
    put_hostname: Some(HTMLLocation_put_hostname),
    get_hostname: Some(HTMLLocation_get_hostname),
    put_port: Some(HTMLLocation_put_port),
    get_port: Some(HTMLLocation_get_port),
    put_pathname: Some(HTMLLocation_put_pathname),
    get_pathname: Some(HTMLLocation_get_pathname),
    put_search: Some(HTMLLocation_put_search),
    get_search: Some(HTMLLocation_get_search),
    put_hash: Some(HTMLLocation_put_hash),
    get_hash: Some(HTMLLocation_get_hash),
    reload: Some(HTMLLocation_reload),
    replace: Some(HTMLLocation_replace),
    assign: Some(HTMLLocation_assign),
    toString: Some(HTMLLocation_toString),
};
