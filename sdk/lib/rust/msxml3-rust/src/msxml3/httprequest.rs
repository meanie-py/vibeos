use crate::msxml3::domdoc::dom_document_create;
use crate::msxml3::dispex::get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut colspaceW: [WCHAR; 3] = [
    ':' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut crlfW: [WCHAR; 3] = [
    '\r' as i32 as WCHAR,
    '\n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut safety_supported_options: DWORD = (INTERFACESAFE_FOR_UNTRUSTED_CALLER
    | INTERFACESAFE_FOR_UNTRUSTED_DATA
    | INTERFACE_USES_SECURITY_MANAGER) as DWORD;

// #define COBJMACROS: flag-only define with no value, nothing to emit.
// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel macro, handled by the crate's DPRINT1! plumbing.
// typedef struct BindStatusCallback BindStatusCallback;: forward typedef, the full struct is defined below.

#[repr(C)]
pub struct httpheader {
    pub entry: list,
    pub header: BSTR,
    pub value: BSTR,
}
pub type Phttpheader = *mut httpheader;

#[repr(C)]
pub struct httprequest {
    pub IXMLHTTPRequest_iface: IXMLHTTPRequest,
    pub IObjectWithSite_iface: IObjectWithSite,
    pub IObjectSafety_iface: IObjectSafety,
    pub ISupportErrorInfo_iface: ISupportErrorInfo,
    pub ref_: LONG,

    pub state: READYSTATE,
    pub sink: *mut IDispatch,

    /* request */
    pub verb: BINDVERB,
    pub custom: BSTR,
    pub uri: *mut IUri,
    pub base_uri: *mut IUri,
    pub async_: BOOL,
    pub reqheaders: list,
    /* cached resulting custom request headers string length in WCHARs */
    pub reqheader_size: LONG,
    /* use UTF-8 content type */
    pub use_utf8_content: BOOL,

    /* response headers */
    pub respheaders: list,
    pub raw_respheaders: BSTR,

    /* credentials */
    pub user: BSTR,
    pub password: BSTR,

    /* bind callback */
    pub bsc: *mut BindStatusCallback,
    pub status: LONG,
    pub status_text: BSTR,

    /* IObjectWithSite */
    pub site: *mut IUnknown,

    /* IObjectSafety */
    pub safeopt: DWORD,
}
pub type Phttprequest = *mut httprequest;

#[repr(C)]
pub struct serverhttp {
    pub req: httprequest,
    pub IServerXMLHTTPRequest_iface: IServerXMLHTTPRequest,
}
pub type Pserverhttp = *mut serverhttp;

#[repr(C)]
pub struct BindStatusCallback {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub IHttpNegotiate_iface: IHttpNegotiate,
    pub IAuthenticate_iface: IAuthenticate,
    pub ref_: LONG,

    pub binding: *mut IBinding,
    pub request: *mut httprequest,

    /* response data */
    pub stream: *mut IStream,

    /* request body data */
    pub body: HGLOBAL,
}

pub const RESPONSE_ENCODING_NONE: i32 = 0;
pub const RESPONSE_ENCODING_UCS4BE: i32 = 1;
pub const RESPONSE_ENCODING_UCS4LE: i32 = 2;
pub const RESPONSE_ENCODING_UCS4_2143: i32 = 3;
pub const RESPONSE_ENCODING_UCS4_3412: i32 = 4;
pub const RESPONSE_ENCODING_EBCDIC: i32 = 5;
pub const RESPONSE_ENCODING_UTF8: i32 = 6;
pub const RESPONSE_ENCODING_UTF16LE: i32 = 7;
pub const RESPONSE_ENCODING_UTF16BE: i32 = 8;

// The static const *Vtbl tables (BindStatusCallbackVtbl, BSCHttpNegotiateVtbl,
// AuthenticateVtbl, XMLHTTPRequestVtbl, ObjectWithSiteVtbl, ObjectSafetyVtbl,
// SupportErrorInfoVtbl, ServerXMLHTTPRequestVtbl) are skipped: they are generated
// from the bindgen structs by vtbl_gen.py.

unsafe extern "C" fn impl_from_IXMLHTTPRequest(mut iface: *mut IXMLHTTPRequest) -> *mut httprequest {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(httprequest, IXMLHTTPRequest_iface))
        as *mut httprequest;
}

unsafe extern "C" fn impl_from_IObjectWithSite(iface: *mut IObjectWithSite) -> *mut httprequest {
    return CONTAINING_RECORD!(iface, httprequest, IObjectWithSite_iface);
}

unsafe extern "C" fn impl_from_IObjectSafety(iface: *mut IObjectSafety) -> *mut httprequest {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(httprequest, IObjectSafety_iface)) as *mut httprequest;
}

unsafe extern "C" fn impl_from_ISupportErrorInfo(iface: *mut ISupportErrorInfo) -> *mut httprequest {
    return (iface as *mut u8).sub(core::mem::offset_of!(httprequest, ISupportErrorInfo_iface)) as *mut httprequest;
}

unsafe extern "C" fn impl_from_IServerXMLHTTPRequest(
    mut iface: *mut IServerXMLHTTPRequest,
) -> *mut serverhttp {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(serverhttp, IServerXMLHTTPRequest_iface),
    ) as *mut serverhttp;
}

unsafe extern "C" fn httprequest_setreadystate(mut This: *mut httprequest, mut state: READYSTATE) {
    let mut last: READYSTATE = (*This).state;
    static mut readystates: [*const ::core::ffi::c_char; 5] = [
        b"READYSTATE_UNINITIALIZED\0" as *const u8 as *const ::core::ffi::c_char,
        b"READYSTATE_LOADING\0" as *const u8 as *const ::core::ffi::c_char,
        b"READYSTATE_LOADED\0" as *const u8 as *const ::core::ffi::c_char,
        b"READYSTATE_INTERACTIVE\0" as *const u8 as *const ::core::ffi::c_char,
        b"READYSTATE_COMPLETE\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    (*This).state = state;
    if !(*This).sink.is_null() && last as ::core::ffi::c_uint != state as ::core::ffi::c_uint {
        let mut params: DISPPARAMS = tagDISPPARAMS {
            rgvarg: ::core::ptr::null_mut::<VARIANTARG>(),
            rgdispidNamedArgs: ::core::ptr::null_mut::<DISPID>(),
            cArgs: 0,
            cNamedArgs: 0,
        };
        memset(
            &raw mut params as *mut ::core::ffi::c_void,
            0,
            ::core::mem::size_of::<DISPPARAMS>() as size_t,
        );
        IDispatch_Invoke(
            (*This).sink,
            0,
            &raw const GUID_NULL, // guiddef.h: #define IID_NULL GUID_NULL
            LOCALE_SYSTEM_DEFAULT,
            DISPATCH_METHOD as WORD,
            &raw mut params,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }
}

unsafe extern "C" fn free_response_headers(This: *mut httprequest) {
    let mut header: *mut httpheader = core::ptr::null_mut::<httpheader>();
    let mut header2: *mut httpheader = core::ptr::null_mut::<httpheader>();
    header = ((*This).respheaders.next as *mut u8)
        .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    header2 = ((*header).entry.next as *mut u8)
        .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    while core::ptr::addr_of_mut!((*header).entry) != core::ptr::addr_of_mut!((*This).respheaders) {
        list_remove(core::ptr::addr_of_mut!((*header).entry));
        SysFreeString((*header).header);
        SysFreeString((*header).value);
        free(header as *mut core::ffi::c_void);
        header = header2;
        header2 = ((*header).entry.next as *mut u8)
            .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    }
    SysFreeString((*This).raw_respheaders);
    (*This).raw_respheaders = core::ptr::null_mut::<OLECHAR>();
}

unsafe extern "C" fn free_request_headers(This: *mut httprequest) {
    let mut header: *mut httpheader = ((*This).reqheaders.next as *mut u8)
        .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    let mut header2: *mut httpheader = ((*header).entry.next as *mut u8)
        .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    while core::ptr::addr_of_mut!((*header).entry) != core::ptr::addr_of_mut!((*This).reqheaders) {
        list_remove(core::ptr::addr_of_mut!((*header).entry));
        SysFreeString((*header).header);
        SysFreeString((*header).value);
        free(header as *mut core::ffi::c_void);
        header = header2;
        header2 = ((*header).entry.next as *mut u8)
            .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    }
}

unsafe extern "C" fn impl_from_IBindStatusCallback(iface: *mut IBindStatusCallback) -> *mut BindStatusCallback {
    return CONTAINING_RECORD!(iface, BindStatusCallback, IBindStatusCallback_iface);
}

unsafe extern "C" fn impl_from_IHttpNegotiate(iface: *mut IHttpNegotiate) -> *mut BindStatusCallback {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BindStatusCallback, IHttpNegotiate_iface)) as *mut BindStatusCallback;
}

unsafe extern "C" fn impl_from_IAuthenticate(iface: *mut IAuthenticate) -> *mut BindStatusCallback {
    return CONTAINING_RECORD!(iface, BindStatusCallback, IAuthenticate_iface);
}

