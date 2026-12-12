use crate::mshtml::nsembed::create_nsfile;
use crate::mshtml::htmlwindow::create_pending_window;
use crate::mshtml::nsembed::is_gecko_path;
use crate::mshtml::nsembed::nsACString_Finish;
use crate::mshtml::nsembed::nsACString_GetData;
use crate::mshtml::nsembed::nsACString_InitDepend;
use crate::mshtml::nsembed::nsACString_SetData;
use crate::mshtml::task::push_task;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const NS_IOSERVICE_CLASSNAME: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"nsIOService\0") };

pub const NS_IOSERVICE_CONTRACTID: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_char; 34]>(
        *b"@mozilla.org/network/io-service;1\0",
    )
};

static mut NS_IOSERVICE_CID: IID = _GUID {
    Data1: 0x9ac9e770 as ::core::ffi::c_uint,
    Data2: 0x18bc as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut IID_nsWineURI: IID = _GUID {
    Data1: 0x5088272e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x900b as ::core::ffi::c_ushort,
    Data3: 0x11da as ::core::ffi::c_ushort,
    Data4: [
        0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut nsio: *mut nsIIOService = ::core::ptr::null::<nsIIOService>() as *mut nsIIOService;

static mut net_util: *mut nsINetUtil = ::core::ptr::null::<nsINetUtil>() as *mut nsINetUtil;

static mut request_method_strings: [*const ::core::ffi::c_char; 3] = [
    b"GET\0" as *const u8 as *const ::core::ffi::c_char,
    b"PUT\0" as *const u8 as *const ::core::ffi::c_char,
    b"POST\0" as *const u8 as *const ::core::ffi::c_char,
];

static mut nsIOService: nsIIOService = unsafe {
    nsIIOService {
        lpVtbl: &raw const nsIOServiceVtbl,
    }
};

static mut nsNetUtil: nsINetUtil = unsafe {
    nsINetUtil {
        lpVtbl: &raw const nsNetUtilVtbl,
    }
};

static mut nsIOServiceFactory: nsIFactory = unsafe {
    nsIFactory {
        lpVtbl: &raw const nsIOServiceFactoryVtbl,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsWineURI {
    pub nsIFileURL_iface: nsIFileURL, /* For non-file URL objects, it's just nsIURL */
    pub nsIStandardURL_iface: nsIStandardURL,

    pub ref_: LONG,

    pub container: *mut NSContainer,
    pub window_ref: *mut windowref_t,
    pub channel_bsc: *mut nsChannelBSC,
    pub uri: *mut IUri,
    pub uri_builder: *mut IUriBuilder,
    pub origin_charset: *mut i8,
    pub is_doc_uri: BOOL,
    pub is_mutable: BOOL,
    pub scheme: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct start_binding_task_t {
    pub header: task_t,
    pub window: *mut HTMLInnerWindow,
    pub bscallback: *mut nsChannelBSC,
}
pub type Pstart_binding_task_t = *mut start_binding_task_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsProtocolHandler {
    pub nsIProtocolHandler_iface: nsIProtocolHandler,

    pub ref_: LONG,

    pub nshandler: *mut nsIProtocolHandler,
}


#[allow(non_snake_case)]
#[inline]

static mut nsio_dbg_dummy: u8 = 0;

unsafe extern "C" fn ensure_uri(This: *mut nsWineURI) -> BOOL {
    let mut hres: HRESULT;

    assert!(!(*This).uri.is_null() || !(*This).uri_builder.is_null());

    if (*This).uri.is_null() {
        hres = IUriBuilder_CreateUriSimple(
            (*This).uri_builder,
            0 as DWORD,
            0 as DWORD_PTR,
            core::ptr::addr_of_mut!((*This).uri),
        );
        if hres < 0 {
            WARN!("CreateUriSimple failed: %08x\n", hres);
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn nsuri_get_uri(nsuri: *mut nsWineURI) -> *mut IUri {
    if ensure_uri(nsuri) == 0 {
        return core::ptr::null_mut();
    }
    IUri_AddRef((*nsuri).uri);
    return (*nsuri).uri;
}
#[no_mangle]
pub unsafe extern "C" fn get_uri_nofrag(uri: *mut IUri) -> *mut IUri {
    let mut uri_builder: *mut IUriBuilder = core::ptr::null_mut();
    let mut ret: *mut IUri = core::ptr::null_mut();
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;

    hres = IUri_HasProperty(uri, Uri_PROPERTY_FRAGMENT, core::ptr::addr_of_mut!(b));
    if hres >= 0 && b == 0 {
        IUri_AddRef(uri);
        return uri;
    }

    hres = CreateIUriBuilder(uri, 0, 0, core::ptr::addr_of_mut!(uri_builder));
    if hres < 0 {
        return core::ptr::null_mut();
    }

    hres = IUriBuilder_RemoveProperties(uri_builder, (Uri_HAS_FRAGMENT) as DWORD);
    if hres >= 0 {
        hres = IUriBuilder_CreateUriSimple(uri_builder, 0, 0, core::ptr::addr_of_mut!(ret));
    }
    IUriBuilder_Release(uri_builder);
    if hres < 0 {
        return core::ptr::null_mut();
    }

    return ret;
}

unsafe extern "C" fn compare_ignoring_frag(uri1: *mut IUri, uri2: *mut IUri) -> BOOL {
    let mut uri_nofrag1: *mut IUri = core::ptr::null_mut();
    let mut uri_nofrag2: *mut IUri = core::ptr::null_mut();
    let mut ret: BOOL = (FALSE) as BOOL;

    uri_nofrag1 = get_uri_nofrag(uri1);
    if uri_nofrag1.is_null() {
        return (FALSE) as BOOL;
    }

    uri_nofrag2 = get_uri_nofrag(uri2);
    if !uri_nofrag2.is_null() {
        IUri_IsEqual(uri_nofrag1, uri_nofrag2, core::ptr::addr_of_mut!(ret));
        IUri_Release(uri_nofrag2);
    }

    IUri_Release(uri_nofrag1);
    return ret;
}

unsafe extern "C" fn combine_url(base_uri: *mut IUri, rel_url: *const WCHAR, ret: *mut *mut IUri) -> HRESULT {
    let mut uri_nofrag: *mut IUri;
    let mut hres: HRESULT;

    uri_nofrag = get_uri_nofrag(base_uri);
    if uri_nofrag.is_null() {
        return E_FAIL;
    }

    hres = CoInternetCombineUrlEx(
        uri_nofrag,
        rel_url as LPCWSTR,
        (URL_ESCAPE_SPACES_ONLY | URL_DONT_ESCAPE_EXTRA_INFO),
        ret,
        0,
    );
    IUri_Release(uri_nofrag);
    if hres < 0 {
        WARN!("CoInternetCombineUrlEx failed: %08x\n", hres);
    }
    return hres;
}

unsafe extern "C" fn debugstr_nsacstr(nsstr: *const nsACString) -> *const ::core::ffi::c_char {
    let mut data: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    nsACString_GetData(nsstr, core::ptr::addr_of_mut!(data));
    return debugstr_a(data);
}

unsafe extern "C" fn return_wstr_nsacstr(ret_str: *mut nsACString, str: *const WCHAR, len: ::core::ffi::c_int) -> nsresult {
    let mut stra: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lena: ::core::ffi::c_int = 0;

    if *str == 0 {
        nsACString_SetData(ret_str, b"\0" as *const u8 as *const ::core::ffi::c_char);
        return NS_OK;
    }

    lena = WideCharToMultiByte(
        CP_UTF8,
        0,
        str as LPCWSTR,
        len,
        ::core::ptr::null_mut::<CHAR>(),
        0,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    stra = heap_alloc((lena + 1) as size_t) as *mut ::core::ffi::c_char;
    if stra.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    WideCharToMultiByte(
        CP_UTF8,
        0,
        str as LPCWSTR,
        len,
        stra as LPSTR,
        lena,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    *stra.offset(lena as isize) = 0;

    nsACString_SetData(ret_str, stra);
    heap_free(stra as *mut ::core::ffi::c_void);
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn nsuri_to_url(nsuri: LPCWSTR, ret_empty: BOOL, ret: *mut BSTR) -> HRESULT {
    let mut ptr: *const WCHAR = nsuri;

    static wine_prefixW: [WCHAR; 5] = [0x0077u16, 0x0069, 0x006E, 0x0065, 0x003A];

    if strncmpW!(
        nsuri,
        core::ptr::addr_of!(wine_prefixW) as *const WCHAR,
        (core::mem::size_of::<[WCHAR; 5]>() / core::mem::size_of::<WCHAR>()) as usize,
    ) == 0
    {
        ptr = ptr.offset((core::mem::size_of::<[WCHAR; 5]>() / core::mem::size_of::<WCHAR>()) as isize);
    }

    if *ptr != 0 || ret_empty != 0 {
        *ret = SysAllocString(ptr as *const OLECHAR);
        if (*ret).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        *ret = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "C" fn exec_shldocvw_67(doc: *mut HTMLDocumentObj, url: BSTR) -> BOOL {
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = IOleClientSite_QueryInterface(
        (*doc).client,
        core::ptr::addr_of!(IID_IOleCommandTarget),
        core::ptr::addr_of_mut!(cmdtrg) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut varUrl: VARIANT = core::mem::zeroed();
        let mut varRes: VARIANT = core::mem::zeroed();

        varUrl.n1.n2.vt = VT_BSTR as VARTYPE;
        varUrl.n1.n2.n3.bstrVal = url;
        varRes.n1.n2.vt = VT_BOOL as VARTYPE;

        hres = IOleCommandTarget_Exec(
            cmdtrg,
            core::ptr::addr_of!(CGID_ShellDocView),
            67 as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(varUrl),
            core::ptr::addr_of_mut!(varRes),
        );

        IOleCommandTarget_Release(cmdtrg);

        if hres >= 0 && varRes.n1.n2.n3.boolVal == 0 {
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn before_async_open(channel: *mut nsChannel, container: *mut NSContainer, cancel: *mut BOOL) -> nsresult {
    let mut doc: *mut HTMLDocumentObj = (*container).doc;
    let mut display_uri: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*doc).client.is_null() {
        *cancel = (TRUE as i32);
        return NS_OK;
    }

    hres = IUri_GetDisplayUri((*(*channel).uri).uri, core::ptr::addr_of_mut!(display_uri));
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    if exec_shldocvw_67(doc, display_uri) == 0 {
        SysFreeString(display_uri);
        *cancel = (FALSE as i32);
        return NS_OK;
    }

    hres = hlink_frame_navigate(
        core::ptr::addr_of_mut!((*doc).basedoc),
        display_uri as LPCWSTR,
        channel,
        0,
        cancel,
    );
    SysFreeString(display_uri);
    if hres < 0 {
        *cancel = (TRUE as i32);
    }
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn load_nsuri(mut window: *mut HTMLOuterWindow, mut uri: *mut nsWineURI, mut post_stream: *mut nsIInputStream, mut channelbsc: *mut nsChannelBSC, mut flags: DWORD) -> HRESULT {
    let mut load_info: *mut nsIDocShellLoadInfo = core::ptr::null_mut();
    let mut web_navigation: *mut nsIWebNavigation = core::ptr::null_mut();
    let mut doc_shell: *mut nsIDocShell = core::ptr::null_mut();
    let mut doc: *mut HTMLDocumentNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = get_nsinterface(
        (*window).nswindow as *mut nsISupports,
        core::ptr::addr_of!(IID_nsIWebNavigation),
        core::ptr::addr_of_mut!(web_navigation) as *mut *mut ::core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        ERR!("Could not get nsIWebNavigation interface: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIWebNavigation_QueryInterface(
        web_navigation,
        core::ptr::addr_of!(IID_nsIDocShell),
        core::ptr::addr_of_mut!(doc_shell) as *mut *mut ::core::ffi::c_void,
    );
    nsIWebNavigation_Release(web_navigation);
    if NS_FAILED(nsres) {
        ERR!("Could not get nsIDocShell: %08x\n", nsres);
        return E_FAIL;
    }

    if !post_stream.is_null() {
        nsres = nsIDocShell_CreateLoadInfo(doc_shell, core::ptr::addr_of_mut!(load_info));
        if NS_FAILED(nsres) {
            nsIDocShell_Release(doc_shell);
            return E_FAIL;
        }

        nsres = nsIDocShellLoadInfo_SetPostDataStream(load_info, post_stream);
        assert!(nsres == NS_OK);
    }

    (*uri).channel_bsc = channelbsc;
    doc = (*(*window).base.inner_window).doc;
    (*doc).skip_mutation_notif = (TRUE as i32);
    nsres = nsIDocShell_LoadURI(
        doc_shell,
        core::ptr::addr_of_mut!((*uri).nsIFileURL_iface) as *mut nsIURI,
        load_info,
        flags,
        (FALSE) as cpp_bool,
    );
    if doc == (*(*window).base.inner_window).doc {
        (*doc).skip_mutation_notif = (FALSE as i32);
    }
    (*uri).channel_bsc = core::ptr::null_mut();
    nsIDocShell_Release(doc_shell);
    if !load_info.is_null() {
        nsIDocShellLoadInfo_Release(load_info);
    }
    if NS_FAILED(nsres) {
        WARN!("LoadURI failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn set_uri_nscontainer(This: *mut nsWineURI, nscontainer: *mut NSContainer) {
    if !(*This).container.is_null() {
        if (*This).container == nscontainer {
            return;
        }
        nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!((*(*This).container).nsIWebBrowserChrome_iface));
    }

    if !nscontainer.is_null() {
        nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*nscontainer).nsIWebBrowserChrome_iface));
    }
    (*This).container = nscontainer;
}

unsafe extern "C" fn set_uri_window(This: *mut nsWineURI, window: *mut HTMLOuterWindow) {
    if !(*This).window_ref.is_null() {
        if (*(*This).window_ref).window == window {
            return;
        }
        windowref_release((*This).window_ref);
    }

    if !window.is_null() {
        windowref_addref((*window).window_ref);
        (*This).window_ref = (*window).window_ref;

        if !(*window).doc_obj.is_null() {
            set_uri_nscontainer(This, (*(*window).doc_obj).nscontainer);
        }
    } else {
        (*This).window_ref = core::ptr::null_mut();
    }
}

unsafe extern "C" fn is_http_channel(mut This: *mut nsChannel) -> BOOL {
    return ((*(*This).uri).scheme == URL_SCHEME_HTTP as ::core::ffi::c_int as DWORD
        || (*(*This).uri).scheme == URL_SCHEME_HTTPS as ::core::ffi::c_int as DWORD)
        as ::core::ffi::c_int;
}

unsafe extern "C" fn find_http_header(
    mut headers: *mut list,
    mut name: *const WCHAR,
    mut len: i32,
) -> *mut http_header_t {
    let mut iter: *mut http_header_t = core::ptr::null_mut();
    iter = ((*headers).next as *mut u8).sub(core::mem::offset_of!(http_header_t, entry)) as *mut http_header_t;
    while &raw mut (*iter).entry != headers {
        if strncmpiW!((*iter).header, name, len) == 0
            && *(*iter).header.offset(len as isize) == 0
        {
            return iter;
        }
        iter = ((*iter).entry.next as *mut u8).sub(core::mem::offset_of!(http_header_t, entry)) as *mut http_header_t;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn get_channel_http_header(
    mut headers: *mut list,
    mut header_name_str: *const nsACString,
    mut _retval: *mut nsACString,
) -> nsresult {
    let mut header_namea: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut header: *mut http_header_t = ::core::ptr::null_mut::<http_header_t>();
    let mut header_name: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    nsACString_GetData(header_name_str, core::ptr::addr_of_mut!(header_namea));
    header_name = heap_strdupAtoW(header_namea);
    if header_name.is_null() {
        return NS_ERROR_UNEXPECTED;
    }
    header = find_http_header(
        headers,
        header_name,
        strlenW(header_name) as ::core::ffi::c_int,
    );
    heap_free(header_name as *mut ::core::ffi::c_void);
    if header.is_null() {
        return NS_ERROR_NOT_AVAILABLE;
    }
    data = heap_strdupWtoA((*header).data as LPCWSTR);
    if data.is_null() {
        return NS_ERROR_UNEXPECTED;
    }
    WINE_TRACE!("%s -> %s\n", debugstr_a(header_namea), debugstr_a(data));
    nsACString_SetData(_retval, data);
    heap_free(data as *mut ::core::ffi::c_void);
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn set_http_header(headers: *mut list, name: *const WCHAR, name_len: ::core::ffi::c_int, value: *const WCHAR, value_len: ::core::ffi::c_int) -> HRESULT {
    let mut header: *mut http_header_t = core::ptr::null_mut();

    TRACE!("%s: %s\n", debugstr_wn(name, name_len), debugstr_wn(value, value_len));

    header = find_http_header(headers, name, name_len);
    if !header.is_null() {
        let mut new_data: *mut WCHAR = core::ptr::null_mut();

        new_data = heap_strndupW(value as LPCWSTR, value_len as UINT32) as *mut WCHAR;
        if new_data.is_null() {
            return E_OUTOFMEMORY;
        }

        heap_free((*header).data as *mut core::ffi::c_void);
        (*header).data = new_data;
    } else {
        header = heap_alloc(core::mem::size_of::<http_header_t>() as size_t) as *mut http_header_t;
        if header.is_null() {
            return E_OUTOFMEMORY;
        }

        (*header).header = heap_strndupW(name as LPCWSTR, name_len as UINT32) as *mut WCHAR;
        (*header).data = heap_strndupW(value as LPCWSTR, value_len as UINT32) as *mut WCHAR;
        if (*header).header.is_null() || (*header).data.is_null() {
            heap_free((*header).header as *mut core::ffi::c_void);
            heap_free((*header).data as *mut core::ffi::c_void);
            heap_free(header as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }

        list_add_tail(headers, core::ptr::addr_of_mut!((*header).entry));
    }

    return S_OK;
}

unsafe extern "C" fn set_channel_http_header(mut headers: *mut list, name_str: *const nsACString, value_str: *const nsACString) -> nsresult {
    let mut namea: *const i8 = core::ptr::null();
    let mut valuea: *const i8 = core::ptr::null();
    let mut name: *mut WCHAR;
    let mut value: *mut WCHAR;
    let mut hres: HRESULT;

    nsACString_GetData(name_str, core::ptr::addr_of_mut!(namea));
    name = heap_strdupAtoW(namea);
    if name.is_null() {
        return NS_ERROR_UNEXPECTED;
    }

    nsACString_GetData(value_str, core::ptr::addr_of_mut!(valuea));
    value = heap_strdupAtoW(valuea);
    if value.is_null() {
        heap_free(name as *mut core::ffi::c_void);
        return NS_ERROR_UNEXPECTED;
    }

    hres = set_http_header(headers, name, strlenW(name) as core::ffi::c_int, value, strlenW(value) as core::ffi::c_int);

    heap_free(name as *mut core::ffi::c_void);
    heap_free(value as *mut core::ffi::c_void);
    return if (hres) >= 0 { NS_OK } else { NS_ERROR_UNEXPECTED };
}

unsafe extern "C" fn visit_http_headers(headers: *mut list, visitor: *mut nsIHttpHeaderVisitor) -> nsresult {
    let mut header_str: nsACString = core::mem::zeroed();
    let mut value_str: nsACString = core::mem::zeroed();
    let mut header: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut value: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut iter: *mut http_header_t = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    iter = ((*headers).next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(http_header_t, entry) as isize)) as *mut http_header_t;
    while core::ptr::addr_of_mut!((*iter).entry) != headers {
        header = heap_strdupWtoA((*iter).header as LPCWSTR);
        if header.is_null() {
            return NS_ERROR_OUT_OF_MEMORY;
        }

        value = heap_strdupWtoA((*iter).data as LPCWSTR);
        if value.is_null() {
            heap_free(header as *mut core::ffi::c_void);
            return NS_ERROR_OUT_OF_MEMORY;
        }

        nsACString_InitDepend(core::ptr::addr_of_mut!(header_str), header);
        nsACString_InitDepend(core::ptr::addr_of_mut!(value_str), value);
        nsres = nsIHttpHeaderVisitor_VisitHeader(
            visitor,
            core::ptr::addr_of_mut!(header_str),
            core::ptr::addr_of_mut!(value_str),
        );
        nsACString_Finish(core::ptr::addr_of_mut!(header_str));
        nsACString_Finish(core::ptr::addr_of_mut!(value_str));
        heap_free(header as *mut core::ffi::c_void);
        heap_free(value as *mut core::ffi::c_void);
        if NS_FAILED(nsres) != false {
            break;
        }

        iter = ((*iter).entry.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(http_header_t, entry) as isize)) as *mut http_header_t;
    }

    return NS_OK;
}

unsafe extern "C" fn free_http_headers(list: *mut list) {
    let mut iter: *mut http_header_t = core::ptr::null_mut::<http_header_t>();
    let mut iter_next: *mut http_header_t = core::ptr::null_mut::<http_header_t>();
    iter = ((*list).next as *mut u8).offset(
        -(core::mem::offset_of!(http_header_t, entry) as isize),
    ) as *mut http_header_t;
    iter_next = ((*iter).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(http_header_t, entry) as isize),
    ) as *mut http_header_t;
    while &raw mut (*iter).entry != list {
        list_remove(&raw mut (*iter).entry);
        heap_free((*iter).header as *mut core::ffi::c_void);
        heap_free((*iter).data as *mut core::ffi::c_void);
        heap_free(iter as *mut core::ffi::c_void);
        iter = iter_next;
        iter_next = ((*iter).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(http_header_t, entry) as isize),
        ) as *mut http_header_t;
    }
}

unsafe extern "C" fn impl_from_nsIHttpChannel(
    iface: *mut nsIHttpChannel,
) -> *mut nsChannel {
    (iface as *mut u8).sub(core::mem::offset_of!(nsChannel, nsIHttpChannel_iface)) as *mut nsChannel
}

unsafe extern "system" fn nsChannel_QueryInterface(
    iface: *mut nsIHttpChannel,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if IsEqualGUID!(&raw const IID_nsISupports, riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIRequest, riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIChannel, riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIHttpChannel, riid) != false {
        *result = (if is_http_channel(This) != 0 {
            core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface)
        } else {
            core::ptr::null_mut::<nsIHttpChannel>()
        }) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIUploadChannel, riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIUploadChannel_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIHttpChannelInternal, riid) != false {
        *result = (if is_http_channel(This) != 0 {
            core::ptr::addr_of_mut!((*This).nsIHttpChannelInternal_iface)
        } else {
            core::ptr::null_mut::<nsIHttpChannelInternal>()
        }) as *mut core::ffi::c_void;
    } else {
        *result = core::ptr::null_mut::<core::ffi::c_void>();
    }

    if !(*result).is_null() {
        nsIHttpChannel_AddRef(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface));
        return NS_OK;
    }

    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsChannel_AddRef(iface: *mut nsIHttpChannel) -> nsrefcnt {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let ref_0: nsrefcnt = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as nsrefcnt;

    return ref_0;
}

unsafe extern "system" fn nsChannel_Release(iface: *mut nsIHttpChannel) -> nsrefcnt {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    if ref_0 == 0 {
        nsIFileURL_Release(core::ptr::addr_of_mut!((*(*This).uri).nsIFileURL_iface));
        if !(*This).owner.is_null() {
            nsISupports_Release((*This).owner);
        }
        if !(*This).post_data_stream.is_null() {
            nsIInputStream_Release((*This).post_data_stream);
        }
        if !(*This).load_group.is_null() {
            nsILoadGroup_Release((*This).load_group);
        }
        if !(*This).notif_callback.is_null() {
            nsIInterfaceRequestor_Release((*This).notif_callback);
        }
        if !(*This).original_uri.is_null() {
            nsIURI_Release((*This).original_uri);
        }
        if !(*This).referrer.is_null() {
            nsIURI_Release((*This).referrer);
        }

        free_http_headers(core::ptr::addr_of_mut!((*This).response_headers));
        free_http_headers(core::ptr::addr_of_mut!((*This).request_headers));

        heap_free((*This).content_type as *mut core::ffi::c_void);
        heap_free((*This).charset as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsChannel_GetName(iface: *mut nsIHttpChannel, aName: *mut nsACString) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aName);
    return nsIFileURL_GetSpec(core::ptr::addr_of_mut!((*(*This).uri).nsIFileURL_iface), aName);
}

unsafe extern "system" fn nsChannel_IsPending(
    iface: *mut nsIHttpChannel,
    _retval: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetStatus(iface: *mut nsIHttpChannel, aStatus: *mut nsresult) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    WARN!("(%p)->(%p) returning NS_OK\n", This, aStatus);

    *aStatus = NS_OK;
    return *aStatus;
}
unsafe extern "system" fn nsChannel_Cancel(
    iface: *mut nsIHttpChannel,
    aStatus: nsresult,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%08x)\n", This, aStatus);
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsChannel_Suspend(iface: *mut nsIHttpChannel) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsChannel_Resume(iface: *mut nsIHttpChannel) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetLoadGroup(iface: *mut nsIHttpChannel, aLoadGroup: *mut *mut nsILoadGroup) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    if !(*This).load_group.is_null() {
        nsILoadGroup_AddRef((*This).load_group);
    }
    *aLoadGroup = (*This).load_group;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetLoadGroup(iface: *mut nsIHttpChannel, aLoadGroup: *mut nsILoadGroup) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if !(*This).load_group.is_null() {
        nsILoadGroup_Release((*This).load_group);
    }
    if !aLoadGroup.is_null() {
        nsILoadGroup_AddRef(aLoadGroup);
    }
    (*This).load_group = aLoadGroup;

    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetLoadFlags(
    iface: *mut nsIHttpChannel,
    aLoadFlags: *mut nsLoadFlags,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aLoadFlags);
    *aLoadFlags = (*This).load_flags;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetLoadFlags(iface: *mut nsIHttpChannel, aLoadFlags: nsLoadFlags) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    (*This).load_flags = aLoadFlags;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetOriginalURI(iface: *mut nsIHttpChannel, aOriginalURI: *mut *mut nsIURI) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    TRACE!("(%p)->(%p)\n", This, aOriginalURI);

    if !(*This).original_uri.is_null() {
        nsIURI_AddRef((*This).original_uri);
    }

    *aOriginalURI = (*This).original_uri;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetOriginalURI(iface: *mut nsIHttpChannel, aOriginalURI: *mut nsIURI) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    TRACE!("(%p)->(%p)\n", This, aOriginalURI);
    if !(*This).original_uri.is_null() {
        nsIURI_Release((*This).original_uri);
    }
    nsIURI_AddRef(aOriginalURI);
    (*This).original_uri = aOriginalURI;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetURI(
    iface: *mut nsIHttpChannel,
    aURI: *mut *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aURI);
    nsIFileURL_AddRef(core::ptr::addr_of_mut!((*(*This).uri).nsIFileURL_iface));
    *aURI = (*This).uri as *mut nsIURI;

    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetOwner(
    iface: *mut nsIHttpChannel,
    aOwner: *mut *mut nsISupports,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if !(*This).owner.is_null() {
        nsISupports_AddRef((*This).owner);
    }
    *aOwner = (*This).owner;

    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetOwner(
    mut iface: *mut nsIHttpChannel,
    mut aOwner: *mut nsISupports,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aOwner);
    if !aOwner.is_null() {
        nsISupports_AddRef(aOwner);
    }
    if !(*This).owner.is_null() {
        nsISupports_Release((*This).owner);
    }
    (*This).owner = aOwner;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetNotificationCallbacks(
    iface: *mut nsIHttpChannel,
    aNotificationCallbacks: *mut *mut nsIInterfaceRequestor,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aNotificationCallbacks);
    if !(*This).notif_callback.is_null() {
        nsIInterfaceRequestor_AddRef((*This).notif_callback);
    }
    *aNotificationCallbacks = (*This).notif_callback;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetNotificationCallbacks(
    iface: *mut nsIHttpChannel,
    aNotificationCallbacks: *mut nsIInterfaceRequestor,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if !(*This).notif_callback.is_null() {
        nsIInterfaceRequestor_Release((*This).notif_callback);
    }
    if !aNotificationCallbacks.is_null() {
        nsIInterfaceRequestor_AddRef(aNotificationCallbacks);
    }

    (*This).notif_callback = aNotificationCallbacks;

    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetSecurityInfo(iface: *mut nsIHttpChannel, aSecurityInfo: *mut *mut nsISupports) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let _ = This;
    let _ = aSecurityInfo;

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetContentType(iface: *mut nsIHttpChannel, aContentType: *mut nsACString) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if !(*This).content_type.is_null() {
        nsACString_SetData(aContentType, (*This).content_type);
        return S_OK;
    }

    if (*(*This).uri).is_doc_uri != 0 {
        WARN!("Document channel with no MIME set. Assuming text/html\n");
        nsACString_SetData(aContentType, b"text/html\0".as_ptr() as *const i8);
        return S_OK;
    }

    WARN!("unknown type\n");
    return NS_ERROR_FAILURE;
}

unsafe extern "system" fn nsChannel_SetContentType(
    mut iface: *mut nsIHttpChannel,
    mut aContentType: *const nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let mut content_type: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aContentType));
    nsACString_GetData(aContentType, core::ptr::addr_of_mut!(content_type));
    heap_free((*This).content_type as *mut ::core::ffi::c_void);
    (*This).content_type = heap_strdupA(content_type);
    return NS_OK;
}
unsafe extern "system" fn nsChannel_GetContentCharset(
    iface: *mut nsIHttpChannel,
    aContentCharset: *mut nsACString,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if !(*This).charset.is_null() {
        nsACString_SetData(aContentCharset, (*This).charset);
        return NS_OK;
    }

    nsACString_SetData(aContentCharset, b"\0".as_ptr() as *const core::ffi::c_char);
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetContentCharset(
    iface: *mut nsIHttpChannel,
    aContentCharset: *const nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let mut data: *const core::ffi::c_char = core::ptr::null();
    let mut charset: *mut core::ffi::c_char = core::ptr::null_mut();

    nsACString_GetData(aContentCharset, core::ptr::addr_of_mut!(data));
    charset = heap_strdupA(data);
    if charset.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    heap_free((*This).charset as *mut core::ffi::c_void);
    (*This).charset = charset;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetContentLength(
    mut iface: *mut nsIHttpChannel,
    mut aContentLength: *mut INT64,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aContentLength);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetContentLength(iface: *mut nsIHttpChannel, aContentLength: INT64) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_Open(
    iface: *mut nsIHttpChannel,
    _retval: *mut *mut nsIInputStream,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn get_window_from_load_group(This: *mut nsChannel) -> *mut HTMLOuterWindow {
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut channel: *mut nsIChannel = core::ptr::null_mut();
    let mut req: *mut nsIRequest = core::ptr::null_mut();
    let mut wine_uri: *mut nsWineURI = core::ptr::null_mut();
    let mut uri: *mut nsIURI = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsILoadGroup_GetDefaultLoadRequest((*This).load_group, core::ptr::addr_of_mut!(req));
    if NS_FAILED(nsres) {
        ERR!("GetDefaultLoadRequest failed: %08x\n", nsres);
        return core::ptr::null_mut();
    }

    if req.is_null() {
        return core::ptr::null_mut();
    }

    nsres = nsIRequest_QueryInterface(
        req,
        core::ptr::addr_of!(IID_nsIChannel),
        core::ptr::addr_of_mut!(channel) as *mut *mut core::ffi::c_void,
    );
    nsIRequest_Release(req);
    if NS_FAILED(nsres) {
        WARN!("Could not get nsIChannel interface: %08x\n", nsres);
        return core::ptr::null_mut();
    }

    nsres = nsIChannel_GetURI(channel, core::ptr::addr_of_mut!(uri));
    nsIChannel_Release(channel);
    if NS_FAILED(nsres) {
        ERR!("GetURI failed: %08x\n", nsres);
        return core::ptr::null_mut();
    }

    nsres = nsIURI_QueryInterface(
        uri,
        core::ptr::addr_of!(IID_nsWineURI),
        core::ptr::addr_of_mut!(wine_uri) as *mut *mut core::ffi::c_void,
    );
    nsIURI_Release(uri);
    if NS_FAILED(nsres) {
        return core::ptr::null_mut();
    }

    window = if !(*wine_uri).window_ref.is_null() {
        (*(*wine_uri).window_ref).window
    } else {
        core::ptr::null_mut()
    };
    if !window.is_null() {
        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    }
    nsIFileURL_Release(core::ptr::addr_of_mut!((*wine_uri).nsIFileURL_iface));

    return window;
}

unsafe extern "C" fn get_channel_window(This: *mut nsChannel) -> *mut HTMLOuterWindow {
    let mut web_progress: *mut nsIWebProgress = core::ptr::null_mut();
    let mut nswindow: *mut nsIDOMWindow = core::ptr::null_mut();
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if !(*This).load_group.is_null() {
        let mut req_observer: *mut nsIRequestObserver = core::ptr::null_mut();

        nsres = nsILoadGroup_GetGroupObserver((*This).load_group, core::ptr::addr_of_mut!(req_observer));
        if NS_FAILED(nsres) || req_observer.is_null() {
            ERR!("GetGroupObserver failed: %08x\n", nsres);
            return core::ptr::null_mut();
        }

        nsres = nsIRequestObserver_QueryInterface(
            req_observer,
            core::ptr::addr_of!(IID_nsIWebProgress),
            core::ptr::addr_of_mut!(web_progress) as *mut *mut core::ffi::c_void,
        );
        nsIRequestObserver_Release(req_observer);
        if NS_FAILED(nsres) {
            ERR!("Could not get nsIWebProgress iface: %08x\n", nsres);
            return core::ptr::null_mut();
        }
    } else if !(*This).notif_callback.is_null() {
        nsres = nsIInterfaceRequestor_GetInterface(
            (*This).notif_callback,
            core::ptr::addr_of!(IID_nsIWebProgress),
            core::ptr::addr_of_mut!(web_progress) as *mut *mut core::ffi::c_void,
        );
        if NS_FAILED(nsres) {
            ERR!("GetInterface(IID_nsIWebProgress failed: %08x\n", nsres);
            return core::ptr::null_mut();
        }
    } else {
        ERR!("no load group nor notif callback\n");
        return core::ptr::null_mut();
    }

    nsres = nsIWebProgress_GetDOMWindow(web_progress, core::ptr::addr_of_mut!(nswindow));
    nsIWebProgress_Release(web_progress);
    if NS_FAILED(nsres) || nswindow.is_null() {
        ERR!("GetDOMWindow failed: %08x\n", nsres);
        return core::ptr::null_mut();
    }

    window = nswindow_to_window(nswindow);
    nsIDOMWindow_Release(nswindow);

    if !window.is_null() {
        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    } else {
        FIXME!("NULL window for %p\n", nswindow);
    }
    return window;
}

unsafe extern "C" fn start_binding_proc(_task: *mut task_t) {
    let task: *mut start_binding_task_t = _task as *mut start_binding_task_t;
    start_binding(
        (*task).window,
        (*task).bscallback as *mut BSCallback,
        core::ptr::null_mut(),
    );
}

unsafe extern "C" fn start_binding_task_destr(_task: *mut task_t) {
    let task: *mut start_binding_task_t = _task as *mut start_binding_task_t;
    IBindStatusCallback_Release(core::ptr::addr_of_mut!((*(*task).bscallback).bsc.IBindStatusCallback_iface));
    heap_free((task).cast());
}

unsafe extern "C" fn async_open(
    This: *mut nsChannel,
    window: *mut HTMLOuterWindow,
    is_doc_channel: BOOL,
    listener: *mut nsIStreamListener,
    context: *mut nsISupports,
) -> nsresult {
    let mut bscallback: *mut nsChannelBSC = core::ptr::null_mut();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = CreateURLMonikerEx2(core::ptr::null_mut(), (*(*This).uri).uri, core::ptr::addr_of_mut!(mon), 0);
    if hres < 0 {
        WARN!("CreateURLMoniker failed: %08x\n", hres);
        return NS_ERROR_UNEXPECTED;
    }

    if is_doc_channel != 0 {
        set_current_mon(window, mon, BINDING_NAVIGATED);
    }

    hres = create_channelbsc(mon, core::ptr::null(), core::ptr::null_mut(), 0, is_doc_channel, core::ptr::addr_of_mut!(bscallback));
    IMoniker_Release(mon);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }

    channelbsc_set_channel(bscallback, This, listener, context);

    if is_doc_channel != 0 {
        hres = create_pending_window(window, bscallback);
        if hres >= 0 {
            async_start_doc_binding(window, (*window).pending_window);
        }
        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bscallback).bsc.IBindStatusCallback_iface));
        if hres < 0 {
            return NS_ERROR_UNEXPECTED;
        }
    } else {
        let mut task: *mut start_binding_task_t = core::ptr::null_mut();

        task = heap_alloc(core::mem::size_of::<start_binding_task_t>() as size_t) as *mut start_binding_task_t;
        if task.is_null() {
            IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bscallback).bsc.IBindStatusCallback_iface));
            return NS_ERROR_OUT_OF_MEMORY;
        }

        (*task).window = (*window).base.inner_window;
        (*task).bscallback = bscallback;
        hres = push_task(
            core::ptr::addr_of_mut!((*task).header),
            Some(start_binding_proc as unsafe extern "C" fn(*mut task_t) -> ()),
            Some(start_binding_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
            (*(*window).base.inner_window).task_magic,
        );
        if hres < 0 {
            return NS_ERROR_OUT_OF_MEMORY;
        }
    }

    return NS_OK;
}

unsafe extern "system" fn nsChannel_AsyncOpen(
    iface: *mut nsIHttpChannel,
    aListener: *mut nsIStreamListener,
    aContext: *mut nsISupports,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut cancel: BOOL = (FALSE) as BOOL;
    let mut nsres: nsresult = NS_OK;

    if ensure_uri(((*This).uri).cast()) == 0 {
        return NS_ERROR_FAILURE;
    }

    if TRACE_ON!(__wine_dbch_mshtml) != 0 {
        let mut hres: HRESULT;
        let mut uri_str: BSTR;

        hres = IUri_GetDisplayUri((*(*This).uri).uri, &mut uri_str);
        if hres >= 0 {
            SysFreeString(uri_str);
        } else {
            WARN!("GetDisplayUri failed: %08x\n", hres);
        }
    }

    if (*(*This).uri).is_doc_uri != 0 {
        window = get_channel_window(This);
        if !window.is_null() {
            set_uri_window(((*This).uri).cast(), window);
        } else if !(*(*This).uri).container.is_null() {
            let mut b: BOOL = 0;

            /* nscontainer->doc should be NULL which means navigation to a new window */
            if !(*(*(*This).uri).container).doc.is_null() {
                FIXME!("nscontainer->doc = %p\n", (*(*(*This).uri).container).doc);
            }

            nsres = before_async_open(This, (*(*This).uri).container, &mut b);
            if NS_FAILED(nsres) != false {
                return nsres;
            }
            if b != 0 {
                FIXME!("Navigation not cancelled\n");
            }
            return NS_ERROR_UNEXPECTED;
        }
    }

    if window.is_null() {
        if !(*(*This).uri).window_ref.is_null() && !(*(*(*This).uri).window_ref).window.is_null() {
            window = (*(*(*This).uri).window_ref).window;
            IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
        } else {
            /* FIXME: Analyze removing get_window_from_load_group call */
            if !(*This).load_group.is_null() {
                window = get_window_from_load_group(This);
            }
            if window.is_null() {
                window = get_channel_window(This);
            }
            if !window.is_null() {
                set_uri_window(((*This).uri).cast(), window);
            }
        }
    }

    if window.is_null() {
        ERR!("window = NULL\n");
        return NS_ERROR_UNEXPECTED;
    }

    if (*(*This).uri).is_doc_uri != 0 && window == (*(*window).doc_obj).basedoc.window {
        if !(*(*This).uri).channel_bsc.is_null() {
            channelbsc_set_channel((*(*This).uri).channel_bsc, This, aListener, aContext);

            if !(*(*window).doc_obj).mime.is_null() {
                heap_free((*This).content_type as *mut core::ffi::c_void);
                (*This).content_type = heap_strdupWtoA((*(*window).doc_obj).mime as LPCWSTR);
            }

            cancel = (TRUE) as BOOL;
        } else {
            nsres = before_async_open(This, (*(*window).doc_obj).nscontainer, &mut cancel);
            if NS_SUCCEEDED!(nsres) != false && cancel != 0 {
                nsres = NS_BINDING_ABORTED;
            }
        }
    }

    if cancel == 0 {
        nsres = async_open(This, window, (*(*This).uri).is_doc_uri, aListener, aContext);
    }

    if NS_SUCCEEDED!(nsres) != false && !(*This).load_group.is_null() {
        nsres = nsILoadGroup_AddRequest(
            (*This).load_group,
            core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface) as *mut nsIRequest,
            aContext,
        );
        if NS_FAILED(nsres) != false {
            ERR!("AddRequest failed: %08x\n", nsres);
        }
    }

    IHTMLWindow2_Release(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    return nsres;
}

unsafe extern "system" fn nsChannel_GetContentDisposition(iface: *mut nsIHttpChannel, aContentDisposition: *mut UINT32) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    FIXME!("(%p)->(%p)\n", This, aContentDisposition);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetContentDisposition(
    iface: *mut nsIHttpChannel,
    aContentDisposition: UINT32,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%u)\n", This, aContentDisposition);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetContentDispositionFilename(
    mut iface: *mut nsIHttpChannel,
    mut aContentDispositionFilename: *mut nsAString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetContentDispositionFilename(
    iface: *mut nsIHttpChannel,
    aContentDispositionFilename: *const nsAString,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aContentDispositionFilename);
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsChannel_GetContentDispositionHeader(
    iface: *mut nsIHttpChannel,
    aContentDispositionHeader: *mut nsACString,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let _ = aContentDispositionHeader;
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsChannel_GetLoadInfo(
    mut iface: *mut nsIHttpChannel,
    mut aLoadInfo: *mut *mut nsILoadInfo,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    if !(*This).load_info.is_null() {
        nsISupports_AddRef((*This).load_info as *mut nsISupports);
    }
    *aLoadInfo = (*This).load_info;
    return NS_OK;
}
unsafe extern "system" fn nsChannel_SetLoadInfo(
    iface: *mut nsIHttpChannel,
    aLoadInfo: *mut nsILoadInfo,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aLoadInfo);
    if !(*This).load_info.is_null() {
        nsISupports_Release((*This).load_info as *mut nsISupports);
    }
    (*This).load_info = aLoadInfo;
    if !(*This).load_info.is_null() {
        nsISupports_AddRef((*This).load_info as *mut nsISupports);
    }
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetRequestMethod(
    mut iface: *mut nsIHttpChannel,
    mut aRequestMethod: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aRequestMethod);
    nsACString_SetData(
        aRequestMethod,
        request_method_strings[(*This).request_method as usize],
    );
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetRequestMethod(
    iface: *mut nsIHttpChannel,
    aRequestMethod: *const nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let mut method: *const i8 = core::ptr::null();
    let mut i: u32;

    nsACString_GetData(aRequestMethod, core::ptr::addr_of_mut!(method));
    i = 0;
    while (i as usize)
        < (core::mem::size_of::<[*const i8; 3]>() / core::mem::size_of::<*const i8>())
    {
        if strcasecmp(method, request_method_strings[i as usize]) == 0 {
            (*This).request_method = i as REQUEST_METHOD;
            return NS_OK;
        }
        i = i.wrapping_add(1);
    }

    ERR!("Invalid method %s\n", debugstr_a(method));
    return NS_ERROR_UNEXPECTED;
}

unsafe extern "system" fn nsChannel_GetReferrer(iface: *mut nsIHttpChannel, aReferrer: *mut *mut nsIURI) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    if !(*This).referrer.is_null() {
        nsIURI_AddRef((*This).referrer);
    }
    *aReferrer = (*This).referrer;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_SetReferrer(iface: *mut nsIHttpChannel, aReferrer: *mut nsIURI) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aReferrer);
    if !aReferrer.is_null() {
        nsIURI_AddRef(aReferrer);
    }
    if !(*This).referrer.is_null() {
        nsIURI_Release((*This).referrer);
    }
    (*This).referrer = aReferrer;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetReferrerPolicy(
    mut iface: *mut nsIHttpChannel,
    mut aReferrerPolicy: *mut UINT32,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aReferrerPolicy);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetReferrerWithPolicy(iface: *mut nsIHttpChannel, aReferrer: *mut nsIURI, aReferrerPolicy: UINT32) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    TRACE!("(%p)->(%p %x)\n", This, aReferrer, aReferrerPolicy);
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsChannel_GetRequestHeader(
    iface: *mut nsIHttpChannel,
    aHeader: *const nsACString,
    _retval: *mut nsACString,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    return get_channel_http_header(core::ptr::addr_of_mut!((*This).request_headers), aHeader, _retval);
}

unsafe extern "system" fn nsChannel_SetRequestHeader(
    mut iface: *mut nsIHttpChannel,
    mut aHeader: *const nsACString,
    mut aValue: *const nsACString,
    mut aMerge: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%s %s %x)\n", This, debugstr_nsacstr(aHeader), debugstr_nsacstr(aValue), aMerge as ::core::ffi::c_int);
    if aMerge != 0 {
        WINE_FIXME!("aMerge not supported\n");
    }
    return set_channel_http_header(&raw mut (*This).request_headers, aHeader, aValue);
}

unsafe extern "system" fn nsChannel_VisitRequestHeaders(
    iface: *mut nsIHttpChannel,
    aVisitor: *mut nsIHttpHeaderVisitor,
) -> nsresult {
    #[allow(unused_variables)]
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    #[allow(unused_variables)]
    let _aVisitor = aVisitor;

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetAllowPipelining(
    iface: *mut nsIHttpChannel,
    aAllowPipelining: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aAllowPipelining);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetAllowPipelining(
    mut iface: *mut nsIHttpChannel,
    mut aAllowPipelining: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, aAllowPipelining as ::core::ffi::c_int);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetAllowTLS(
    iface: *mut nsIHttpChannel,
    aAllowTLS: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aAllowTLS);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetAllowTLS(
    mut iface: *mut nsIHttpChannel,
    mut aAllowTLS: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, aAllowTLS as ::core::ffi::c_int);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetRedirectionLimit(iface: *mut nsIHttpChannel, aRedirectionLimit: *mut UINT32) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aRedirectionLimit);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_SetRedirectionLimit(
    mut iface: *mut nsIHttpChannel,
    mut aRedirectionLimit: UINT32,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%u)\n", This, aRedirectionLimit);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_GetResponseStatus(iface: *mut nsIHttpChannel, aResponseStatus: *mut UINT32) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    TRACE!("(%p)->(%p)\n", This, aResponseStatus);
    if (*This).response_status != 0 {
        *aResponseStatus = (*This).response_status;
        return NS_OK;
    }
    WARN!("No response status\n");
    return NS_ERROR_UNEXPECTED;
}

unsafe extern "system" fn nsChannel_GetResponseStatusText(
    mut iface: *mut nsIHttpChannel,
    mut aResponseStatusText: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aResponseStatusText);
    nsACString_SetData(aResponseStatusText, (*This).response_status_text);
    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetRequestSucceeded(
    mut iface: *mut nsIHttpChannel,
    mut aRequestSucceeded: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    if (*This).response_status == 0 {
        return NS_ERROR_NOT_AVAILABLE;
    }

    *aRequestSucceeded = (((*This).response_status / 100) == 2)
        as cpp_bool;

    return NS_OK;
}

unsafe extern "system" fn nsChannel_GetResponseHeader(
    iface: *mut nsIHttpChannel,
    header: *const nsACString,
    _retval: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_nsacstr(header), _retval);
    return get_channel_http_header(&raw mut (*This).response_headers, header, _retval);
}

unsafe extern "system" fn nsChannel_SetResponseHeader(
    iface: *mut nsIHttpChannel,
    header: *const nsACString,
    value: *const nsACString,
    merge: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%s %s %x)\n", This, debugstr_nsacstr(header), debugstr_nsacstr(value), merge as ::core::ffi::c_int);
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsChannel_VisitResponseHeaders(
    iface: *mut nsIHttpChannel,
    aVisitor: *mut nsIHttpHeaderVisitor,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);

    return visit_http_headers(core::ptr::addr_of_mut!((*This).response_headers), aVisitor);
}

unsafe extern "system" fn nsChannel_IsNoStoreResponse(iface: *mut nsIHttpChannel, _retval: *mut cpp_bool) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    let mut header: *mut http_header_t;

    static cache_controlW: [WCHAR; 13] = [
    0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x002D, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0072, 0x006F, 0x006C,
];
    static no_storeW: [WCHAR; 9] = [0x006Eu16, 0x006F, 0x002D, 0x0073, 0x0074, 0x006F, 0x0072, 0x0065, 0x0000];

    header = find_http_header(
        &raw mut (*This).response_headers,
        &raw const cache_controlW as *const WCHAR,
        (core::mem::size_of::<[WCHAR; 13]>() / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
    );
    *_retval = (!header.is_null() && strcmpiW!((*header).data, &raw const no_storeW as *const WCHAR) == 0) as cpp_bool;
    return NS_OK;
}

unsafe extern "system" fn nsChannel_IsNoCacheResponse(
    iface: *mut nsIHttpChannel,
    _retval: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_IsPrivateResponse(
    mut iface: *mut nsIHttpChannel,
    mut _retval: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsChannel_RedirectTo(
    mut iface: *mut nsIHttpChannel,
    mut aNewURI: *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannel(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aNewURI);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn impl_from_nsIUploadChannel(
    iface: *mut nsIUploadChannel,
) -> *mut nsChannel {
    (iface as *mut u8).sub(core::mem::offset_of!(nsChannel, nsIUploadChannel_iface)) as *mut nsChannel
}

unsafe extern "system" fn nsUploadChannel_QueryInterface(
    iface: *mut nsIUploadChannel,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIUploadChannel(iface);
    return nsIHttpChannel_QueryInterface(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface), riid, result);
}

unsafe extern "system" fn nsUploadChannel_AddRef(iface: *mut nsIUploadChannel) -> nsrefcnt {
    let mut This: *mut nsChannel = impl_from_nsIUploadChannel(iface);
    return nsIHttpChannel_AddRef(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface));
}

unsafe extern "system" fn nsUploadChannel_Release(iface: *mut nsIUploadChannel) -> nsrefcnt {
    let mut This: *mut nsChannel = impl_from_nsIUploadChannel(iface);
    return nsIHttpChannel_Release(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface));
}

unsafe extern "system" fn nsUploadChannel_SetUploadStream(
    iface: *mut nsIUploadChannel,
    aStream: *mut nsIInputStream,
    aContentType: *const nsACString,
    aContentLength: INT64,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIUploadChannel(iface);
    let mut content_type: *const core::ffi::c_char = core::ptr::null();

    static mut content_typeW: [WCHAR; 13] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x0054, 0x0079,
    0x0070, 0x0065, 0x0000,
];

    TRACE!(
        "(%p)->(%p %s %s)\n",
        This,
        aStream,
        debugstr_nsacstr(aContentType),
        wine_dbgstr_longlong(aContentLength as u64)
    );

    (*This).post_data_contains_headers = (TRUE as i32);

    if !aContentType.is_null() {
        nsACString_GetData(aContentType, core::ptr::addr_of_mut!(content_type));
        if *content_type != 0 {
            let mut ct: *mut WCHAR = core::ptr::null_mut();

            ct = heap_strdupAtoW(content_type);
            if ct.is_null() {
                return NS_ERROR_UNEXPECTED;
            }

            set_http_header(
                core::ptr::addr_of_mut!((*This).request_headers),
                core::ptr::addr_of!(content_typeW) as *const WCHAR,
                (core::mem::size_of::<[WCHAR; 13]>() / core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
                ct,
                strlenW(ct) as core::ffi::c_int,
            );
            heap_free(ct as *mut core::ffi::c_void);
            (*This).post_data_contains_headers = (FALSE as i32);
        }
    }

    if aContentLength != (-(1) as INT64) {
        FIXME!(
            "Unsupported acontentLength = %s\n",
            wine_dbgstr_longlong(aContentLength as u64)
        );
    }

    if !(*This).post_data_stream.is_null() {
        nsIInputStream_Release((*This).post_data_stream);
    }
    (*This).post_data_stream = aStream;
    if !aStream.is_null() {
        nsIInputStream_AddRef(aStream);
    }

    (*This).request_method = METHOD_POST;
    return NS_OK;
}

unsafe extern "system" fn nsUploadChannel_GetUploadStream(
    mut iface: *mut nsIUploadChannel,
    mut aUploadStream: *mut *mut nsIInputStream,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIUploadChannel(iface);
    if !(*This).post_data_stream.is_null() {
        nsIInputStream_AddRef((*This).post_data_stream);
    }
    *aUploadStream = (*This).post_data_stream;
    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIHttpChannelInternal(
    iface: *mut nsIHttpChannelInternal,
) -> *mut nsChannel {
    (iface as *mut u8).sub(core::mem::offset_of!(nsChannel, nsIHttpChannelInternal_iface)) as *mut nsChannel
}

unsafe extern "system" fn nsHttpChannelInternal_QueryInterface(iface: *mut nsIHttpChannelInternal, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return nsIHttpChannel_QueryInterface(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface), riid, result);
}

unsafe extern "system" fn nsHttpChannelInternal_AddRef(
    iface: *mut nsIHttpChannelInternal,
) -> nsrefcnt {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return nsIHttpChannel_AddRef(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface));
}

unsafe extern "system" fn nsHttpChannelInternal_Release(
    iface: *mut nsIHttpChannelInternal,
) -> nsrefcnt {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return nsIHttpChannel_Release(core::ptr::addr_of_mut!((*This).nsIHttpChannel_iface));
}

unsafe extern "system" fn nsHttpChannelInternal_GetDocumentURI(
    mut iface: *mut nsIHttpChannelInternal,
    mut aDocumentURI: *mut *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetDocumentURI(
    mut iface: *mut nsIHttpChannelInternal,
    mut aDocumentURI: *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetRequestVersion(
    mut iface: *mut nsIHttpChannelInternal,
    mut major: *mut UINT32,
    mut minor: *mut UINT32,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);

    FIXME!("(%p)->()\n", This);

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetResponseVersion(
    iface: *mut nsIHttpChannelInternal,
    major: *mut UINT32,
    minor: *mut UINT32,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_TakeAllSecurityMessages(iface: *mut nsIHttpChannelInternal, aMessages: *mut core::ffi::c_void) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetCookie(
    mut iface: *mut nsIHttpChannelInternal,
    mut aCookieHeader: *const core::ffi::c_char,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetupFallbackChannel(mut iface: *mut nsIHttpChannelInternal, mut aFallbackKey: *const core::ffi::c_char) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetForceAllowThirdPartyCookie(
    mut iface: *mut nsIHttpChannelInternal,
    mut aForceThirdPartyCookie: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->()\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetForceAllowThirdPartyCookie(iface: *mut nsIHttpChannelInternal, aForceThirdPartyCookie: cpp_bool) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);

    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsHttpChannelInternal_GetCanceled(
    iface: *mut nsIHttpChannelInternal,
    aCanceled: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aCanceled);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetChannelIsForDownload(
    mut iface: *mut nsIHttpChannelInternal,
    mut aCanceled: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aCanceled);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetChannelIsForDownload(
    mut iface: *mut nsIHttpChannelInternal,
    mut aCanceled: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, aCanceled as ::core::ffi::c_int);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetLocalAddress(
    mut iface: *mut nsIHttpChannelInternal,
    mut aLocalAddress: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    FIXME!("(%p)->(%p)\n", This, aLocalAddress);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetLocalPort(
    mut iface: *mut nsIHttpChannelInternal,
    mut aLocalPort: *mut LONG,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aLocalPort);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetRemoteAddress(
    mut iface: *mut nsIHttpChannelInternal,
    mut aRemoteAddress: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    FIXME!("(%p)->(%p)\n", This, aRemoteAddress);

    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetRemotePort(
    mut iface: *mut nsIHttpChannelInternal,
    mut aRemotePort: *mut LONG,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetCacheKeysRedirectChain(
    mut iface: *mut nsIHttpChannelInternal,
    mut cacheKeys: *mut core::ffi::c_void,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, cacheKeys);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_HTTPUpgrade(
    iface: *mut nsIHttpChannelInternal,
    aProtocolName: *const nsACString,
    aListener: *mut nsIHttpUpgradeListener,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetAllowSpdy(
    mut iface: *mut nsIHttpChannelInternal,
    mut aAllowSpdy: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aAllowSpdy);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetAllowSpdy(
    mut iface: *mut nsIHttpChannelInternal,
    mut aAllowSpdy: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, aAllowSpdy as ::core::ffi::c_int);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetResponseTimeoutEnabled(
    mut iface: *mut nsIHttpChannelInternal,
    mut aResponseTimeoutEnabled: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetResponseTimeoutEnabled(
    mut iface: *mut nsIHttpChannelInternal,
    mut aResponseTimeoutEnabled: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, aResponseTimeoutEnabled as ::core::ffi::c_int);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetApiRedirectToURI(mut iface: *mut nsIHttpChannelInternal, mut aApiRedirectToURI: *mut *mut nsIURI) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        FIXME!("(%p)->(%p)\n", This, aApiRedirectToURI);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetAllowAltSvc(
    mut iface: *mut nsIHttpChannelInternal,
    mut aAllowAltSvc: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aAllowAltSvc);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetAllowAltSvc(iface: *mut nsIHttpChannelInternal, aAllowAltSvc: cpp_bool) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_AddRedirect(iface: *mut nsIHttpChannelInternal, aPrincipal: *mut nsIPrincipal) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    let _ = aPrincipal;
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsHttpChannelInternal_GetLastModifiedTime(iface: *mut nsIHttpChannelInternal, aLastModifiedTime: *mut PRTime) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    let _ = (This, aLastModifiedTime);
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsHttpChannelInternal_ForceNoIntercept(
    iface: *mut nsIHttpChannelInternal,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)\n", This);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetCorsIncludeCredentials(
    mut iface: *mut nsIHttpChannelInternal,
    mut aCorsIncludeCredentials: *mut cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetCorsIncludeCredentials(
    iface: *mut nsIHttpChannelInternal,
    aCorsIncludeCredentials: cpp_bool,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, aCorsIncludeCredentials as i32);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetCorsMode(
    mut iface: *mut nsIHttpChannelInternal,
    mut aCorsMode: *mut UINT32,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aCorsMode);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetCorsMode(iface: *mut nsIHttpChannelInternal, aCorsMode: UINT32) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetTopWindowURI(
    mut iface: *mut nsIHttpChannelInternal,
    mut aTopWindowURI: *mut *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        FIXME!("(%p)->(%p)\n", This, aTopWindowURI);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_GetNetworkInterfaceId(
    mut iface: *mut nsIHttpChannelInternal,
    mut aNetworkInterfaceId: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, aNetworkInterfaceId);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_SetNetworkInterfaceId(
    iface: *mut nsIHttpChannelInternal,
    aNetworkInterfaceId: *const nsACString,
) -> nsresult {
    let mut This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_nsacstr(aNetworkInterfaceId));
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsHttpChannelInternal_ContinueBeginConnect(
    iface: *mut nsIHttpChannelInternal,
) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    let _ = This;
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsHttpChannelInternal_GetProxyURI(iface: *mut nsIHttpChannelInternal, aProxyURI: *mut *mut nsIURI) -> nsresult {
    let This: *mut nsChannel = impl_from_nsIHttpChannelInternal(iface);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn invalidate_uri(This: *mut nsWineURI) {
    if !(*This).uri.is_null() {
        IUri_Release((*This).uri);
        (*This).uri = core::ptr::null_mut();
    }
}

unsafe extern "C" fn ensure_uri_builder(This: *mut nsWineURI) -> BOOL {
    if (*This).is_mutable == 0 {
        WARN!("Not mutable URI\n");
        return (FALSE) as BOOL;
    }

    if (*This).uri_builder.is_null() {
        let mut hres: HRESULT = 0;

        if ensure_uri(This) == 0 {
            return (FALSE) as BOOL;
        }

        hres = CreateIUriBuilder(
            (*This).uri,
            0,
            0,
            core::ptr::addr_of_mut!((*This).uri_builder),
        );
        if hres < 0 {
            WARN!("CreateIUriBuilder failed: %08x\n", hres);
            return (FALSE) as BOOL;
        }
    }

    invalidate_uri(This);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_uri_string(This: *mut nsWineURI, prop: Uri_PROPERTY, ret: *mut nsACString) -> nsresult {
    let mut vala: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut val: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !ensure_uri(This) != 0 {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetPropertyBSTR((*This).uri, prop, core::ptr::addr_of_mut!(val), 0);
    if hres < 0 {
        WARN!("GetPropertyBSTR failed: %08x\n", hres);
        return NS_ERROR_UNEXPECTED;
    }

    vala = heap_strdupWtoU(val as *const WCHAR);
    SysFreeString(val);
    if vala.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    nsACString_SetData(ret, vala);
    heap_free(vala as *mut ::core::ffi::c_void);
    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIFileURL(iface: *mut nsIFileURL) -> *mut nsWineURI {
    (iface as *mut u8).sub(core::mem::offset_of!(nsWineURI, nsIFileURL_iface)) as *mut nsWineURI
}

unsafe extern "system" fn nsURI_QueryInterface(
    iface: *mut nsIFileURL,
    riid: nsIIDRef,
    result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    *result = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_nsISupports, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsISupports %p)\n", This, result);
        *result = &raw mut (*This).nsIFileURL_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIURI, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsIURI %p)\n", This, result);
        *result = &raw mut (*This).nsIFileURL_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIURL, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsIURL %p)\n", This, result);
        *result = &raw mut (*This).nsIFileURL_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIFileURL, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsIFileURL %p)\n", This, result);
        *result = if (*This).scheme == (URL_SCHEME_FILE) as u32 {
            &raw mut (*This).nsIFileURL_iface as *mut ::core::ffi::c_void
        } else {
            core::ptr::null_mut::<::core::ffi::c_void>()
        };
    } else if IsEqualGUID!(&raw const IID_nsIMutable, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsIMutable %p)\n", This, result);
        *result = &raw mut (*This).nsIStandardURL_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIStandardURL, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsIStandardURL %p)\n", This, result);
        *result = &raw mut (*This).nsIStandardURL_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsWineURI, riid) != false {
        WINE_TRACE!("(%p)->(IID_nsWineURI %p)\n", This, result);
        *result = This as *mut ::core::ffi::c_void;
    }

    if !(*result).is_null() {
        nsIFileURL_AddRef(&raw mut (*This).nsIFileURL_iface);
        return NS_OK;
    }

    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsURI_AddRef(mut iface: *mut nsIFileURL) -> nsrefcnt {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsURI_Release(mut iface: *mut nsIFileURL) -> nsrefcnt {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).window_ref.is_null() {
            windowref_release((*This).window_ref);
        }
        if !(*This).container.is_null() {
            nsIWebBrowserChrome_Release(core::ptr::addr_of_mut!(
                (*(*This).container).nsIWebBrowserChrome_iface
            ));
        }
        if !(*This).uri.is_null() {
            IUri_Release((*This).uri);
        }
        heap_free((*This).origin_charset as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsURI_GetSpec(iface: *mut nsIFileURL, aSpec: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aSpec);
    return get_uri_string(This, Uri_PROPERTY_DISPLAY_URI, aSpec);
}

unsafe extern "system" fn nsURI_SetSpec(
    mut iface: *mut nsIFileURL,
    mut aSpec: *const nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut speca: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut spec: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aSpec));
    if (*This).is_mutable == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aSpec, &raw mut speca);
    spec = heap_strdupUtoW(speca);
    if spec.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = create_uri(spec, 0 as DWORD, &raw mut uri);
    heap_free(spec as *mut ::core::ffi::c_void);
    if hres < 0 as HRESULT {
        WARN!("create_uri failed: %08x\n", hres);
        return NS_ERROR_FAILURE;
    }
    invalidate_uri(This);
    if !(*This).uri_builder.is_null() {
        IUriBuilder_Release((*This).uri_builder);
        (*This).uri_builder = ::core::ptr::null_mut::<IUriBuilder>();
    }
    (*This).uri = uri;
    return NS_OK;
}
unsafe extern "system" fn nsURI_GetPrePath(
    mut iface: *mut nsIFileURL,
    mut aPrePath: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut uri_builder: *mut IUriBuilder = core::ptr::null_mut::<IUriBuilder>();
    let mut display_uri: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut uri: *mut IUri = core::ptr::null_mut::<IUri>();
    let mut len: core::ffi::c_int = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, aPrePath);
    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    hres = CreateIUriBuilder(
        (*This).uri,
        0 as DWORD,
        0 as DWORD_PTR,
        &raw mut uri_builder,
    );
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }
    hres = IUriBuilder_RemoveProperties(
        uri_builder,
        ((1 as core::ffi::c_int) << Uri_PROPERTY_PATH as core::ffi::c_int
            | (1 as core::ffi::c_int) << Uri_PROPERTY_QUERY as core::ffi::c_int
            | (1 as core::ffi::c_int) << Uri_PROPERTY_FRAGMENT as core::ffi::c_int)
            as DWORD,
    );
    if hres >= 0 {
        hres = IUriBuilder_CreateUriSimple(
            uri_builder,
            0 as DWORD,
            0 as DWORD_PTR,
            &raw mut uri,
        );
    }
    IUriBuilder_Release(uri_builder);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }
    hres = IUri_GetDisplayUri(uri, &raw mut display_uri);
    IUri_Release(uri);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }
    /* Remove trailing slash that may be appended as default path. */
    len = SysStringLen(display_uri) as core::ffi::c_int;
    if len != 0
        && *display_uri.offset((len - 1) as isize) as core::ffi::c_int
            == '/' as core::ffi::c_int
    {
        *display_uri.offset((len - 1) as isize) = 0 as OLECHAR;
    }
    nsres = return_wstr_nsacstr(
        aPrePath,
        display_uri as *const WCHAR,
        -(1 as core::ffi::c_int),
    );
    SysFreeString(display_uri);
    return nsres;
}

unsafe extern "system" fn nsURI_GetScheme(iface: *mut nsIFileURL, aScheme: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut scheme: DWORD = 0;
    let mut hres: HRESULT = 0;

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetScheme((*This).uri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 {
        WARN!("GetScheme failed: %08x\n", hres);
        return NS_ERROR_UNEXPECTED;
    }

    if scheme == (URL_SCHEME_ABOUT) as u32 {
        nsACString_SetData(aScheme, b"wine\0".as_ptr() as *const i8);
        return NS_OK;
    }

    return get_uri_string(This, Uri_PROPERTY_SCHEME_NAME, aScheme);
}

unsafe extern "system" fn nsURI_SetScheme(
    mut iface: *mut nsIFileURL,
    mut aScheme: *const nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut schemea: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut scheme: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aScheme));
    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aScheme, core::ptr::addr_of_mut!(schemea));
    scheme = heap_strdupUtoW(schemea);
    if scheme.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = IUriBuilder_SetSchemeName((*This).uri_builder, scheme as LPCWSTR);
    heap_free(scheme as *mut ::core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    return NS_OK;
}

unsafe extern "system" fn nsURI_GetUserPass(
    mut iface: *mut nsIFileURL,
    mut aUserPass: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut user: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut pass: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, aUserPass);
    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    hres = IUri_GetUserName((*This).uri, &raw mut user);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }
    hres = IUri_GetPassword((*This).uri, &raw mut pass);
    if hres < 0 {
        SysFreeString(user);
        return NS_ERROR_FAILURE;
    }
    if *user as ::core::ffi::c_int != 0 || *pass as ::core::ffi::c_int != 0 {
        WINE_FIXME!("Construct user:pass string\n");
    } else {
        nsACString_SetData(aUserPass, b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    SysFreeString(user);
    SysFreeString(pass);
    return NS_OK;
}

unsafe extern "system" fn nsURI_SetUserPass(iface: *mut nsIFileURL, aUserPass: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut user: *mut WCHAR = core::ptr::null_mut();
    let mut pass: *mut WCHAR = core::ptr::null_mut();
    let mut buf: *mut WCHAR = core::ptr::null_mut();
    let mut user_pass: *const core::ffi::c_char = core::ptr::null();
    let mut hres: HRESULT = 0;

    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    nsACString_GetData(aUserPass, core::ptr::addr_of_mut!(user_pass));
    if *user_pass != 0 {
        let mut ptr: *mut WCHAR = core::ptr::null_mut();

        buf = heap_strdupUtoW(user_pass);
        if buf.is_null() {
            return NS_ERROR_OUT_OF_MEMORY;
        }

        ptr = strchrW!(buf, ':' as WCHAR) as *mut WCHAR;
        if ptr.is_null() {
            user = buf;
        } else if ptr != buf {
            let fresh = ptr;
            ptr = ptr.offset(1);
            *fresh = 0 as WCHAR;
            user = buf;
            if *ptr != 0 {
                pass = ptr;
            }
        } else {
            pass = buf.offset(1 as isize);
        }
    }

    hres = IUriBuilder_SetUserName((*This).uri_builder, user as LPCWSTR);
    if hres >= 0 {
        hres = IUriBuilder_SetPassword((*This).uri_builder, pass as LPCWSTR);
    }

    heap_free(buf as *mut core::ffi::c_void);
    return if hres >= 0 {
        NS_OK
    } else {
        NS_ERROR_FAILURE
    };
}

unsafe extern "system" fn nsURI_GetUsername(iface: *mut nsIFileURL, aUsername: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    TRACE!("(%p)->(%p)\n", This, aUsername);

    return get_uri_string(This, Uri_PROPERTY_USER_NAME, aUsername);
}

unsafe extern "system" fn nsURI_SetUsername(mut iface: *mut nsIFileURL, mut aUsername: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut usera: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
    let mut user: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;

    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    nsACString_GetData(aUsername, core::ptr::addr_of_mut!(usera));
    user = heap_strdupUtoW(usera);
    if user.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    hres = IUriBuilder_SetUserName((*This).uri_builder, user as LPCWSTR);
    heap_free(user as *mut core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }

    return NS_OK;
}
unsafe extern "system" fn nsURI_GetPassword(
    mut iface: *mut nsIFileURL,
    mut aPassword: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aPassword);
    return get_uri_string(This, Uri_PROPERTY_PASSWORD, aPassword);
}

unsafe extern "system" fn nsURI_SetPassword(
    iface: *mut nsIFileURL,
    aPassword: *const nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut passa: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut pass: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aPassword));
    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aPassword, core::ptr::addr_of_mut!(passa));
    pass = heap_strdupUtoW(passa);
    if pass.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = IUriBuilder_SetPassword((*This).uri_builder, pass as LPCWSTR);
    heap_free(pass as *mut ::core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    return NS_OK;
}

unsafe extern "system" fn nsURI_GetHostPort(iface: *mut nsIFileURL, aHostPort: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut vala: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut val: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, aHostPort);

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetAuthority((*This).uri, core::ptr::addr_of_mut!(val));
    if hres < 0 {
        WARN!("GetAuthority failed: %08x\n", hres);
        return NS_ERROR_UNEXPECTED;
    }

    ptr = strchrW!(val, '@' as WCHAR);
    if ptr.is_null() {
        ptr = val as *const WCHAR;
    }

    vala = heap_strdupWtoU(ptr);
    SysFreeString(val);
    if vala.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    TRACE!("ret %s\n", debugstr_a(vala));

    nsACString_SetData(aHostPort, vala);
    heap_free(vala as *mut core::ffi::c_void);
    return NS_OK;
}
unsafe extern "system" fn nsURI_SetHostPort(iface: *mut nsIFileURL, aHostPort: *const nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    WARN!("(%p)->(%s)\n", This, debugstr_nsacstr(aHostPort));

    /* Not implemented by Gecko */
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsURI_GetHost(iface: *mut nsIFileURL, aHost: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    return get_uri_string(This, Uri_PROPERTY_HOST, aHost);
}

unsafe extern "system" fn nsURI_SetHost(iface: *mut nsIFileURL, aHost: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut hosta: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut host: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aHost));
    if ((ensure_uri_builder(This)) == 0) {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aHost, core::ptr::addr_of_mut!(hosta));
    host = heap_strdupUtoW(hosta);
    if host.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = IUriBuilder_SetHost((*This).uri_builder, host as LPCWSTR);
    heap_free(host as *mut ::core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    return NS_OK;
}
unsafe extern "system" fn nsURI_GetPort(iface: *mut nsIFileURL, aPort: *mut LONG) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut port: DWORD = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, aPort);

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetPort((*This).uri, core::ptr::addr_of_mut!(port));
    if hres < 0 {
        WARN!("GetPort failed: %08x\n", hres);
        return NS_ERROR_UNEXPECTED;
    }

    *aPort = (if port != 0 {
        port
    } else {
        -(1 as ::core::ffi::c_int) as DWORD
    }) as LONG;
    return NS_OK;
}

unsafe extern "system" fn nsURI_SetPort(mut iface: *mut nsIFileURL, mut aPort: LONG) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut hres: HRESULT = 0;
    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    hres = IUriBuilder_SetPort(
        (*This).uri_builder,
        (aPort != -1) as ::core::ffi::c_int,
        aPort as DWORD,
    );
    return if hres >= 0 {
        NS_OK
    } else {
        NS_ERROR_FAILURE
    };
}

unsafe extern "system" fn nsURI_GetPath(iface: *mut nsIFileURL, aPath: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, aPath);
    return get_uri_string(This, Uri_PROPERTY_PATH, aPath);
}

