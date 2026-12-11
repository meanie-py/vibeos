use crate::msxml3::xmldoc::bsc;
use crate::msxml3::domdoc::dom_document_create;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use ntdll_sys::nt::*;
pub static RUSTCONV_WSTR_3830889FE8BF: [u16; 16] = [
    0x0058u16, 0x004D, 0x004C, 0x0042, 0x0075, 0x0066, 0x0066, 0x0065, 0x0072, 0x0053,
    0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0000,
];
pub static RUSTCONV_WSTR_6180B43F8800: [u16; 14] = [
    0x0058u16, 0x0053, 0x004C, 0x0050, 0x0061, 0x0072, 0x0061, 0x006D, 0x0065, 0x0074,
    0x0065, 0x0072, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_7F8358217CC3: [u16; 6] = [0x0058u16, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_843EFE9EF697: [u16; 18] = [
    0x005Fu16, 0x005F, 0x0048, 0x0054, 0x004D, 0x004C, 0x004C, 0x004F, 0x0041, 0x0044,
    0x004F, 0x0050, 0x0054, 0x0049, 0x004F, 0x004E, 0x0053, 0x0000,
];
pub static RUSTCONV_WSTR_9673FFED05EC: [u16; 18] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x004C,
    0x0061, 0x006E, 0x0067, 0x0075, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_AAF59CB8B172: [u16; 6] = [0x0068u16, 0x0072, 0x0065, 0x0066, 0x003D, 0x0000];
pub static RUSTCONV_WSTR_AC29ED06AD16: [u16; 14] = [
    0x005Fu16, 0x005F, 0x0044, 0x0057, 0x004E, 0x0042, 0x0049, 0x004E, 0x0044, 0x0049,
    0x004E, 0x0046, 0x004F, 0x0000,
];
pub static RUSTCONV_WSTR_D35E2EC05CBF: [u16; 41] = [
    0x0070u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x0069, 0x006E, 0x0067,
    0x002D, 0x0069, 0x006E, 0x0073, 0x0074, 0x0072, 0x0075, 0x0063, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0028, 0x0027, 0x0078, 0x006D, 0x006C, 0x002D, 0x0073, 0x0074,
    0x0079, 0x006C, 0x0065, 0x0073, 0x0068, 0x0065, 0x0065, 0x0074, 0x0027, 0x0029,
    0x0000,
];
pub static RUSTCONV_WSTR_F2F2409342CF: [u16; 14] = [
    0x005Fu16, 0x0042, 0x0053, 0x0043, 0x0042, 0x005F, 0x0048, 0x006F, 0x006C, 0x0064,
    0x0065, 0x0072, 0x005F, 0x0000,
];

use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    static mut __wine_dbch___default: __wine_debug_channel;
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const SZ_HTML_CLIENTSITE_OBJECTPARAM: [WCHAR; 39] = [
    '{' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '4' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    '6' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    '}' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

// #define COBJMACROS: no value, nothing to emit.
// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel declaration, emitted as a comment.

#[repr(C)]
pub struct XMLView {
    pub IPersistMoniker_iface: IPersistMoniker,
    pub IPersistHistory_iface: IPersistHistory,
    pub IOleCommandTarget_iface: IOleCommandTarget,
    pub IOleObject_iface: IOleObject,

    pub ref_: LONG,

    pub html_doc: *mut IUnknown,
    pub mon: *mut IMoniker,
}

#[repr(C)]
pub struct Moniker {
    pub IMoniker_iface: IMoniker,
    pub ref_: LONG,
    pub mon: *mut IMoniker,

    pub stream: *mut IStream,
}

#[repr(C)]
pub struct BindStatusCallback {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub ref_: LONG,
    pub bsc: *mut IBindStatusCallback,

    pub mon: *mut IMoniker,
    pub stream: *mut IStream,
}

#[repr(C)]
pub struct Binding {
    pub IBinding_iface: IBinding,
    pub ref_: LONG,
    pub binding: *mut IBinding,
}

#[allow(non_snake_case)]

#[link(name = "ntdll")]

const __WINE_DBCL_FIXME: i32 = 0; // __WINE_DBCL_FIXME

unsafe extern "C" fn impl_from_IBinding(iface: *mut IBinding) -> *mut Binding {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(Binding, IBinding_iface)) as *mut Binding;
}

unsafe extern "system" fn XMLView_Binding_QueryInterface(
    iface: *mut IBinding,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut Binding = impl_from_IBinding(iface);

    if IsEqualGUID(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualGUID(riid, core::ptr::addr_of!(IID_IBinding)) != 0 {
        *ppvObject = iface as *mut core::ffi::c_void;
        IBinding_AddRef(iface);
        return S_OK;
    }

    *ppvObject = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn XMLView_Binding_AddRef(iface: *mut IBinding) -> ULONG {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return ref_0;
}

unsafe extern "system" fn XMLView_Binding_Release(iface: *mut IBinding) -> ULONG {
    let This: *mut Binding = impl_from_IBinding(iface);
    let mut ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    TRACE!("%p, refcount %lu.\n", iface, ref_);

    if ref_ == 0 {
        IBinding_Release((*This).binding);
        free(This as *mut core::ffi::c_void);
    }
    return ref_;
}

unsafe extern "system" fn XMLView_Binding_Abort(iface: *mut IBinding) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    return IBinding_Abort((*This).binding);
}

unsafe extern "system" fn XMLView_Binding_Suspend(iface: *mut IBinding) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Binding_Resume(iface: *mut IBinding) -> HRESULT {
    let This: *mut Binding = impl_from_IBinding(iface);
    TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Binding_SetPriority(
    iface: *mut IBinding,
    nPriority: LONG,
) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32 << __WINE_DBCL_TRACE as i32)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_Binding_SetPriority\0".as_ptr() as *const i8,
            151i32,
            b"%p, %ld.\n\0".as_ptr() as *const i8,
            iface,
            nPriority,
        );
    }
    return IBinding_SetPriority((*This).binding, nPriority);
}

unsafe extern "system" fn XMLView_Binding_GetPriority(
    iface: *mut IBinding,
    pnPriority: *mut LONG,
) -> HRESULT {
    let This: *mut Binding = impl_from_IBinding(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_Binding_GetPriority\0".as_ptr() as *const i8,
            160 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            pnPriority,
        );
    }
    return IBinding_GetPriority((*This).binding, pnPriority);
}