unsafe extern "C" fn BindStatusCallback_Detach(bsc: *mut BindStatusCallback) {
    if !bsc.is_null() {
        if !(*bsc).binding.is_null() {
            IBinding_Abort((*bsc).binding);
        }
        (*(*bsc).request).bsc = core::ptr::null_mut();
        (*bsc).request = core::ptr::null_mut();
        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bsc).IBindStatusCallback_iface));
    }
}
unsafe extern "system" fn BindStatusCallback_QueryInterface(
    mut iface: *mut IBindStatusCallback,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    *ppv = core::ptr::null_mut();
    WINE_TRACE!("(%p)->(%s, %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
    if IsEqualGUID!(&raw const IID_IUnknown, riid)
        || IsEqualGUID!(&raw const IID_IBindStatusCallback, riid)
    {
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHttpNegotiate, riid) {
        *ppv = &raw mut (*This).IHttpNegotiate_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IAuthenticate, riid) {
        *ppv = &raw mut (*This).IAuthenticate_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IServiceProvider, riid)
        || IsEqualGUID!(&raw const IID_IBindStatusCallbackEx, riid)
        || IsEqualGUID!(&raw const IID_IInternetProtocol, riid)
        || IsEqualGUID!(&raw const IID_IHttpNegotiate2, riid)
    {
        return E_NOINTERFACE;
    }
    if !(*ppv).is_null() {
        IBindStatusCallback_AddRef(iface);
        return S_OK;
    }
    WINE_FIXME!("Unsupported riid = %s\n", debugstr_guid(riid as *const _GUID));
    return E_NOINTERFACE;
}
unsafe extern "system" fn BindStatusCallback_AddRef(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        if !(*This).binding.is_null() {
            IBinding_Release((*This).binding);
        }
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        if !(*This).body.is_null() {
            GlobalFree((*This).body);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn BindStatusCallback_OnStartBinding(iface: *mut IBindStatusCallback, reserved: DWORD, pbind: *mut IBinding) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    if pbind.is_null() { return E_INVALIDARG; }
    (*This).binding = pbind;
    IBinding_AddRef(pbind);
    httprequest_setreadystate((*This).request, READYSTATE_LOADED);
    return CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, core::ptr::addr_of_mut!((*This).stream));
}
unsafe extern "system" fn BindStatusCallback_GetPriority(iface: *mut IBindStatusCallback, pPriority: *mut LONG) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn BindStatusCallback_OnLowResource(
    iface: *mut IBindStatusCallback,
    reserved: DWORD,
) -> HRESULT {
    // TRACE("%p, %ld.\n", iface, reserved);
    E_NOTIMPL
}
unsafe extern "system" fn BindStatusCallback_OnProgress(
    iface: *mut IBindStatusCallback,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
    ulStatusCode: ULONG,
    szStatusText: LPCWSTR,
) -> HRESULT {
    // TRACE("%p, %lu, %lu, %lu, %s.\n", iface, ulProgress, ulProgressMax, ulStatusCode, debugstr_w(szStatusText));
    S_OK
}

unsafe extern "system" fn BindStatusCallback_OnStopBinding(
    iface: *mut IBindStatusCallback,
    hr: HRESULT,
    error: LPCWSTR,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    TRACE!("%p, %#lx, %s.\n", iface, hr, debugstr_w(error));

    if !(*This).binding.is_null() {
        IBinding_Release((*This).binding);
        (*This).binding = core::ptr::null_mut::<IBinding>();
    }

    if hr == S_OK {
        BindStatusCallback_Detach((*(*This).request).bsc);
        (*(*This).request).bsc = This;
        httprequest_setreadystate((*This).request, READYSTATE_COMPLETE);
    }

    return S_OK;
}

unsafe extern "system" fn BindStatusCallback_GetBindInfo(
    iface: *mut IBindStatusCallback,
    bind_flags: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);

    *bind_flags = 0 as DWORD;
    if (*(*This).request).async_ != 0 {
        *bind_flags |= BINDF_ASYNCHRONOUS as DWORD;
    }

    if (*(*This).request).verb as ::core::ffi::c_uint
        != BINDVERB_GET as ::core::ffi::c_uint
        && !(*This).body.is_null()
    {
        (*pbindinfo).stgmedData.tymed = TYMED_HGLOBAL as DWORD;
        (*pbindinfo).stgmedData.__bindgen_anon_1.hGlobal = (*This).body;
        (*pbindinfo).cbstgmedData = GlobalSize((*This).body) as DWORD;
        /* callback owns passed body pointer */
        IBindStatusCallback_QueryInterface(
            iface,
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!((*pbindinfo).stgmedData.pUnkForRelease)
                as *mut *mut ::core::ffi::c_void,
        );
    }

    (*pbindinfo).dwBindVerb = (*(*This).request).verb as DWORD;
    if (*(*This).request).verb as ::core::ffi::c_uint
        == BINDVERB_CUSTOM as ::core::ffi::c_uint
    {
        (*pbindinfo).szCustomVerb = CoTaskMemAlloc(
            (SysStringByteLen((*(*This).request).custom) as SIZE_T)
                .wrapping_add(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        lstrcpyW(
            (*pbindinfo).szCustomVerb,
            (*(*This).request).custom as LPCWSTR,
        );
    }

    return S_OK as HRESULT;
}

unsafe extern "system" fn BindStatusCallback_OnDataAvailable(
    iface: *mut IBindStatusCallback,
    flags: DWORD,
    size: DWORD,
    format: *mut FORMATETC,
    stgmed: *mut STGMEDIUM,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    let mut read: DWORD = 0;
    let mut written: DWORD = 0;
    let mut buf: [BYTE; 4096] = [0; 4096];
    let mut hr: HRESULT;

    TRACE!(
        "%p, %#lx, %lu, %p, %p.\n",
        iface,
        flags,
        size,
        format,
        stgmed
    );

    loop {
        hr = IStream_Read(
            (*stgmed).__bindgen_anon_1.pstm,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *mut core::ffi::c_void,
            core::mem::size_of::<[BYTE; 4096]>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if hr != S_OK {
            break;
        }

        hr = IStream_Write(
            (*This).stream,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *const core::ffi::c_void,
            read as ULONG,
            core::ptr::addr_of_mut!(written),
        );

        if !((hr == S_OK)
            && written != 0
            && read != 0)
        {
            break;
        }
    }

    httprequest_setreadystate((*This).request, READYSTATE_INTERACTIVE);

    return S_OK;
}
unsafe extern "system" fn BindStatusCallback_OnObjectAvailable(iface: *mut IBindStatusCallback, riid: REFIID, punk: *mut IUnknown) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IBindStatusCallback(iface);
    FIXME!("(%p)->(%s %p): stub\n", This, debugstr_guid(riid), punk);
    return E_NOTIMPL;
}

unsafe extern "system" fn BSCHttpNegotiate_QueryInterface(iface: *mut IHttpNegotiate, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    return IBindStatusCallback_QueryInterface(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface), riid, ppv);
}

unsafe extern "system" fn BSCHttpNegotiate_AddRef(iface: *mut IHttpNegotiate) -> ULONG {
    let mut This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn BSCHttpNegotiate_Release(iface: *mut IHttpNegotiate) -> ULONG {
    let mut This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn BSCHttpNegotiate_BeginningTransaction(
    iface: *mut IHttpNegotiate,
    url: LPCWSTR,
    headers: LPCWSTR,
    reserved: DWORD,
    add_headers: *mut LPWSTR,
) -> HRESULT {
    static content_type_utf8W: [WCHAR; 41] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0054, 0x0079,
    0x0070, 0x0065, 0x003A, 0x0020, 0x0074, 0x0065, 0x0078, 0x0074, 0x002F, 0x0070,
    0x006C, 0x0061, 0x0069, 0x006E, 0x003B, 0x0063, 0x0068, 0x0061, 0x0072, 0x0073,
    0x0065, 0x0074, 0x003D, 0x0075, 0x0074, 0x0066, 0x002D, 0x0038, 0x000D, 0x000A,
    0x0000,
];
    static refererW: [WCHAR; 10] = [0x0052u16, 0x0065, 0x0066, 0x0065, 0x0072, 0x0065, 0x0072, 0x003A, 0x0020, 0x0000];

    let mut This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    let mut entry: *const httpheader = core::ptr::null();
    let mut base_uri: BSTR = core::ptr::null_mut();
    let mut buff: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut size: i32 = 0;

    *add_headers = core::ptr::null_mut();

    if (*(*This).request).use_utf8_content != 0 {
        size = core::mem::size_of::<[WCHAR; 41]>() as i32;
    }

    if list_empty(core::ptr::addr_of_mut!((*(*This).request).reqheaders)) == 0 {
        size = size.wrapping_add(
            (*(*This).request)
                .reqheader_size
                .wrapping_mul(core::mem::size_of::<WCHAR>() as i32),
        );
    }

    if !(*(*This).request).base_uri.is_null() {
        IUri_GetRawUri(
            (*(*This).request).base_uri,
            core::ptr::addr_of_mut!(base_uri),
        );
        size = size.wrapping_add(
            (SysStringLen(base_uri) as i32)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as i32)
                .wrapping_add(core::mem::size_of::<[WCHAR; 10]>() as i32)
                .wrapping_add(core::mem::size_of::<[WCHAR; 3]>() as i32),
        );
    }

    if size == 0 {
        SysFreeString(base_uri);
        return S_OK;
    }

    buff = CoTaskMemAlloc(size as SIZE_T) as *mut WCHAR;
    if buff.is_null() {
        SysFreeString(base_uri);
        return E_OUTOFMEMORY;
    }

    ptr = buff;
    if (*(*This).request).use_utf8_content != 0 {
        lstrcpyW(
            ptr as LPWSTR,
            core::ptr::addr_of!(content_type_utf8W) as LPCWSTR,
        );
        ptr = ptr.offset(
            (ARRAY_SIZE!(content_type_utf8W) - 1) as isize,
        );
    }

    if !base_uri.is_null() {
        lstrcpyW(ptr as LPWSTR, core::ptr::addr_of!(refererW) as LPCWSTR);
        lstrcatW(ptr as LPWSTR, base_uri as LPCWSTR);
        lstrcatW(ptr as LPWSTR, core::ptr::addr_of!(crlfW) as LPCWSTR);
        ptr = ptr.offset(
            (lstrlenW(core::ptr::addr_of!(refererW) as LPCWSTR) as UINT)
                .wrapping_add(SysStringLen(base_uri))
                .wrapping_add(
                    lstrlenW(core::ptr::addr_of!(crlfW) as LPCWSTR) as UINT,
                ) as isize,
        );
        SysFreeString(base_uri);
    }

    /* user headers */
    entry = ((*(*This).request).reqheaders.next as *mut i8)
        .offset(-(core::mem::offset_of!(httpheader, entry) as isize))
        as *mut httpheader;
    while core::ptr::addr_of!((*entry).entry)
        != core::ptr::addr_of_mut!((*(*This).request).reqheaders) as *const list
    {
        lstrcpyW(ptr as LPWSTR, (*entry).header as LPCWSTR);
        ptr = ptr.offset(SysStringLen((*entry).header) as isize);

        lstrcpyW(ptr as LPWSTR, core::ptr::addr_of!(colspaceW) as LPCWSTR);
        ptr = ptr.offset((ARRAY_SIZE!(colspaceW) - 1) as isize);

        lstrcpyW(ptr as LPWSTR, (*entry).value as LPCWSTR);
        ptr = ptr.offset(SysStringLen((*entry).value) as isize);

        lstrcpyW(ptr as LPWSTR, core::ptr::addr_of!(crlfW) as LPCWSTR);
        ptr = ptr.offset((ARRAY_SIZE!(crlfW) - 1) as isize);

        entry = ((*entry).entry.next as *mut i8)
            .offset(-(core::mem::offset_of!(httpheader, entry) as isize))
            as *mut httpheader;
    }

    *add_headers = buff as LPWSTR;

    return S_OK;
}

unsafe extern "C" fn add_response_header(
    mut This: *mut httprequest,
    mut data: *const WCHAR,
    mut len: ::core::ffi::c_int,
) {
    let mut entry: *mut httpheader = ::core::ptr::null_mut::<httpheader>();
    let mut ptr: *const WCHAR = data;
    let mut header: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut value: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    while *ptr != 0 {
        if *ptr as ::core::ffi::c_int == ':' as i32 {
            header = SysAllocStringLen(
                data as *const OLECHAR,
                ptr.offset_from(data) as ::core::ffi::c_longlong as UINT,
            );
            loop {
                ptr = ptr.offset(1);
                if !(*ptr as ::core::ffi::c_int == ' ' as i32) {
                    break;
                }
            }
            value = SysAllocStringLen(
                ptr as *const OLECHAR,
                (len as ::core::ffi::c_longlong - ptr.offset_from(data) as ::core::ffi::c_longlong)
                    as UINT,
            );
            break;
        } else {
            ptr = ptr.offset(1);
        }
    }
    if *ptr == 0 {
        return;
    }
    WINE_TRACE!("got header %s:%s\n", debugstr_w(header as *const WCHAR), debugstr_w(value as *const WCHAR));
    entry = malloc(::core::mem::size_of::<httpheader>() as size_t) as *mut httpheader;
    (*entry).header = header;
    (*entry).value = value;
    list_add_head(&raw mut (*This).respheaders, &raw mut (*entry).entry);
}
unsafe extern "system" fn BSCHttpNegotiate_OnResponse(iface: *mut IHttpNegotiate, code: DWORD, resp_headers: LPCWSTR, req_headers: LPCWSTR, add_reqheaders: *mut LPWSTR) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IHttpNegotiate(iface);
    TRACE!("%p, %ld, %s, %s, %p.\n", iface, code, debugstr_w(resp_headers), debugstr_w(req_headers), add_reqheaders);

    (*(*This).request).status = code as LONG;
    /* store headers and status text */
    free_response_headers((*This).request);
    SysFreeString((*(*This).request).status_text);
    (*(*This).request).status_text = core::ptr::null_mut();
    if !resp_headers.is_null() {
        let mut ptr: *const WCHAR = core::ptr::null();
        let mut line: *const WCHAR = core::ptr::null();
        let mut status_text: *const WCHAR = core::ptr::null();

        ptr = resp_headers as *const WCHAR;
        line = ptr;

        /* skip HTTP-Version */
        ptr = wcschr(ptr, ' ' as WCHAR) as *const WCHAR;
        if !ptr.is_null() {
            /* skip Status-Code */
            ptr = ptr.offset(1);
            ptr = wcschr(ptr, ' ' as WCHAR) as *const WCHAR;
            if !ptr.is_null() {
                ptr = ptr.offset(1);
                status_text = ptr;
                /* now it supposed to end with CRLF */
                while *ptr != 0 {
                    if *ptr == '\r' as WCHAR && (*(ptr.offset(1 as isize))) == '\n' as WCHAR {
                        line = ptr.offset(2 as isize);
                        (*(*This).request).status_text = SysAllocStringLen(status_text, ptr.offset_from(status_text) as UINT);
                        TRACE!("status text %s\n", debugstr_w((*(*This).request).status_text));
                        break;
                    }
                    ptr = ptr.offset(1);
                }
            }
        }

        /* store as unparsed string for now */
        (*(*This).request).raw_respheaders = SysAllocString(line);
    }

    return S_OK;
}