unsafe extern "system" fn nsURI_SetPath(mut iface: *mut nsIFileURL, mut aPath: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut patha: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aPath));
    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aPath, core::ptr::addr_of_mut!(patha));
    path = heap_strdupUtoW(patha);
    if path.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = IUriBuilder_SetPath((*This).uri_builder, path as LPCWSTR);
    heap_free(path as *mut ::core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    return NS_OK;
}
unsafe extern "system" fn nsURI_Equals(iface: *mut nsIFileURL, other: *mut nsIURI, _retval: *mut cpp_bool) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut other_obj: *mut nsWineURI = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIURI_QueryInterface(
        other,
        core::ptr::addr_of!(IID_nsWineURI),
        core::ptr::addr_of_mut!(other_obj) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        *_retval = (FALSE as u8);
        return NS_OK;
    }

    if ensure_uri(This) != 0 && ensure_uri(other_obj) != 0 {
        let mut b: BOOL = 0;

        hres = IUri_IsEqual((*This).uri, (*other_obj).uri, core::ptr::addr_of_mut!(b));
        if hres >= 0 {
            *_retval = b as cpp_bool;
            nsres = NS_OK;
        } else {
            nsres = NS_ERROR_FAILURE;
        }
    } else {
        nsres = NS_ERROR_UNEXPECTED;
    }

    nsIFileURL_Release(core::ptr::addr_of_mut!((*other_obj).nsIFileURL_iface));
    return nsres;
}