unsafe extern "system" fn XMLView_Binding_GetBindResult(iface: *mut IBinding, pclsidProtocol: *mut CLSID, pdwResult: *mut DWORD, pszResult: *mut LPOLESTR, pdwReserved: *mut DWORD) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Binding_GetBindResult\0" as *const u8 as *const ::core::ffi::c_char,
            171 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_guid(pclsidProtocol),
            pdwResult,
            pszResult,
            pdwReserved,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn XMLView_Binding_Create(binding: *mut IBinding, ret: *mut *mut IBinding) -> HRESULT {
    let mut bind: *mut Binding;

    bind = calloc(1, core::mem::size_of::<Binding>()) as *mut Binding;
    if bind.is_null() {
        return E_OUTOFMEMORY;
    }

    (*bind).IBinding_iface.lpVtbl = core::ptr::addr_of_mut!(XMLView_BindingVtbl);
    (*bind).ref_ = 1;

    (*bind).binding = binding;
    IBinding_AddRef(binding);

    *ret = core::ptr::addr_of_mut!((*bind).IBinding_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IBindStatusCallback(
    iface: *mut IBindStatusCallback,
) -> *mut BindStatusCallback {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(BindStatusCallback, IBindStatusCallback_iface),
    ) as *mut BindStatusCallback;
}
unsafe extern "system" fn XMLView_BindStatusCallback_QueryInterface(
    iface: *mut IBindStatusCallback,
    riid: *const IID,
    ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const GUID), ppvObject);

    if IsEqualGUID(riid as *const GUID, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualGUID(riid as *const GUID, core::ptr::addr_of!(IID_IBindStatusCallback)) != 0
    {
        *ppvObject = iface as *mut ::core::ffi::c_void;
        IBindStatusCallback_AddRef(iface);
        return S_OK;
    }

    *ppvObject = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn XMLView_BindStatusCallback_AddRef(
    mut iface: *mut IBindStatusCallback,
) -> ULONG {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn XMLView_BindStatusCallback_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    if ref_0 == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        IBindStatusCallback_Release((*This).bsc);
        IMoniker_Release((*This).mon);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn XMLView_BindStatusCallback_OnStartBinding(
    iface: *mut IBindStatusCallback,
    dwReserved: DWORD,
    pib: *mut IBinding,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let mut binding: *mut IBinding = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("%p, %lx, %p.\n", iface, dwReserved, pib);

    hres = XMLView_Binding_Create(pib, core::ptr::addr_of_mut!(binding));
    if hres < 0 {
        IBinding_Abort(pib);
        return hres;
    }

    hres = IBindStatusCallback_OnStartBinding((*This).bsc, dwReserved, binding);
    if hres < 0 {
        IBinding_Abort(binding);
        return hres;
    }

    IBinding_Release(binding);
    return hres;
}

unsafe extern "system" fn XMLView_BindStatusCallback_GetPriority(
    iface: *mut IBindStatusCallback,
    pnPriority: *mut LONG,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut core::ffi::c_void = __wine_dbch___default as *mut core::ffi::c_void;
        let __dbcl: i32 = __WINE_DBCL_FIXME as i32;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr()
                as *const core::ffi::c_char,
            b"XMLView_BindStatusCallback_GetPriority\0".as_ptr() as *const core::ffi::c_char,
            287i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            pnPriority,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_BindStatusCallback_OnLowResource(
    iface: *mut IBindStatusCallback,
    reserved: DWORD,
) -> HRESULT {
    // FIXME("%p, %lx.\n", iface, reserved);
    E_NOTIMPL
}

unsafe extern "system" fn XMLView_BindStatusCallback_OnProgress(
    iface: *mut IBindStatusCallback,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
    ulStatusCode: ULONG,
    szStatusText: LPCWSTR,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!(
        "%p, %lu, %lu, %lu, %s.\n",
        iface,
        ulProgress,
        ulProgressMax,
        ulStatusCode,
        debugstr_w(szStatusText)
    );

    match ulStatusCode {
        BINDSTATUS_BEGINDOWNLOADDATA => {
            return IBindStatusCallback_OnProgress(
                (*This).bsc,
                ulProgress,
                ulProgressMax,
                ulStatusCode,
                szStatusText,
            );
        }
        BINDSTATUS_MIMETYPEAVAILABLE => {
            return S_OK;
        }
        _ => {
            FIXME!("ulStatusCode: %lu\n", ulStatusCode);
            return E_NOTIMPL;
        }
    }
}

unsafe extern "system" fn XMLView_BindStatusCallback_OnStopBinding(
    iface: *mut IBindStatusCallback,
    hresult: HRESULT,
    szError: LPCWSTR,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("%p, %#lx, %s.\n", iface, hresult, debugstr_w(szError));
    return IBindStatusCallback_OnStopBinding((*This).bsc, hresult, szError);
}

unsafe extern "system" fn XMLView_BindStatusCallback_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%p %p)\n", This, grfBINDF, pbindinfo);
    return IBindStatusCallback_GetBindInfo((*This).bsc, grfBINDF, pbindinfo);
}

unsafe extern "C" fn report_data(This: *mut BindStatusCallback) -> HRESULT {
    let mut formatetc: FORMATETC = tagFORMATETC {
        cfFormat: 0 as CLIPFORMAT,
        ptd: core::ptr::null_mut::<DVTARGETDEVICE>(),
        dwAspect: 1 as DWORD,
        lindex: -(1 as LONG),
        tymed: TYMED_ISTREAM as DWORD,
    };
    let mut stgmedium: STGMEDIUM = tagSTGMEDIUM {
        tymed: 0,
        c2rust_unnamed: C2RustUnnamed_8 {
            hBitmap: core::ptr::null_mut::<HBITMAP__>(),
        },
        pUnkForRelease: core::ptr::null_mut::<IUnknown>(),
    };
    let mut off: LARGE_INTEGER = _LARGE_INTEGER {
        c2rust_unnamed: C2RustUnnamed_0 {
            LowPart: 0,
            HighPart: 0,
        },
    };
    let mut size: ULARGE_INTEGER = _ULARGE_INTEGER {
        c2rust_unnamed: C2RustUnnamed_2 {
            LowPart: 0,
            HighPart: 0,
        },
    };
    let mut hres: HRESULT;

    off.QuadPart = 0 as LONGLONG;
    hres = IStream_Seek(
        (*This).stream,
        off,
        STREAM_SEEK_CUR as DWORD,
        core::ptr::addr_of_mut!(size),
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    hres = IStream_Seek(
        (*This).stream,
        off,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    stgmedium.tymed = TYMED_ISTREAM as DWORD;
    stgmedium.c2rust_unnamed.pstm = (*This).stream;
    stgmedium.pUnkForRelease = core::ptr::null_mut::<IUnknown>();

    hres = IBindStatusCallback_OnDataAvailable(
        (*This).bsc,
        (BSCF_FIRSTDATANOTIFICATION as DWORD) | (BSCF_LASTDATANOTIFICATION as DWORD),
        size.u.LowPart,
        core::ptr::addr_of_mut!(formatetc),
        core::ptr::addr_of_mut!(stgmedium),
    );

    IStream_Release((*This).stream);
    (*This).stream = core::ptr::null_mut::<IStream>();
    return hres;
}

unsafe extern "C" fn display_error_page(This: *mut BindStatusCallback) -> HRESULT {
    // FIXME("Error page not implemented yet.\n");
    report_data(This)
}

unsafe extern "C" fn dom_document_use_xpath(doc: *mut IXMLDOMDocument3) {
    let mut name: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut v: VARIANT = core::mem::zeroed();

    (*(&mut v as *mut VARIANT as *mut tagVARIANT)).n1.n2.vt = VT_BSTR;
    V_BSTR(&mut v) = SysAllocString(RUSTCONV_WSTR_7F8358217CC3.as_ptr());
    name = SysAllocString(RUSTCONV_WSTR_9673FFED05EC.as_ptr());
    IXMLDOMDocument3_setProperty(doc, name, v);
    SysFreeString(name);
    VariantClear(&mut v);
}

unsafe extern "C" fn handle_xml_load(This: *mut BindStatusCallback) -> HRESULT {
    let mut xml: *mut IXMLDOMDocument3 = core::ptr::null_mut();
    let mut xsl: *mut IXMLDOMDocument3 = core::ptr::null_mut();
    let mut stylesheet: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut pbc: *mut IBindCtx = core::ptr::null_mut();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut xsl_url: LPOLESTR = core::ptr::null_mut();
    let mut off: LARGE_INTEGER = core::mem::zeroed();
    let mut succ: VARIANT_BOOL = 0;
    let mut var: VARIANT = core::mem::zeroed();
    let mut href: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut bstr: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    *off.QuadPart_mut() = 0;
    hres = IStream_Seek((*This).stream, off, STREAM_SEEK_SET, core::ptr::null_mut());
    if hres < 0 {
        return display_error_page(This);
    }

    hres = dom_document_create(MSXML_DEFAULT, &mut xml as *mut _ as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return display_error_page(This);
    }
    dom_document_use_xpath(xml);

    var.n1.n2_mut().vt = VT_UNKNOWN;
    var.n1.n2_mut().n3.punkVal = (*This).stream as *mut IUnknown;
    hres = IXMLDOMDocument3_load(xml, var, &mut succ);
    if hres < 0 || succ == 0 {
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }
    var.n1.n2_mut().vt = VT_EMPTY;

    bstr = SysAllocString(RUSTCONV_WSTR_D35E2EC05CBF.as_ptr());
    hres = IXMLDOMDocument3_selectSingleNode(xml, bstr, &mut stylesheet);
    SysFreeString(bstr);
    if hres != S_OK {
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    hres = IXMLDOMNode_get_nodeValue(stylesheet, &mut var);
    IXMLDOMNode_Release(stylesheet);
    if hres >= 0 && var.n1.n2.vt != VT_BSTR {
        VariantClear(&mut var);
        hres = E_FAIL;
    }
    if hres < 0 {
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    /* TODO: fix parsing processing instruction value */
    p = wcsstr(var.n1.n2.n3.bstrVal, RUSTCONV_WSTR_AAF59CB8B172.as_ptr());
    if !p.is_null() {
        p = p.offset((ARRAY_SIZE!(RUSTCONV_WSTR_AAF59CB8B172.as_ptr()) - 1) as isize);
        if *p != '\'' as WCHAR && *p != '"' as WCHAR {
            p = core::ptr::null_mut();
        } else {
            href = p.offset(1 as isize);
            p = wcschr(href, *p) as *mut WCHAR;
        }
    }
    if !p.is_null() {
        *p = 0 as WCHAR;
    } else {
        VariantClear(&mut var);
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    hres = CreateURLMonikerEx((*This).mon, href, &mut mon, 0);
    VariantClear(&mut var);
    if hres < 0 {
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    hres = CreateBindCtx(0, &mut pbc);
    if hres >= 0 {
        hres = IMoniker_GetDisplayName(mon, pbc, core::ptr::null_mut(), &mut xsl_url);
        IMoniker_Release(mon);
        IBindCtx_Release(pbc);
    }
    if hres < 0 {
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    var.n1.n2_mut().vt = VT_BSTR;
    var.n1.n2_mut().n3.bstrVal = SysAllocString(xsl_url);
    CoTaskMemFree(xsl_url);
    if var.n1.n2.n3.bstrVal.is_null() {
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    hres = dom_document_create(MSXML_DEFAULT, &mut xsl as *mut _ as *mut *mut core::ffi::c_void);
    if hres < 0 {
        VariantClear(&mut var);
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }
    dom_document_use_xpath(xsl);

    /* TODO: do the binding asynchronously */
    hres = IXMLDOMDocument3_load(xsl, var, &mut succ);
    VariantClear(&mut var);
    if hres < 0 || succ == 0 {
        IXMLDOMDocument3_Release(xsl);
        IXMLDOMDocument3_Release(xml);
        return display_error_page(This);
    }

    hres = IXMLDOMDocument3_transformNode(xml, xsl as *mut IXMLDOMNode, &mut bstr);
    IXMLDOMDocument3_Release(xsl);
    IXMLDOMDocument3_Release(xml);
    if hres < 0 {
        return display_error_page(This);
    }

    hres = IStream_Seek((*This).stream, off, STREAM_SEEK_SET, core::ptr::null_mut());
    if hres < 0 {
        SysFreeString(bstr);
        return display_error_page(This);
    }

    hres = IStream_Write(
        (*This).stream,
        bstr as *mut BYTE,
        SysStringLen(bstr) * core::mem::size_of::<WCHAR>() as ULONG,
        core::ptr::null_mut(),
    );
    SysFreeString(bstr);
    if hres < 0 {
        return display_error_page(This);
    }

    return report_data(This);
}
unsafe extern "system" fn XMLView_BindStatusCallback_OnDataAvailable(
    iface: *mut IBindStatusCallback,
    grfBSCF: DWORD,
    dwSize: DWORD,
    pformatetc: *mut FORMATETC,
    pstgmed: *mut STGMEDIUM,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let mut buf: [core::ffi::c_char; 1024] = [0; 1024];
    let mut size: DWORD = 0;
    let mut hres: HRESULT;

    TRACE!("%p, %lx, %ld, %p, %p.\n", iface, grfBSCF, dwSize, pformatetc, pstgmed);

    if (*This).stream.is_null() {
        return E_FAIL;
    }

    loop {
        hres = IStream_Read(
            (*pstgmed).pstm,
            core::ptr::addr_of_mut!(buf) as *mut core::ffi::c_char as *mut core::ffi::c_void,
            core::mem::size_of_val(&buf) as ULONG,
            core::ptr::addr_of_mut!(size),
        );
        IStream_Write(
            (*This).stream,
            core::ptr::addr_of_mut!(buf) as *mut core::ffi::c_char as *const core::ffi::c_void,
            size as ULONG,
            core::ptr::addr_of_mut!(size),
        );
        if !(hres == S_OK && size != 0) {
            break;
        }
    }

    if hres < 0 && hres != E_PENDING {
        return hres;
    }
    if hres != S_FALSE {
        return S_OK;
    }

    return handle_xml_load(This);
}
unsafe extern "system" fn XMLView_BindStatusCallback_OnObjectAvailable(
    iface: *mut IBindStatusCallback,
    riid: *const IID,
    punk: *mut IUnknown,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_BindStatusCallback_OnObjectAvailable\0" as *const u8
                as *const ::core::ffi::c_char,
            538 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_guid(riid as *const _GUID),
            punk,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn XMLView_BindStatusCallback_Create(
    mut bsc_html: *mut IBindStatusCallback,
    mut mon: *mut IMoniker,
    mut stream: *mut IStream,
    mut ret: *mut *mut IBindStatusCallback,
) -> HRESULT {
    let mut bsc: *mut BindStatusCallback = core::ptr::null_mut::<BindStatusCallback>();
    bsc = calloc(1, core::mem::size_of::<BindStatusCallback>() as usize) as *mut BindStatusCallback;
    if bsc.is_null() {
        return E_OUTOFMEMORY;
    }
    (*bsc).IBindStatusCallback_iface.lpVtbl = core::ptr::addr_of_mut!(XMLView_BindStatusCallbackVtbl);
    (*bsc).ref_ = 1 as LONG;
    (*bsc).bsc = bsc_html;
    IBindStatusCallback_AddRef(bsc_html);
    (*bsc).stream = stream;
    IStream_AddRef((*bsc).stream);
    (*bsc).mon = mon;
    IMoniker_AddRef(mon);
    *ret = core::ptr::addr_of_mut!((*bsc).IBindStatusCallback_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IMoniker(iface: *mut IMoniker) -> *mut Moniker {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(Moniker, IMoniker_iface)) as *mut Moniker;
}

unsafe extern "system" fn XMLView_Moniker_QueryInterface(
    iface: *mut IMoniker,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut Moniker = impl_from_IMoniker(iface);

    if IsEqualGUID(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualGUID(riid, core::ptr::addr_of!(IID_IPersist)) != 0
        || IsEqualGUID(riid, core::ptr::addr_of!(IID_IPersistStream)) != 0
        || IsEqualGUID(riid, core::ptr::addr_of!(IID_IMoniker)) != 0
    {
        *ppvObject = iface as *mut core::ffi::c_void;
        IMoniker_AddRef(iface);
        return S_OK;
    }

    *ppvObject = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn XMLView_Moniker_AddRef(mut iface: *mut IMoniker) -> ULONG {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            607 as ::core::ffi::c_int,
            b"%p, refcount %lu.\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn XMLView_Moniker_Release(iface: *mut IMoniker) -> ULONG {
    let This: *mut Moniker = impl_from_IMoniker(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const core::ffi::c_char,
            b"XMLView_Moniker_Release\0".as_ptr() as *const core::ffi::c_char,
            617 as core::ffi::c_int,
            b"%p, refcount %lu.\n\0".as_ptr() as *const core::ffi::c_char,
            iface,
            ref_0,
        );
    }
    if ref_0 == 0 {
        IMoniker_Release((*This).mon);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn XMLView_Moniker_GetClassID(
    iface: *mut IMoniker,
    pClassID: *mut CLSID,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0" as *const u8 as *const i8,
            b"XMLView_Moniker_GetClassID\0" as *const u8 as *const i8,
            629 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            pClassID,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_IsDirty(iface: *mut IMoniker) -> HRESULT {
    let This: *mut Moniker = impl_from_IMoniker(iface);
    TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_Load(iface: *mut IMoniker, pStm: *mut IStream) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_Load\0" as *const u8 as *const ::core::ffi::c_char,
            643 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pStm,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_Save(iface: *mut IMoniker, pStm: *mut IStream, fClearDirty: BOOL) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_Moniker_Save\0".as_ptr() as *const i8,
            651i32,
            b"(%p)->(%p %x)\n\0".as_ptr() as *const i8,
            This,
            pStm,
            fClearDirty,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_GetSizeMax(
    iface: *mut IMoniker,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_BindToObject(
    mut iface: *mut IMoniker,
    mut pbc: *mut IBindCtx,
    mut pmkToLeft: *mut IMoniker,
    riidResult: *const IID,
    mut ppvResult: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_BindToObject\0" as *const u8 as *const ::core::ffi::c_char,
            668 as ::core::ffi::c_int,
            b"(%p)->(%p %p %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pbc,
            pmkToLeft,
            debugstr_guid(riidResult as *const _GUID),
            ppvResult,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_BindToStorage(iface: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const GUID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut Moniker = impl_from_IMoniker(iface);

    if IsEqualGUID(riid, core::ptr::addr_of!(IID_IStream)) != 0 {
        if (*This).stream.is_null() {
            return E_FAIL;
        }

        *ppvObj = (*This).stream as *mut core::ffi::c_void;
        (*This).stream = core::ptr::null_mut();
        return S_ASYNCHRONOUS;
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_Moniker_Reduce(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    dwReduceHowFar: DWORD,
    ppmkToLeft: *mut *mut IMoniker,
    ppmkReduced: *mut *mut IMoniker,
) -> HRESULT {
    // FIXME("%p, %p, %ld, %p, %p.\n", iface, pbc, dwReduceHowFar, ppmkToLeft, ppmkReduced);
    E_NOTIMPL
}

unsafe extern "system" fn XMLView_Moniker_ComposeWith(
    iface: *mut IMoniker,
    pmkRight: *mut IMoniker,
    fOnlyIfNotGeneric: BOOL,
    ppmkComposite: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const i8,
            b"XMLView_Moniker_ComposeWith\0" as *const u8 as *const i8,
            702 as i32,
            b"(%p)->(%p %x %p)\n\0" as *const u8 as *const i8,
            This,
            pmkRight,
            fOnlyIfNotGeneric,
            ppmkComposite,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_Enum(
    iface: *mut IMoniker,
    fForward: BOOL,
    ppenumMoniker: *mut *mut IEnumMoniker,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    DPRINT1!("(%p)->(%x %p)\n", This, fForward, ppenumMoniker);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_IsEqual(
    iface: *mut IMoniker,
    pmkOtherMoniker: *mut IMoniker,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_Moniker_IsEqual\0".as_ptr() as *const i8,
            718 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            pmkOtherMoniker,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_Hash(
    mut iface: *mut IMoniker,
    mut pdwHash: *mut DWORD,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_Hash\0" as *const u8 as *const ::core::ffi::c_char,
            725 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pdwHash,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_IsRunning(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pmkNewlyRunning: *mut IMoniker,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    FIXME!("(%p)->(%p %p %p)\n", This, pbc, pmkToLeft, pmkNewlyRunning);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_GetTimeOfLastChange(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pFileTime: *mut FILETIME,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_GetTimeOfLastChange\0" as *const u8 as *const ::core::ffi::c_char,
            741 as ::core::ffi::c_int,
            b"(%p)->(%p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pbc,
            pmkToLeft,
            pFileTime,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_Inverse(
    iface: *mut IMoniker,
    ppmk: *mut *mut IMoniker,
) -> HRESULT {
    let This: *mut Moniker = impl_from_IMoniker(iface);
    if (*core::ptr::addr_of!(__wine_dbch___default)).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr()
                as *const core::ffi::c_char,
            b"XMLView_Moniker_Inverse\0".as_ptr() as *const core::ffi::c_char,
            748i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            ppmk,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_CommonPrefixWith(
    iface: *mut IMoniker,
    pmkOther: *mut IMoniker,
    ppmkPrefix: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_CommonPrefixWith\0" as *const u8 as *const ::core::ffi::c_char,
            756 as ::core::ffi::c_int,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pmkOther,
            ppmkPrefix,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_RelativePathTo(
    iface: *mut IMoniker,
    pmkOther: *mut IMoniker,
    ppmkRelPath: *mut *mut IMoniker,
) -> HRESULT {
    let This: *mut Moniker = impl_from_IMoniker(iface);
    TRACE!("(%p)->(%p %p)\n", This, pmkOther, ppmkRelPath);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_Moniker_GetDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    ppszDisplayName: *mut LPOLESTR,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_Moniker_GetDisplayName\0".as_ptr() as *const i8,
            772i32,
            b"(%p)->(%p %p %p)\n\0".as_ptr() as *const i8,
            This,
            pbc,
            pmkToLeft,
            ppszDisplayName,
        );
    }
    return IMoniker_GetDisplayName((*This).mon, pbc, pmkToLeft, ppszDisplayName);
}

unsafe extern "system" fn XMLView_Moniker_ParseDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pszDisplayName: LPOLESTR,
    pchEaten: *mut ULONG,
    ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut Moniker = impl_from_IMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_Moniker_ParseDisplayName\0" as *const u8 as *const ::core::ffi::c_char,
            782 as ::core::ffi::c_int,
            b"(%p)->(%p %p %s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pbc,
            pmkToLeft,
            debugstr_w(pszDisplayName as *const WCHAR),
            pchEaten,
            ppmkOut,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_Moniker_IsSystemMoniker(
    iface: *mut IMoniker,
    pdwMksys: *mut DWORD,
) -> HRESULT {
    let This: *mut Moniker = impl_from_IMoniker(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"XMLView_Moniker_IsSystemMoniker\0" as *const u8 as *const core::ffi::c_char,
            790 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            pdwMksys,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn XMLView_Moniker_Create(
    mut mon: *mut IMoniker,
    mut stream: *mut IStream,
    mut ret: *mut *mut IMoniker,
) -> HRESULT {
    let mut wrap: *mut Moniker = core::ptr::null_mut::<Moniker>();
    wrap = calloc(1 as size_t, core::mem::size_of::<Moniker>() as size_t) as *mut Moniker;
    if wrap.is_null() {
        return E_OUTOFMEMORY;
    }
    (*wrap).IMoniker_iface.lpVtbl = &raw mut XMLView_MonikerVtbl;
    (*wrap).ref_ = 1 as LONG;
    (*wrap).mon = mon;
    IMoniker_AddRef(mon);
    (*wrap).stream = stream;
    IStream_AddRef(stream);
    *ret = &raw mut (*wrap).IMoniker_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistMoniker(mut iface: *mut IPersistMoniker) -> *mut XMLView {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(XMLView, IPersistMoniker_iface)) as *mut XMLView;
}

unsafe extern "system" fn XMLView_PersistMoniker_QueryInterface(
    iface: *mut IPersistMoniker,
    riid: *const GUID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IPersistMoniker(iface);

    if IsEqualGUID(riid, &raw const IID_IUnknown) != 0 || IsEqualGUID(riid, &raw const IID_IPersistMoniker) != 0 {
        *ppvObject = &raw mut (*This).IPersistMoniker_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &raw const IID_IPersistHistory) != 0 || IsEqualGUID(riid, &raw const IID_IPersist) != 0 {
        *ppvObject = &raw mut (*This).IPersistHistory_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &raw const IID_IOleCommandTarget) != 0 {
        *ppvObject = &raw mut (*This).IOleCommandTarget_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &raw const IID_IOleObject) != 0 {
        *ppvObject = &raw mut (*This).IOleObject_iface as *mut core::ffi::c_void;
    } else {
        return IUnknown_QueryInterface((*This).html_doc, riid, ppvObject);
    }

    IPersistMoniker_AddRef(&raw mut (*This).IPersistMoniker_iface);
    return S_OK;
}

unsafe extern "system" fn XMLView_PersistMoniker_AddRef(iface: *mut IPersistMoniker) -> ULONG {
    let This: *mut XMLView = impl_from_IPersistMoniker(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    // C source's TRACE line (debug-channel check + ros_dbg_log in the anchor) is not present in the C text; elided.

    return ref_0;
}

unsafe extern "system" fn XMLView_PersistMoniker_Release(iface: *mut IPersistMoniker) -> ULONG {
    let This: *mut XMLView = impl_from_IPersistMoniker(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        if !(*This).mon.is_null() {
            IMoniker_Release((*This).mon);
        }
        IUnknown_Release((*This).html_doc);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn XMLView_PersistMoniker_GetClassID(
    iface: *mut IPersistMoniker, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut XMLView = impl_from_IPersistMoniker(iface);
    let _ = This;
    let _ = pClassID;
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_PersistMoniker_IsDirty(iface: *mut IPersistMoniker) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IPersistMoniker(iface);
    if true {
        FIXME!("(%p)\n", This);
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_PersistMoniker_Load(
    iface: *mut IPersistMoniker,
    fFullyAvailable: BOOL,
    pimkName: *mut IMoniker,
    pibc: LPBC,
    grfMode: DWORD,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IPersistMoniker(iface);
    let mut html_persist_mon: *mut IPersistMoniker = core::ptr::null_mut();
    let mut bsc: *mut IBindStatusCallback = core::ptr::null_mut();
    let mut bsc_html: *mut IBindStatusCallback = core::ptr::null_mut();
    let mut bindctx: *mut IBindCtx = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IBindCtx_GetObjectParam(pibc, RUSTCONV_WSTR_6180B43F8800.as_ptr(), &mut unk);
    if hres >= 0 {
        IUnknown_Release(unk);
    }
    hres = IBindCtx_GetObjectParam(pibc, RUSTCONV_WSTR_3830889FE8BF.as_ptr(), &mut unk);
    if hres >= 0 {
        IUnknown_Release(unk);
    }

    hres = CreateBindCtx(0, &mut bindctx);
    if hres < 0 {
        return hres;
    }

    hres = IBindCtx_GetObjectParam(pibc, RUSTCONV_WSTR_AC29ED06AD16.as_ptr(), &mut unk);
    if hres >= 0 {
        IBindCtx_RegisterObjectParam(bindctx, RUSTCONV_WSTR_AC29ED06AD16.as_ptr(), unk);
        IUnknown_Release(unk);
    }
    hres = IBindCtx_GetObjectParam(pibc, RUSTCONV_WSTR_843EFE9EF697.as_ptr(), &mut unk);
    if hres >= 0 {
        IBindCtx_RegisterObjectParam(bindctx, RUSTCONV_WSTR_843EFE9EF697.as_ptr(), unk);
        IUnknown_Release(unk);
    }
    hres = IBindCtx_GetObjectParam(pibc, SZ_HTML_CLIENTSITE_OBJECTPARAM as LPOLESTR, &mut unk);
    if hres >= 0 {
        IBindCtx_RegisterObjectParam(bindctx, SZ_HTML_CLIENTSITE_OBJECTPARAM as LPOLESTR, unk);
        IUnknown_Release(unk);
    }

    hres = CreateStreamOnHGlobal(core::ptr::null_mut(), TRUE, &mut stream);
    if hres < 0 {
        IBindCtx_Release(bindctx);
        return hres;
    }

    if !(*This).mon.is_null() {
        IMoniker_Release((*This).mon);
    }
    (*This).mon = pimkName;
    IMoniker_AddRef((*This).mon);

    hres = XMLView_Moniker_Create((*This).mon, stream, &mut mon);
    if hres < 0 {
        IStream_Release(stream);
        IBindCtx_Release(bindctx);
        return hres;
    }

    hres = IUnknown_QueryInterface(
        (*This).html_doc,
        &IID_IPersistMoniker,
        &mut html_persist_mon as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        IMoniker_Release(mon);
        IStream_Release(stream);
        IBindCtx_Release(bindctx);
        return hres;
    }

    hres = IPersistMoniker_Load(
        html_persist_mon,
        FALSE,
        mon,
        bindctx,
        0,
    );
    IPersistMoniker_Release(html_persist_mon);
    IMoniker_Release(mon);
    if hres < 0 {
        IStream_Release(stream);
        IBindCtx_Release(bindctx);
        return hres;
    }

    hres = IBindCtx_GetObjectParam(bindctx, RUSTCONV_WSTR_F2F2409342CF.as_ptr(), &mut unk);
    IBindCtx_Release(bindctx);
    if hres < 0 {
        IStream_Release(stream);
        return hres;
    }
    hres = IUnknown_QueryInterface(unk, &IID_IBindStatusCallback, &mut bsc_html as *mut _ as *mut *mut core::ffi::c_void);
    IUnknown_Release(unk);
    if hres < 0 {
        IStream_Release(stream);
        return hres;
    }

    hres = XMLView_BindStatusCallback_Create(bsc_html, (*This).mon, stream, &mut bsc);
    IStream_Release(stream);
    if hres < 0 {
        IBindStatusCallback_OnStopBinding(bsc_html, hres, core::ptr::null());
        IBindStatusCallback_Release(bsc_html);
        return hres;
    }

    hres = RegisterBindStatusCallback(pibc, bsc, core::ptr::null_mut(), 0);
    IBindStatusCallback_Release(bsc);
    if hres < 0 {
        IBindStatusCallback_OnStopBinding(bsc_html, hres, core::ptr::null());
        IBindStatusCallback_Release(bsc_html);
        return hres;
    }

    hres = IMoniker_BindToStorage(
        pimkName,
        pibc,
        core::ptr::null_mut(),
        &IID_IStream,
        &mut stream as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        IBindStatusCallback_OnStopBinding(bsc_html, hres, core::ptr::null());
        IBindStatusCallback_Release(bsc_html);
        return hres;
    }

    if !stream.is_null() {
        IStream_Release(stream);
    }
    IBindStatusCallback_Release(bsc_html);
    return S_OK;
}

unsafe extern "system" fn XMLView_PersistMoniker_Save(iface: *mut IPersistMoniker, pimkName: *mut IMoniker, pbc: LPBC, fRemember: BOOL) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IPersistMoniker(iface);
    DPRINT1!("(%p)->(%p %p %x)\n", This, pimkName, pbc, fRemember);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_PersistMoniker_SaveCompleted(
    iface: *mut IPersistMoniker,
    pimkName: *mut IMoniker,
    pibc: LPBC,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IPersistMoniker(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_PersistMoniker_SaveCompleted\0".as_ptr() as *const i8,
            1052i32,
            b"(%p)->(%p %p)\n\0".as_ptr() as *const i8,
            This,
            pimkName,
            pibc,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_PersistMoniker_GetCurMoniker(
    mut iface: *mut IPersistMoniker,
    mut ppimkName: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IPersistMoniker(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_PersistMoniker_GetCurMoniker\0" as *const u8 as *const ::core::ffi::c_char,
            1060 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ppimkName,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistHistory(iface: *mut IPersistHistory) -> *mut XMLView {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(XMLView, IPersistHistory_iface)) as *mut XMLView;
}

unsafe extern "system" fn XMLView_PersistHistory_QueryInterface(
    iface: *mut IPersistHistory,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IPersistHistory(iface);
    return IPersistMoniker_QueryInterface(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface), riid, ppvObject);
}

unsafe extern "system" fn XMLView_PersistHistory_AddRef(iface: *mut IPersistHistory) -> ULONG {
    let mut This: *mut XMLView = impl_from_IPersistHistory(iface);
    return IPersistMoniker_AddRef(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface));
}

unsafe extern "system" fn XMLView_PersistHistory_Release(iface: *mut IPersistHistory) -> ULONG {
    let mut This: *mut XMLView = impl_from_IPersistHistory(iface);
    return IPersistMoniker_Release(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface));
}
unsafe extern "system" fn XMLView_PersistHistory_GetClassID(
    iface: *mut IPersistHistory, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut XMLView = impl_from_IPersistHistory(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_PersistHistory_LoadHistory(
    iface: *mut IPersistHistory,
    pStream: *mut IStream,
    pbc: *mut IBindCtx,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IPersistHistory(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_PersistHistory_SaveHistory(
    iface: *mut IPersistHistory,
    pStream: *mut IStream,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IPersistHistory(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_PersistHistory_SaveHistory\0" as *const u8 as *const ::core::ffi::c_char,
            1120 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pStream,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_PersistHistory_SetPositionCookie(
    iface: *mut IPersistHistory,
    dwPositioncookie: DWORD,
) -> HRESULT {
    // FIXME("%p, %ld.\n", iface, dwPositioncookie);
    E_NOTIMPL
}

unsafe extern "system" fn XMLView_PersistHistory_GetPositionCookie(
    iface: *mut IPersistHistory,
    pdwPositioncookie: *mut DWORD,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IPersistHistory(iface);
    DPRINT1!("(%p)->(%p)\n", This, pdwPositioncookie);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleCommandTarget(iface: *mut IOleCommandTarget) -> *mut XMLView {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(XMLView, IOleCommandTarget_iface)) as *mut XMLView;
}

unsafe extern "system" fn XMLView_OleCommandTarget_QueryInterface(iface: *mut IOleCommandTarget, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleCommandTarget(iface);
    return IPersistMoniker_QueryInterface(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface), riid, ppvObject);
}

unsafe extern "system" fn XMLView_OleCommandTarget_AddRef(iface: *mut IOleCommandTarget) -> ULONG {
    let mut This: *mut XMLView = impl_from_IOleCommandTarget(iface);
    return IPersistMoniker_AddRef(&raw mut (*This).IPersistMoniker_iface);
}

unsafe extern "system" fn XMLView_OleCommandTarget_Release(iface: *mut IOleCommandTarget) -> ULONG {
    let mut This: *mut XMLView = impl_from_IOleCommandTarget(iface);
    return IPersistMoniker_Release(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface));
}

unsafe extern "system" fn XMLView_OleCommandTarget_QueryStatus(
    mut iface: *mut IOleCommandTarget,
    mut pguidCmdGroup: *const GUID,
    mut cCmds: ULONG,
    mut prgCmds: *mut OLECMD,
    mut pCmdText: *mut OLECMDTEXT,
) -> HRESULT {
    if (*core::ptr::addr_of!(__wine_dbch___default)).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_OleCommandTarget_QueryStatus\0" as *const u8 as *const ::core::ffi::c_char,
            1177 as ::core::ffi::c_int,
            b"%p, %p, %lu, %p, %p.\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            pguidCmdGroup,
            cCmds,
            prgCmds,
            pCmdText,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_OleCommandTarget_Exec(
    iface: *mut IOleCommandTarget,
    pguidCmdGroup: *const GUID,
    nCmdID: DWORD,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p, %ld, %lx, %p, %p.\n", iface, pguidCmdGroup, nCmdID, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleObject(iface: *mut IOleObject) -> *mut XMLView {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(XMLView, IOleObject_iface)) as *mut XMLView;
}

unsafe extern "system" fn XMLView_OleObject_QueryInterface(
    iface: *mut IOleObject,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IOleObject(iface);
    return IPersistMoniker_QueryInterface(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface), riid, ppvObject);
}
unsafe extern "system" fn XMLView_OleObject_AddRef(iface: *mut IOleObject) -> ULONG {
    let This: *mut XMLView = impl_from_IOleObject(iface);
    return IPersistMoniker_AddRef(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface));
}

unsafe extern "system" fn XMLView_OleObject_Release(iface: *mut IOleObject) -> ULONG {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    return IPersistMoniker_Release(core::ptr::addr_of_mut!((*This).IPersistMoniker_iface));
}

unsafe extern "system" fn XMLView_OleObject_SetClientSite(
    iface: *mut IOleObject,
    pClientSite: *mut IOleClientSite,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"XMLView_OleObject_SetClientSite\0" as *const u8 as *const core::ffi::c_char,
            1226 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            pClientSite,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_OleObject_GetClientSite(
    iface: *mut IOleObject,
    ppClientSite: *mut *mut IOleClientSite,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_OleObject_SetHostNames(
    mut iface: *mut IOleObject,
    mut szContainerApp: LPCOLESTR,
    mut szContainerObj: LPCOLESTR,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_OleObject_SetHostNames\0" as *const u8 as *const ::core::ffi::c_char,
            1242 as ::core::ffi::c_int,
            b"(%p)->(%s %s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(szContainerApp as *const WCHAR),
            debugstr_w(szContainerObj as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_OleObject_Close(
    iface: *mut IOleObject,
    dwSaveOption: DWORD,
) -> HRESULT {
    // FIXME("%p, %lx.\n", iface, dwSaveOption);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_SetMoniker(
    iface: *mut IOleObject,
    dwWhichMoniker: DWORD,
    pmk: *mut IMoniker,
) -> HRESULT {
    // FIXME("%p, %lx, %p.\n", iface, dwWhichMoniker, pmk);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_GetMoniker(
    iface: *mut IOleObject,
    dwAssign: DWORD,
    dwWhichMoniker: DWORD,
    ppmk: *mut *mut IMoniker,
) -> HRESULT {
    // FIXME("%p, %lx, %lx, %p.\n", iface, dwAssign, dwWhichMoniker, ppmk);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_InitFromData(
    iface: *mut IOleObject,
    pDataObject: *mut IDataObject,
    fCreation: BOOL,
    dwReserved: DWORD,
) -> HRESULT {
    // FIXME("%p, %p, %x, %lx.\n", iface, pDataObject, fCreation, dwReserved);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_GetClipboardData(
    iface: *mut IOleObject,
    dwReserved: DWORD,
    ppDataObject: *mut *mut IDataObject,
) -> HRESULT {
    // FIXME("%p, %lx, %p.\n", iface, dwReserved, ppDataObject);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_DoVerb(
    iface: *mut IOleObject,
    iVerb: LONG,
    lpmsg: LPMSG,
    pActiveSite: *mut IOleClientSite,
    lindex: LONG,
    hwndParent: HWND,
    lprcPosRect: LPCRECT,
) -> HRESULT {
    // FIXME("%p, %ld, %p, %p, %ld, %p, %p.\n", iface, iVerb, lpmsg, pActiveSite, lindex, hwndParent, lprcPosRect);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn XMLView_OleObject_EnumVerbs(
    iface: *mut IOleObject,
    ppEnumOleVerb: *mut *mut IEnumOLEVERB,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IOleObject(iface);
    if (*core::ptr::addr_of_mut!(__wine_dbch___default)).flags as i32
        & (1i32 << __WINE_DBCL_FIXME)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = core::ptr::addr_of_mut!(__wine_dbch___default);
        let __dbcl: i32 = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_OleObject_EnumVerbs\0".as_ptr() as *const i8,
            1293,
            b"(%p)->{%p)\n\0".as_ptr() as *const i8,
            This,
            ppEnumOleVerb,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_OleObject_Update(iface: *mut IOleObject) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0".as_ptr() as *const i8,
            b"XMLView_OleObject_Update\0".as_ptr() as *const i8,
            1300i32,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_OleObject_IsUpToDate(iface: *mut IOleObject) -> HRESULT {
    let This: *mut XMLView = impl_from_IOleObject(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn XMLView_OleObject_GetUserClassID(
    mut iface: *mut IOleObject,
    mut pClsid: *mut CLSID,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0" as *const u8
                as *const i8,
            b"XMLView_OleObject_GetUserClassID\0" as *const u8 as *const i8,
            1314 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            pClsid,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_OleObject_GetUserType(
    iface: *mut IOleObject,
    dwFormOfType: DWORD,
    pszUserType: *mut LPOLESTR,
) -> HRESULT {
    // FIXME("%p, %lx, %p.\n", iface, dwFormOfType, pszUserType);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_SetExtent(
    iface: *mut IOleObject,
    dwDrawAspect: DWORD,
    psizel: *mut SIZEL,
) -> HRESULT {
    // FIXME("%p, %lx, %p.\n", iface, dwDrawAspect, psizel);
    E_NOTIMPL
}
unsafe extern "system" fn XMLView_OleObject_GetExtent(
    iface: *mut IOleObject,
    dwDrawAspect: DWORD,
    psizel: *mut SIZEL,
) -> HRESULT {
    // FIXME("%p, %lx, %p.\n", iface, dwDrawAspect, psizel);
    E_NOTIMPL
}

unsafe extern "system" fn XMLView_OleObject_Advise(
    iface: *mut IOleObject,
    pAdvSink: *mut IAdviseSink,
    pdwConnection: *mut DWORD,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p %p)\n", This, pAdvSink, pdwConnection);
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_OleObject_Unadvise(
    iface: *mut IOleObject,
    dwConnection: DWORD,
) -> HRESULT {
    // FIXME("%p, %ld.\n", iface, dwConnection);
    E_NOTIMPL
}

unsafe extern "system" fn XMLView_OleObject_EnumAdvise(
    iface: *mut IOleObject,
    ppenumAdvise: *mut *mut IEnumSTATDATA,
) -> HRESULT {
    let This: *mut XMLView = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn XMLView_OleObject_GetMiscStatus(
    iface: *mut IOleObject,
    dwAspect: DWORD,
    pdwStatus: *mut DWORD,
) -> HRESULT {
    // FIXME("%p, %ld, %p.\n", iface, dwAspect, pdwStatus);
    E_NOTIMPL
}

unsafe extern "system" fn XMLView_OleObject_SetColorScheme(
    iface: *mut IOleObject,
    pLogpal: *mut LOGPALETTE,
) -> HRESULT {
    let mut This: *mut XMLView = impl_from_IOleObject(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"/home/curi/Projects/os-playground/vibeos-smp/dll/win32/msxml3/xmlview.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"XMLView_OleObject_SetColorScheme\0" as *const u8 as *const ::core::ffi::c_char,
            1373 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pLogpal,
        );
    }
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn XMLView_create(ppObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut XMLView = core::ptr::null_mut::<XMLView>();
    let mut hres: HRESULT;

    This = calloc(1 as size_t, core::mem::size_of::<XMLView>() as size_t) as *mut XMLView;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IPersistMoniker_iface.lpVtbl = core::ptr::addr_of_mut!(XMLView_PersistMonikerVtbl);
    (*This).IPersistHistory_iface.lpVtbl = core::ptr::addr_of_mut!(XMLView_PersistHistoryVtbl);
    (*This).IOleCommandTarget_iface.lpVtbl = core::ptr::addr_of_mut!(XMLView_OleCommandTargetVtbl);
    (*This).IOleObject_iface.lpVtbl = core::ptr::addr_of_mut!(XMLView_OleObjectVtbl);
    (*This).ref_ = 1 as LONG;

    hres = CoCreateInstance(
        core::ptr::addr_of!(CLSID_HTMLDocument),
        core::ptr::addr_of_mut!((*This).IPersistMoniker_iface) as *mut IUnknown,
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!((*This).html_doc) as *mut LPVOID,
    );
    if hres < 0 {
        free(This as *mut core::ffi::c_void);
        return hres;
    }

    *ppObj = core::ptr::addr_of_mut!((*This).IPersistMoniker_iface) as *mut core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from xmlview.c by vtbl_gen.py
/// xmlview.c:175 `static const IBindingVtbl XMLView_BindingVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XMLView_BindingVtbl: IBindingVtbl = IBindingVtbl {
    QueryInterface: Some(XMLView_Binding_QueryInterface),
    AddRef: Some(XMLView_Binding_AddRef),
    Release: Some(XMLView_Binding_Release),
    Abort: Some(XMLView_Binding_Abort),
    Suspend: Some(XMLView_Binding_Suspend),
    Resume: Some(XMLView_Binding_Resume),
    SetPriority: Some(XMLView_Binding_SetPriority),
    GetPriority: Some(XMLView_Binding_GetPriority),
    GetBindResult: Some(XMLView_Binding_GetBindResult),
};

/// xmlview.c:552 `static const IBindStatusCallbackVtbl XMLView_BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XMLView_BindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(XMLView_BindStatusCallback_QueryInterface),
    AddRef: Some(XMLView_BindStatusCallback_AddRef),
    Release: Some(XMLView_BindStatusCallback_Release),
    OnStartBinding: Some(XMLView_BindStatusCallback_OnStartBinding),
    GetPriority: Some(XMLView_BindStatusCallback_GetPriority),
    OnLowResource: Some(XMLView_BindStatusCallback_OnLowResource),
    OnProgress: Some(XMLView_BindStatusCallback_OnProgress),
    OnStopBinding: Some(XMLView_BindStatusCallback_OnStopBinding),
    GetBindInfo: Some(XMLView_BindStatusCallback_GetBindInfo),
    OnDataAvailable: Some(XMLView_BindStatusCallback_OnDataAvailable),
    OnObjectAvailable: Some(XMLView_BindStatusCallback_OnObjectAvailable),
};

/// xmlview.c:804 `static const IMonikerVtbl XMLView_MonikerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XMLView_MonikerVtbl: IMonikerVtbl = IMonikerVtbl {
    QueryInterface: Some(XMLView_Moniker_QueryInterface),
    AddRef: Some(XMLView_Moniker_AddRef),
    Release: Some(XMLView_Moniker_Release),
    GetClassID: Some(XMLView_Moniker_GetClassID),
    IsDirty: Some(XMLView_Moniker_IsDirty),
    Load: Some(XMLView_Moniker_Load),
    Save: Some(XMLView_Moniker_Save),
    GetSizeMax: Some(XMLView_Moniker_GetSizeMax),
    BindToObject: Some(XMLView_Moniker_BindToObject),
    BindToStorage: Some(XMLView_Moniker_BindToStorage),
    Reduce: Some(XMLView_Moniker_Reduce),
    ComposeWith: Some(XMLView_Moniker_ComposeWith),
    Enum: Some(XMLView_Moniker_Enum),
    IsEqual: Some(XMLView_Moniker_IsEqual),
    Hash: Some(XMLView_Moniker_Hash),
    IsRunning: Some(XMLView_Moniker_IsRunning),
    GetTimeOfLastChange: Some(XMLView_Moniker_GetTimeOfLastChange),
    Inverse: Some(XMLView_Moniker_Inverse),
    CommonPrefixWith: Some(XMLView_Moniker_CommonPrefixWith),
    RelativePathTo: Some(XMLView_Moniker_RelativePathTo),
    GetDisplayName: Some(XMLView_Moniker_GetDisplayName),
    ParseDisplayName: Some(XMLView_Moniker_ParseDisplayName),
    IsSystemMoniker: Some(XMLView_Moniker_IsSystemMoniker),
};

/// xmlview.c:1068 `static const IPersistMonikerVtbl XMLView_PersistMonikerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XMLView_PersistMonikerVtbl: IPersistMonikerVtbl = IPersistMonikerVtbl {
    QueryInterface: Some(XMLView_PersistMoniker_QueryInterface),
    AddRef: Some(XMLView_PersistMoniker_AddRef),
    Release: Some(XMLView_PersistMoniker_Release),
    GetClassID: Some(XMLView_PersistMoniker_GetClassID),
    IsDirty: Some(XMLView_PersistMoniker_IsDirty),
    Load: Some(XMLView_PersistMoniker_Load),
    Save: Some(XMLView_PersistMoniker_Save),
    SaveCompleted: Some(XMLView_PersistMoniker_SaveCompleted),
    GetCurMoniker: Some(XMLView_PersistMoniker_GetCurMoniker),
};

/// xmlview.c:1143 `static const IPersistHistoryVtbl XMLView_PersistHistoryVtbl`  (slot order: rust:types_amd64.rs)
pub static XMLView_PersistHistoryVtbl: IPersistHistoryVtbl = IPersistHistoryVtbl {
    QueryInterface: Some(XMLView_PersistHistory_QueryInterface),
    AddRef: Some(XMLView_PersistHistory_AddRef),
    Release: Some(XMLView_PersistHistory_Release),
    GetClassID: Some(XMLView_PersistHistory_GetClassID),
    LoadHistory: Some(XMLView_PersistHistory_LoadHistory),
    SaveHistory: Some(XMLView_PersistHistory_SaveHistory),
    SetPositionCookie: Some(XMLView_PersistHistory_SetPositionCookie),
    GetPositionCookie: Some(XMLView_PersistHistory_GetPositionCookie),
};

/// xmlview.c:1194 `static const IOleCommandTargetVtbl XMLView_OleCommandTargetVtbl`  (slot order: rust:types_amd64.rs)
pub static XMLView_OleCommandTargetVtbl: IOleCommandTargetVtbl = IOleCommandTargetVtbl {
    QueryInterface: Some(XMLView_OleCommandTarget_QueryInterface),
    AddRef: Some(XMLView_OleCommandTarget_AddRef),
    Release: Some(XMLView_OleCommandTarget_Release),
    QueryStatus: Some(XMLView_OleCommandTarget_QueryStatus),
    Exec: Some(XMLView_OleCommandTarget_Exec),
};

/// xmlview.c:1381 `static const IOleObjectVtbl XMLView_OleObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XMLView_OleObjectVtbl: IOleObjectVtbl = IOleObjectVtbl {
    QueryInterface: Some(XMLView_OleObject_QueryInterface),
    AddRef: Some(XMLView_OleObject_AddRef),
    Release: Some(XMLView_OleObject_Release),
    SetClientSite: Some(XMLView_OleObject_SetClientSite),
    GetClientSite: Some(XMLView_OleObject_GetClientSite),
    SetHostNames: Some(XMLView_OleObject_SetHostNames),
    Close: Some(XMLView_OleObject_Close),
    SetMoniker: Some(XMLView_OleObject_SetMoniker),
    GetMoniker: Some(XMLView_OleObject_GetMoniker),
    InitFromData: Some(XMLView_OleObject_InitFromData),
    GetClipboardData: Some(XMLView_OleObject_GetClipboardData),
    DoVerb: Some(XMLView_OleObject_DoVerb),
    EnumVerbs: Some(XMLView_OleObject_EnumVerbs),
    Update: Some(XMLView_OleObject_Update),
    IsUpToDate: Some(XMLView_OleObject_IsUpToDate),
    GetUserClassID: Some(XMLView_OleObject_GetUserClassID),
    GetUserType: Some(XMLView_OleObject_GetUserType),
    SetExtent: Some(XMLView_OleObject_SetExtent),
    GetExtent: Some(XMLView_OleObject_GetExtent),
    Advise: Some(XMLView_OleObject_Advise),
    Unadvise: Some(XMLView_OleObject_Unadvise),
    EnumAdvise: Some(XMLView_OleObject_EnumAdvise),
    GetMiscStatus: Some(XMLView_OleObject_GetMiscStatus),
    SetColorScheme: Some(XMLView_OleObject_SetColorScheme),
};