unsafe extern "system" fn Authenticate_QueryInterface(iface: *mut IAuthenticate, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BindStatusCallback = impl_from_IAuthenticate(iface);
    return IBindStatusCallback_QueryInterface(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface), riid, ppv);
}

unsafe extern "system" fn Authenticate_AddRef(iface: *mut IAuthenticate) -> ULONG {
    let mut This: *mut BindStatusCallback = impl_from_IAuthenticate(iface);
    return IBindStatusCallback_AddRef(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn Authenticate_Release(iface: *mut IAuthenticate) -> ULONG {
    let mut This: *mut BindStatusCallback = impl_from_IAuthenticate(iface);
    return IBindStatusCallback_Release(core::ptr::addr_of_mut!((*This).IBindStatusCallback_iface));
}

unsafe extern "system" fn Authenticate_Authenticate(
    iface: *mut IAuthenticate,
    hwnd: *mut HWND,
    username: *mut LPWSTR,
    password: *mut LPWSTR,
) -> HRESULT {
    let This: *mut BindStatusCallback = impl_from_IAuthenticate(iface);
    let request: *mut httprequest = (*This).request;

    if !(*request).user.is_null() && *(*request).user as i32 != 0 {
        if !hwnd.is_null() {
            *hwnd = core::ptr::null_mut();
        }
        *username = CoTaskMemAlloc(
            (SysStringByteLen((*request).user) as SIZE_T)
                .wrapping_add(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        *password = CoTaskMemAlloc(
            (SysStringByteLen((*request).password) as SIZE_T)
                .wrapping_add(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*username).is_null() || (*password).is_null() {
            CoTaskMemFree(*username as LPVOID);
            CoTaskMemFree(*password as LPVOID);
            return E_OUTOFMEMORY;
        }

        memcpy(
            *username as *mut core::ffi::c_void,
            (*request).user as *const core::ffi::c_void,
            ((SysStringByteLen((*request).user) as SIZE_T)
                .wrapping_add(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        );
        memcpy(
            *password as *mut core::ffi::c_void,
            (*request).password as *const core::ffi::c_void,
            ((SysStringByteLen((*request).password) as SIZE_T)
                .wrapping_add(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        );
    }

    return S_OK;
}

unsafe extern "C" fn BindStatusCallback_create(mut This: *mut httprequest, mut obj: *mut *mut BindStatusCallback, mut body: *const VARIANT) -> HRESULT {
    let mut bsc: *mut BindStatusCallback = ::core::ptr::null_mut::<BindStatusCallback>();
    let mut pbc: *mut IBindCtx = ::core::ptr::null_mut::<IBindCtx>();
    let mut hr: HRESULT = 0;
    let mut size: LONG = 0;
    bsc = malloc(::core::mem::size_of::<BindStatusCallback>() as size_t) as *mut BindStatusCallback;
    if bsc.is_null() {
        return E_OUTOFMEMORY;
    }
    (*bsc).IBindStatusCallback_iface.lpVtbl = &raw const BindStatusCallbackVtbl;
    (*bsc).IHttpNegotiate_iface.lpVtbl = &raw const BSCHttpNegotiateVtbl;
    (*bsc).IAuthenticate_iface.lpVtbl = &raw const AuthenticateVtbl;
    (*bsc).ref_ = 1;
    (*bsc).request = This;
    (*bsc).binding = ::core::ptr::null_mut::<IBinding>();
    (*bsc).stream = ::core::ptr::null_mut::<IStream>();
    (*bsc).body = ::core::ptr::null_mut();

    (*This).use_utf8_content = (FALSE as i32);

    if (*This).verb as ::core::ffi::c_int != BINDVERB_GET {
        let mut send_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut sa: *mut SAFEARRAY = ::core::ptr::null_mut::<SAFEARRAY>();

        if (*body).n1.n2.vt as ::core::ffi::c_int == ((VT_VARIANT | (VT_BYREF as u16))) as _ {
            body = (*body).n1.n2.n3.pvarVal as *const VARIANT;
        }

        match (*body).n1.n2.vt as ::core::ffi::c_int {
            x if x == VT_BSTR => {
                let mut len: ::core::ffi::c_int = SysStringLen((*body).n1.n2.n3.bstrVal) as ::core::ffi::c_int;
                let mut str: *const WCHAR = (*body).n1.n2.n3.bstrVal as *const WCHAR;
                let mut i: UINT = 0;
                let mut cp: UINT = 0;
                cp = CP_ACP;
                i = 0;
                while i < len as UINT {
                    if *str.offset(i as isize) as ::core::ffi::c_int > 127 {
                        cp = CP_UTF8;
                        break;
                    } else {
                        i = i.wrapping_add(1);
                    }
                }
                size = WideCharToMultiByte(
                    cp,
                    0,
                    str as LPCWSTR,
                    len,
                    ::core::ptr::null_mut::<CHAR>(),
                    0,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                ) as LONG;
                ptr = malloc(size as size_t);
                if ptr.is_null() {
                    free(bsc as *mut ::core::ffi::c_void);
                    return E_OUTOFMEMORY;
                }
                WideCharToMultiByte(
                    cp,
                    0,
                    str as LPCWSTR,
                    len,
                    ptr as LPSTR,
                    size as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                if cp == CP_UTF8 {
                    (*This).use_utf8_content = (TRUE as i32);
                }
            }
            x if x == (VT_ARRAY | VT_UI1) => {
                sa = (*body).n1.n2.n3.parray;
                hr = SafeArrayAccessData(sa, &raw mut ptr);
                if hr != S_OK {
                    free(bsc as *mut ::core::ffi::c_void);
                    return hr;
                }
                hr = SafeArrayGetUBound(sa, 1, &raw mut size);
                if hr != S_OK {
                    SafeArrayUnaccessData(sa);
                    free(bsc as *mut ::core::ffi::c_void);
                    return hr;
                }
                size += 1;
            }
            x => {
                if x != VT_EMPTY && x != VT_ERROR && x != VT_NULL {
                    FIXME!("unsupported body data type %d\n", (*body).n1.n2.vt as ::core::ffi::c_int);
                }
                ptr = ::core::ptr::null_mut();
                size = 0;
            }
        }

        if size != 0 {
            (*bsc).body = GlobalAlloc(GMEM_FIXED, size as SIZE_T);
            if (*bsc).body.is_null() {
                if (*body).n1.n2.vt as ::core::ffi::c_int == VT_BSTR {
                    free(ptr);
                } else if (*body).n1.n2.vt as ::core::ffi::c_int == (VT_ARRAY | VT_UI1) {
                    SafeArrayUnaccessData(sa);
                }

                free(bsc as *mut ::core::ffi::c_void);
                return E_OUTOFMEMORY;
            }

            send_data = GlobalLock((*bsc).body) as *mut ::core::ffi::c_void;
            memcpy(send_data, ptr, size as size_t);
            GlobalUnlock((*bsc).body);
        }

        if (*body).n1.n2.vt as ::core::ffi::c_int == VT_BSTR {
            free(ptr);
        } else if (*body).n1.n2.vt as ::core::ffi::c_int == (VT_ARRAY | VT_UI1) {
            SafeArrayUnaccessData(sa);
        }
    }

    hr = CreateBindCtx(0, &raw mut pbc);
    if hr == S_OK {
        hr = RegisterBindStatusCallback(
            pbc,
            &raw mut (*bsc).IBindStatusCallback_iface,
            ::core::ptr::null_mut::<*mut IBindStatusCallback>(),
            0,
        );
    }
    if hr == S_OK {
        let mut moniker: *mut IMoniker = ::core::ptr::null_mut::<IMoniker>();

        hr = CreateURLMonikerEx2(
            ::core::ptr::null_mut::<IMoniker>(),
            (*This).uri,
            &raw mut moniker,
            URL_MK_UNIFORM,
        );
        if hr == S_OK {
            let mut stream: *mut IStream = ::core::ptr::null_mut::<IStream>();

            hr = IMoniker_BindToStorage(
                moniker,
                pbc,
                ::core::ptr::null_mut::<IMoniker>(),
                &raw const IID_IStream,
                &raw mut stream as *mut *mut ::core::ffi::c_void,
            );
            IMoniker_Release(moniker);
            if !stream.is_null() {
                IStream_Release(stream);
            }
        }
    }

    if !pbc.is_null() {
        IBindCtx_Release(pbc);
    }

    if hr < 0 {
        IBindStatusCallback_Release(&raw mut (*bsc).IBindStatusCallback_iface);
        bsc = ::core::ptr::null_mut::<BindStatusCallback>();
    }

    *obj = bsc;
    return hr;
}

unsafe extern "C" fn verify_uri(This: *mut httprequest, uri: *mut IUri) -> HRESULT {
    let mut scheme: DWORD = 0;
    let mut base_scheme: DWORD = 0;
    let mut host: BSTR = core::ptr::null_mut();
    let mut base_host: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if ((*This).safeopt & INTERFACESAFE_FOR_UNTRUSTED_DATA) == 0 {
        return S_OK;
    }

    if (*This).base_uri.is_null() {
        return E_ACCESSDENIED;
    }

    hr = IUri_GetScheme(uri, core::ptr::addr_of_mut!(scheme));
    if hr < 0 {
        return hr;
    }

    hr = IUri_GetScheme((*This).base_uri, core::ptr::addr_of_mut!(base_scheme));
    if hr < 0 {
        return hr;
    }

    if scheme != base_scheme {
        WARN!("Schemes don't match\n");
        return E_ACCESSDENIED;
    }

    if scheme == (INTERNET_SCHEME_UNKNOWN) as u32 {
        return E_ACCESSDENIED;
    }

    hr = IUri_GetHost(uri, core::ptr::addr_of_mut!(host));
    if hr < 0 {
        return hr;
    }

    hr = IUri_GetHost((*This).base_uri, core::ptr::addr_of_mut!(base_host));
    if hr >= 0 {
        if wcsicmp(host, base_host) != 0 {
            WARN!("Hosts don't match\n");
            hr = E_ACCESSDENIED;
        }
        SysFreeString(base_host);
    }

    SysFreeString(host);
    return hr;
}

unsafe extern "C" fn httprequest_open(This: *mut httprequest, method: BSTR, url: BSTR, mut async_0: VARIANT, mut user: VARIANT, mut password: VARIANT) -> HRESULT {
    static MethodHeadW: [WCHAR; 5] = [0x0048u16, 0x0045, 0x0041, 0x0044, 0x0000];
    static MethodGetW: [WCHAR; 4] = [0x0047u16, 0x0045, 0x0054, 0x0000];
    static MethodPutW: [WCHAR; 4] = [0x0050u16, 0x0055, 0x0054, 0x0000];
    static MethodPostW: [WCHAR; 5] = [0x0050u16, 0x004F, 0x0053, 0x0054, 0x0000];
    static MethodDeleteW: [WCHAR; 7] = [0x0044u16, 0x0045, 0x004C, 0x0045, 0x0054, 0x0045, 0x0000];
    static MethodPropFindW: [WCHAR; 9] = [0x0050u16, 0x0052, 0x004F, 0x0050, 0x0046, 0x0049, 0x004E, 0x0044, 0x0000];
    let mut str: VARIANT = core::mem::zeroed();
    let mut is_async: VARIANT = core::mem::zeroed();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if method.is_null() || url.is_null() {
        return E_INVALIDARG;
    }

    /* free previously set data */
    if !(*This).uri.is_null() {
        IUri_Release((*This).uri);
        (*This).uri = core::ptr::null_mut();
    }

    SysFreeString((*This).user);
    SysFreeString((*This).password);
    (*This).password = core::ptr::null_mut();
    (*This).user = (*This).password;
    free_request_headers(This);

    if wcsicmp(method as *const WCHAR, core::ptr::addr_of!(MethodGetW) as *const WCHAR) == 0
    {
        (*This).verb = (BINDVERB_GET as u32);
    }
    else if wcsicmp(method as *const WCHAR, core::ptr::addr_of!(MethodPutW) as *const WCHAR) == 0
    {
        (*This).verb = (BINDVERB_PUT as u32);
    }
    else if wcsicmp(method as *const WCHAR, core::ptr::addr_of!(MethodPostW) as *const WCHAR) == 0
    {
        (*This).verb = (BINDVERB_POST as u32);
    }
    else if wcsicmp(method as *const WCHAR, core::ptr::addr_of!(MethodDeleteW) as *const WCHAR) == 0
        || wcsicmp(method as *const WCHAR, core::ptr::addr_of!(MethodHeadW) as *const WCHAR) == 0
        || wcsicmp(method as *const WCHAR, core::ptr::addr_of!(MethodPropFindW) as *const WCHAR) == 0
    {
        (*This).verb = (BINDVERB_CUSTOM as u32);
        SysReAllocString(core::ptr::addr_of_mut!((*This).custom), method as *const OLECHAR);
    }
    else
    {
        (*This).verb = (1 as u32).wrapping_neg();
        return E_FAIL;
    }

    if !(*This).base_uri.is_null() {
        hr = CoInternetCombineUrlEx((*This).base_uri, url as LPCWSTR, 0, core::ptr::addr_of_mut!(uri), 0);
    } else {
        hr = CreateUri(url as LPCWSTR, 0, 0, core::ptr::addr_of_mut!(uri));
    }
    if hr < 0 {
        WARN!("Could not create IUri object, hr %#lx.\n", hr);
        return hr;
    }

    hr = verify_uri(This, uri);
    if hr < 0 {
        IUri_Release(uri);
        return hr;
    }

    VariantInit(core::ptr::addr_of_mut!(str));
    hr = VariantChangeType(core::ptr::addr_of_mut!(str), core::ptr::addr_of_mut!(user), 0, (VT_BSTR as u16));
    if hr == S_OK {
        (*This).user = V_BSTR!(core::ptr::addr_of_mut!(str));
    }

    VariantInit(core::ptr::addr_of_mut!(str));
    hr = VariantChangeType(core::ptr::addr_of_mut!(str), core::ptr::addr_of_mut!(password), 0, (VT_BSTR as u16));
    if hr == S_OK {
        (*This).password = V_BSTR!(core::ptr::addr_of_mut!(str));
    }

    /* add authentication info */
    if !(*This).user.is_null() && *(*This).user != 0
    {
        let mut builder: *mut IUriBuilder = core::ptr::null_mut();

        hr = CreateIUriBuilder(uri, 0, 0, core::ptr::addr_of_mut!(builder));
        if hr == S_OK
        {
            let mut full_uri: *mut IUri = core::ptr::null_mut();

            IUriBuilder_SetUserName(builder, (*This).user);
            IUriBuilder_SetPassword(builder, (*This).password);
            hr = IUriBuilder_CreateUri(builder, (1 as u32).wrapping_neg(), 0, 0, core::ptr::addr_of_mut!(full_uri));
            if hr == S_OK
            {
                IUri_Release(uri);
                uri = full_uri;
            }
            else {
                WARN!("failed to create modified uri, hr %#lx.\n", hr);
            }
            IUriBuilder_Release(builder);
        }
        else {
            WARN!("IUriBuilder creation failed, hr %#lx.\n", hr);
        }
    }

    (*This).uri = uri;

    VariantInit(core::ptr::addr_of_mut!(is_async));
    hr = VariantChangeType(core::ptr::addr_of_mut!(is_async), core::ptr::addr_of_mut!(async_0), 0, VT_BOOL);
    (*This).async_ = (hr == S_OK && V_BOOL!(core::ptr::addr_of_mut!(is_async)) != 0) as BOOL;

    httprequest_setreadystate(This, READYSTATE_LOADING);

    return S_OK;
}

unsafe extern "C" fn httprequest_setRequestHeader(This: *mut httprequest, header: BSTR, value: BSTR) -> HRESULT {
    let mut entry: *mut httpheader = ::core::ptr::null_mut::<httpheader>();
    if header.is_null() || *header == 0 {
        return E_INVALIDARG;
    }
    if (*This).state as ::core::ffi::c_uint != READYSTATE_LOADING as ::core::ffi::c_uint {
        return E_FAIL;
    }
    if value.is_null() {
        return E_INVALIDARG;
    }
    entry = ((*This).reqheaders.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(httpheader, entry) as isize),
    ) as *mut httpheader;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).reqheaders) {
        if wcscmp((*entry).header as *const wchar_t, header as *const wchar_t)
            == 0
        {
            let length: LONG = SysStringLen((*entry).value) as LONG;
            let mut hr: HRESULT = 0;

            hr = if SysReAllocString(core::ptr::addr_of_mut!((*entry).value), value as *const OLECHAR) != 0 {
                S_OK
            } else {
                E_OUTOFMEMORY
            };

            if hr == S_OK {
                (*This).reqheader_size = ((*This).reqheader_size as UINT)
                    .wrapping_add(
                        (SysStringLen((*entry).value) as UINT).wrapping_sub(length as UINT),
                    ) as LONG;
            }
            return hr;
        }
        entry = ((*entry).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(httpheader, entry) as isize),
        ) as *mut httpheader;
    }

    entry = malloc(core::mem::size_of::<httpheader>() as size_t) as *mut httpheader;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    (*entry).header = SysAllocString(header as *const OLECHAR);
    (*entry).value = SysAllocString(value as *const OLECHAR);

    (*This).reqheader_size = ((*This).reqheader_size as UINT)
        .wrapping_add(SysStringLen((*entry).header) as UINT)
        .wrapping_add(ARRAY_SIZE!(colspaceW) as UINT)
        .wrapping_add(SysStringLen((*entry).value) as UINT)
        .wrapping_add(ARRAY_SIZE!(crlfW) as UINT)
        .wrapping_sub(1 as UINT) as LONG;

    list_add_head(core::ptr::addr_of_mut!((*This).reqheaders), core::ptr::addr_of_mut!((*entry).entry));

    return S_OK;
}

unsafe extern "C" fn httprequest_getResponseHeader(
    This: *mut httprequest,
    header: BSTR,
    value: *mut BSTR,
) -> HRESULT {
    let mut entry: *mut httpheader = core::ptr::null_mut();

    if header.is_null() {
        return E_INVALIDARG;
    }
    if value.is_null() {
        return E_POINTER;
    }

    if !(*This).raw_respheaders.is_null()
        && list_empty(core::ptr::addr_of_mut!((*This).respheaders)) != 0
    {
        let mut ptr: *mut WCHAR;
        let mut line: *mut WCHAR;

        ptr = (*This).raw_respheaders as *mut WCHAR;
        line = ptr;
        while *ptr != 0 {
            if *ptr == '\r' as u16
                && *ptr.offset(1 as isize) == '\n' as u16
            {
                add_response_header(
                    This,
                    line,
                    ptr.offset_from(line) as core::ffi::c_longlong as core::ffi::c_int,
                );
                ptr = ptr.offset(1);
                ptr = ptr.offset(1);
                line = ptr;
                continue;
            }
            ptr = ptr.offset(1);
        }
    }

    entry = ((*This).respheaders.next as *mut u8)
        .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).respheaders) {
        if wcsicmp((*entry).header, header) == 0 {
            *value = SysAllocString((*entry).value);
            WINE_TRACE!("header value %s\n", debugstr_w(*value as *const WCHAR));
            return S_OK;
        }
        entry = ((*entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(httpheader, entry)) as *mut httpheader;
    }

    return S_FALSE;
}

unsafe extern "C" fn httprequest_getAllResponseHeaders(This: *mut httprequest, respheaders: *mut BSTR) -> HRESULT {
    if respheaders.is_null() {
        return E_POINTER;
    }

    *respheaders = SysAllocString((*This).raw_respheaders as *const OLECHAR);

    return S_OK;
}

unsafe extern "C" fn httprequest_send(This: *mut httprequest, mut body: VARIANT) -> HRESULT {
    let mut bsc: *mut BindStatusCallback = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*This).state as ::core::ffi::c_uint
        != READYSTATE_LOADING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return E_FAIL;
    }

    hr = BindStatusCallback_create(This, core::ptr::addr_of_mut!(bsc), core::ptr::addr_of_mut!(body));
    if hr < 0 {
        /* success path to detach it is OnStopBinding call */
        BindStatusCallback_Detach(bsc);
    }

    return hr;
}

unsafe extern "C" fn httprequest_abort(This: *mut httprequest) -> HRESULT {
    BindStatusCallback_Detach((*This).bsc);

    httprequest_setreadystate(This, READYSTATE_UNINITIALIZED);

    return S_OK;
}

unsafe extern "C" fn httprequest_get_status(This: *mut httprequest, status: *mut LONG) -> HRESULT {
    if status.is_null() {
        return E_POINTER;
    }
    *status = (*This).status;
    return if (*This).state == READYSTATE_COMPLETE {
        S_OK
    } else {
        E_FAIL
    };
}

unsafe extern "C" fn httprequest_get_statusText(This: *mut httprequest, status: *mut BSTR) -> HRESULT {
    if status.is_null() {
        return E_POINTER;
    }
    if (*This).state as u32 != READYSTATE_COMPLETE as u32 {
        return E_FAIL;
    }

    *status = SysAllocString((*This).status_text as *const OLECHAR);

    return S_OK;
}

unsafe extern "C" fn detect_response_encoding(in_: *const BYTE, len: u32) -> u32 {
    if len >= 4 {
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UCS4BE as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UCS4LE as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UCS4_2143 as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UCS4_3412 as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0x4c as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0x6f as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0xa7 as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0x94 as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_EBCDIC as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0x3f as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0x78 as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0x6d as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UTF8 as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0x3f as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UTF16LE as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0x3c as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *in_.offset(3 as isize) as ::core::ffi::c_int == 0x3f as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UTF16BE as u32;
        }
    }

    if len >= 3 {
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0xef as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0xbb as ::core::ffi::c_int
            && *in_.offset(2 as isize) as ::core::ffi::c_int == 0xbf as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UTF8 as u32;
        }
    }

    if len >= 2 {
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0xfe as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UTF16BE as u32;
        }
        if *in_.offset(0 as isize) as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
            && *in_.offset(1 as isize) as ::core::ffi::c_int == 0xfe as ::core::ffi::c_int
        {
            return RESPONSE_ENCODING_UTF16LE as u32;
        }
    }

    return RESPONSE_ENCODING_NONE as u32;
}