unsafe extern "system" fn nsURI_SchemeIs(iface: *mut nsIFileURL, scheme: *const ::core::ffi::c_char, _retval: *mut cpp_bool) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut buf: [WCHAR; (INTERNET_MAX_SCHEME_LENGTH as _)] = [0; (INTERNET_MAX_SCHEME_LENGTH as _)];
    let mut scheme_name: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetSchemeName((*This).uri, ::core::ptr::addr_of_mut!(scheme_name));
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }

    MultiByteToWideChar(
        CP_UTF8 as UINT,
        0 as DWORD,
        scheme as LPCSTR,
        -(1 as ::core::ffi::c_int),
        buf.as_mut_ptr(),
        (::core::mem::size_of::<[WCHAR; (INTERNET_MAX_SCHEME_LENGTH as _)]>()
            / ::core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
    );
    *_retval = (strcmpW!(scheme_name, buf.as_ptr()) == 0) as ::core::ffi::c_int as cpp_bool;
    SysFreeString(scheme_name);
    return NS_OK;
}
unsafe extern "system" fn nsURI_Clone(iface: *mut nsIFileURL, _retval: *mut *mut nsIURI) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut wine_uri: *mut nsWineURI = core::ptr::null_mut();
    let mut nsres: nsresult;

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    nsres = create_nsuri(
        (*This).uri,
        if !(*This).window_ref.is_null() {
            (*(*This).window_ref).window
        } else {
            core::ptr::null_mut()
        },
        (*This).container,
        (*This).origin_charset,
        core::ptr::addr_of_mut!(wine_uri),
    );
    if NS_FAILED(nsres) != false {
        WARN!("create_nsuri failed: %08x\n", nsres);
        return nsres;
    }

    *_retval = core::ptr::addr_of_mut!((*wine_uri).nsIFileURL_iface) as *mut nsIURI;
    return NS_OK;
}
unsafe extern "system" fn nsURI_Resolve(iface: *mut nsIFileURL, aRelativePath: *const nsACString, _retval: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut patha: *const i8 = core::ptr::null();
    let mut new_uri: *mut IUri = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut reta: *mut i8 = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    nsACString_GetData(aRelativePath, core::ptr::addr_of_mut!(patha));
    path = heap_strdupUtoW(patha);
    if path.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    hres = combine_url((*This).uri, path, core::ptr::addr_of_mut!(new_uri));
    heap_free(path as *mut core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    hres = IUri_GetDisplayUri(new_uri, core::ptr::addr_of_mut!(ret));
    IUri_Release(new_uri);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    reta = heap_strdupWtoU(ret as *const WCHAR);
    SysFreeString(ret);
    if reta.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    nsACString_SetData(_retval, reta);
    heap_free(reta as *mut core::ffi::c_void);
    return NS_OK;
}

unsafe extern "system" fn nsURI_GetAsciiSpec(iface: *mut nsIFileURL, aAsciiSpec: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    TRACE!("(%p)->(%p)\n", This, aAsciiSpec);

    return nsIFileURL_GetSpec(core::ptr::addr_of_mut!((*This).nsIFileURL_iface), aAsciiSpec);
}

unsafe extern "system" fn nsURI_GetAsciiHost(iface: *mut nsIFileURL, aAsciiHost: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    WARN!("(%p)->(%p) FIXME: Use Uri_PUNYCODE_IDN_HOST flag\n", This, aAsciiHost);

    return get_uri_string(This, Uri_PROPERTY_HOST, aAsciiHost);
}

unsafe extern "system" fn nsURI_GetOriginCharset(iface: *mut nsIFileURL, aOriginCharset: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    nsACString_SetData(aOriginCharset, (*This).origin_charset);
    return NS_OK;
}

unsafe extern "system" fn nsURL_GetRef(
    mut iface: *mut nsIFileURL,
    mut aRef: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut refa: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ref_0: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, aRef);
    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    hres = IUri_GetFragment((*This).uri, core::ptr::addr_of_mut!(ref_0));
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    refa = heap_strdupWtoU(ref_0 as *const WCHAR);
    SysFreeString(ref_0);
    if !ref_0.is_null() && refa.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    nsACString_SetData(
        aRef,
        if !refa.is_null() && *refa as ::core::ffi::c_int == '#' as i32 {
            refa.offset(1 as isize)
        } else {
            refa
        },
    );
    heap_free(refa as *mut ::core::ffi::c_void);
    return NS_OK;
}

unsafe extern "system" fn nsURL_SetRef(iface: *mut nsIFileURL, aRef: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut refa: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ref_0: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aRef));
    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aRef, core::ptr::addr_of_mut!(refa));
    ref_0 = heap_strdupUtoW(refa);
    if ref_0.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = IUriBuilder_SetFragment((*This).uri_builder, ref_0 as LPCWSTR);
    heap_free(ref_0 as *mut ::core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    return NS_OK;
}
unsafe extern "system" fn nsURI_EqualsExceptRef(iface: *mut nsIFileURL, other: *mut nsIURI, _retval: *mut cpp_bool) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut other_obj: *mut nsWineURI = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIURI_QueryInterface(
        other,
        core::ptr::addr_of!(IID_nsWineURI),
        core::ptr::addr_of_mut!(other_obj) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        *_retval = (FALSE as u8);
        return NS_OK;
    }

    if ensure_uri(This) != 0 && ensure_uri(other_obj) != 0 {
        *_retval = compare_ignoring_frag((*This).uri, (*other_obj).uri) as cpp_bool;
        nsres = NS_OK;
    } else {
        nsres = NS_ERROR_UNEXPECTED;
    }

    nsIFileURL_Release(core::ptr::addr_of_mut!((*other_obj).nsIFileURL_iface));
    return nsres;
}