unsafe extern "C" fn httprequest_get_responseText(This: *mut httprequest, body: *mut BSTR) -> HRESULT {
    let mut hglobal: HGLOBAL = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut hr: HRESULT = 0;
    if body.is_null() {
        return E_POINTER;
    }
    if (*This).state as ::core::ffi::c_uint != READYSTATE_COMPLETE as ::core::ffi::c_uint {
        return E_FAIL;
    }
    hr = GetHGlobalFromStream((*(*This).bsc).stream as LPSTREAM, core::ptr::addr_of_mut!(hglobal));
    if hr == S_OK {
        let mut ptr: *const ::core::ffi::c_char = GlobalLock(hglobal) as *const ::core::ffi::c_char;
        let mut size: DWORD = GlobalSize(hglobal) as DWORD;
        let mut encoding: ::core::ffi::c_uint = RESPONSE_ENCODING_NONE as ::core::ffi::c_uint;

        /* try to determine data encoding */
        if size >= 4 as DWORD {
            encoding = detect_response_encoding(ptr as *const BYTE, 4 as ::core::ffi::c_uint);

            if encoding != RESPONSE_ENCODING_UTF8 as ::core::ffi::c_uint
                && encoding != RESPONSE_ENCODING_UTF16LE as ::core::ffi::c_uint
                && encoding != RESPONSE_ENCODING_NONE as ::core::ffi::c_uint
            {
                GlobalUnlock(hglobal);
                return E_FAIL;
            }
        }

        /* without BOM assume UTF-8 */
        if encoding == RESPONSE_ENCODING_UTF8 as ::core::ffi::c_uint
            || encoding == RESPONSE_ENCODING_NONE as ::core::ffi::c_uint
        {
            let mut length: DWORD = MultiByteToWideChar(
                CP_UTF8 as UINT,
                0 as DWORD,
                ptr as LPCSTR,
                size as ::core::ffi::c_int,
                ::core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;

            *body = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), length as UINT);
            if !(*body).is_null() {
                MultiByteToWideChar(
                    CP_UTF8 as UINT,
                    0 as DWORD,
                    ptr as LPCSTR,
                    size as ::core::ffi::c_int,
                    *body,
                    length as ::core::ffi::c_int,
                );
            }
        } else {
            *body = SysAllocStringByteLen(ptr as LPCSTR, size as UINT);
        }

        if (*body).is_null() {
            hr = E_OUTOFMEMORY;
        }
        GlobalUnlock(hglobal);
    }

    return hr;
}

unsafe extern "C" fn httprequest_get_responseXML(This: *mut httprequest, body: *mut *mut IDispatch) -> HRESULT {
    let mut doc: *mut IXMLDOMDocument3 = core::ptr::null_mut::<IXMLDOMDocument3>();
    let mut hr: HRESULT = 0;
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
    if body.is_null() {
        return E_INVALIDARG;
    }
    if (*This).state as ::core::ffi::c_uint != READYSTATE_COMPLETE as ::core::ffi::c_uint {
        return E_FAIL;
    }
    hr = dom_document_create(MSXML_DEFAULT, &raw mut doc as *mut *mut ::core::ffi::c_void);
    if hr != S_OK {
        return hr;
    }
    hr = httprequest_get_responseText(This, &raw mut str);
    if hr == S_OK {
        let mut ok: VARIANT_BOOL = 0;
        hr = IXMLDOMDocument3_loadXML(doc, str, &raw mut ok);
        SysFreeString(str);
    }
    IXMLDOMDocument3_QueryInterface(
        doc,
        &raw const IID_IDispatch,
        body as *mut *mut ::core::ffi::c_void,
    );
    IXMLDOMDocument3_Release(doc);
    return hr;
}

unsafe extern "C" fn httprequest_get_responseBody(
    mut This: *mut httprequest,
    mut body: *mut VARIANT,
) -> HRESULT {
    let mut hglobal: HGLOBAL = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hr: HRESULT = 0;
    if body.is_null() {
        return E_INVALIDARG;
    }
    (*body).n1.n2.vt = VT_EMPTY as VARTYPE;

    if (*This).state as core::ffi::c_uint != READYSTATE_COMPLETE as core::ffi::c_uint {
        return E_PENDING;
    }

    hr = GetHGlobalFromStream(
        (*(*This).bsc).stream as LPSTREAM,
        core::ptr::addr_of_mut!(hglobal),
    );
    if hr == S_OK {
        let mut ptr: *mut core::ffi::c_void =
            GlobalLock(hglobal) as *mut core::ffi::c_void;
        let mut size: DWORD = GlobalSize(hglobal) as DWORD;

        let mut bound: SAFEARRAYBOUND = tagSAFEARRAYBOUND {
            cElements: 0,
            lLbound: 0,
        };
        let mut array: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();

        bound.lLbound = 0 as LONG;
        bound.cElements = size as ULONG;
        array = SafeArrayCreate(
            VT_UI1 as VARTYPE,
            1 as UINT,
            core::ptr::addr_of_mut!(bound),
        );

        if !array.is_null() {
            let mut dest: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();

            (*body).n1.n2.vt =
                (VT_ARRAY as core::ffi::c_int | VT_UI1 as core::ffi::c_int)
                    as VARTYPE;
            (*body).n1.n2.n3.parray = array;

            hr = SafeArrayAccessData(array, core::ptr::addr_of_mut!(dest));
            if hr == S_OK {
                memcpy(dest, ptr, size as usize);
                SafeArrayUnaccessData(array);
            } else {
                VariantClear(body);
            }
        } else {
            hr = E_FAIL;
        }

        GlobalUnlock(hglobal);
    }

    return hr;
}