unsafe extern "system" fn nsURI_CloneIgnoreRef(iface: *mut nsIFileURL, _retval: *mut *mut nsIURI) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut wine_uri: *mut nsWineURI = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    uri = get_uri_nofrag((*This).uri);
    if uri.is_null() {
        return NS_ERROR_FAILURE;
    }

    nsres = create_nsuri(
        uri,
        if !(*This).window_ref.is_null() {
            (*(*This).window_ref).window
        } else {
            core::ptr::null_mut()
        },
        (*This).container,
        (*This).origin_charset,
        &mut wine_uri,
    );
    IUri_Release(uri);
    if NS_FAILED(nsres) {
        WARN!("create_nsuri failed: %08x\n", nsres);
        return nsres;
    }

    *_retval = core::ptr::addr_of_mut!((*wine_uri).nsIFileURL_iface) as *mut nsIURI;
    return NS_OK;
}

unsafe extern "system" fn nsURI_GetSpecIgnoringRef(iface: *mut nsIFileURL, aSpecIgnoringRef: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    return nsIFileURL_GetSpec(&raw mut (*This).nsIFileURL_iface, aSpecIgnoringRef);
}

unsafe extern "system" fn nsURI_GetHasRef(iface: *mut nsIFileURL, aHasRef: *mut cpp_bool) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, aHasRef);
    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    hres = IUri_HasProperty((*This).uri, Uri_PROPERTY_FRAGMENT, core::ptr::addr_of_mut!(b));
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }
    *aHasRef = b as cpp_bool;
    return NS_OK;
}

unsafe extern "system" fn nsURL_GetFilePath(iface: *mut nsIFileURL, aFilePath: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    return nsIFileURL_GetPath(core::ptr::addr_of_mut!((*This).nsIFileURL_iface), aFilePath);
}

unsafe extern "system" fn nsURL_SetFilePath(iface: *mut nsIFileURL, aFilePath: *const nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    if (*This).is_mutable == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    return nsIFileURL_SetPath(core::ptr::addr_of_mut!((*This).nsIFileURL_iface), aFilePath);
}

unsafe extern "system" fn nsURL_GetQuery(iface: *mut nsIFileURL, aQuery: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut ptr: *mut WCHAR;
    let mut query: BSTR = core::mem::zeroed();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    if ((ensure_uri(This)) == 0) {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetQuery((*This).uri, core::ptr::addr_of_mut!(query));
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    ptr = query as *mut WCHAR;
    if !ptr.is_null() && *ptr as ::core::ffi::c_int == '?' as ::core::ffi::c_int {
        ptr = ptr.offset(1);
    }

    nsres = return_wstr_nsacstr(aQuery, ptr, -(1));
    SysFreeString(query);
    return nsres;
}

unsafe extern "system" fn nsURL_SetQuery(
    mut iface: *mut nsIFileURL,
    mut aQuery: *const nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut querya: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut query: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aQuery));
    if ensure_uri_builder(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }
    nsACString_GetData(aQuery, &raw mut querya);
    query = heap_strdupUtoW(querya);
    if query.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }
    hres = IUriBuilder_SetQuery((*This).uri_builder, query as LPCWSTR);
    heap_free(query as *mut ::core::ffi::c_void);
    if hres < 0 {
        return NS_ERROR_UNEXPECTED;
    }
    return NS_OK;
}

unsafe extern "C" fn get_uri_path(This: *mut nsWineURI, path: *mut BSTR, file: *mut *const WCHAR, ext: *mut *const WCHAR) -> nsresult {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut hres: HRESULT;

    if ensure_uri(This) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    hres = IUri_GetPath((*This).uri, path);
    if hres < 0 {
        return NS_ERROR_FAILURE;
    }

    ptr = (*path).offset(SysStringLen(*path) as isize).offset(-(1 as isize)) as *const WCHAR;
    while ptr > (*path as *const WCHAR) && *ptr != '/' as u16 && *ptr != '\\' as u16 {
        ptr = ptr.offset(-1);
    }
    if *ptr == '/' as u16 || *ptr == '\\' as u16 {
        ptr = ptr.offset(1);
    }
    *file = ptr;

    if !ext.is_null() {
        ptr = strrchrW!(ptr, '.' as u16);
        if ptr.is_null() {
            ptr = (*path).offset(SysStringLen(*path) as isize) as *const WCHAR;
        }
        *ext = ptr;
    }

    return NS_OK;
}

unsafe fn NS_FAILED(nsres: nsresult) -> bool {
    (nsres as u32 & 0x8000_0000u32) != 0
}
unsafe extern "system" fn nsURL_GetDirectory(
    iface: *mut nsIFileURL,
    aDirectory: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut file: *const WCHAR = core::ptr::null();
    let mut path: BSTR = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = get_uri_path(
        This,
        core::ptr::addr_of_mut!(path),
        core::ptr::addr_of_mut!(file),
        core::ptr::null_mut(),
    );
    if NS_FAILED(nsres) {
        return nsres;
    }

    nsres = return_wstr_nsacstr(
        aDirectory,
        path,
        file.offset_from(path as *const WCHAR) as i32,
    );
    SysFreeString(path);
    return nsres;
}

unsafe extern "system" fn nsURL_SetDirectory(iface: *mut nsIFileURL, aDirectory: *const nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    WARN!("(%p)->(%s)\n", This, debugstr_nsacstr(aDirectory));

    /* Not implemented by Gecko */
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsURL_GetFileName(iface: *mut nsIFileURL, aFileName: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut file: *const WCHAR = core::ptr::null();
    let mut path: BSTR = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = get_uri_path(
        This,
        core::ptr::addr_of_mut!(path),
        core::ptr::addr_of_mut!(file),
        core::ptr::null_mut(),
    );
    if NS_FAILED(nsres) {
        return nsres;
    }

    nsres = return_wstr_nsacstr(aFileName, file, -1);
    SysFreeString(path);
    return nsres;
}

unsafe extern "system" fn nsURL_SetFileName(iface: *mut nsIFileURL, aFileName: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_nsacstr(aFileName));
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsURL_GetFileBaseName(iface: *mut nsIFileURL, aFileBaseName: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut file: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut ext: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut path: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut nsres: nsresult = 0;

    nsres = get_uri_path(This, core::ptr::addr_of_mut!(path), core::ptr::addr_of_mut!(file), core::ptr::addr_of_mut!(ext));
    if NS_FAILED(nsres) != false {
        return nsres;
    }

    nsres = return_wstr_nsacstr(aFileBaseName, file, ext.offset_from(file) as i32);
    SysFreeString(path);
    return nsres;
}

unsafe extern "system" fn nsURL_SetFileBaseName(iface: *mut nsIFileURL, aFileBaseName: *const nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_nsacstr(aFileBaseName));
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsURL_GetFileExtension(iface: *mut nsIFileURL, aFileExtension: *mut nsACString) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);

    TRACE!("(%p)->(%p)\n", This, aFileExtension);

    return get_uri_string(This, Uri_PROPERTY_EXTENSION, aFileExtension);
}

unsafe extern "system" fn nsURL_SetFileExtension(
    mut iface: *mut nsIFileURL,
    mut aFileExtension: *const nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_nsacstr(aFileExtension));
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsURL_GetCommonBaseSpec(
    mut iface: *mut nsIFileURL,
    mut aURIToCompare: *mut nsIURI,
    mut _retval: *mut nsACString,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, aURIToCompare, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsURL_GetRelativeSpec(iface: *mut nsIFileURL, aURIToCompare: *mut nsIURI, _retval: *mut nsACString) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    FIXME!("(%p)->(%p %p)\n", This, aURIToCompare, _retval);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsFileURL_GetFile(iface: *mut nsIFileURL, aFile: *mut *mut nsIFile) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut size: DWORD = 0;
    let mut hres: HRESULT = 0;

    hres = CoInternetParseIUri(
        (*This).uri,
        PARSE_PATH_FROM_URL,
        0,
        core::ptr::addr_of_mut!(path) as LPWSTR,
        (core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as usize)
            .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD,
        core::ptr::addr_of_mut!(size),
        0,
    );
    if hres < 0 {
        WARN!("CoInternetParseIUri failed: %08x\n", hres);
        return NS_ERROR_FAILURE;
    }

    return create_nsfile(core::ptr::addr_of_mut!(path) as *mut WCHAR, aFile);
}

unsafe extern "system" fn nsFileURL_SetFile(iface: *mut nsIFileURL, aFile: *mut nsIFile) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIFileURL(iface);
    TRACE!("(%p)->(%p)\n", This, aFile);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn impl_from_nsIStandardURL(
    iface: *mut nsIStandardURL,
) -> *mut nsWineURI {
    (iface as *mut u8).sub(core::mem::offset_of!(nsWineURI, nsIStandardURL_iface)) as *mut nsWineURI
}

unsafe extern "system" fn nsStandardURL_QueryInterface(iface: *mut nsIStandardURL, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIStandardURL(iface);
    return nsIFileURL_QueryInterface(core::ptr::addr_of_mut!((*This).nsIFileURL_iface), riid, result);
}

unsafe extern "system" fn nsStandardURL_AddRef(iface: *mut nsIStandardURL) -> nsrefcnt {
    let mut This: *mut nsWineURI = impl_from_nsIStandardURL(iface);
    return nsIFileURL_AddRef(core::ptr::addr_of_mut!((*This).nsIFileURL_iface));
}

unsafe extern "system" fn nsStandardURL_Release(mut iface: *mut nsIStandardURL) -> nsrefcnt {
    let mut This: *mut nsWineURI = impl_from_nsIStandardURL(iface);
    return nsIFileURL_Release(core::ptr::addr_of_mut!((*This).nsIFileURL_iface));
}

unsafe extern "system" fn nsStandardURL_GetMutable(iface: *mut nsIStandardURL, aMutable: *mut cpp_bool) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIStandardURL(iface);

    *aMutable = (*This).is_mutable as cpp_bool;
    return NS_OK;
}

unsafe extern "system" fn nsStandardURL_SetMutable(iface: *mut nsIStandardURL, aMutable: cpp_bool) -> nsresult {
    let This: *mut nsWineURI = impl_from_nsIStandardURL(iface);

    (*This).is_mutable = aMutable as BOOL;
    return NS_OK;
}