unsafe extern "C" fn httprequest_get_responseStream(This: *mut httprequest, body: *mut VARIANT) -> HRESULT {
    let mut move_0: LARGE_INTEGER = core::mem::zeroed();
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    let mut hr: HRESULT = 0;
    if body.is_null() {
        return E_INVALIDARG;
    }
    (*body).n1.n2.vt = VT_EMPTY as VARTYPE;
    if (*This).state as core::ffi::c_uint != READYSTATE_COMPLETE as core::ffi::c_uint {
        return E_PENDING;
    }
    hr = IStream_Clone((*(*This).bsc).stream, core::ptr::addr_of_mut!(stream));
    move_0.QuadPart = 0 as LONGLONG;
    IStream_Seek(
        stream,
        move_0,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    (*body).n1.n2.vt = VT_UNKNOWN as VARTYPE;
    (*body).n1.n2.n3.punkVal = stream as *mut IUnknown;
    return hr;
}

unsafe extern "C" fn httprequest_get_readyState(This: *mut httprequest, state: *mut LONG) -> HRESULT {
    if state.is_null() {
        return E_POINTER;
    }

    *state = (*This).state as LONG;
    return S_OK;
}

unsafe extern "C" fn httprequest_put_onreadystatechange(
    This: *mut httprequest,
    sink: *mut IDispatch,
) -> HRESULT {
    if !(*This).sink.is_null() {
        IDispatch_Release((*This).sink);
    }
    (*This).sink = sink;
    if !(*This).sink.is_null() {
        IDispatch_AddRef((*This).sink);
    }

    return S_OK;
}

unsafe extern "C" fn httprequest_release(This: *mut httprequest) {
    if !(*This).site.is_null() {
        IUnknown_Release((*This).site);
    }
    if !(*This).uri.is_null() {
        IUri_Release((*This).uri);
    }
    if !(*This).base_uri.is_null() {
        IUri_Release((*This).base_uri);
    }

    SysFreeString((*This).custom);
    SysFreeString((*This).user);
    SysFreeString((*This).password);

    /* cleanup headers lists */
    free_request_headers(This);
    free_response_headers(This);
    SysFreeString((*This).status_text);

    /* detach callback object */
    BindStatusCallback_Detach((*This).bsc);

    if !(*This).sink.is_null() {
        IDispatch_Release((*This).sink);
    }
}

unsafe extern "system" fn XMLHTTPRequest_QueryInterface(iface: *mut IXMLHTTPRequest, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLHTTPRequest)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(core::ptr::addr_of!(IID_IObjectWithSite), riid) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IObjectWithSite_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(core::ptr::addr_of!(IID_IObjectSafety), riid) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IObjectSafety_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(core::ptr::addr_of!(IID_ISupportErrorInfo), riid) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).ISupportErrorInfo_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);

    return S_OK;
}
unsafe extern "system" fn XMLHTTPRequest_AddRef(iface: *mut IXMLHTTPRequest) -> ULONG {
    let request: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*request).ref_) as *mut core::ffi::c_long) as ULONG;
    return ref_;
}

unsafe extern "system" fn XMLHTTPRequest_Release(iface: *mut IXMLHTTPRequest) -> ULONG {
    let mut request: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*request).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        httprequest_release(request);
        free(request as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn XMLHTTPRequest_GetTypeInfoCount(
    mut iface: *mut IXMLHTTPRequest,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, pctinfo);
    *pctinfo = 1 as UINT;
    return S_OK;
}

unsafe extern "system" fn XMLHTTPRequest_GetTypeInfo(
    mut iface: *mut IXMLHTTPRequest,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("%p, %u, %lx,%p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IXMLHTTPRequest_tid, ppTInfo);
}

unsafe extern "system" fn XMLHTTPRequest_GetIDsOfNames(iface: *mut IXMLHTTPRequest, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IXMLHTTPRequest_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn XMLHTTPRequest_Invoke(
    iface: *mut IXMLHTTPRequest,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IXMLHTTPRequest_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}
unsafe extern "system" fn XMLHTTPRequest_open(
    iface: *mut IXMLHTTPRequest,
    method: BSTR,
    url: BSTR,
    mut async_0: VARIANT,
    user: VARIANT,
    password: VARIANT,
) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%s %s %s)\n", This, debugstr_w(method as *const WCHAR), debugstr_w(url as *const WCHAR), debugstr_variant(core::ptr::addr_of_mut!(async_0)));
    return httprequest_open(This, method, url, async_0, user, password);
}
unsafe extern "system" fn XMLHTTPRequest_setRequestHeader(iface: *mut IXMLHTTPRequest, header: BSTR, value: BSTR) -> HRESULT {
    let This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    return httprequest_setRequestHeader(This, header, value);
}

unsafe extern "system" fn XMLHTTPRequest_getResponseHeader(iface: *mut IXMLHTTPRequest, header: BSTR, value: *mut BSTR) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    return httprequest_getResponseHeader(This, header, value);
}

unsafe extern "system" fn XMLHTTPRequest_getAllResponseHeaders(iface: *mut IXMLHTTPRequest, respheaders: *mut BSTR) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    return httprequest_getAllResponseHeaders(This, respheaders);
}
unsafe extern "system" fn XMLHTTPRequest_send(iface: *mut IXMLHTTPRequest, mut body: VARIANT) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut body));
    return httprequest_send(This, body);
}

unsafe extern "system" fn XMLHTTPRequest_abort(iface: *mut IXMLHTTPRequest) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        TRACE!("(%p)\n", This);
    }
    return httprequest_abort(This);
}
unsafe extern "system" fn XMLHTTPRequest_get_status(mut iface: *mut IXMLHTTPRequest, mut status: *mut LONG) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, status);
    return httprequest_get_status(This, status);
}

unsafe extern "system" fn XMLHTTPRequest_get_statusText(iface: *mut IXMLHTTPRequest, status: *mut BSTR) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    return httprequest_get_statusText(This, status);
}

unsafe extern "system" fn XMLHTTPRequest_get_responseXML(iface: *mut IXMLHTTPRequest, body: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    DPRINT1!("(%p)->(%p)\n", This, body);
    return httprequest_get_responseXML(This, body);
}

unsafe extern "system" fn XMLHTTPRequest_get_responseText(iface: *mut IXMLHTTPRequest, body: *mut BSTR) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    return httprequest_get_responseText(This, body);
}
unsafe extern "system" fn XMLHTTPRequest_get_responseBody(iface: *mut IXMLHTTPRequest, body: *mut VARIANT) -> HRESULT {
    let This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    return httprequest_get_responseBody(This, body);
}

unsafe extern "system" fn XMLHTTPRequest_get_responseStream(iface: *mut IXMLHTTPRequest, body: *mut VARIANT) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, body);
    return httprequest_get_responseStream(This, body);
}
unsafe extern "system" fn XMLHTTPRequest_get_readyState(
    mut iface: *mut IXMLHTTPRequest,
    mut state: *mut LONG,
) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, state);
    return httprequest_get_readyState(This, state);
}

unsafe extern "system" fn XMLHTTPRequest_put_onreadystatechange(
    iface: *mut IXMLHTTPRequest,
    sink: *mut IDispatch,
) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, sink);
    return httprequest_put_onreadystatechange(This, sink);
}

unsafe extern "system" fn httprequest_ObjectWithSite_QueryInterface(iface: *mut IObjectWithSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut httprequest = impl_from_IObjectWithSite(iface);
    return IXMLHTTPRequest_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface), riid, ppvObject);
}

unsafe extern "system" fn httprequest_ObjectWithSite_AddRef(iface: *mut IObjectWithSite) -> ULONG {
    let mut This: *mut httprequest = impl_from_IObjectWithSite(iface);
    return IXMLHTTPRequest_AddRef(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface));
}

unsafe extern "system" fn httprequest_ObjectWithSite_Release(iface: *mut IObjectWithSite) -> ULONG {
    let mut This: *mut httprequest = impl_from_IObjectWithSite(iface);
    return IXMLHTTPRequest_Release(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface));
}
unsafe extern "system" fn httprequest_ObjectWithSite_GetSite(iface: *mut IObjectWithSite, iid: *const IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IObjectWithSite(iface);

    if (*This).site.is_null() {
        return E_FAIL;
    }

    return IUnknown_QueryInterface((*This).site, iid, ppvSite);
}
#[no_mangle]
pub unsafe extern "C" fn get_base_uri(site: *mut IUnknown) -> *mut IUri {
    let mut provider: *mut IServiceProvider = core::ptr::null_mut();
    let mut doc: *mut IHTMLDocument2 = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut url: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface(
        site,
        core::ptr::addr_of!(IID_IServiceProvider),
        core::ptr::addr_of_mut!(provider) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return core::ptr::null_mut();
    }

    hr = IServiceProvider_QueryService(
        provider,
        core::ptr::addr_of!(SID_SContainerDispatch),
        core::ptr::addr_of!(IID_IHTMLDocument2),
        core::ptr::addr_of_mut!(doc) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        hr = IServiceProvider_QueryService(
            provider,
            core::ptr::addr_of!(SID_SInternetHostSecurityManager),
            core::ptr::addr_of!(IID_IHTMLDocument2),
            core::ptr::addr_of_mut!(doc) as *mut *mut core::ffi::c_void,
        );
    }
    IServiceProvider_Release(provider);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    hr = IHTMLDocument2_get_URL(doc, core::ptr::addr_of_mut!(url));
    IHTMLDocument2_Release(doc);
    if hr < 0 || url.is_null() || *url == 0 {
        return core::ptr::null_mut();
    }

    hr = CreateUri(
        url as LPCWSTR,
        0 as DWORD,
        0 as DWORD_PTR,
        core::ptr::addr_of_mut!(uri),
    );
    SysFreeString(url);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    uri
}