unsafe extern "system" fn nsStandardURL_Init(
    mut iface: *mut nsIStandardURL,
    mut aUrlType: UINT32,
    mut aDefaultPort: LONG,
    mut aSpec: *const nsACString,
    mut aOriginCharset: *const ::core::ffi::c_char,
    mut aBaseURI: *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsWineURI = impl_from_nsIStandardURL(iface);
    WINE_FIXME!("(%p)->(%d %d %s %s %p)\n", This, aUrlType, aDefaultPort, debugstr_nsacstr(aSpec), debugstr_a(aOriginCharset), aBaseURI);
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "C" fn create_nsuri(
    iuri: *mut IUri,
    window: *mut HTMLOuterWindow,
    container: *mut NSContainer,
    origin_charset: *const ::core::ffi::c_char,
    _retval: *mut *mut nsWineURI,
) -> nsresult {
    let mut ret: *mut nsWineURI = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    ret = heap_alloc_zero(core::mem::size_of::<nsWineURI>() as size_t) as *mut nsWineURI;
    if ret.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    (*ret).nsIFileURL_iface.lpVtbl = core::ptr::addr_of!(nsFileURLVtbl);
    (*ret).nsIStandardURL_iface.lpVtbl = core::ptr::addr_of!(nsStandardURLVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).is_mutable = TRUE as BOOL;

    set_uri_nscontainer(ret, container);
    set_uri_window(ret, window);

    IUri_AddRef(iuri);
    (*ret).uri = iuri;

    hres = IUri_GetScheme(iuri, core::ptr::addr_of_mut!((*ret).scheme));
    if hres < 0 {
        (*ret).scheme = URL_SCHEME_UNKNOWN as DWORD;
    }

    if !origin_charset.is_null()
        && *origin_charset as ::core::ffi::c_int != 0
        && strcmp(
            origin_charset,
            b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0
    {
        (*ret).origin_charset = heap_strdupA(origin_charset);
        if (*ret).origin_charset.is_null() {
            nsIFileURL_Release(core::ptr::addr_of_mut!((*ret).nsIFileURL_iface));
            return NS_ERROR_OUT_OF_MEMORY;
        }
    }

    WINE_TRACE!("retval=%p\n", ret);

    *_retval = ret;
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_uri(window: *mut HTMLOuterWindow, iuri: *mut IUri, ret: *mut *mut nsWineURI) -> HRESULT {
    let mut uri: *mut nsWineURI = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = create_nsuri(iuri, window, (*(*window).doc_obj).nscontainer, core::ptr::null(), core::ptr::addr_of_mut!(uri));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    (*uri).is_doc_uri = (TRUE as i32);

    *ret = uri;
    return S_OK;
}

unsafe extern "C" fn create_nschannel(uri: *mut nsWineURI, ret: *mut *mut nsChannel) -> nsresult {
    let mut channel: *mut nsChannel;

    if ensure_uri(uri) == 0 {
        return NS_ERROR_UNEXPECTED;
    }

    channel = heap_alloc_zero(core::mem::size_of::<nsChannel>() as usize) as *mut nsChannel;
    if channel.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    (*channel).nsIHttpChannel_iface.lpVtbl = core::ptr::addr_of!(nsChannelVtbl);
    (*channel).nsIUploadChannel_iface.lpVtbl = core::ptr::addr_of!(nsUploadChannelVtbl);
    (*channel).nsIHttpChannelInternal_iface.lpVtbl = core::ptr::addr_of!(nsHttpChannelInternalVtbl);
    (*channel).ref_ = 1;
    (*channel).request_method = METHOD_GET;
    list_init(core::ptr::addr_of_mut!((*channel).response_headers));
    list_init(core::ptr::addr_of_mut!((*channel).request_headers));

    nsIFileURL_AddRef(core::ptr::addr_of_mut!((*uri).nsIFileURL_iface));
    (*channel).uri = (uri).cast();

    *ret = channel;
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_redirect_nschannel(url: *const WCHAR, orig_channel: *mut nsChannel, ret: *mut *mut nsChannel) -> HRESULT {
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut channel: *mut nsChannel = core::ptr::null_mut();
    let mut uri: *mut nsWineURI = core::ptr::null_mut();
    let mut iuri: *mut IUri = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    hres = create_uri(url, 0, core::ptr::addr_of_mut!(iuri));
    if hres < 0 {
        return hres;
    }

    if !(*(*orig_channel).uri).window_ref.is_null() {
        window = (*(*(*orig_channel).uri).window_ref).window;
    }
    nsres = create_nsuri(iuri, window, core::ptr::null_mut(), core::ptr::null(), core::ptr::addr_of_mut!(uri));
    IUri_Release(iuri);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsres = create_nschannel(uri, core::ptr::addr_of_mut!(channel));
    nsIFileURL_Release(core::ptr::addr_of_mut!((*uri).nsIFileURL_iface));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    if !(*orig_channel).load_group.is_null() {
        nsILoadGroup_AddRef((*orig_channel).load_group);
        (*channel).load_group = (*orig_channel).load_group;
    }

    if !(*orig_channel).notif_callback.is_null() {
        nsIInterfaceRequestor_AddRef((*orig_channel).notif_callback);
        (*channel).notif_callback = (*orig_channel).notif_callback;
    }

    (*channel).load_flags = (*orig_channel).load_flags | LOAD_REPLACE;

    if (*orig_channel).request_method == METHOD_POST {
        FIXME!("unsupported POST method\n");
    }

    if !(*orig_channel).original_uri.is_null() {
        nsIURI_AddRef((*orig_channel).original_uri);
        (*channel).original_uri = (*orig_channel).original_uri;
    }

    if !(*orig_channel).referrer.is_null() {
        nsIURI_AddRef((*orig_channel).referrer);
        (*channel).referrer = (*orig_channel).referrer;
    }

    *ret = channel;
    return S_OK;
}

unsafe extern "C" fn impl_from_nsIProtocolHandler(
    iface: *mut nsIProtocolHandler,
) -> *mut nsProtocolHandler {
    (iface as *mut u8).sub(core::mem::offset_of!(nsProtocolHandler, nsIProtocolHandler_iface)) as *mut nsProtocolHandler
}

unsafe extern "system" fn nsProtocolHandler_QueryInterface(
    iface: *mut nsIProtocolHandler,
    riid: nsIIDRef,
    result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);

    *result = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIProtocolHandler_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIProtocolHandler), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIProtocolHandler_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIExternalProtocolHandler), riid) != false {
        return NS_NOINTERFACE;
    }

    if !(*result).is_null() {
        nsISupports_AddRef(*result as *mut nsISupports);
        return NS_OK;
    }

    WARN!("(%s %p)\n", debugstr_guid(riid), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsProtocolHandler_AddRef(iface: *mut nsIProtocolHandler) -> nsrefcnt {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);
    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsProtocolHandler_Release(iface: *mut nsIProtocolHandler) -> nsrefcnt {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).nshandler.is_null() {
            nsIProtocolHandler_Release((*This).nshandler);
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as nsrefcnt;
}

unsafe extern "system" fn nsProtocolHandler_GetScheme(iface: *mut nsIProtocolHandler, aScheme: *mut nsACString) -> nsresult {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);
    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_GetScheme((*This).nshandler, aScheme);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsProtocolHandler_GetDefaultPort(
    mut iface: *mut nsIProtocolHandler,
    mut aDefaultPort: *mut LONG,
) -> nsresult {
    let mut This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);

    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_GetDefaultPort((*This).nshandler, aDefaultPort);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsProtocolHandler_GetProtocolFlags(
    iface: *mut nsIProtocolHandler,
    aProtocolFlags: *mut UINT32,
) -> nsresult {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);
    TRACE!("(%p)->(%p)\n", This, aProtocolFlags);
    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_GetProtocolFlags((*This).nshandler, aProtocolFlags);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsProtocolHandler_NewURI(
    mut iface: *mut nsIProtocolHandler,
    mut aSpec: *const nsACString,
    mut aOriginCharset: *const ::core::ffi::c_char,
    mut aBaseURI: *mut nsIURI,
    mut _retval: *mut *mut nsIURI,
) -> nsresult {
    let mut This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);
    WINE_TRACE!("((%p)->%s %s %p %p)\n", This, debugstr_nsacstr(aSpec), debugstr_a(aOriginCharset), aBaseURI, _retval);
    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_NewURI(
            (*This).nshandler,
            aSpec,
            aOriginCharset,
            aBaseURI,
            _retval,
        );
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsProtocolHandler_NewChannel2(
    iface: *mut nsIProtocolHandler,
    aURI: *mut nsIURI,
    aLoadInfo: *mut nsILoadInfo,
    _retval: *mut *mut nsIChannel,
) -> nsresult {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);

    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_NewChannel2((*This).nshandler, aURI, aLoadInfo, _retval);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsProtocolHandler_NewChannel(
    iface: *mut nsIProtocolHandler,
    aURI: *mut nsIURI,
    _retval: *mut *mut nsIChannel,
) -> nsresult {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);

    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_NewChannel((*This).nshandler, aURI, _retval);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}
unsafe extern "system" fn nsProtocolHandler_AllowPort(
    iface: *mut nsIProtocolHandler,
    port: LONG,
    scheme: *const ::core::ffi::c_char,
    _retval: *mut cpp_bool,
) -> nsresult {
    let This: *mut nsProtocolHandler = impl_from_nsIProtocolHandler(iface);
    WINE_TRACE!("(%p)->(%d %s %p)\n", This, port, debugstr_a(scheme), _retval);
    if !(*This).nshandler.is_null() {
        return nsIProtocolHandler_AllowPort((*This).nshandler, port, scheme, _retval);
    }
    return NS_ERROR_NOT_IMPLEMENTED;
}

unsafe extern "system" fn nsIOService_AddRef(iface: *mut nsIIOService) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsIOService_Release(iface: *mut nsIIOService) -> nsrefcnt {
    1
}

unsafe extern "system" fn nsIOService_GetProtocolHandler(iface: *mut nsIIOService, aScheme: *const core::ffi::c_char, _retval: *mut *mut nsIProtocolHandler) -> nsresult {
    let mut nsexthandler: *mut nsIExternalProtocolHandler = core::ptr::null_mut();
    let mut nshandler: *mut nsIProtocolHandler = core::ptr::null_mut();
    let mut ret: *mut nsProtocolHandler = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    TRACE!("(%s %p)\n", debugstr_a(aScheme), _retval);

    nsres = nsIIOService_GetProtocolHandler(nsio, aScheme, core::ptr::addr_of_mut!(nshandler));
    if NS_FAILED(nsres) {
        WARN!("GetProtocolHandler failed: %08x\n", nsres);
        return nsres;
    }

    nsres = nsIProtocolHandler_QueryInterface(
        nshandler,
        core::ptr::addr_of!(IID_nsIExternalProtocolHandler),
        core::ptr::addr_of_mut!(nsexthandler) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        *_retval = nshandler;
        return NS_OK;
    }

    nsIExternalProtocolHandler_Release(nsexthandler);

    ret = heap_alloc(core::mem::size_of::<nsProtocolHandler>() as size_t) as *mut nsProtocolHandler;
    if ret.is_null() {
        return NS_ERROR_OUT_OF_MEMORY;
    }

    (*ret).nsIProtocolHandler_iface.lpVtbl = core::ptr::addr_of!(nsProtocolHandlerVtbl);
    (*ret).ref_ = 1;
    (*ret).nshandler = nshandler;
    *_retval = core::ptr::addr_of_mut!((*ret).nsIProtocolHandler_iface);

    TRACE!("return %p\n", *_retval);

    return NS_OK;
}

unsafe extern "system" fn nsIOService_GetProtocolFlags(
    iface: *mut nsIIOService,
    aScheme: *const ::core::ffi::c_char,
    _retval: *mut UINT32,
) -> nsresult {
    WINE_TRACE!("(%s %p)\n", debugstr_a(aScheme), _retval);
    return nsIIOService_GetProtocolFlags(nsio, aScheme, _retval);
}

unsafe extern "C" fn is_gecko_special_uri(spec: *const ::core::ffi::c_char) -> BOOL {
    let special_schemes: [*const ::core::ffi::c_char; 7] = [
        b"chrome:\0" as *const u8 as *const ::core::ffi::c_char,
        b"data:\0" as *const u8 as *const ::core::ffi::c_char,
        b"jar:\0" as *const u8 as *const ::core::ffi::c_char,
        b"moz-safe-about\0" as *const u8 as *const ::core::ffi::c_char,
        b"resource:\0" as *const u8 as *const ::core::ffi::c_char,
        b"javascript:\0" as *const u8 as *const ::core::ffi::c_char,
        b"wyciwyg:\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of::<[*const ::core::ffi::c_char; 7]>() as usize)
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
    {
        if strncasecmp(
            spec,
            special_schemes[i as usize],
            strlen(special_schemes[i as usize]),
        ) == 0
        {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    if strncasecmp(
        spec,
        b"file:\0" as *const u8 as *const ::core::ffi::c_char,
        5,
    ) == 0
    {
        let mut ptr: *const ::core::ffi::c_char = spec.offset(5 as isize);
        while *ptr as ::core::ffi::c_int == '/' as ::core::ffi::c_int {
            ptr = ptr.offset(1);
        }
        return is_gecko_path(ptr);
    }
    return (FALSE) as BOOL;
}

unsafe extern "system" fn nsIOService_NewURI(
    iface: *mut nsIIOService,
    aSpec: *const nsACString,
    aOriginCharset: *const core::ffi::c_char,
    aBaseURI: *mut nsIURI,
    _retval: *mut *mut nsIURI,
) -> nsresult {
    let mut wine_uri: *mut nsWineURI = core::ptr::null_mut();
    let mut base_wine_uri: *mut nsWineURI = core::ptr::null_mut();
    let mut new_spec: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut spec: *const core::ffi::c_char = core::ptr::null();
    let mut cp: UINT = CP_UTF8 as UINT;
    let mut urlmon_uri: *mut IUri = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!(
        "(%s %s %p %p)\n",
        debugstr_nsacstr(aSpec),
        debugstr_a(aOriginCharset),
        aBaseURI,
        _retval
    );

    nsACString_GetData(aSpec, &raw mut spec);
    if is_gecko_special_uri(spec) != 0 {
        return nsIIOService_NewURI(nsio, aSpec, aOriginCharset, aBaseURI, _retval);
    }

    if strncmp(spec, b"wine:\0".as_ptr() as *const core::ffi::c_char, 5 as usize) == 0 {
        spec = spec.offset(5 as isize);
    }

    if !aBaseURI.is_null() {
        nsres = nsIURI_QueryInterface(
            aBaseURI,
            &raw const IID_nsWineURI,
            &raw mut base_wine_uri as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED!(nsres) {
            if ensure_uri(base_wine_uri) == 0 {
                return NS_ERROR_UNEXPECTED;
            }
            if !(*base_wine_uri).window_ref.is_null() {
                window = (*(*base_wine_uri).window_ref).window;
            }
        } else {
            WARN!("Could not get base nsWineURI: %08x\n", nsres);
        }
    }

    if !aOriginCharset.is_null()
        && *aOriginCharset as core::ffi::c_int != 0
        && strncasecmp(aOriginCharset, b"utf\0".as_ptr() as *const core::ffi::c_char, 3 as usize) != 0
    {
        let mut charset: BSTR = core::ptr::null_mut();
        let mut len: core::ffi::c_int = 0;

        len = MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            aOriginCharset as LPCSTR,
            -1,
            core::ptr::null_mut(),
            0,
        );
        charset = SysAllocStringLen(core::ptr::null(), (len - 1) as UINT);
        if charset.is_null() {
            return NS_ERROR_OUT_OF_MEMORY;
        }
        MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            aOriginCharset as LPCSTR,
            -1,
            charset as LPWSTR,
            len,
        );

        cp = cp_from_charset_string(charset);

        SysFreeString(charset);
    }

    MultiByteToWideChar(
        cp,
        0 as DWORD,
        spec as LPCSTR,
        -1,
        &raw mut new_spec as LPWSTR,
        (core::mem::size_of::<[WCHAR; (INTERNET_MAX_URL_LENGTH) as _]>() as usize)
            .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as core::ffi::c_int,
    );

    if !base_wine_uri.is_null() {
        hres = combine_url(
            (*base_wine_uri).uri,
            &raw mut new_spec as *mut WCHAR,
            &raw mut urlmon_uri,
        );
    } else {
        hres = create_uri(
            &raw mut new_spec as *mut WCHAR,
            0 as DWORD,
            &raw mut urlmon_uri,
        );
        if hres < 0 {
            WARN!("create_uri failed: %08x\n", hres);
        }
    }

    if hres < 0 {
        return nsIIOService_NewURI(nsio, aSpec, aOriginCharset, aBaseURI, _retval);
    }

    nsres = create_nsuri(
        urlmon_uri,
        window,
        core::ptr::null_mut(),
        core::ptr::null(),
        &raw mut wine_uri,
    );
    IUri_Release(urlmon_uri);
    if !base_wine_uri.is_null() {
        nsIFileURL_Release(&raw mut (*base_wine_uri).nsIFileURL_iface);
    }
    if NS_FAILED(nsres) {
        return nsres;
    }

    *_retval = &raw mut (*wine_uri).nsIFileURL_iface as *mut nsIURI;
    return nsres;
}

unsafe extern "system" fn nsIOService_NewFileURI(iface: *mut nsIIOService, aFile: *mut nsIFile, _retval: *mut *mut nsIURI) -> nsresult {
    return nsIIOService_NewFileURI(nsio, aFile, _retval);
}

unsafe extern "C" fn new_channel_from_uri(
    mut uri: *mut nsIURI,
    mut load_info: *mut nsILoadInfo,
    mut _retval: *mut *mut nsIChannel,
) -> nsresult {
    let mut wine_uri: *mut nsWineURI = core::ptr::null_mut::<nsWineURI>();
    let mut ret: *mut nsChannel = core::ptr::null_mut::<nsChannel>();
    let mut nsres: nsresult = 0;
    nsres = nsIURI_QueryInterface(
        uri,
        &raw const IID_nsWineURI,
        &raw mut wine_uri as *mut *mut ::core::ffi::c_void,
    );
    if NS_FAILED(nsres) {
        WINE_TRACE!("Could not get nsWineURI: %08x\n", nsres);
        return nsIIOService_NewChannelFromURI(nsio, uri, _retval);
    }
    nsres = create_nschannel(wine_uri, &raw mut ret);
    nsIFileURL_Release(&raw mut (*wine_uri).nsIFileURL_iface);
    if NS_FAILED(nsres) {
        return nsres;
    }
    nsIURI_AddRef(uri);
    (*ret).original_uri = uri;
    if !load_info.is_null() {
        nsIHttpChannel_SetLoadInfo(&raw mut (*ret).nsIHttpChannel_iface, load_info);
    }
    *_retval = &raw mut (*ret).nsIHttpChannel_iface as *mut nsIChannel;
    return NS_OK;
}

unsafe extern "system" fn nsIOService_NewChannelFromURI2(
    mut iface: *mut nsIIOService,
    mut aURI: *mut nsIURI,
    mut aLoadingNode: *mut nsIDOMNode,
    mut aLoadingPrincipal: *mut nsIPrincipal,
    mut aTriggeringPrincipal: *mut nsIPrincipal,
    mut aSecurityFlags: UINT32,
    mut aContentPolicyType: UINT32,
    mut _retval: *mut *mut nsIChannel,
) -> nsresult {
    let mut load_info: *mut nsILoadInfo = core::ptr::null_mut::<nsILoadInfo>();
    let mut nsres: nsresult = 0;
    WINE_TRACE!("(%p %p %p %p %x %d %p)\n", aURI, aLoadingNode, aLoadingPrincipal, aTriggeringPrincipal, aSecurityFlags, aContentPolicyType, _retval);
    if !aLoadingNode.is_null() || !aLoadingPrincipal.is_null() {
        nsres = nsIIOService_NewLoadInfo(
            nsio,
            aLoadingPrincipal,
            aTriggeringPrincipal,
            aLoadingNode,
            aSecurityFlags,
            aContentPolicyType,
            core::ptr::addr_of_mut!(load_info),
        );
        assert!(nsres == NS_OK);
    }
    nsres = new_channel_from_uri(aURI, load_info, _retval);
    if !load_info.is_null() {
        nsISupports_Release(load_info as *mut nsISupports);
    }
    return nsres;
}

unsafe extern "system" fn nsIOService_NewChannelFromURIWithLoadInfo(
    iface: *mut nsIIOService,
    aURI: *mut nsIURI,
    aLoadInfo: *mut nsILoadInfo,
    _retval: *mut *mut nsIChannel,
) -> nsresult {
    return new_channel_from_uri(aURI, aLoadInfo, _retval);
}

unsafe extern "system" fn nsIOService_NewChannelFromURI(
    iface: *mut nsIIOService,
    aURI: *mut nsIURI,
    _retval: *mut *mut nsIChannel,
) -> nsresult {
    return new_channel_from_uri(aURI, core::ptr::null_mut(), _retval);
}

unsafe extern "system" fn nsIOService_NewChannel2(
    mut iface: *mut nsIIOService,
    mut aSpec: *const nsACString,
    mut aOriginCharset: *const ::core::ffi::c_char,
    mut aBaseURI: *mut nsIURI,
    mut aLoadingNode: *mut nsIDOMNode,
    mut aLoadingPrincipal: *mut nsIPrincipal,
    mut aTriggeringPrincipal: *mut nsIPrincipal,
    mut aSecurityFlags: UINT32,
    mut aContentPolicyType: UINT32,
    mut _retval: *mut *mut nsIChannel,
) -> nsresult {
    WINE_TRACE!("(%s %s %p %p %p %p %x %d %p)\n", debugstr_nsacstr(aSpec), debugstr_a(aOriginCharset), aBaseURI, aLoadingNode, aLoadingPrincipal, aTriggeringPrincipal, aSecurityFlags, aContentPolicyType, _retval);
    return nsIIOService_NewChannel2(
        nsio,
        aSpec,
        aOriginCharset,
        aBaseURI,
        aLoadingNode,
        aLoadingPrincipal,
        aTriggeringPrincipal,
        aSecurityFlags,
        aContentPolicyType,
        _retval,
    );
}

unsafe extern "system" fn nsIOService_NewChannel(iface: *mut nsIIOService, aSpec: *const nsACString, aOriginCharset: *const core::ffi::c_char, aBaseURI: *mut nsIURI, _retval: *mut *mut nsIChannel) -> nsresult {
    return nsIIOService_NewChannel(nsio, aSpec, aOriginCharset, aBaseURI, _retval);
}

unsafe extern "system" fn nsIOService_GetOffline(iface: *mut nsIIOService, aOffline: *mut cpp_bool) -> nsresult {
    return nsIIOService_GetOffline(nsio, aOffline);
}

unsafe extern "system" fn nsIOService_SetOffline(iface: *mut nsIIOService, aOffline: cpp_bool) -> nsresult {
    WINE_TRACE!("(%x)\n", aOffline as ::core::ffi::c_int);
    return nsIIOService_SetOffline(nsio, aOffline);
}
unsafe extern "system" fn nsIOService_GetConnectivity(iface: *mut nsIIOService, aConnectivity: *mut cpp_bool) -> nsresult {
    return nsIIOService_GetConnectivity(nsio, aConnectivity);
}

unsafe extern "system" fn nsIOService_SetAppOffline(
    mut iface: *mut nsIIOService,
    mut appId: UINT32,
    mut state: INT32,
) -> nsresult {
    WINE_TRACE!("(%d %x)\n", appId, state);
    return nsIIOService_SetAppOffline(nsio, appId, state as LONG);
}

unsafe extern "system" fn nsIOService_IsAppOffline(iface: *mut nsIIOService, appId: UINT32, _retval: *mut cpp_bool) -> nsresult {
    return nsIIOService_IsAppOffline(nsio, appId, _retval);
}

unsafe extern "system" fn nsIOService_GetAppOfflineState(iface: *mut nsIIOService, appId: UINT32, _retval: *mut INT32) -> nsresult {
    return nsIIOService_GetAppOfflineState(nsio, appId, _retval);
}

unsafe extern "system" fn nsIOService_AllowPort(
    iface: *mut nsIIOService,
    aPort: LONG,
    aScheme: *const core::ffi::c_char,
    _retval: *mut cpp_bool,
) -> nsresult {
    return nsIIOService_AllowPort(nsio, aPort, debugstr_a(aScheme), _retval);
}

unsafe extern "system" fn nsIOService_ExtractScheme(
    mut iface: *mut nsIIOService,
    mut urlString: *const nsACString,
    mut _retval: *mut nsACString,
) -> nsresult {
    WINE_TRACE!("(%s %p)\n", debugstr_nsacstr(urlString), _retval);
    return nsIIOService_ExtractScheme(nsio, urlString, _retval);
}

unsafe extern "system" fn nsNetUtil_QueryInterface(iface: *mut nsINetUtil, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    return nsIIOService_QueryInterface(core::ptr::addr_of_mut!(nsIOService), riid, result);
}

unsafe extern "system" fn nsNetUtil_AddRef(iface: *mut nsINetUtil) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsNetUtil_Release(iface: *mut nsINetUtil) -> nsrefcnt {
    1
}
unsafe extern "system" fn nsNetUtil_ParseContentType(iface: *mut nsINetUtil, aTypeHeader: *const nsACString, aCharset: *mut nsACString, aHadCharset: *mut cpp_bool, aContentType: *mut nsACString) -> nsresult {
    WINE_TRACE!("(%s %p %p %p)\n", debugstr_nsacstr(aTypeHeader), aCharset, aHadCharset, aContentType);
    return nsINetUtil_ParseContentType(net_util, aTypeHeader, aCharset, aHadCharset, aContentType);
}

unsafe extern "C" fn debugstr_protocol_flags(mut flags: UINT32) -> *const i8 {
    match flags {
        URI_STD => { return b"URI_STD\0".as_ptr() as *const i8; }
        URI_NORELATIVE => { return b"URI_NORELATIVE\0".as_ptr() as *const i8; }
        URI_NOAUTH => { return b"URI_NOAUTH\0".as_ptr() as *const i8; }
        ALLOWS_PROXY => { return b"ALLOWS_PROXY\0".as_ptr() as *const i8; }
        ALLOWS_PROXY_HTTP => { return b"ALLOWS_PROXY_HTTP\0".as_ptr() as *const i8; }
        URI_INHERITS_SECURITY_CONTEXT => { return b"URI_INHERITS_SECURITY_CONTEXT\0".as_ptr() as *const i8; }
        URI_FORBIDS_AUTOMATIC_DOCUMENT_REPLACEMENT => { return b"URI_FORBIDS_AUTOMATIC_DOCUMENT_REPLACEMENT\0".as_ptr() as *const i8; }
        URI_LOADABLE_BY_ANYONE => { return b"URI_LOADABLE_BY_ANYONE\0".as_ptr() as *const i8; }
        URI_DANGEROUS_TO_LOAD => { return b"URI_DANGEROUS_TO_LOAD\0".as_ptr() as *const i8; }
        URI_IS_UI_RESOURCE => { return b"URI_IS_UI_RESOURCE\0".as_ptr() as *const i8; }
        URI_IS_LOCAL_FILE => { return b"URI_IS_LOCAL_FILE\0".as_ptr() as *const i8; }
        URI_LOADABLE_BY_SUBSUMERS => { return b"URI_LOADABLE_BY_SUBSUMERS\0".as_ptr() as *const i8; }
        URI_DOES_NOT_RETURN_DATA => { return b"URI_DOES_NOT_RETURN_DATA\0".as_ptr() as *const i8; }
        URI_IS_LOCAL_RESOURCE => { return b"URI_IS_LOCAL_RESOURCE\0".as_ptr() as *const i8; }
        URI_OPENING_EXECUTES_SCRIPT => { return b"URI_OPENING_EXECUTES_SCRIPT\0".as_ptr() as *const i8; }
        URI_NON_PERSISTABLE => { return b"URI_NON_PERSISTABLE\0".as_ptr() as *const i8; }
        URI_FORBIDS_COOKIE_ACCESS => { return b"URI_FORBIDS_COOKIE_ACCESS\0".as_ptr() as *const i8; }
        URI_CROSS_ORIGIN_NEEDS_WEBAPPS_PERM => { return b"URI_CROSS_ORIGIN_NEEDS_WEBAPPS_PERM\0".as_ptr() as *const i8; }
        URI_SYNC_LOAD_IS_OK => { return b"URI_SYNC_LOAD_IS_OK\0".as_ptr() as *const i8; }
        URI_SAFE_TO_LOAD_IN_SECURE_CONTEXT => { return b"URI_SAFE_TO_LOAD_IN_SECURE_CONTEXT\0".as_ptr() as *const i8; }
        _ => {
            return wine_dbg_sprintf(b"%08x\0".as_ptr() as *const i8, flags);
        }
    }
}

unsafe extern "system" fn nsNetUtil_ProtocolHasFlags(iface: *mut nsINetUtil, aURI: *mut nsIURI, aFlags: UINT32, _retval: *mut cpp_bool) -> nsresult {
    return nsINetUtil_ProtocolHasFlags(net_util, aURI, aFlags, _retval);
}

unsafe extern "system" fn nsNetUtil_URIChainHasFlags(iface: *mut nsINetUtil, aURI: *mut nsIURI, aFlags: UINT32, _retval: *mut cpp_bool) -> nsresult {

    if aFlags == URI_DOES_NOT_RETURN_DATA {
        *_retval = (FALSE as u8);
        return NS_OK;
    }

    return nsINetUtil_URIChainHasFlags(net_util, aURI, aFlags, _retval);
}

unsafe extern "system" fn nsNetUtil_ToImmutableURI(
    mut iface: *mut nsINetUtil,
    mut aURI: *mut nsIURI,
    mut _retval: *mut *mut nsIURI,
) -> nsresult {
    WINE_TRACE!("(%p %p)\n", aURI, _retval);
    return nsINetUtil_ToImmutableURI(net_util, aURI, _retval);
}

unsafe extern "system" fn nsNetUtil_NewSimpleNestedURI(iface: *mut nsINetUtil, aURI: *mut nsIURI, _retval: *mut *mut nsIURI) -> nsresult {
    return nsINetUtil_NewSimpleNestedURI(net_util, aURI, _retval);
}

unsafe extern "system" fn nsNetUtil_EscapeString(
    iface: *mut nsINetUtil,
    aString: *const nsACString,
    aEscapeType: UINT32,
    _retval: *mut nsACString,
) -> nsresult {
    WINE_TRACE!("(%s %x %p)\n", debugstr_nsacstr(aString), aEscapeType, _retval);
    return nsINetUtil_EscapeString(net_util, aString, aEscapeType, _retval);
}

unsafe extern "system" fn nsNetUtil_EscapeURL(iface: *mut nsINetUtil, aStr: *const nsACString, aFlags: UINT32, _retval: *mut nsACString) -> nsresult {
    return nsINetUtil_EscapeURL(net_util, aStr, aFlags, _retval);
}
unsafe extern "system" fn nsNetUtil_UnescapeString(
    iface: *mut nsINetUtil,
    aStr: *const nsACString,
    aFlags: UINT32,
    _retval: *mut nsACString,
) -> nsresult {
    WINE_TRACE!("(%s %08x %p)\n", debugstr_nsacstr(aStr), aFlags, _retval);
    return nsINetUtil_UnescapeString(net_util, aStr, aFlags, _retval);
}
unsafe extern "system" fn nsNetUtil_ExtractCharsetFromContentType(
    mut iface: *mut nsINetUtil,
    mut aTypeHeader: *const nsACString,
    mut aCharset: *mut nsACString,
    mut aCharsetStart: *mut LONG,
    mut aCharsetEnd: *mut LONG,
    mut _retval: *mut cpp_bool,
) -> nsresult {
    WINE_TRACE!("(%s %p %p %p %p)\n", debugstr_nsacstr(aTypeHeader), aCharset, aCharsetStart, aCharsetEnd, _retval);
    return nsINetUtil_ExtractCharsetFromContentType(
        net_util,
        aTypeHeader,
        aCharset,
        aCharsetStart,
        aCharsetEnd,
        _retval,
    );
}

unsafe extern "system" fn nsIOService_QueryInterface(iface: *mut nsIIOService, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    *result = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = core::ptr::addr_of_mut!(nsIOService) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIIOService), riid) != false {
        *result = core::ptr::addr_of_mut!(nsIOService) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsINetUtil), riid) != false {
        *result = core::ptr::addr_of_mut!(nsNetUtil) as *mut core::ffi::c_void;
    }

    if !(*result).is_null() {
        nsISupports_AddRef(*result as *mut nsISupports);
        return NS_OK;
    }

    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsIOServiceFactory_QueryInterface(iface: *mut nsIFactory, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    *result = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIFactory), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    }

    if !(*result).is_null() {
        nsIFactory_AddRef(iface);
        return NS_OK;
    }

    WARN!("(%s %p)\n", debugstr_guid(riid), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsIOServiceFactory_AddRef(iface: *mut nsIFactory) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsIOServiceFactory_Release(iface: *mut nsIFactory) -> nsrefcnt {
    1
}

unsafe extern "system" fn nsIOServiceFactory_CreateInstance(
    mut iface: *mut nsIFactory,
    mut aOuter: *mut nsISupports,
    mut iid: *const nsIID,
    mut result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    return nsIIOService_QueryInterface(core::ptr::addr_of_mut!(nsIOService), iid as nsIIDRef, result);
}

unsafe extern "system" fn nsIOServiceFactory_LockFactory(
    iface: *mut nsIFactory,
    lock: cpp_bool,
) -> nsresult {
    WARN!("(%x)\n", lock as core::ffi::c_uint);
    NS_OK
}

unsafe extern "C" fn translate_url(mut doc: *mut HTMLDocumentObj, mut uri: *mut nsWineURI) -> BOOL {
    let mut new_url: *mut OLECHAR = ::core::ptr::null_mut::<OLECHAR>();
    let mut url: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hres: HRESULT = 0;
    if (*doc).hostui.is_null() || ensure_uri(uri) == 0 {
        return (FALSE) as BOOL;
    }
    hres = IUri_GetDisplayUri((*uri).uri, &raw mut url);
    if hres < 0 {
        return (FALSE) as BOOL;
    }
    hres = IDocHostUIHandler_TranslateUrl(
        (*doc).hostui,
        0,
        url,
        &raw mut new_url,
    );
    if hres == S_OK && !new_url.is_null() {
        if strcmpW!(url, new_url) != 0 {
            WINE_FIXME!("TranslateUrl returned new URL %s -> %s\n", debugstr_w(url), debugstr_w(new_url));
            ret = (TRUE) as BOOL;
        }
        CoTaskMemFree(new_url as LPVOID);
    }
    SysFreeString(url as BSTR);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn on_start_uri_open(nscontainer: *mut NSContainer, uri: *mut nsIURI, _retval: *mut cpp_bool) -> nsresult {
    let mut wine_uri: *mut nsWineURI = core::ptr::null_mut();
    let mut nsres: nsresult;

    *_retval = (FALSE as u8);

    nsres = nsIURI_QueryInterface(uri, core::ptr::addr_of!(IID_nsWineURI), core::ptr::addr_of_mut!(wine_uri) as *mut *mut core::ffi::c_void);
    if NS_FAILED(nsres) {
        WARN!("Could not get nsWineURI: %08x\n", nsres);
        return NS_ERROR_NOT_IMPLEMENTED;
    }

    if (*wine_uri).is_doc_uri == 0 {
        (*wine_uri).is_doc_uri = (TRUE as i32);

        if (*wine_uri).container.is_null() {
            nsIWebBrowserChrome_AddRef(core::ptr::addr_of_mut!((*nscontainer).nsIWebBrowserChrome_iface));
            (*wine_uri).container = nscontainer;
        }

        if !(*nscontainer).doc.is_null() {
            *_retval = translate_url((*nscontainer).doc, wine_uri) as cpp_bool;
        }
    }

    nsIFileURL_Release(core::ptr::addr_of_mut!((*wine_uri).nsIFileURL_iface));
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn init_nsio(
    component_manager: *mut nsIComponentManager,
    registrar: *mut nsIComponentRegistrar,
) {
    let mut old_factory: *mut nsIFactory = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsIComponentManager_GetClassObject(
        component_manager,
        core::ptr::addr_of!(NS_IOSERVICE_CID),
        core::ptr::addr_of!(IID_nsIFactory),
        core::ptr::addr_of_mut!(old_factory) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) != false {
        ERR!("Could not get factory: %08x\n", nsres);
        return;
    }

    nsres = nsIFactory_CreateInstance(
        old_factory,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_nsIIOService),
        core::ptr::addr_of_mut!(nsio) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) != false {
        ERR!("Couldn not create nsIOService instance %08x\n", nsres);
        nsIFactory_Release(old_factory);
        return;
    }

    nsres = nsIIOService_QueryInterface(
        nsio,
        core::ptr::addr_of!(IID_nsINetUtil),
        core::ptr::addr_of_mut!(net_util) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED(nsres) != false {
        WARN!("Could not get nsINetUtil interface: %08x\n", nsres);
        nsIIOService_Release(nsio);
        return;
    }

    nsres = nsIComponentRegistrar_UnregisterFactory(
        registrar,
        core::ptr::addr_of!(NS_IOSERVICE_CID),
        old_factory,
    );
    nsIFactory_Release(old_factory);
    if NS_FAILED(nsres) != false {
        ERR!("UnregisterFactory failed: %08x\n", nsres);
    }

    nsres = nsIComponentRegistrar_RegisterFactory(
        registrar,
        core::ptr::addr_of!(NS_IOSERVICE_CID),
        (NS_IOSERVICE_CLASSNAME).as_ptr(),
        (NS_IOSERVICE_CONTRACTID).as_ptr(),
        core::ptr::addr_of_mut!(nsIOServiceFactory),
    );
    if NS_FAILED(nsres) != false {
        ERR!("RegisterFactory failed: %08x\n", nsres);
    }
}
#[no_mangle]
pub unsafe extern "C" fn release_nsio() {
    if !net_util.is_null() {
        nsINetUtil_Release(net_util);
        net_util = core::ptr::null_mut();
    }

    if !nsio.is_null() {
        nsIIOService_Release(nsio);
        nsio = core::ptr::null_mut();
    }
}

// COM vtable tables — generated from nsio.c by vtbl_gen.py
/// nsio.c:1469 `static const nsIHttpChannelVtbl nsChannelVtbl`  (slot order: rust:types_amd64.rs)
pub static nsChannelVtbl: nsIHttpChannelVtbl = nsIHttpChannelVtbl {
    QueryInterface: Some(nsChannel_QueryInterface),
    AddRef: Some(nsChannel_AddRef),
    Release: Some(nsChannel_Release),
    GetName: Some(nsChannel_GetName),
    IsPending: Some(nsChannel_IsPending),
    GetStatus: Some(nsChannel_GetStatus),
    Cancel: Some(nsChannel_Cancel),
    Suspend: Some(nsChannel_Suspend),
    Resume: Some(nsChannel_Resume),
    GetLoadGroup: Some(nsChannel_GetLoadGroup),
    SetLoadGroup: Some(nsChannel_SetLoadGroup),
    GetLoadFlags: Some(nsChannel_GetLoadFlags),
    SetLoadFlags: Some(nsChannel_SetLoadFlags),
    GetOriginalURI: Some(nsChannel_GetOriginalURI),
    SetOriginalURI: Some(nsChannel_SetOriginalURI),
    GetURI: Some(nsChannel_GetURI),
    GetOwner: Some(nsChannel_GetOwner),
    SetOwner: Some(nsChannel_SetOwner),
    GetNotificationCallbacks: Some(nsChannel_GetNotificationCallbacks),
    SetNotificationCallbacks: Some(nsChannel_SetNotificationCallbacks),
    GetSecurityInfo: Some(nsChannel_GetSecurityInfo),
    GetContentType: Some(nsChannel_GetContentType),
    SetContentType: Some(nsChannel_SetContentType),
    GetContentCharset: Some(nsChannel_GetContentCharset),
    SetContentCharset: Some(nsChannel_SetContentCharset),
    GetContentLength: Some(nsChannel_GetContentLength),
    SetContentLength: Some(nsChannel_SetContentLength),
    Open: Some(nsChannel_Open),
    AsyncOpen: Some(nsChannel_AsyncOpen),
    GetContentDisposition: Some(nsChannel_GetContentDisposition),
    SetContentDisposition: Some(nsChannel_SetContentDisposition),
    GetContentDispositionFilename: Some(nsChannel_GetContentDispositionFilename),
    SetContentDispositionFilename: Some(nsChannel_SetContentDispositionFilename),
    GetContentDispositionHeader: Some(nsChannel_GetContentDispositionHeader),
    GetLoadInfo: Some(nsChannel_GetLoadInfo),
    SetLoadInfo: Some(nsChannel_SetLoadInfo),
    GetRequestMethod: Some(nsChannel_GetRequestMethod),
    SetRequestMethod: Some(nsChannel_SetRequestMethod),
    GetReferrer: Some(nsChannel_GetReferrer),
    SetReferrer: Some(nsChannel_SetReferrer),
    GetReferrerPolicy: Some(nsChannel_GetReferrerPolicy),
    SetReferrerWithPolicy: Some(nsChannel_SetReferrerWithPolicy),
    GetRequestHeader: Some(nsChannel_GetRequestHeader),
    SetRequestHeader: Some(nsChannel_SetRequestHeader),
    VisitRequestHeaders: Some(nsChannel_VisitRequestHeaders),
    GetAllowPipelining: Some(nsChannel_GetAllowPipelining),
    SetAllowPipelining: Some(nsChannel_SetAllowPipelining),
    GetAllowSTS: Some(nsChannel_GetAllowTLS),
    SetAllowSTS: Some(nsChannel_SetAllowTLS),
    GetRedirectionLimit: Some(nsChannel_GetRedirectionLimit),
    SetRedirectionLimit: Some(nsChannel_SetRedirectionLimit),
    GetResponseStatus: Some(nsChannel_GetResponseStatus),
    GetResponseStatusText: Some(nsChannel_GetResponseStatusText),
    GetRequestSucceeded: Some(nsChannel_GetRequestSucceeded),
    GetResponseHeader: Some(nsChannel_GetResponseHeader),
    SetResponseHeader: Some(nsChannel_SetResponseHeader),
    VisitResponseHeaders: Some(nsChannel_VisitResponseHeaders),
    IsNoStoreResponse: Some(nsChannel_IsNoStoreResponse),
    IsNoCacheResponse: Some(nsChannel_IsNoCacheResponse),
    IsPrivateResponse: Some(nsChannel_IsPrivateResponse),
    RedirectTo: Some(nsChannel_RedirectTo),
};

/// nsio.c:1613 `static const nsIUploadChannelVtbl nsUploadChannelVtbl`  (slot order: rust:types_amd64.rs)
pub static nsUploadChannelVtbl: nsIUploadChannelVtbl = nsIUploadChannelVtbl {
    QueryInterface: Some(nsUploadChannel_QueryInterface),
    AddRef: Some(nsUploadChannel_AddRef),
    Release: Some(nsUploadChannel_Release),
    SetUploadStream: Some(nsUploadChannel_SetUploadStream),
    GetUploadStream: Some(nsUploadChannel_GetUploadStream),
};

/// nsio.c:1945 `static const nsIHttpChannelInternalVtbl nsHttpChannelInternalVtbl`  (slot order: rust:types_amd64.rs)
pub static nsHttpChannelInternalVtbl: nsIHttpChannelInternalVtbl = nsIHttpChannelInternalVtbl {
    QueryInterface: Some(nsHttpChannelInternal_QueryInterface),
    AddRef: Some(nsHttpChannelInternal_AddRef),
    Release: Some(nsHttpChannelInternal_Release),
    GetDocumentURI: Some(nsHttpChannelInternal_GetDocumentURI),
    SetDocumentURI: Some(nsHttpChannelInternal_SetDocumentURI),
    GetRequestVersion: Some(nsHttpChannelInternal_GetRequestVersion),
    GetResponseVersion: Some(nsHttpChannelInternal_GetResponseVersion),
    TakeAllSecurityMessages: Some(nsHttpChannelInternal_TakeAllSecurityMessages),
    SetCookie: Some(nsHttpChannelInternal_SetCookie),
    SetupFallbackChannel: Some(nsHttpChannelInternal_SetupFallbackChannel),
    GetForceAllowThirdPartyCookie: Some(nsHttpChannelInternal_GetForceAllowThirdPartyCookie),
    SetForceAllowThirdPartyCookie: Some(nsHttpChannelInternal_SetForceAllowThirdPartyCookie),
    GetCanceled: Some(nsHttpChannelInternal_GetCanceled),
    GetChannelIsForDownload: Some(nsHttpChannelInternal_GetChannelIsForDownload),
    SetChannelIsForDownload: Some(nsHttpChannelInternal_SetChannelIsForDownload),
    GetLocalAddress: Some(nsHttpChannelInternal_GetLocalAddress),
    GetLocalPort: Some(nsHttpChannelInternal_GetLocalPort),
    GetRemoteAddress: Some(nsHttpChannelInternal_GetRemoteAddress),
    GetRemotePort: Some(nsHttpChannelInternal_GetRemotePort),
    SetCacheKeysRedirectChain: Some(nsHttpChannelInternal_SetCacheKeysRedirectChain),
    HTTPUpgrade: Some(nsHttpChannelInternal_HTTPUpgrade),
    GetAllowSpdy: Some(nsHttpChannelInternal_GetAllowSpdy),
    SetAllowSpdy: Some(nsHttpChannelInternal_SetAllowSpdy),
    GetResponseTimeoutEnabled: Some(nsHttpChannelInternal_GetResponseTimeoutEnabled),
    SetResponseTimeoutEnabled: Some(nsHttpChannelInternal_SetResponseTimeoutEnabled),
    GetApiRedirectToURI: Some(nsHttpChannelInternal_GetApiRedirectToURI),
    GetAllowAltSvc: Some(nsHttpChannelInternal_GetAllowAltSvc),
    SetAllowAltSvc: Some(nsHttpChannelInternal_SetAllowAltSvc),
    AddRedirect: Some(nsHttpChannelInternal_AddRedirect),
    GetLastModifiedTime: Some(nsHttpChannelInternal_GetLastModifiedTime),
    ForceNoIntercept: Some(nsHttpChannelInternal_ForceNoIntercept),
    GetCorsIncludeCredentials: Some(nsHttpChannelInternal_GetCorsIncludeCredentials),
    SetCorsIncludeCredentials: Some(nsHttpChannelInternal_SetCorsIncludeCredentials),
    GetCorsMode: Some(nsHttpChannelInternal_GetCorsMode),
    SetCorsMode: Some(nsHttpChannelInternal_SetCorsMode),
    GetTopWindowURI: Some(nsHttpChannelInternal_GetTopWindowURI),
    GetNetworkInterfaceId: Some(nsHttpChannelInternal_GetNetworkInterfaceId),
    SetNetworkInterfaceId: Some(nsHttpChannelInternal_SetNetworkInterfaceId),
    ContinueBeginConnect: Some(nsHttpChannelInternal_ContinueBeginConnect),
    GetProxyURI: Some(nsHttpChannelInternal_GetProxyURI),
};

/// nsio.c:3057 `static const nsIFileURLVtbl nsFileURLVtbl`  (slot order: rust:types_amd64.rs)
pub static nsFileURLVtbl: nsIFileURLVtbl = nsIFileURLVtbl {
    QueryInterface: Some(nsURI_QueryInterface),
    AddRef: Some(nsURI_AddRef),
    Release: Some(nsURI_Release),
    GetSpec: Some(nsURI_GetSpec),
    SetSpec: Some(nsURI_SetSpec),
    GetPrePath: Some(nsURI_GetPrePath),
    GetScheme: Some(nsURI_GetScheme),
    SetScheme: Some(nsURI_SetScheme),
    GetUserPass: Some(nsURI_GetUserPass),
    SetUserPass: Some(nsURI_SetUserPass),
    GetUsername: Some(nsURI_GetUsername),
    SetUsername: Some(nsURI_SetUsername),
    GetPassword: Some(nsURI_GetPassword),
    SetPassword: Some(nsURI_SetPassword),
    GetHostPort: Some(nsURI_GetHostPort),
    SetHostPort: Some(nsURI_SetHostPort),
    GetHost: Some(nsURI_GetHost),
    SetHost: Some(nsURI_SetHost),
    GetPort: Some(nsURI_GetPort),
    SetPort: Some(nsURI_SetPort),
    GetPath: Some(nsURI_GetPath),
    SetPath: Some(nsURI_SetPath),
    Equals: Some(nsURI_Equals),
    SchemeIs: Some(nsURI_SchemeIs),
    Clone: Some(nsURI_Clone),
    Resolve: Some(nsURI_Resolve),
    GetAsciiSpec: Some(nsURI_GetAsciiSpec),
    GetAsciiHost: Some(nsURI_GetAsciiHost),
    GetOriginCharset: Some(nsURI_GetOriginCharset),
    GetRef: Some(nsURL_GetRef),
    SetRef: Some(nsURL_SetRef),
    EqualsExceptRef: Some(nsURI_EqualsExceptRef),
    CloneIgnoringRef: Some(nsURI_CloneIgnoreRef),
    GetSpecIgnoringRef: Some(nsURI_GetSpecIgnoringRef),
    GetHasRef: Some(nsURI_GetHasRef),
    GetFilePath: Some(nsURL_GetFilePath),
    SetFilePath: Some(nsURL_SetFilePath),
    GetQuery: Some(nsURL_GetQuery),
    SetQuery: Some(nsURL_SetQuery),
    GetDirectory: Some(nsURL_GetDirectory),
    SetDirectory: Some(nsURL_SetDirectory),
    GetFileName: Some(nsURL_GetFileName),
    SetFileName: Some(nsURL_SetFileName),
    GetFileBaseName: Some(nsURL_GetFileBaseName),
    SetFileBaseName: Some(nsURL_SetFileBaseName),
    GetFileExtension: Some(nsURL_GetFileExtension),
    SetFileExtension: Some(nsURL_SetFileExtension),
    GetCommonBaseSpec: Some(nsURL_GetCommonBaseSpec),
    GetRelativeSpec: Some(nsURL_GetRelativeSpec),
    GetFile: Some(nsFileURL_GetFile),
    SetFile: Some(nsFileURL_SetFile),
};

/// nsio.c:3163 `static const nsIStandardURLVtbl nsStandardURLVtbl`  (slot order: rust:types_amd64.rs)
pub static nsStandardURLVtbl: nsIStandardURLVtbl = nsIStandardURLVtbl {
    QueryInterface: Some(nsStandardURL_QueryInterface),
    AddRef: Some(nsStandardURL_AddRef),
    Release: Some(nsStandardURL_Release),
    GetMutable: Some(nsStandardURL_GetMutable),
    SetMutable: Some(nsStandardURL_SetMutable),
    Init: Some(nsStandardURL_Init),
};

/// nsio.c:3455 `static const nsIProtocolHandlerVtbl nsProtocolHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static nsProtocolHandlerVtbl: nsIProtocolHandlerVtbl = nsIProtocolHandlerVtbl {
    QueryInterface: Some(nsProtocolHandler_QueryInterface),
    AddRef: Some(nsProtocolHandler_AddRef),
    Release: Some(nsProtocolHandler_Release),
    GetScheme: Some(nsProtocolHandler_GetScheme),
    GetDefaultPort: Some(nsProtocolHandler_GetDefaultPort),
    GetProtocolFlags: Some(nsProtocolHandler_GetProtocolFlags),
    NewURI: Some(nsProtocolHandler_NewURI),
    NewChannel2: Some(nsProtocolHandler_NewChannel2),
    NewChannel: Some(nsProtocolHandler_NewChannel),
    AllowPort: Some(nsProtocolHandler_AllowPort),
};

/// nsio.c:3755 `static const nsIIOServiceVtbl nsIOServiceVtbl`  (slot order: rust:types_amd64.rs)
pub static nsIOServiceVtbl: nsIIOServiceVtbl = nsIIOServiceVtbl {
    QueryInterface: Some(nsIOService_QueryInterface),
    AddRef: Some(nsIOService_AddRef),
    Release: Some(nsIOService_Release),
    GetProtocolHandler: Some(nsIOService_GetProtocolHandler),
    GetProtocolFlags: Some(nsIOService_GetProtocolFlags),
    NewURI: Some(nsIOService_NewURI),
    NewFileURI: Some(nsIOService_NewFileURI),
    NewChannelFromURI2: Some(nsIOService_NewChannelFromURI2),
    NewChannelFromURIWithLoadInfo: Some(nsIOService_NewChannelFromURIWithLoadInfo),
    NewChannelFromURI: Some(nsIOService_NewChannelFromURI),
    NewChannel2: Some(nsIOService_NewChannel2),
    NewChannel: Some(nsIOService_NewChannel),
    GetOffline: Some(nsIOService_GetOffline),
    SetOffline: Some(nsIOService_SetOffline),
    GetConnectivity: Some(nsIOService_GetConnectivity),
    SetAppOffline: Some(nsIOService_SetAppOffline),
    IsAppOffline: Some(nsIOService_IsAppOffline),
    GetAppOfflineState: Some(nsIOService_GetAppOfflineState),
    AllowPort: Some(nsIOService_AllowPort),
    ExtractScheme: Some(nsIOService_ExtractScheme),
    NewLoadInfo: None,
};

/// nsio.c:3900 `static const nsINetUtilVtbl nsNetUtilVtbl`  (slot order: rust:types_amd64.rs)
pub static nsNetUtilVtbl: nsINetUtilVtbl = nsINetUtilVtbl {
    QueryInterface: Some(nsNetUtil_QueryInterface),
    AddRef: Some(nsNetUtil_AddRef),
    Release: Some(nsNetUtil_Release),
    ParseContentType: Some(nsNetUtil_ParseContentType),
    ProtocolHasFlags: Some(nsNetUtil_ProtocolHasFlags),
    URIChainHasFlags: Some(nsNetUtil_URIChainHasFlags),
    ToImmutableURI: Some(nsNetUtil_ToImmutableURI),
    NewSimpleNestedURI: Some(nsNetUtil_NewSimpleNestedURI),
    EscapeString: Some(nsNetUtil_EscapeString),
    EscapeURL: Some(nsNetUtil_EscapeURL),
    UnescapeString: Some(nsNetUtil_UnescapeString),
    ExtractCharsetFromContentType: Some(nsNetUtil_ExtractCharsetFromContentType),
};

/// nsio.c:3982 `static const nsIFactoryVtbl nsIOServiceFactoryVtbl`  (slot order: rust:types_amd64.rs)
pub static nsIOServiceFactoryVtbl: nsIFactoryVtbl = nsIFactoryVtbl {
    QueryInterface: Some(nsIOServiceFactory_QueryInterface),
    AddRef: Some(nsIOServiceFactory_AddRef),
    Release: Some(nsIOServiceFactory_Release),
    CreateInstance: Some(nsIOServiceFactory_CreateInstance),
    LockFactory: Some(nsIOServiceFactory_LockFactory),
};