unsafe extern "system" fn httprequest_ObjectWithSite_SetSite(iface: *mut IObjectWithSite, punk: *mut IUnknown) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IObjectWithSite(iface);

    if !(*This).site.is_null() {
        IUnknown_Release((*This).site);
    }
    if !(*This).base_uri.is_null() {
        IUri_Release((*This).base_uri);
    }

    (*This).site = punk;

    if !punk.is_null() {
        IUnknown_AddRef(punk);
        (*This).base_uri = get_base_uri((*This).site);
    }

    return S_OK;
}

unsafe extern "system" fn httprequest_Safety_QueryInterface(iface: *mut IObjectSafety, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut httprequest = impl_from_IObjectSafety(iface);
    return IXMLHTTPRequest_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface), riid, ppv);
}
unsafe extern "system" fn httprequest_Safety_AddRef(iface: *mut IObjectSafety) -> ULONG {
    let mut This: *mut httprequest = impl_from_IObjectSafety(iface);
    return IXMLHTTPRequest_AddRef(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface));
}

unsafe extern "system" fn httprequest_Safety_Release(iface: *mut IObjectSafety) -> ULONG {
    let mut This: *mut httprequest = impl_from_IObjectSafety(iface);
    return IXMLHTTPRequest_Release(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface));
}

unsafe extern "system" fn httprequest_Safety_GetInterfaceSafetyOptions(iface: *mut IObjectSafety, riid: REFIID, supported: *mut DWORD, enabled: *mut DWORD) -> HRESULT {
    let mut This: *mut httprequest = impl_from_IObjectSafety(iface);

    if supported.is_null() || enabled.is_null() {
        return E_POINTER;
    }

    *supported = safety_supported_options;
    *enabled = (*This).safeopt;

    return S_OK;
}

unsafe extern "system" fn httprequest_Safety_SetInterfaceSafetyOptions(iface: *mut IObjectSafety, riid: REFIID, mask: DWORD, enabled: DWORD) -> HRESULT {
    let request: *mut httprequest = impl_from_IObjectSafety(iface);

    if (mask & !safety_supported_options) != 0 {
        return E_FAIL;
    }

    (*request).safeopt = ((*request).safeopt & !mask) | (mask & enabled);

    return S_OK;
}

unsafe extern "system" fn SupportErrorInfo_QueryInterface(iface: *mut ISupportErrorInfo, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut httprequest = impl_from_ISupportErrorInfo(iface);
    return IXMLHTTPRequest_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface), riid, obj);
}

unsafe extern "system" fn SupportErrorInfo_AddRef(iface: *mut ISupportErrorInfo) -> ULONG {
    let mut This: *mut httprequest = impl_from_ISupportErrorInfo(iface);
    return IXMLHTTPRequest_AddRef(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface));
}

unsafe extern "system" fn SupportErrorInfo_Release(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut httprequest = impl_from_ISupportErrorInfo(iface);
    return IXMLHTTPRequest_Release(core::ptr::addr_of_mut!((*This).IXMLHTTPRequest_iface));
}

unsafe extern "system" fn SupportErrorInfo_InterfaceSupportsErrorInfo(iface: *mut ISupportErrorInfo, riid: *const IID) -> HRESULT {
    let mut This: *mut httprequest = impl_from_ISupportErrorInfo(iface);
    DPRINT1!("(%p)->(%s)\n", This, debugstr_guid(riid));
    return E_NOTIMPL;
}
unsafe extern "system" fn ServerXMLHTTPRequest_QueryInterface(iface: *mut IServerXMLHTTPRequest, riid: *const GUID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IServerXMLHTTPRequest)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLHTTPRequest)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) != false {
        *obj = core::ptr::addr_of_mut!((*This).req.ISupportErrorInfo_iface) as *mut core::ffi::c_void;
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);

    return S_OK;
}

unsafe extern "system" fn ServerXMLHTTPRequest_AddRef(iface: *mut IServerXMLHTTPRequest) -> ULONG {
    let request: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*request).req.ref_)) as ULONG;
    return ref_0;
}

unsafe extern "system" fn ServerXMLHTTPRequest_Release(iface: *mut IServerXMLHTTPRequest) -> ULONG {
    let request: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*request).req.ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        httprequest_release(core::ptr::addr_of_mut!((*request).req));
        free(request as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn ServerXMLHTTPRequest_GetTypeInfoCount(iface: *mut IServerXMLHTTPRequest, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn ServerXMLHTTPRequest_GetTypeInfo(iface: *mut IServerXMLHTTPRequest, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    return get_typeinfo(IServerXMLHTTPRequest_tid, ppTInfo);
}

unsafe extern "system" fn ServerXMLHTTPRequest_GetIDsOfNames(iface: *mut IServerXMLHTTPRequest, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);

    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IServerXMLHTTPRequest_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn ServerXMLHTTPRequest_Invoke(iface: *mut IServerXMLHTTPRequest, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IServerXMLHTTPRequest_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, dispIdMember as MEMBERID, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn ServerXMLHTTPRequest_open(
    mut iface: *mut IServerXMLHTTPRequest,
    mut method: BSTR,
    mut url: BSTR,
    mut async_0: VARIANT,
    mut user: VARIANT,
    mut password: VARIANT,
) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%s %s %s)\n", This, debugstr_w(method as *const WCHAR), debugstr_w(url as *const WCHAR), debugstr_variant(&raw mut async_0));
    return httprequest_open(&raw mut (*This).req, method, url, async_0, user, password);
}

unsafe extern "system" fn ServerXMLHTTPRequest_setRequestHeader(iface: *mut IServerXMLHTTPRequest, header: BSTR, value: BSTR) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    TRACE!("(%p)->(%s %s)\n", This, debugstr_w(header as *const WCHAR), debugstr_w(value as *const WCHAR));
    return httprequest_setRequestHeader(core::ptr::addr_of_mut!((*This).req), header, value);
}
unsafe extern "system" fn ServerXMLHTTPRequest_getResponseHeader(
    mut iface: *mut IServerXMLHTTPRequest,
    mut header: BSTR,
    mut value: *mut BSTR,
) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(header as *const WCHAR), value);
    return httprequest_getResponseHeader(core::ptr::addr_of_mut!((*This).req), header, value);
}
unsafe extern "system" fn ServerXMLHTTPRequest_getAllResponseHeaders(
    iface: *mut IServerXMLHTTPRequest,
    respheaders: *mut BSTR,
) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, respheaders);
    return httprequest_getAllResponseHeaders(core::ptr::addr_of_mut!((*This).req), respheaders);
}

unsafe extern "system" fn ServerXMLHTTPRequest_send(
    iface: *mut IServerXMLHTTPRequest,
    mut body: VARIANT,
) -> HRESULT {
    let This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(body)));
    return httprequest_send(core::ptr::addr_of_mut!((*This).req), body);
}

unsafe extern "system" fn ServerXMLHTTPRequest_abort(iface: *mut IServerXMLHTTPRequest) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    TRACE!("(%p)\n", This);
    return httprequest_abort(core::ptr::addr_of_mut!((*This).req));
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_status(iface: *mut IServerXMLHTTPRequest, status: *mut LONG) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    return httprequest_get_status(core::ptr::addr_of_mut!((*This).req), status);
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_statusText(iface: *mut IServerXMLHTTPRequest, status: *mut BSTR) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    return httprequest_get_statusText(core::ptr::addr_of_mut!((*This).req), status);
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_responseXML(iface: *mut IServerXMLHTTPRequest, body: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, body);
    return httprequest_get_responseXML(core::ptr::addr_of_mut!((*This).req), body);
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_responseText(iface: *mut IServerXMLHTTPRequest, body: *mut BSTR) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    return httprequest_get_responseText(core::ptr::addr_of_mut!((*This).req), body);
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_responseBody(iface: *mut IServerXMLHTTPRequest, body: *mut VARIANT) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, body);
    return httprequest_get_responseBody(core::ptr::addr_of_mut!((*This).req), body);
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_responseStream(iface: *mut IServerXMLHTTPRequest, body: *mut VARIANT) -> HRESULT {
    let This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    return httprequest_get_responseStream(core::ptr::addr_of_mut!((*This).req), body);
}

unsafe extern "system" fn ServerXMLHTTPRequest_get_readyState(iface: *mut IServerXMLHTTPRequest, state: *mut LONG) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    TRACE!("(%p)->(%p)\n", This, state);
    return httprequest_get_readyState(core::ptr::addr_of_mut!((*This).req), state);
}

unsafe extern "system" fn ServerXMLHTTPRequest_put_onreadystatechange(iface: *mut IServerXMLHTTPRequest, sink: *mut IDispatch) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    return httprequest_put_onreadystatechange(core::ptr::addr_of_mut!((*This).req), sink);
}
unsafe extern "system" fn ServerXMLHTTPRequest_setTimeouts(
    iface: *mut IServerXMLHTTPRequest,
    resolveTimeout: LONG,
    connectTimeout: LONG,
    sendTimeout: LONG,
    receiveTimeout: LONG,
) -> HRESULT {
    // FIXME("%p, %ld, %ld, %ld, %ld: stub\n", iface, resolveTimeout, connectTimeout, sendTimeout, receiveTimeout);
    S_OK
}

unsafe extern "system" fn ServerXMLHTTPRequest_waitForResponse(iface: *mut IServerXMLHTTPRequest, mut timeout: VARIANT, isSuccessful: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_FIXME!("(%p)->(%s %p): stub\n", This, debugstr_variant(core::ptr::addr_of_mut!(timeout)), isSuccessful);
    return E_NOTIMPL;
}

unsafe extern "system" fn ServerXMLHTTPRequest_getOption(
    iface: *mut IServerXMLHTTPRequest,
    option: SERVERXMLHTTP_OPTION,
    value: *mut VARIANT,
) -> HRESULT {
    let This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_FIXME!("(%p)->(%d %p): stub\n", This, option as i32, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn ServerXMLHTTPRequest_setOption(
    mut iface: *mut IServerXMLHTTPRequest,
    mut option: SERVERXMLHTTP_OPTION,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut serverhttp = impl_from_IServerXMLHTTPRequest(iface);
    WINE_FIXME!("(%p)->(%d %s): stub\n", This, option as i32, debugstr_variant(&raw mut value));
    return E_NOTIMPL;
}

unsafe extern "C" fn init_httprequest(req: *mut httprequest) {
    (*req).IXMLHTTPRequest_iface.lpVtbl = &raw const XMLHTTPRequestVtbl as *const IXMLHTTPRequestVtbl;
    (*req).IObjectWithSite_iface.lpVtbl = &raw const ObjectWithSiteVtbl;
    (*req).IObjectSafety_iface.lpVtbl = &raw const ObjectSafetyVtbl;
    (*req).ISupportErrorInfo_iface.lpVtbl = &raw const SupportErrorInfoVtbl;
    (*req).ref_ = 1;

    (*req).async_ = (FALSE as i32);
    (*req).verb = (1 as u32).wrapping_neg();
    (*req).custom = core::ptr::null_mut();
    (*req).base_uri = core::ptr::null_mut();
    (*req).uri = (*req).base_uri;
    (*req).password = core::ptr::null_mut();
    (*req).user = (*req).password;

    (*req).state = READYSTATE_UNINITIALIZED;
    (*req).sink = core::ptr::null_mut();

    (*req).bsc = core::ptr::null_mut();
    (*req).status = 0;
    (*req).status_text = core::ptr::null_mut();
    (*req).reqheader_size = 0;
    (*req).raw_respheaders = core::ptr::null_mut();
    (*req).use_utf8_content = (FALSE as i32);

    list_init(core::ptr::addr_of_mut!((*req).reqheaders));
    list_init(core::ptr::addr_of_mut!((*req).respheaders));

    (*req).site = core::ptr::null_mut();
    (*req).safeopt = 0;
}
#[no_mangle]
pub unsafe extern "C" fn XMLHTTPRequest_create(obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut req: *mut httprequest;

    req = malloc(core::mem::size_of::<httprequest>()) as *mut httprequest;
    if req.is_null() {
        return E_OUTOFMEMORY;
    }

    init_httprequest(req);
    *obj = core::ptr::addr_of_mut!((*req).IXMLHTTPRequest_iface) as *mut core::ffi::c_void;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ServerXMLHTTP_create(obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut req: *mut serverhttp = core::ptr::null_mut();

    req = malloc(core::mem::size_of::<serverhttp>()) as *mut serverhttp;
    if req.is_null() {
        return E_OUTOFMEMORY;
    }

    init_httprequest(core::ptr::addr_of_mut!((*req).req));
    (*req).IServerXMLHTTPRequest_iface.lpVtbl =
        core::ptr::addr_of!(ServerXMLHTTPRequestVtbl) as *const _;

    *obj = core::ptr::addr_of_mut!((*req).IServerXMLHTTPRequest_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from httprequest.c by vtbl_gen.py
/// httprequest.c:426 `static const IBindStatusCallbackVtbl BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(BindStatusCallback_QueryInterface),
    AddRef: Some(BindStatusCallback_AddRef),
    Release: Some(BindStatusCallback_Release),
    OnStartBinding: Some(BindStatusCallback_OnStartBinding),
    GetPriority: Some(BindStatusCallback_GetPriority),
    OnLowResource: Some(BindStatusCallback_OnLowResource),
    OnProgress: Some(BindStatusCallback_OnProgress),
    OnStopBinding: Some(BindStatusCallback_OnStopBinding),
    GetBindInfo: Some(BindStatusCallback_GetBindInfo),
    OnDataAvailable: Some(BindStatusCallback_OnDataAvailable),
    OnObjectAvailable: Some(BindStatusCallback_OnObjectAvailable),
};

/// httprequest.c:619 `static const IHttpNegotiateVtbl BSCHttpNegotiateVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BSCHttpNegotiateVtbl: IHttpNegotiateVtbl = IHttpNegotiateVtbl {
    QueryInterface: Some(BSCHttpNegotiate_QueryInterface),
    AddRef: Some(BSCHttpNegotiate_AddRef),
    Release: Some(BSCHttpNegotiate_Release),
    BeginningTransaction: Some(BSCHttpNegotiate_BeginningTransaction),
    OnResponse: Some(BSCHttpNegotiate_OnResponse),
};

/// httprequest.c:673 `static const IAuthenticateVtbl AuthenticateVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static AuthenticateVtbl: IAuthenticateVtbl = IAuthenticateVtbl {
    QueryInterface: Some(Authenticate_QueryInterface),
    AddRef: Some(Authenticate_AddRef),
    Release: Some(Authenticate_Release),
    Authenticate: Some(Authenticate_Authenticate),
};

/// httprequest.c:1572 `static const IXMLHTTPRequestVtbl XMLHTTPRequestVtbl`  (slot order: rust:types_amd64.rs)
pub static XMLHTTPRequestVtbl: IXMLHTTPRequestVtbl = IXMLHTTPRequestVtbl {
    QueryInterface: Some(XMLHTTPRequest_QueryInterface),
    AddRef: Some(XMLHTTPRequest_AddRef),
    Release: Some(XMLHTTPRequest_Release),
    GetTypeInfoCount: Some(XMLHTTPRequest_GetTypeInfoCount),
    GetTypeInfo: Some(XMLHTTPRequest_GetTypeInfo),
    GetIDsOfNames: Some(XMLHTTPRequest_GetIDsOfNames),
    Invoke: Some(XMLHTTPRequest_Invoke),
    open: Some(XMLHTTPRequest_open),
    setRequestHeader: Some(XMLHTTPRequest_setRequestHeader),
    getResponseHeader: Some(XMLHTTPRequest_getResponseHeader),
    getAllResponseHeaders: Some(XMLHTTPRequest_getAllResponseHeaders),
    send: Some(XMLHTTPRequest_send),
    abort: Some(XMLHTTPRequest_abort),
    get_status: Some(XMLHTTPRequest_get_status),
    get_statusText: Some(XMLHTTPRequest_get_statusText),
    get_responseXML: Some(XMLHTTPRequest_get_responseXML),
    get_responseText: Some(XMLHTTPRequest_get_responseText),
    get_responseBody: Some(XMLHTTPRequest_get_responseBody),
    get_responseStream: Some(XMLHTTPRequest_get_responseStream),
    get_readyState: Some(XMLHTTPRequest_get_readyState),
    put_onreadystatechange: Some(XMLHTTPRequest_put_onreadystatechange),
};

/// httprequest.c:1685 `static const IObjectWithSiteVtbl ObjectWithSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ObjectWithSiteVtbl: IObjectWithSiteVtbl = IObjectWithSiteVtbl {
    QueryInterface: Some(httprequest_ObjectWithSite_QueryInterface),
    AddRef: Some(httprequest_ObjectWithSite_AddRef),
    Release: Some(httprequest_ObjectWithSite_Release),
    SetSite: Some(httprequest_ObjectWithSite_SetSite),
    GetSite: Some(httprequest_ObjectWithSite_GetSite),
};

/// httprequest.c:1743 `static const IObjectSafetyVtbl ObjectSafetyVtbl`  (slot order: rust:types_amd64.rs)
pub static ObjectSafetyVtbl: IObjectSafetyVtbl = IObjectSafetyVtbl {
    QueryInterface: Some(httprequest_Safety_QueryInterface),
    AddRef: Some(httprequest_Safety_AddRef),
    Release: Some(httprequest_Safety_Release),
    GetInterfaceSafetyOptions: Some(httprequest_Safety_GetInterfaceSafetyOptions),
    SetInterfaceSafetyOptions: Some(httprequest_Safety_SetInterfaceSafetyOptions),
};

/// httprequest.c:1778 `static const ISupportErrorInfoVtbl SupportErrorInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SupportErrorInfoVtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(SupportErrorInfo_QueryInterface),
    AddRef: Some(SupportErrorInfo_AddRef),
    Release: Some(SupportErrorInfo_Release),
    InterfaceSupportsErrorInfo: Some(SupportErrorInfo_InterfaceSupportsErrorInfo),
};

/// httprequest.c:2028 `static const IServerXMLHTTPRequestVtbl ServerXMLHTTPRequestVtbl`  (slot order: rust:types_amd64.rs)
pub static ServerXMLHTTPRequestVtbl: IServerXMLHTTPRequestVtbl = IServerXMLHTTPRequestVtbl {
    QueryInterface: Some(ServerXMLHTTPRequest_QueryInterface),
    AddRef: Some(ServerXMLHTTPRequest_AddRef),
    Release: Some(ServerXMLHTTPRequest_Release),
    GetTypeInfoCount: Some(ServerXMLHTTPRequest_GetTypeInfoCount),
    GetTypeInfo: Some(ServerXMLHTTPRequest_GetTypeInfo),
    GetIDsOfNames: Some(ServerXMLHTTPRequest_GetIDsOfNames),
    Invoke: Some(ServerXMLHTTPRequest_Invoke),
    open: Some(ServerXMLHTTPRequest_open),
    setRequestHeader: Some(ServerXMLHTTPRequest_setRequestHeader),
    getResponseHeader: Some(ServerXMLHTTPRequest_getResponseHeader),
    getAllResponseHeaders: Some(ServerXMLHTTPRequest_getAllResponseHeaders),
    send: Some(ServerXMLHTTPRequest_send),
    abort: Some(ServerXMLHTTPRequest_abort),
    get_status: Some(ServerXMLHTTPRequest_get_status),
    get_statusText: Some(ServerXMLHTTPRequest_get_statusText),
    get_responseXML: Some(ServerXMLHTTPRequest_get_responseXML),
    get_responseText: Some(ServerXMLHTTPRequest_get_responseText),
    get_responseBody: Some(ServerXMLHTTPRequest_get_responseBody),
    get_responseStream: Some(ServerXMLHTTPRequest_get_responseStream),
    get_readyState: Some(ServerXMLHTTPRequest_get_readyState),
    put_onreadystatechange: Some(ServerXMLHTTPRequest_put_onreadystatechange),
    setTimeouts: Some(ServerXMLHTTPRequest_setTimeouts),
    waitForResponse: Some(ServerXMLHTTPRequest_waitForResponse),
    getOption: Some(ServerXMLHTTPRequest_getOption),
    setOption: Some(ServerXMLHTTPRequest_setOption),
};
