use crate::urlmon::bindctx::CreateAsyncBindCtxEx;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
use crate::urlmon::urlmon_main::{debugstr_bindstatus, ReleaseBindInfo, CopyBindInfo};
pub static RUSTCONV_WSTR_7976BA3DA815: [u16; 4] = [0x002Au16, 0x002F, 0x002A, 0x0000];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut cbinding_contextW: [WCHAR; 17] = unsafe {
    ::core::mem::transmute::<[u8; 34], [WCHAR; 17]>(
        *b"C\0B\0i\0n\0d\0i\0n\0g\0 \0C\0o\0n\0t\0e\0x\0t\0\0\0",
    )
};

static mut bscb_holderW: [WCHAR; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [WCHAR; 14]>(*b"_\0B\0S\0C\0B\0_\0H\0o\0l\0d\0e\0r\0_\0\0\0")
};

static mut stgmed_stream_vtbl: stgmed_obj_vtbl = unsafe {
    stgmed_obj_vtbl {
        release: stgmed_stream_release,
        fill_stgmed: stgmed_stream_fill_stgmed,
        get_result: stgmed_stream_get_result,
    }
};

static mut stgmed_file_vtbl: stgmed_obj_vtbl = unsafe {
    stgmed_obj_vtbl {
        release: stgmed_file_release,
        fill_stgmed: stgmed_file_fill_stgmed,
        get_result: stgmed_file_get_result,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(urlmon); -- debug channel handled by the crate's logging macros.

// cbinding_contextW / bscb_holderW / stgmed_stream_vtbl / stgmed_file_vtbl:
// defined by c2rust's file-scope data, not emitted here.

#[repr(C)]
#[allow(non_snake_case)]
pub struct stgmed_buf_t {
    pub IUnknown_iface: IUnknown,
    pub ref_: LONG,
    pub protocol: *mut IInternetProtocolEx,
    pub file: HANDLE,
    pub hres: HRESULT,
    pub cache_file: LPWSTR,
}

pub type stgmed_obj_t = _stgmed_obj_t;

#[repr(C)]
#[allow(non_snake_case)]
pub struct stgmed_obj_vtbl {
    pub release: unsafe extern "C" fn(*mut stgmed_obj_t),
    pub fill_stgmed: unsafe extern "C" fn(*mut stgmed_obj_t, *mut STGMEDIUM) -> HRESULT,
    pub get_result: unsafe extern "C" fn(*mut stgmed_obj_t, DWORD, *mut *mut core::ffi::c_void) -> HRESULT,
}

// NOTE: the C source is missing the trailing ';' after this struct definition.
#[repr(C)]
#[allow(non_camel_case_types)]
pub struct _stgmed_obj_t {
    pub vtbl: *const stgmed_obj_vtbl,
}

pub type download_state_t = i32;
pub const BEFORE_DOWNLOAD: i32 = 0;
pub const DOWNLOADING: i32 = 1;
pub const END_DOWNLOAD: i32 = 2;

pub const BINDING_LOCKED: u32 = 0x0001;
pub const BINDING_STOPPED: u32 = 0x0002;
pub const BINDING_OBJAVAIL: u32 = 0x0004;
pub const BINDING_ABORTED: u32 = 0x0008;

#[repr(C)]
#[allow(non_snake_case)]
pub struct Binding {
    pub IBinding_iface: IBinding,
    pub IInternetProtocolSink_iface: IInternetProtocolSink,
    pub IInternetBindInfo_iface: IInternetBindInfo,
    pub IWinInetHttpInfo_iface: IWinInetHttpInfo,
    pub IServiceProvider_iface: IServiceProvider,

    pub ref_: LONG,

    pub callback: *mut IBindStatusCallback,
    pub service_provider: *mut IServiceProvider,

    pub protocol: *mut BindProtocol,

    pub stgmed_buf: *mut stgmed_buf_t,
    pub stgmed_obj: *mut stgmed_obj_t,

    pub bindinfo: BINDINFO,
    pub bindf: DWORD,
    pub to_object: BOOL,
    pub mime: LPWSTR,
    pub clipboard_format: UINT,
    pub url: LPWSTR,
    pub redirect_url: LPWSTR,
    pub iid: IID,
    pub report_mime: BOOL,
    pub use_cache_file: BOOL,
    pub state: DWORD,
    pub hres: HRESULT,
    pub clsid: CLSID,
    pub download_state: download_state_t,
    pub obj: *mut IUnknown,
    pub mon: *mut IMoniker,
    pub bctx: *mut IBindCtx,
    pub notif_hwnd: HWND,

    pub section: CRITICAL_SECTION,
}

#[repr(C)]
#[allow(non_snake_case)]
pub struct ProtocolStream {
    pub stgmed_obj: stgmed_obj_t,
    pub IStream_iface: IStream,

    pub ref_: LONG,

    pub buf: *mut stgmed_buf_t,
}

#[repr(C)]
#[allow(non_snake_case)]
pub struct stgmed_file_obj_t {
    pub stgmed_obj: stgmed_obj_t,
    pub buf: *mut stgmed_buf_t,
}
unsafe extern "C" fn read_protocol_data(mut stgmed_buf: *mut stgmed_buf_t) {
    let mut buf: [BYTE; 8192] = [0; 8192];
    let mut read: DWORD = 0;
    let mut hres: HRESULT = 0;
    loop {
        hres = IInternetProtocolEx_Read(
            (*stgmed_buf).protocol,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *mut ::core::ffi::c_void,
            core::mem::size_of::<[BYTE; 8192]>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        if !(hres == S_OK) {
            break;
        }
    }
}

unsafe extern "C" fn dump_BINDINFO(mut bi: *mut BINDINFO) {
    static mut BINDINFOF_str: [*const ::core::ffi::c_char; 3] = [
        b"#0\0" as *const u8 as *const ::core::ffi::c_char,
        b"BINDINFOF_URLENCODESTGMEDDATA\0" as *const u8 as *const ::core::ffi::c_char,
        b"BINDINFOF_URLENCODEDEXTRAINFO\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    static mut BINDVERB_str: [*const ::core::ffi::c_char; 4] = [
        b"BINDVERB_GET\0" as *const u8 as *const ::core::ffi::c_char,
        b"BINDVERB_POST\0" as *const u8 as *const ::core::ffi::c_char,
        b"BINDVERB_PUT\0" as *const u8 as *const ::core::ffi::c_char,
        b"BINDVERB_CUSTOM\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    WINE_TRACE!("\nBINDINFO = {\n    %ld, %s,\n    {%ld, %p, %p},\n    %s,\n    %s,\n    %s,\n    %ld, %08lx, %ld, %ld\n    {%ld %p %x},\n    %s\n    %p, %ld\n}\n", (*bi).cbSize, debugstr_w((*bi).szExtraInfo as *const WCHAR), (*bi).stgmedData.tymed, (*bi).stgmedData.__bindgen_anon_1.hGlobal, (*bi).stgmedData.pUnkForRelease, if (*bi).grfBindInfoF > BINDINFOF_URLENCODEDEXTRAINFO as ::core::ffi::c_int as DWORD { b"unknown\0" as *const u8 as *const ::core::ffi::c_char } else { BINDINFOF_str[(*bi).grfBindInfoF as usize] }, if (*bi).dwBindVerb > BINDVERB_CUSTOM as ::core::ffi::c_int as DWORD { b"unknown\0" as *const u8 as *const ::core::ffi::c_char } else { BINDVERB_str[(*bi).dwBindVerb as usize] }, debugstr_w((*bi).szCustomVerb as *const WCHAR), (*bi).cbstgmedData, (*bi).dwOptions, (*bi).dwOptionsFlags, (*bi).dwCodePage, (*bi).securityAttributes.nLength, (*bi).securityAttributes.lpSecurityDescriptor, (*bi).securityAttributes.bInheritHandle, debugstr_guid(core::ptr::addr_of_mut!((*bi).iid)), (*bi).pUnk, (*bi).dwReserved);
}

unsafe extern "C" fn mime_available(This: *mut Binding, mime: LPCWSTR) {
    free((*This).mime as *mut ::core::ffi::c_void);
    (*This).mime = wcsdup(mime as *const wchar_t) as LPWSTR;

    if (*This).mime.is_null() || (*This).report_mime == 0 {
        return;
    }

    IBindStatusCallback_OnProgress(
        (*This).callback,
        0 as ULONG,
        0 as ULONG,
        BINDSTATUS_MIMETYPEAVAILABLE as ULONG,
        (*This).mime as LPCWSTR,
    );

    (*This).clipboard_format = RegisterClipboardFormatW((*This).mime as LPCWSTR);
}

unsafe extern "C" fn stop_binding(binding: *mut Binding, hres: HRESULT, str: LPCWSTR) {
    if (*binding).state & BINDING_LOCKED as DWORD != 0 {
        IInternetProtocolEx_UnlockRequest(core::ptr::addr_of_mut!((*(*binding).protocol).IInternetProtocolEx_iface));
        (*binding).state &= !(BINDING_LOCKED as DWORD);
    }
    if (*binding).state & BINDING_STOPPED as DWORD == 0 {
        (*binding).state |= BINDING_STOPPED as DWORD;
        (*binding).hres = hres;
        IBindStatusCallback_OnStopBinding((*binding).callback, hres, str);
    }
}

unsafe extern "C" fn get_mime_clsid(mime: LPCWSTR, clsid: *mut CLSID) -> LPWSTR {
    let mut key_name: LPWSTR = core::ptr::null_mut();
    let mut ret: LPWSTR = core::ptr::null_mut();
    let mut res: DWORD;
    let mut type_0: DWORD = 0;
    let mut size: DWORD;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut len: core::ffi::c_int;
    let mut hres: HRESULT;
    static mut mime_keyW: [WCHAR; 27] = [
    0x004Du16, 0x0049, 0x004D, 0x0045, 0x005C, 0x0044, 0x0061, 0x0074, 0x0061, 0x0062,
    0x0061, 0x0073, 0x0065, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E,
    0x0074, 0x0020, 0x0054, 0x0079, 0x0070, 0x0065, 0x005C,
];

    len = lstrlenW(mime) + 1;
    key_name = malloc(
        (core::mem::size_of::<[WCHAR; 27]>() as size_t)
            .wrapping_add((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)),
    ) as LPWSTR;
    memcpy(
        key_name as *mut core::ffi::c_void,
        core::ptr::addr_of!(mime_keyW) as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 27]>() as size_t,
    );
    lstrcpyW(
        key_name.add(ARRAY_SIZE!(mime_keyW) as usize),
        mime,
    );

    res = RegOpenKeyW(
        HKEY_CLASSES_ROOT,
        key_name as LPCWSTR,
        core::ptr::addr_of_mut!(hkey),
    ) as DWORD;
    free(key_name as *mut core::ffi::c_void);
    if res != ERROR_SUCCESS as DWORD {
        WARN!("Could not open MIME key: %lx\n", res);
        return core::ptr::null_mut();
    }

    size = (50 as usize * core::mem::size_of::<WCHAR>()) as DWORD;
    ret = malloc(size as size_t) as LPWSTR;
    res = RegQueryValueExW(
        hkey,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(type_0),
        ret as LPBYTE,
        core::ptr::addr_of_mut!(size),
    ) as DWORD;
    RegCloseKey(hkey);
    if res != ERROR_SUCCESS as DWORD {
        WARN!("Could not get CLSID: %08lx\n", res);
        free(ret as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    hres = CLSIDFromString(ret as LPCOLESTR, clsid as LPCLSID) as HRESULT;
    if hres < 0 {
        WARN!("Could not parse CLSID: %08lx\n", hres);
        free(ret as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    return ret;
}

unsafe extern "C" fn load_doc_mon(binding: *mut Binding, persist: *mut IPersistMoniker) {
    let mut bctx: *mut IBindCtx = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = CreateAsyncBindCtxEx((*binding).bctx, 0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(bctx), 0);
    if hres < 0 {
        WARN!("CreateAsyncBindCtxEx failed: %08lx\n", hres);
        return;
    }

    IBindCtx_RevokeObjectParam(bctx, core::ptr::addr_of_mut!(bscb_holderW) as LPOLESTR);
    IBindCtx_RegisterObjectParam(bctx, core::ptr::addr_of_mut!(cbinding_contextW) as LPOLESTR, core::ptr::addr_of_mut!((*binding).IBinding_iface) as *mut IUnknown);

    hres = IPersistMoniker_Load(persist, ((*binding).download_state as core::ffi::c_uint == END_DOWNLOAD as core::ffi::c_uint) as core::ffi::c_int, (*binding).mon, bctx as LPBC, 0x12);
    IBindCtx_RevokeObjectParam(bctx, core::ptr::addr_of_mut!(cbinding_contextW) as LPOLESTR);
    IBindCtx_Release(bctx);
    if hres < 0 {
        FIXME!("Load failed: %08lx\n", hres);
    }
}

unsafe extern "C" fn create_mime_object(binding: *mut Binding, clsid: *const CLSID, clsid_str: LPCWSTR) -> HRESULT {
    let mut persist: *mut IPersistMoniker = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = CoCreateInstance(
        clsid,
        core::ptr::null_mut(),
        (CLSCTX_INPROC_SERVER | CLSCTX_INPROC_HANDLER) as DWORD,
        core::ptr::addr_of_mut!((*binding).iid),
        core::ptr::addr_of_mut!((*binding).obj) as *mut LPVOID,
    );
    if hres < 0 {
        WARN!("CoCreateInstance failed: %08lx\n", hres);
        return INET_E_CANNOT_INSTANTIATE_OBJECT;
    }

    (*binding).state |= BINDING_OBJAVAIL as DWORD;

    hres = IUnknown_QueryInterface(
        (*binding).obj,
        core::ptr::addr_of!(IID_IPersistMoniker),
        core::ptr::addr_of_mut!(persist) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut prop: *mut IMonikerProp = core::ptr::null_mut();

        hres = IPersistMoniker_QueryInterface(
            persist,
            core::ptr::addr_of!(IID_IMonikerProp),
            core::ptr::addr_of_mut!(prop) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IMonikerProp_PutProperty(prop, MIMETYPEPROP, (*binding).mime as LPCWSTR);
            IMonikerProp_PutProperty(prop, CLASSIDPROP, clsid_str);
            IMonikerProp_Release(prop);
        }

        load_doc_mon(binding, persist);

        IPersistMoniker_Release(persist);
    } else {
        /* FIXME: Try query IPersistFile */
    }

    IBindStatusCallback_OnObjectAvailable(
        (*binding).callback,
        core::ptr::addr_of_mut!((*binding).iid),
        (*binding).obj,
    );

    return S_OK;
}

unsafe extern "C" fn create_object(binding: *mut Binding) {
    let mut clsid_str: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut clsid: CLSID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hres: HRESULT = 0;

    if (*binding).mime.is_null() {
        WINE_FIXME!("MIME not available\n");
        return;
    }

    if {
        clsid_str = get_mime_clsid((*binding).mime as LPCWSTR, core::ptr::addr_of_mut!(clsid));
        !clsid_str.is_null()
    } {
        IBindStatusCallback_OnProgress(
            (*binding).callback,
            0,
            0,
            BINDSTATUS_CLASSIDAVAILABLE,
            clsid_str as LPCWSTR,
        );
    }

    IBindStatusCallback_OnProgress(
        (*binding).callback,
        0,
        0,
        BINDSTATUS_BEGINSYNCOPERATION,
        core::ptr::null::<WCHAR>(),
    );

    if !clsid_str.is_null() {
        hres = create_mime_object(binding, core::ptr::addr_of_mut!(clsid), clsid_str as LPCWSTR);
        free(clsid_str as *mut ::core::ffi::c_void);
    } else {
        WINE_FIXME!("Could not find object for MIME %s\n", debugstr_w((*binding).mime as *const WCHAR));
        hres = REGDB_E_CLASSNOTREG;
    }

    IBindStatusCallback_OnProgress(
        (*binding).callback,
        0,
        0,
        BINDSTATUS_ENDSYNCOPERATION,
        core::ptr::null::<WCHAR>(),
    );
    (*binding).clsid = CLSID_NULL;

    stop_binding(binding, hres, core::ptr::null::<WCHAR>());
    if hres < 0 {
        IInternetProtocolEx_Terminate(
            core::ptr::addr_of_mut!((*(*binding).protocol).IInternetProtocolEx_iface),
            0,
        );
    }
}

unsafe extern "C" fn cache_file_available(This: *mut Binding, file_name: *const WCHAR) {
    free((*(*This).stgmed_buf).cache_file as *mut core::ffi::c_void);
    (*(*This).stgmed_buf).cache_file = wcsdup(file_name as *const wchar_t) as LPWSTR;

    if (*This).use_cache_file != 0 {
        (*(*This).stgmed_buf).file = CreateFileW(
            file_name as LPCWSTR,
            GENERIC_READ,
            (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            core::ptr::null_mut(),
        );
        if (*(*This).stgmed_buf).file == INVALID_HANDLE_VALUE {
            WARN!("CreateFile failed: %lu\n", GetLastError());
        }
    }
}

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut stgmed_buf_t {
    return (iface as *mut u8).sub(core::mem::offset_of!(stgmed_buf_t, IUnknown_iface)) as *mut stgmed_buf_t;
}

unsafe extern "system" fn StgMedUnk_QueryInterface(iface: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut stgmed_buf_t = impl_from_IUnknown(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {

        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_iface) as *mut core::ffi::c_void;
        IUnknown_AddRef(core::ptr::addr_of_mut!((*This).IUnknown_iface));
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn StgMedUnk_AddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut stgmed_buf_t = impl_from_IUnknown(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn StgMedUnk_Release(iface: *mut IUnknown) -> ULONG {
    let This: *mut stgmed_buf_t = impl_from_IUnknown(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_);

    if ref_ == 0 {
        if (*This).file != INVALID_HANDLE_VALUE {
            CloseHandle((*This).file);
        }
        IInternetProtocolEx_Release((*This).protocol);
        free((*This).cache_file as *mut ::core::ffi::c_void);
        free(This as *mut ::core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return ref_ as ULONG;
}

unsafe extern "C" fn create_stgmed_buf(protocol: *mut IInternetProtocolEx) -> *mut stgmed_buf_t {
    let mut ret: *mut stgmed_buf_t =
        malloc(::core::mem::size_of::<stgmed_buf_t>() as size_t) as *mut stgmed_buf_t;

    (*ret).IUnknown_iface.lpVtbl = &raw const StgMedUnkVtbl;
    (*ret).ref_ = 1;
    (*ret).file = INVALID_HANDLE_VALUE;
    (*ret).hres = S_OK;
    (*ret).cache_file = ::core::ptr::null_mut::<WCHAR>();

    IInternetProtocolEx_AddRef(protocol);
    (*ret).protocol = protocol;

    URLMON_LockModule();

    return ret;
}

unsafe extern "C" fn impl_from_IStream(mut iface: *mut IStream) -> *mut ProtocolStream {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ProtocolStream, IStream_iface)) as *mut ProtocolStream;
}

unsafe extern "system" fn ProtocolStream_QueryInterface(iface: *mut IStream, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    let This: *mut ProtocolStream = impl_from_IStream(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IStream_iface) as *mut c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_ISequentialStream), riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IStream_iface) as *mut c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IStream), riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IStream_iface) as *mut c_void;
    }

    if !(*ppv).is_null() {
        IStream_AddRef(core::ptr::addr_of_mut!((*This).IStream_iface));
        return S_OK;
    }

    WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
    return E_NOINTERFACE;
}
unsafe extern "system" fn ProtocolStream_AddRef(iface: *mut IStream) -> ULONG {
    let This: *mut ProtocolStream = impl_from_IStream(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    return ref_0 as ULONG;
}

unsafe extern "system" fn ProtocolStream_Release(iface: *mut IStream) -> ULONG {
    let This: *mut ProtocolStream = impl_from_IStream(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        IUnknown_Release(core::ptr::addr_of_mut!((*(*This).buf).IUnknown_iface));
        free(This as *mut core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn ProtocolStream_Read(iface: *mut IStream, pv: *mut c_void, cb: ULONG, pcbRead: *mut ULONG) -> HRESULT {
    let This: *mut ProtocolStream = impl_from_IStream(iface);
    let mut read: DWORD = 0;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%p %ld %p)\n", This, pv, cb, pcbRead);

    if (*(*This).buf).file == INVALID_HANDLE_VALUE {
        (*(*This).buf).hres = IInternetProtocolEx_Read((*(*This).buf).protocol, (pv as PBYTE).cast(), cb, &raw mut read);
        hres = (*(*This).buf).hres;
    } else {
        hres = if ReadFile((*(*This).buf).file, pv as PVOID, cb as DWORD, &raw mut read, core::ptr::null_mut()) != 0 {
            S_OK
        } else {
            INET_E_DOWNLOAD_FAILURE
        };
    }

    if !pcbRead.is_null() {
        *pcbRead = read as ULONG;
    }

    if hres == E_PENDING {
        return E_PENDING;
    } else if hres < 0 {
        FIXME!("Read failed: %08lx\n", hres);
    }

    return if read != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn ProtocolStream_Write(
    iface: *mut IStream,
    pv: *const core::ffi::c_void,
    cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    WINE_TRACE!("(%p)->(%p %ld %p)\n", This, pv, cb, pcbWritten);
    return STG_E_ACCESSDENIED;
}

unsafe extern "system" fn ProtocolStream_Seek(iface: *mut IStream, dlibMove: LARGE_INTEGER, dwOrigin: DWORD, plibNewPosition: *mut ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    let mut new_pos: LARGE_INTEGER = core::mem::zeroed();
    let mut method: DWORD = 0;

    TRACE!("(%p)->(%ld %08lx %p)\n", This, dlibMove.QuadPart, dwOrigin, plibNewPosition);

    if (*(*This).buf).file == INVALID_HANDLE_VALUE {
        /* We should probably call protocol handler's Seek. */
        FIXME!("no cache file, not supported\n");
        return E_FAIL;
    }

    match dwOrigin as i32 {
        x if x == STREAM_SEEK_SET as i32 => {
            method = FILE_BEGIN;
        }
        x if x == STREAM_SEEK_CUR as i32 => {
            method = FILE_CURRENT;
        }
        STREAM_SEEK_END => {
            method = FILE_END;
        }
        _ => {
            WARN!("Invalid origin %lx\n", dwOrigin);
            return E_FAIL;
        }
    }

    if SetFilePointerEx((*(*This).buf).file, dlibMove, core::ptr::addr_of_mut!(new_pos), method) == 0 {
        FIXME!("SetFilePointerEx failed: %lu\n", GetLastError());
        return E_FAIL;
    }

    if !plibNewPosition.is_null() {
        (*plibNewPosition).QuadPart = new_pos.QuadPart as ULONGLONG;
    }
    return S_OK;
}
unsafe extern "system" fn ProtocolStream_SetSize(iface: *mut IStream, libNewSize: ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, libNewSize.__bindgen_anon_1.LowPart);
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolStream_CopyTo(
    iface: *mut IStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    let _ = This;
    let _ = pstm;
    let _ = cb;
    let _ = pcbRead;
    let _ = pcbWritten;
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolStream_Commit(iface: *mut IStream, grfCommitFlags: DWORD) -> HRESULT {
    let This: *mut ProtocolStream = impl_from_IStream(iface);
    let _ = grfCommitFlags;
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolStream_Revert(iface: *mut IStream) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    WINE_TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolStream_LockRegion(iface: *mut IStream, libOffset: ULARGE_INTEGER, cb: ULARGE_INTEGER, dwLockType: DWORD) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    WINE_FIXME!("(%p)->(%ld %ld %ld)\n", This, libOffset.u.LowPart, cb.u.LowPart, dwLockType);
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolStream_UnlockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    let This: *mut ProtocolStream = impl_from_IStream(iface);
    TRACE!(
        "(%p)->(%ld %ld %ld)\n",
        This,
        libOffset.__bindgen_anon_1.LowPart,
        cb.__bindgen_anon_1.LowPart,
        dwLockType
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn ProtocolStream_Stat(
    iface: *mut IStream,
    pstatstg: *mut STATSTG,
    dwStatFlag: DWORD,
) -> HRESULT {
    let This: *mut ProtocolStream = impl_from_IStream(iface);

    if pstatstg.is_null() {
        return E_FAIL;
    }

    memset(
        pstatstg as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<STATSTG>(),
    );

    if (dwStatFlag & STATFLAG_NONAME) == 0 && !(*(*This).buf).cache_file.is_null() {
        (*pstatstg).pwcsName = CoTaskMemAlloc(
            ((lstrlenW((*(*This).buf).cache_file as LPCWSTR) + 1 as core::ffi::c_int) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPOLESTR;
        if (*pstatstg).pwcsName.is_null() {
            return STG_E_INSUFFICIENTMEMORY;
        }

        lstrcpyW(
            (*pstatstg).pwcsName as LPWSTR,
            (*(*This).buf).cache_file as LPCWSTR,
        );
    }

    (*pstatstg).type_ = STGTY_STREAM as DWORD;
    if (*(*This).buf).file != INVALID_HANDLE_VALUE {
        GetFileSizeEx(
            (*(*This).buf).file,
            core::ptr::addr_of_mut!((*pstatstg).cbSize) as PLARGE_INTEGER,
        );
        GetFileTime(
            (*(*This).buf).file,
            core::ptr::addr_of_mut!((*pstatstg).ctime),
            core::ptr::addr_of_mut!((*pstatstg).atime),
            core::ptr::addr_of_mut!((*pstatstg).mtime),
        );
        if (*pstatstg).cbSize.QuadPart != 0 {
            (*pstatstg).grfMode = GENERIC_READ as DWORD;
        }
    }

    return S_OK;
}

unsafe extern "system" fn ProtocolStream_Clone(iface: *mut IStream, ppstm: *mut *mut IStream) -> HRESULT {
    let mut This: *mut ProtocolStream = impl_from_IStream(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, ppstm);
    return E_NOTIMPL;
}

unsafe extern "C" fn stgmed_stream_release(obj: *mut stgmed_obj_t) {
    let stream: *mut ProtocolStream = obj as *mut ProtocolStream;
    IStream_Release(core::ptr::addr_of_mut!((*stream).IStream_iface));
}

unsafe extern "C" fn stgmed_stream_fill_stgmed(obj: *mut stgmed_obj_t, stgmed: *mut STGMEDIUM) -> HRESULT {
    let stream: *mut ProtocolStream = obj as *mut ProtocolStream;

    (*stgmed).tymed = TYMED_ISTREAM as DWORD;
    (*stgmed).__bindgen_anon_1.pstm = core::ptr::addr_of_mut!((*stream).IStream_iface);
    (*stgmed).pUnkForRelease = core::ptr::addr_of_mut!((*(*stream).buf).IUnknown_iface);

    return S_OK;
}

unsafe extern "C" fn stgmed_stream_get_result(obj: *mut stgmed_obj_t, bindf: DWORD, result: *mut *mut core::ffi::c_void) -> HRESULT {
    let stream: *mut ProtocolStream = obj as *mut ProtocolStream;
    if (bindf & BINDF_ASYNCHRONOUS as DWORD) == 0
        && (*(*stream).buf).file == INVALID_HANDLE_VALUE
        && (*(*stream).buf).hres != S_FALSE
    {
        return INET_E_DATA_NOT_AVAILABLE;
    }

    IStream_AddRef(core::ptr::addr_of_mut!((*stream).IStream_iface));
    *result = core::ptr::addr_of_mut!((*stream).IStream_iface) as *mut core::ffi::c_void;
    return S_OK;
}

unsafe extern "C" fn create_stgmed_stream(buf: *mut stgmed_buf_t) -> *mut stgmed_obj_t {
    let ret: *mut ProtocolStream = malloc(core::mem::size_of::<ProtocolStream>() as size_t) as *mut ProtocolStream;

    (*ret).stgmed_obj.vtbl = core::ptr::addr_of!(stgmed_stream_vtbl);
    (*ret).IStream_iface.lpVtbl = core::ptr::addr_of!(ProtocolStreamVtbl);
    (*ret).ref_ = 1;

    IUnknown_AddRef(core::ptr::addr_of_mut!((*buf).IUnknown_iface));
    (*ret).buf = buf;

    URLMON_LockModule();

    return core::ptr::addr_of_mut!((*ret).stgmed_obj);
}

unsafe extern "C" fn stgmed_file_release(obj: *mut stgmed_obj_t) {
    let file_obj: *mut stgmed_file_obj_t = obj as *mut stgmed_file_obj_t;

    IUnknown_Release(core::ptr::addr_of_mut!((*(*file_obj).buf).IUnknown_iface));
    free(file_obj as *mut core::ffi::c_void);
}

unsafe extern "C" fn stgmed_file_fill_stgmed(obj: *mut stgmed_obj_t, stgmed: *mut STGMEDIUM) -> HRESULT {
    let mut file_obj: *mut stgmed_file_obj_t = obj as *mut stgmed_file_obj_t;
    if (*(*file_obj).buf).cache_file.is_null() {
        WARN!("cache_file not set\n");
        return INET_E_DATA_NOT_AVAILABLE;
    }
    read_protocol_data((*file_obj).buf);
    (*stgmed).tymed = TYMED_FILE as DWORD;
    (*stgmed).__bindgen_anon_1.lpszFileName = (*(*file_obj).buf).cache_file as LPOLESTR;
    (*stgmed).pUnkForRelease = core::ptr::addr_of_mut!((*(*file_obj).buf).IUnknown_iface);
    return S_OK;
}

unsafe extern "C" fn stgmed_file_get_result(obj: *mut stgmed_obj_t, bindf: DWORD, result: *mut *mut core::ffi::c_void) -> HRESULT {
    return if (bindf & BINDF_ASYNCHRONOUS as DWORD) != 0 { MK_S_ASYNCHRONOUS } else { S_OK };
}

unsafe extern "C" fn create_stgmed_file(buf: *mut stgmed_buf_t) -> *mut stgmed_obj_t {
    let mut ret: *mut stgmed_file_obj_t =
        malloc(core::mem::size_of::<stgmed_file_obj_t>() as usize) as *mut stgmed_file_obj_t;

    (*ret).stgmed_obj.vtbl = core::ptr::addr_of!(stgmed_file_vtbl);

    IUnknown_AddRef(core::ptr::addr_of_mut!((*buf).IUnknown_iface));
    (*ret).buf = buf;

    return core::ptr::addr_of_mut!((*ret).stgmed_obj) as *mut stgmed_obj_t;
}

unsafe extern "C" fn impl_from_IBinding(iface: *mut IBinding) -> *mut Binding {
    return CONTAINING_RECORD!(iface, Binding, IBinding_iface);
}

unsafe extern "system" fn Binding_QueryInterface(iface: *mut IBinding, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IBinding_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IBinding, riid) != false {
        *ppv = &raw mut (*This).IBinding_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IInternetProtocolSink, riid) != false {
        *ppv = &raw mut (*This).IInternetProtocolSink_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IInternetBindInfo, riid) != false {
        *ppv = &raw mut (*This).IInternetBindInfo_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IServiceProvider, riid) != false {
        *ppv = &raw mut (*This).IServiceProvider_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWinInetInfo, riid) != false {
        let mut wininet_info: *mut IWinInetInfo = core::ptr::null_mut();
        let mut hres: HRESULT = 0;

        /* NOTE: This violidates COM rules, but tests prove that we should do it */
        hres = IInternetProtocolEx_QueryInterface(
            &raw mut (*(*This).protocol).IInternetProtocolEx_iface,
            &raw const IID_IWinInetInfo,
            &raw mut wininet_info as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IWinInetInfo_Release(wininet_info);
            *ppv = &raw mut (*This).IWinInetHttpInfo_iface as *mut core::ffi::c_void;
        }
    } else if IsEqualGUID!(&raw const IID_IWinInetHttpInfo, riid) != false {
        let mut http_info: *mut IWinInetHttpInfo = core::ptr::null_mut();
        let mut hres: HRESULT = 0;

        /* NOTE: This violidates COM rules, but tests prove that we should do it */
        hres = IInternetProtocolEx_QueryInterface(
            &raw mut (*(*This).protocol).IInternetProtocolEx_iface,
            &raw const IID_IWinInetHttpInfo,
            &raw mut http_info as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IWinInetHttpInfo_Release(http_info);
            *ppv = &raw mut (*This).IWinInetHttpInfo_iface as *mut core::ffi::c_void;
        }
    }

    if !(*ppv).is_null() {
        IBinding_AddRef(&raw mut (*This).IBinding_iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn Binding_AddRef(iface: *mut IBinding) -> ULONG {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn Binding_Release(mut iface: *mut IBinding) -> ULONG {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    let mut ref_0: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        if !(*This).notif_hwnd.is_null() {
            release_notif_hwnd((*This).notif_hwnd);
        }
        if !(*This).mon.is_null() {
            IMoniker_Release((*This).mon);
        }
        if !(*This).callback.is_null() {
            IBindStatusCallback_Release((*This).callback);
        }
        if !(*This).protocol.is_null() {
            IInternetProtocolEx_Release(&raw mut (*(*This).protocol).IInternetProtocolEx_iface);
        }
        if !(*This).service_provider.is_null() {
            IServiceProvider_Release((*This).service_provider);
        }
        if !(*This).stgmed_buf.is_null() {
            IUnknown_Release(&raw mut (*(*This).stgmed_buf).IUnknown_iface);
        }
        if !(*This).stgmed_obj.is_null() {
            ((*(*(*This).stgmed_obj).vtbl).release)((*This).stgmed_obj);
        }
        if !(*This).obj.is_null() {
            IUnknown_Release((*This).obj);
        }
        if !(*This).bctx.is_null() {
            IBindCtx_Release((*This).bctx);
        }

        ReleaseBindInfo(&raw mut (*This).bindinfo);
        (*(*This).section.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(&raw mut (*This).section);
        SysFreeString((*This).url);
        free(((*This).mime).cast());
        free(((*This).redirect_url).cast());
        free((This).cast());

        URLMON_UnlockModule();
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn Binding_Abort(iface: *mut IBinding) -> HRESULT {
    let This: *mut Binding = impl_from_IBinding(iface);
    let mut hres: HRESULT;

    if ((*This).state & BINDING_ABORTED) != 0 {
        return E_FAIL;
    }

    hres = IInternetProtocolEx_Abort(
        core::ptr::addr_of_mut!((*(*This).protocol).IInternetProtocolEx_iface),
        E_ABORT,
        ERROR_SUCCESS,
    );
    if hres < 0 {
        return hres;
    }

    (*This).state |= BINDING_ABORTED;
    return S_OK;
}

unsafe extern "system" fn Binding_Suspend(iface: *mut IBinding) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn Binding_Resume(iface: *mut IBinding) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn Binding_SetPriority(iface: *mut IBinding, nPriority: LONG) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    FIXME!("(%p)->(%ld)\n", This, nPriority);
    return E_NOTIMPL;
}

unsafe extern "system" fn Binding_GetPriority(iface: *mut IBinding, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut Binding = impl_from_IBinding(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn Binding_GetBindResult(
    iface: *mut IBinding,
    pclsidProtocol: *mut CLSID,
    pdwResult: *mut DWORD,
    pszResult: *mut LPOLESTR,
    pdwReserved: *mut DWORD,
) -> HRESULT {
    let This: *mut Binding = impl_from_IBinding(iface);

    TRACE!(
        "(%p)->(%p %p %p %p)\n",
        This,
        pclsidProtocol,
        pdwResult,
        pszResult,
        pdwReserved
    );

    if pdwResult.is_null() || pszResult.is_null() || !pdwReserved.is_null() {
        return E_INVALIDARG;
    }

    if ((*This).state & BINDING_STOPPED) == 0 {
        *pclsidProtocol = CLSID_NULL;
        *pdwResult = 0;
        *pszResult = core::ptr::null_mut();
        return S_OK;
    }

    *pclsidProtocol = if (*This).hres == S_OK {
        CLSID_NULL
    } else {
        (*This).clsid
    };
    *pdwResult = (*This).hres as DWORD;
    *pszResult = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "C" fn get_bctx_binding(bctx: *mut IBindCtx) -> *mut Binding {
    let mut binding: *mut IBinding = core::ptr::null_mut::<IBinding>();
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hres: HRESULT;

    hres = IBindCtx_GetObjectParam(
        bctx,
        core::ptr::addr_of_mut!(cbinding_contextW) as *mut u16,
        core::ptr::addr_of_mut!(unk),
    );
    if hres < 0 {
        return core::ptr::null_mut::<Binding>();
    }

    hres = IUnknown_QueryInterface(
        unk,
        core::ptr::addr_of!(IID_IBinding),
        core::ptr::addr_of_mut!(binding) as *mut *mut core::ffi::c_void,
    );
    IUnknown_Release(unk);
    if hres < 0 {
        return core::ptr::null_mut::<Binding>();
    }

    if (*binding).lpVtbl != core::ptr::addr_of!(BindingVtbl) {
        return core::ptr::null_mut::<Binding>();
    }
    return impl_from_IBinding(binding);
}

unsafe extern "C" fn impl_from_IInternetProtocolSink(iface: *mut IInternetProtocolSink) -> *mut Binding {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(Binding, IInternetProtocolSink_iface))
        as *mut Binding;
}

unsafe extern "system" fn InternetProtocolSink_QueryInterface(iface: *mut IInternetProtocolSink, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut Binding = impl_from_IInternetProtocolSink(iface);
    return IBinding_QueryInterface(core::ptr::addr_of_mut!((*This).IBinding_iface), riid, ppv);
}

unsafe extern "system" fn InternetProtocolSink_AddRef(iface: *mut IInternetProtocolSink) -> ULONG {
    let mut This: *mut Binding = impl_from_IInternetProtocolSink(iface);
    return IBinding_AddRef(core::ptr::addr_of_mut!((*This).IBinding_iface));
}
unsafe extern "system" fn InternetProtocolSink_Release(iface: *mut IInternetProtocolSink) -> ULONG {
    let mut This: *mut Binding = impl_from_IInternetProtocolSink(iface);
    return IBinding_Release(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn InternetProtocolSink_Switch(iface: *mut IInternetProtocolSink, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let This: *mut Binding = impl_from_IInternetProtocolSink(iface);

    WARN!("(%p)->(%p)\n", This, pProtocolData);

    return E_FAIL;
}

unsafe extern "C" fn on_progress(
    This: *mut Binding,
    progress: ULONG,
    progress_max: ULONG,
    status_code: ULONG,
    status_text: LPCWSTR,
) {
    IBindStatusCallback_OnProgress((*This).callback, progress, progress_max, status_code, status_text);
}

unsafe extern "system" fn InternetProtocolSink_ReportProgress(iface: *mut IInternetProtocolSink, ulStatusCode: ULONG, szStatusText: LPCWSTR) -> HRESULT {
    let mut This: *mut Binding = impl_from_IInternetProtocolSink(iface);

    TRACE!("(%p)->(%s %s)\n", This, debugstr_bindstatus(ulStatusCode), debugstr_w(szStatusText));

    match ulStatusCode {
        BINDSTATUS_FINDINGRESOURCE => {
            on_progress(This, 0 as ULONG, 0 as ULONG, BINDSTATUS_FINDINGRESOURCE as ULONG, szStatusText);
        }
        BINDSTATUS_CONNECTING => {
            on_progress(This, 0 as ULONG, 0 as ULONG, BINDSTATUS_CONNECTING as ULONG, szStatusText);
        }
        BINDSTATUS_REDIRECTING => {
            free((*This).redirect_url as *mut core::ffi::c_void);
            (*This).redirect_url = wcsdup(szStatusText as *const wchar_t) as LPWSTR;
            on_progress(This, 0 as ULONG, 0 as ULONG, BINDSTATUS_REDIRECTING as ULONG, szStatusText);
        }
        BINDSTATUS_BEGINDOWNLOADDATA => {
        }
        BINDSTATUS_SENDINGREQUEST => {
            on_progress(This, 0 as ULONG, 0 as ULONG, BINDSTATUS_SENDINGREQUEST as ULONG, szStatusText);
        }
        BINDSTATUS_PROTOCOLCLASSID => {
            CLSIDFromString(szStatusText as LPCOLESTR, core::ptr::addr_of_mut!((*This).clsid));
        }
        BINDSTATUS_MIMETYPEAVAILABLE | BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE => {
            mime_available(This, szStatusText);
        }
        BINDSTATUS_CACHEFILENAMEAVAILABLE => {
            cache_file_available(This, szStatusText as *const WCHAR);
        }
        BINDSTATUS_DECODING => {
            IBindStatusCallback_OnProgress((*This).callback, 0 as ULONG, 0 as ULONG, BINDSTATUS_DECODING as ULONG, szStatusText);
        }
        BINDSTATUS_LOADINGMIMEHANDLER => {
            on_progress(This, 0 as ULONG, 0 as ULONG, BINDSTATUS_LOADINGMIMEHANDLER as ULONG, szStatusText);
        }
        BINDSTATUS_DIRECTBIND => {
            (*This).report_mime = FALSE as BOOL;
        }
        BINDSTATUS_ACCEPTRANGES => {
        }
        _ => {
            FIXME!("Unhandled status code %ld\n", ulStatusCode);
            return E_NOTIMPL;
        }
    };

    return S_OK;
}

unsafe extern "C" fn report_data(This: *mut Binding, bscf: DWORD, progress: ULONG, progress_max: ULONG) {
    let mut formatetc: FORMATETC = tagFORMATETC {
        cfFormat: 0 as CLIPFORMAT,
        ptd: core::ptr::null_mut::<DVTARGETDEVICE>(),
        dwAspect: 1 as DWORD,
        lindex: -(1 as LONG) as LONG,
        tymed: TYMED_ISTREAM as DWORD,
    };
    let mut sent_begindownloaddata: BOOL = FALSE as BOOL;

    if ((*This).download_state as c_uint) == (END_DOWNLOAD as c_uint)
        || (((*This).state & (BINDING_ABORTED as DWORD)) != 0)
    {
        read_protocol_data((*This).stgmed_buf);
        return;
    }

    if ((*This).state & (BINDING_STOPPED as DWORD)) != 0 {
        return;
    }

    if (*(*This).stgmed_buf).file != (INVALID_HANDLE_VALUE as HANDLE) {
        read_protocol_data((*This).stgmed_buf);
    }

    if ((*This).download_state as c_uint) == (BEFORE_DOWNLOAD as c_uint) {
        (*This).download_state = DOWNLOADING as _;
        sent_begindownloaddata = TRUE as BOOL;
        IBindStatusCallback_OnProgress(
            (*This).callback,
            progress,
            progress_max,
            BINDSTATUS_BEGINDOWNLOADDATA as ULONG,
            (*This).url as LPCWSTR,
        );

        if !(*(*This).stgmed_buf).cache_file.is_null() {
            IBindStatusCallback_OnProgress(
                (*This).callback,
                progress,
                progress_max,
                BINDSTATUS_CACHEFILENAMEAVAILABLE as ULONG,
                (*(*This).stgmed_buf).cache_file as LPCWSTR,
            );
        }
    }

    if (*(*This).stgmed_buf).hres == (S_FALSE as HRESULT)
        || ((bscf & (BSCF_LASTDATANOTIFICATION as DWORD)) != 0)
    {
        (*This).download_state = END_DOWNLOAD as _;
        IBindStatusCallback_OnProgress(
            (*This).callback,
            progress,
            progress_max,
            BINDSTATUS_ENDDOWNLOADDATA as ULONG,
            (*This).url as LPCWSTR,
        );
    } else if sent_begindownloaddata == 0 {
        IBindStatusCallback_OnProgress(
            (*This).callback,
            progress,
            progress_max,
            BINDSTATUS_DOWNLOADINGDATA as ULONG,
            (*This).url as LPCWSTR,
        );
    }

    if ((*This).state & ((BINDING_STOPPED | BINDING_ABORTED) as DWORD)) != 0 {
        return;
    }

    if (*This).to_object != 0 {
        if ((*This).state & (BINDING_OBJAVAIL as DWORD)) == 0 {
            IBinding_AddRef(core::ptr::addr_of_mut!((*This).IBinding_iface));
            create_object(This);
            IBinding_Release(core::ptr::addr_of_mut!((*This).IBinding_iface));
        }
    } else {
        let mut stgmed: STGMEDIUM = tagSTGMEDIUM {
            tymed: 0,
            __bindgen_anon_1: tagSTGMEDIUM__bindgen_ty_1 { hBitmap: core::ptr::null_mut::<HBITMAP__>(),
            },
            pUnkForRelease: core::ptr::null_mut::<IUnknown>(),
        };
        let mut hres: HRESULT = 0;

        if ((*This).state & (BINDING_LOCKED as DWORD)) == 0 {
            hres = IInternetProtocolEx_LockRequest(
                core::ptr::addr_of_mut!((*(*This).protocol).IInternetProtocolEx_iface),
                0 as DWORD,
            );
            if hres >= (0 as HRESULT) {
                (*This).state |= BINDING_LOCKED as DWORD;
            }
        }

        hres = ((*(*(*This).stgmed_obj).vtbl).fill_stgmed)(
            (*This).stgmed_obj,
            core::ptr::addr_of_mut!(stgmed),
        );
        if hres < (0 as HRESULT) {
            stop_binding(This, hres, core::ptr::null::<WCHAR>());
            return;
        }

        formatetc.tymed = stgmed.tymed;
        formatetc.cfFormat = (*This).clipboard_format as CLIPFORMAT;

        hres = IBindStatusCallback_OnDataAvailable(
            (*This).callback,
            bscf,
            progress as DWORD,
            core::ptr::addr_of_mut!(formatetc),
            core::ptr::addr_of_mut!(stgmed),
        );
        if hres != (S_OK as HRESULT) {
            if ((*This).download_state as c_uint) != (END_DOWNLOAD as c_uint) {
                (*This).download_state = END_DOWNLOAD as _;
                IBindStatusCallback_OnProgress(
                    (*This).callback,
                    progress,
                    progress_max,
                    BINDSTATUS_ENDDOWNLOADDATA as ULONG,
                    (*This).url as LPCWSTR,
                );
            }

            WARN!("OnDataAvailable returned %lx\n", hres);
            stop_binding(This, hres, core::ptr::null::<WCHAR>());
            return;
        }

        if ((*This).download_state as c_uint) == (END_DOWNLOAD as c_uint) {
            stop_binding(This, S_OK as HRESULT, core::ptr::null::<WCHAR>());
        }
    }
}
unsafe extern "system" fn InternetProtocolSink_ReportData(
    iface: *mut IInternetProtocolSink,
    grfBSCF: DWORD,
    ulProgress: ULONG,
    ulProgressMax: ULONG,
) -> HRESULT {
    let mut This: *mut Binding = impl_from_IInternetProtocolSink(iface);
    WINE_TRACE!("(%p)->(%ld %lu %lu)\n", This, grfBSCF, ulProgress, ulProgressMax);
    report_data(This, grfBSCF, ulProgress, ulProgressMax);
    return S_OK;
}
unsafe extern "system" fn InternetProtocolSink_ReportResult(
    mut iface: *mut IInternetProtocolSink,
    mut hrResult: HRESULT,
    mut dwError: DWORD,
    mut szResult: LPCWSTR,
) -> HRESULT {
    let mut This: *mut Binding = impl_from_IInternetProtocolSink(iface);
    WINE_TRACE!("(%p)->(%08lx %ld %s)\n", This, hrResult, dwError, debugstr_w(szResult as *const WCHAR));
    stop_binding(This, hrResult, szResult);
    IInternetProtocolEx_Terminate(
        &raw mut (*(*This).protocol).IInternetProtocolEx_iface,
        0,
    );
    return S_OK;
}

unsafe extern "C" fn impl_from_IInternetBindInfo(iface: *mut IInternetBindInfo) -> *mut Binding {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(Binding, IInternetBindInfo_iface)) as *mut Binding;
}

unsafe extern "system" fn InternetBindInfo_QueryInterface(
    iface: *mut IInternetBindInfo,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut Binding = impl_from_IInternetBindInfo(iface);
    return IBinding_QueryInterface(core::ptr::addr_of_mut!((*This).IBinding_iface), riid, ppv);
}

unsafe extern "system" fn InternetBindInfo_AddRef(iface: *mut IInternetBindInfo) -> ULONG {
    let This: *mut Binding = impl_from_IInternetBindInfo(iface);
    return IBinding_AddRef(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn InternetBindInfo_Release(iface: *mut IInternetBindInfo) -> ULONG {
    let This: *mut Binding = impl_from_IInternetBindInfo(iface);
    return IBinding_Release(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn InternetBindInfo_GetBindInfo(iface: *mut IInternetBindInfo, grfBINDF: *mut DWORD, pbindinfo: *mut BINDINFO) -> HRESULT {
    let mut This: *mut Binding = impl_from_IInternetBindInfo(iface);
    TRACE!("(%p)->(%p %p)\n", This, grfBINDF, pbindinfo);
    *grfBINDF = (*This).bindf;
    return CopyBindInfo(core::ptr::addr_of_mut!((*This).bindinfo), pbindinfo);
}
unsafe extern "system" fn InternetBindInfo_GetBindString(
    mut iface: *mut IInternetBindInfo,
    mut ulStringType: ULONG,
    mut ppwzStr: *mut LPOLESTR,
    mut cEl: ULONG,
    mut pcElFetched: *mut ULONG,
) -> HRESULT {
    let mut This: *mut Binding = impl_from_IInternetBindInfo(iface);
    WINE_TRACE!("(%p)->(%ld %p %ld %p)\n", This, ulStringType, ppwzStr, cEl, pcElFetched);
    match ulStringType {
        BINDSTRING_ACCEPT_MIMES => {
            if ppwzStr.is_null() || pcElFetched.is_null() {
                return E_INVALIDARG;
            }
            *ppwzStr.offset(0 as isize) =
                CoTaskMemAlloc((core::mem::size_of_val(&[0x002Au16, 0x002F, 0x002A, 0x0000])) as SIZE_T)
                    as LPOLESTR;
            memcpy(
                *ppwzStr.offset(0 as isize) as *mut ::core::ffi::c_void,
                RUSTCONV_WSTR_7976BA3DA815.as_ptr() as *const ::core::ffi::c_void,
                core::mem::size_of_val(&[0x002Au16, 0x002F, 0x002A, 0x0000]) as usize,
            );
            *pcElFetched = 1 as ULONG;
            return S_OK;
        }
        BINDSTRING_USER_AGENT => {
            let mut bindinfo: *mut IInternetBindInfo = ::core::ptr::null_mut::<IInternetBindInfo>();
            let mut hres: HRESULT = 0;
            hres = IBindStatusCallback_QueryInterface(
                (*This).callback,
                &raw const IID_IInternetBindInfo,
                &raw mut bindinfo as *mut *mut ::core::ffi::c_void,
            );
            if hres < 0 as HRESULT {
                return hres;
            }
            hres = IInternetBindInfo_GetBindString(bindinfo, ulStringType, ppwzStr, cEl, pcElFetched);
            IInternetBindInfo_Release(bindinfo);
            return hres;
        }
        BINDSTRING_URL => {
            let mut size: DWORD = (SysStringLen((*This).url as BSTR)
                .wrapping_add(1 as UINT) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as DWORD;
            if ppwzStr.is_null() || pcElFetched.is_null() {
                return E_INVALIDARG;
            }
            *ppwzStr = CoTaskMemAlloc(size as SIZE_T) as LPOLESTR;
            memcpy(
                *ppwzStr as *mut ::core::ffi::c_void,
                (*This).url as *const ::core::ffi::c_void,
                size as usize,
            );
            *pcElFetched = 1 as ULONG;
            return S_OK;
        }
        _ => {}
    }
    WINE_FIXME!("not supported string type %ld\n", ulStringType);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IWinInetHttpInfo(iface: *mut IWinInetHttpInfo) -> *mut Binding {
    return CONTAINING_RECORD!(iface, Binding, IWinInetHttpInfo_iface);
}

unsafe extern "system" fn WinInetHttpInfo_QueryInterface(iface: *mut IWinInetHttpInfo, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut Binding = impl_from_IWinInetHttpInfo(iface);
    return IBinding_QueryInterface(core::ptr::addr_of_mut!((*This).IBinding_iface), riid, ppv);
}
unsafe extern "system" fn WinInetHttpInfo_AddRef(iface: *mut IWinInetHttpInfo) -> ULONG {
    let mut This: *mut Binding = impl_from_IWinInetHttpInfo(iface);
    return IBinding_AddRef(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn WinInetHttpInfo_Release(iface: *mut IWinInetHttpInfo) -> ULONG {
    let mut This: *mut Binding = impl_from_IWinInetHttpInfo(iface);
    return IBinding_Release(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn WinInetHttpInfo_QueryOption(
    iface: *mut IWinInetHttpInfo,
    dwOption: DWORD,
    pBuffer: *mut core::ffi::c_void,
    pcbBuffer: *mut DWORD,
) -> HRESULT {
    let mut This: *mut Binding = impl_from_IWinInetHttpInfo(iface);
    let mut wininet_info: *mut IWinInetInfo = core::ptr::null_mut::<IWinInetInfo>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%lx %p %p)\n", This, dwOption, pBuffer, pcbBuffer);
    hres = IInternetProtocolEx_QueryInterface(
        &raw mut (*(*This).protocol).IInternetProtocolEx_iface,
        &raw const IID_IWinInetInfo,
        &raw mut wininet_info as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return E_FAIL;
    }
    hres = IWinInetInfo_QueryOption(wininet_info, dwOption, pBuffer as LPVOID, pcbBuffer);
    IWinInetInfo_Release(wininet_info);
    return hres;
}
unsafe extern "system" fn WinInetHttpInfo_QueryInfo(
    mut iface: *mut IWinInetHttpInfo,
    mut dwOption: DWORD,
    mut pBuffer: *mut ::core::ffi::c_void,
    mut pcbBuffer: *mut DWORD,
    mut pdwFlags: *mut DWORD,
    mut pdwReserved: *mut DWORD,
) -> HRESULT {
    let mut This: *mut Binding = impl_from_IWinInetHttpInfo(iface);
    let mut http_info: *mut IWinInetHttpInfo = ::core::ptr::null_mut::<IWinInetHttpInfo>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%lx %p %p %p %p)\n", This, dwOption, pBuffer, pcbBuffer, pdwFlags, pdwReserved);
    hres = IInternetProtocolEx_QueryInterface(
        &raw mut (*(*This).protocol).IInternetProtocolEx_iface,
        &raw const IID_IWinInetHttpInfo,
        &raw mut http_info as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 as HRESULT {
        return E_FAIL;
    }
    hres = IWinInetHttpInfo_QueryInfo(
        http_info,
        dwOption,
        pBuffer as LPVOID,
        pcbBuffer,
        pdwFlags,
        pdwReserved,
    );
    IWinInetHttpInfo_Release(http_info);
    return hres;
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut Binding {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(Binding, IServiceProvider_iface)) as *mut Binding;
}

unsafe extern "system" fn ServiceProvider_QueryInterface(
    iface: *mut IServiceProvider,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut Binding = impl_from_IServiceProvider(iface);
    return IBinding_QueryInterface(core::ptr::addr_of_mut!((*This).IBinding_iface), riid, ppv);
}

unsafe extern "system" fn ServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut Binding = impl_from_IServiceProvider(iface);
    return IBinding_AddRef(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn ServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let mut This: *mut Binding = impl_from_IServiceProvider(iface);
    return IBinding_Release(core::ptr::addr_of_mut!((*This).IBinding_iface));
}

unsafe extern "system" fn ServiceProvider_QueryService(iface: *mut IServiceProvider, guidService: REFGUID, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut Binding = impl_from_IServiceProvider(iface);
    let mut hres: HRESULT;

    if !(*This).service_provider.is_null() {
        hres = IServiceProvider_QueryService((*This).service_provider, guidService, riid, ppv);
        if hres >= 0 {
            return hres;
        }
    }

    WARN!("unknown service %s\n", debugstr_guid(guidService));
    return E_NOINTERFACE;
}

unsafe extern "C" fn get_callback(pbc: *mut IBindCtx, callback: *mut *mut IBindStatusCallback) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = IBindCtx_GetObjectParam(pbc, core::ptr::addr_of_mut!(bscb_holderW) as LPWSTR, &mut unk);
    if hres < 0 {
        return create_default_callback(callback);
    }
    hres = IUnknown_QueryInterface(
        unk,
        core::ptr::addr_of!(IID_IBindStatusCallback),
        callback as *mut *mut core::ffi::c_void,
    );
    IUnknown_Release(unk);
    return hres;
}

unsafe extern "C" fn is_urlmon_protocol(uri: *mut IUri) -> BOOL {
    let mut scheme: DWORD = 0;
    let mut hres: HRESULT = 0;

    hres = IUri_GetScheme(uri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    match (scheme) as i32 {
        URL_SCHEME_FILE
        | URL_SCHEME_FTP
        | URL_SCHEME_GOPHER
        | URL_SCHEME_HTTP
        | URL_SCHEME_HTTPS
        | URL_SCHEME_MK => {
            return (TRUE) as BOOL;
        }
        _ => {}
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn Binding_Create(mut mon: *mut IMoniker, mut binding_ctx: *mut Binding, mut uri: *mut IUri, mut pbc: *mut IBindCtx, mut to_obj: BOOL, riid: *const IID, mut binding: *mut *mut Binding) -> HRESULT {
    let mut ret: *mut Binding = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    URLMON_LockModule();

    ret = calloc((1 as size_t) as _, (core::mem::size_of::<Binding>() as size_t) as _) as *mut Binding;

    (*ret).IBinding_iface.lpVtbl = &raw const BindingVtbl;
    (*ret).IInternetProtocolSink_iface.lpVtbl = &raw const InternetProtocolSinkVtbl;
    (*ret).IInternetBindInfo_iface.lpVtbl = &raw const InternetBindInfoVtbl;
    (*ret).IWinInetHttpInfo_iface.lpVtbl = &raw const WinInetHttpInfoVtbl;
    (*ret).IServiceProvider_iface.lpVtbl = &raw const ServiceProviderVtbl;

    (*ret).ref_ = 1 as LONG;

    (*ret).to_object = to_obj;
    (*ret).iid = *riid;
    (*ret).notif_hwnd = get_notif_hwnd();
    (*ret).report_mime = (binding_ctx.is_null()) as i32 as BOOL;
    (*ret).download_state = BEFORE_DOWNLOAD as _;

    if to_obj != 0 {
        IBindCtx_AddRef(pbc);
        (*ret).bctx = pbc;
    }

    if !mon.is_null() {
        IMoniker_AddRef(mon);
        (*ret).mon = mon;
    }

    (*ret).bindinfo.cbSize = core::mem::size_of::<BINDINFO>() as ULONG;

    InitializeCriticalSectionEx(&raw mut (*ret).section, 0 as DWORD, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD);
    (*(*ret).section.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = concat!(file!(), ": Binding.section\0").as_ptr() as DWORD_PTR;

    hres = get_callback(pbc, &raw mut (*ret).callback);
    if hres < 0 as HRESULT {
        WARN!("Could not get IBindStatusCallback\n");
        IBinding_Release(&raw mut (*ret).IBinding_iface);
        return hres;
    }

    IBindStatusCallback_QueryInterface(
        (*ret).callback,
        &raw const IID_IServiceProvider,
        &raw mut (*ret).service_provider as *mut *mut core::ffi::c_void,
    );

    if !binding_ctx.is_null() {
        (*ret).protocol = (*binding_ctx).protocol;
        IInternetProtocolEx_AddRef(&raw mut (*(*ret).protocol).IInternetProtocolEx_iface);
    } else {
        hres = create_binding_protocol(&raw mut (*ret).protocol);
        if hres < 0 as HRESULT {
            WARN!("Could not get protocol handler\n");
            IBinding_Release(&raw mut (*ret).IBinding_iface);
            return hres;
        }
    }

    hres = IBindStatusCallback_GetBindInfo((*ret).callback, &raw mut (*ret).bindf, &raw mut (*ret).bindinfo);
    if hres < 0 as HRESULT {
        WARN!("GetBindInfo failed: %08lx\n", hres);
        IBinding_Release(&raw mut (*ret).IBinding_iface);
        return hres;
    }

    dump_BINDINFO(&raw mut (*ret).bindinfo);

    (*ret).bindf |= BINDF_FROMURLMON as DWORD;
    if to_obj != 0 {
        (*ret).bindinfo.dwOptions |= 0x100000 as DWORD;
    }

    if ((*ret).bindf & (BINDF_ASYNCHRONOUS as DWORD)) == 0 || ((*ret).bindf & (BINDF_PULLDATA as DWORD)) == 0 {
        (*ret).bindf |= BINDF_NEEDFILE as DWORD;
        (*ret).use_cache_file = TRUE as BOOL;
    } else if is_urlmon_protocol(uri) == 0 {
        (*ret).bindf |= BINDF_NEEDFILE as DWORD;
    }

    hres = IUri_GetDisplayUri(uri, &raw mut (*ret).url);
    if hres < 0 as HRESULT {
        IBinding_Release(&raw mut (*ret).IBinding_iface);
        return hres;
    }

    if !binding_ctx.is_null() {
        (*ret).stgmed_buf = (*binding_ctx).stgmed_buf;
        IUnknown_AddRef(&raw mut (*(*ret).stgmed_buf).IUnknown_iface);
        (*ret).clipboard_format = (*binding_ctx).clipboard_format;
    } else {
        (*ret).stgmed_buf = create_stgmed_buf(&raw mut (*(*ret).protocol).IInternetProtocolEx_iface);
    }

    if to_obj != 0 {
        (*ret).stgmed_obj = core::ptr::null_mut();
    } else if IsEqualGUID!(&raw const IID_IStream, riid) != false {
        (*ret).stgmed_obj = create_stgmed_stream((*ret).stgmed_buf);
    } else if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        (*ret).bindf |= BINDF_NEEDFILE as DWORD;
        (*ret).stgmed_obj = create_stgmed_file((*ret).stgmed_buf);
    } else {
        IBinding_Release(&raw mut (*ret).IBinding_iface);
        return E_NOTIMPL as HRESULT;
    }

    *binding = ret;
    return S_OK as HRESULT;
}

unsafe extern "C" fn start_binding(mut mon: *mut IMoniker, mut binding_ctx: *mut Binding, mut uri: *mut IUri, mut pbc: *mut IBindCtx, mut to_obj: BOOL, riid: REFIID, mut ret: *mut *mut Binding) -> HRESULT {
    let mut binding: *mut Binding = core::ptr::null_mut::<Binding>();
    let mut hres: HRESULT = 0;
    let mut msg: MSG = core::mem::zeroed::<MSG>();

    hres = Binding_Create(mon, binding_ctx, uri, pbc, to_obj, riid, &raw mut binding);
    if hres < 0 as HRESULT {
        return hres;
    }

    hres = IBindStatusCallback_OnStartBinding((*binding).callback, 0 as DWORD, &raw mut (*binding).IBinding_iface);
    if hres < 0 as HRESULT {
        WARN!("OnStartBinding failed: %08lx\n", hres);
        if hres != E_ABORT as HRESULT && hres != E_NOTIMPL as HRESULT {
            hres = INET_E_DOWNLOAD_FAILURE as HRESULT;
        }

        stop_binding(binding, hres, core::ptr::null::<WCHAR>());
        IBinding_Release(&raw mut (*binding).IBinding_iface);
        return hres;
    }

    if !binding_ctx.is_null() {
        set_binding_sink(
            (*binding).protocol,
            &raw mut (*binding).IInternetProtocolSink_iface,
            &raw mut (*binding).IInternetBindInfo_iface,
        );
        if !(*binding_ctx).redirect_url.is_null() {
            IBindStatusCallback_OnProgress(
                (*binding).callback,
                0 as ULONG,
                0 as ULONG,
                BINDSTATUS_REDIRECTING as ULONG,
                (*binding_ctx).redirect_url as LPCWSTR,
            );
        }
        report_data(
            binding,
            (BSCF_FIRSTDATANOTIFICATION as DWORD
                | (if (*binding_ctx).download_state as u32 == END_DOWNLOAD as u32 {
                    BSCF_LASTDATANOTIFICATION as DWORD
                } else {
                    0 as DWORD
                })) as DWORD,
            0 as ULONG,
            0 as ULONG,
        );
    } else {
        hres = IInternetProtocolEx_StartEx(
            &raw mut (*(*binding).protocol).IInternetProtocolEx_iface,
            uri,
            &raw mut (*binding).IInternetProtocolSink_iface,
            &raw mut (*binding).IInternetBindInfo_iface,
            (PI_APARTMENTTHREADED as DWORD | PI_MIMEVERIFICATION as DWORD) as DWORD,
            (0 as HANDLE).cast(),
        );

        if (hres < 0 as HRESULT) && hres != E_PENDING as HRESULT {
            stop_binding(binding, hres, core::ptr::null::<WCHAR>());
            IBinding_Release(&raw mut (*binding).IBinding_iface);

            return hres;
        }
    }

    while ((*binding).bindf & (BINDF_ASYNCHRONOUS as DWORD) == 0)
        && ((*binding).state & (BINDING_STOPPED as DWORD) == 0)
    {
        MsgWaitForMultipleObjects(
            0 as DWORD,
            core::ptr::null_mut::<HANDLE>(),
            FALSE as BOOL,
            5000 as DWORD,
            QS_POSTMESSAGE as DWORD,
        );
        while PeekMessageW(
            &raw mut msg,
            (*binding).notif_hwnd,
            WM_USER as UINT,
            (WM_USER + 117) as UINT,
            (PM_REMOVE | PM_NOYIELD) as UINT,
        ) != 0
        {
            TranslateMessage(&raw mut msg);
            DispatchMessageW(&raw mut msg);
        }
    }

    *ret = binding;
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn bind_to_storage(uri: *mut IUri, pbc: *mut IBindCtx, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut binding: *mut Binding = core::ptr::null_mut();
    let mut binding_ctx: *mut Binding = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    binding_ctx = get_bctx_binding(pbc);

    hres = start_binding(core::ptr::null_mut(), binding_ctx, uri, pbc, (FALSE) as BOOL, riid, core::ptr::addr_of_mut!(binding));
    if !binding_ctx.is_null() {
        IBinding_Release(core::ptr::addr_of_mut!((*binding_ctx).IBinding_iface));
    }
    if hres < 0 {
        return hres;
    }

    if (*binding).hres == S_OK && (*binding).download_state != BEFORE_DOWNLOAD /* FIXME */ {
        if ((*binding).state & BINDING_STOPPED) != 0 && ((*binding).state & BINDING_LOCKED) != 0 {
            IInternetProtocolEx_UnlockRequest(core::ptr::addr_of_mut!((*(*binding).protocol).IInternetProtocolEx_iface));
        }

        hres = ((*(*(*binding).stgmed_obj).vtbl).get_result)((*binding).stgmed_obj, (*binding).bindf, ppv);
    } else if ((*binding).bindf & BINDF_ASYNCHRONOUS) != 0 {
        hres = MK_S_ASYNCHRONOUS;
    } else {
        hres = if (*binding).hres < 0 { (*binding).hres } else { S_OK };
    }

    IBinding_Release(core::ptr::addr_of_mut!((*binding).IBinding_iface));

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn bind_to_object(mon: *mut IMoniker, uri: *mut IUri, pbc: *mut IBindCtx, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut binding: *mut Binding = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    *ppv = core::ptr::null_mut();
    hres = start_binding(mon, core::ptr::null_mut(), uri, pbc, (TRUE) as BOOL, riid, core::ptr::addr_of_mut!(binding));
    if hres < 0 {
        return hres;
    }
    if (*binding).hres != S_OK {
        hres = if (*binding).hres >= 0 {
            S_OK
        } else {
            (*binding).hres
        };
    } else if (*binding).bindf & BINDF_ASYNCHRONOUS != 0 {
        hres = MK_S_ASYNCHRONOUS;
    } else {
        *ppv = (*binding).obj as *mut core::ffi::c_void;
        IUnknown_AddRef((*binding).obj);
        hres = S_OK;
    }
    IBinding_Release(core::ptr::addr_of_mut!((*binding).IBinding_iface));
    return hres;
}

// COM vtable tables — generated from binding.c by vtbl_gen.py
/// binding.c:388 `static const IUnknownVtbl StgMedUnkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static StgMedUnkVtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(StgMedUnk_QueryInterface),
    AddRef: Some(StgMedUnk_AddRef),
    Release: Some(StgMedUnk_Release),
};

/// binding.c:642 `static const IStreamVtbl ProtocolStreamVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ProtocolStreamVtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(ProtocolStream_QueryInterface),
    AddRef: Some(ProtocolStream_AddRef),
    Release: Some(ProtocolStream_Release),
    Read: Some(ProtocolStream_Read),
    Write: Some(ProtocolStream_Write),
    Seek: Some(ProtocolStream_Seek),
    SetSize: Some(ProtocolStream_SetSize),
    CopyTo: Some(ProtocolStream_CopyTo),
    Commit: Some(ProtocolStream_Commit),
    Revert: Some(ProtocolStream_Revert),
    LockRegion: Some(ProtocolStream_LockRegion),
    UnlockRegion: Some(ProtocolStream_UnlockRegion),
    Stat: Some(ProtocolStream_Stat),
    Clone: Some(ProtocolStream_Clone),
};

/// binding.c:949 `static const IBindingVtbl BindingVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindingVtbl: IBindingVtbl = IBindingVtbl {
    QueryInterface: Some(Binding_QueryInterface),
    AddRef: Some(Binding_AddRef),
    Release: Some(Binding_Release),
    Abort: Some(Binding_Abort),
    Suspend: Some(Binding_Suspend),
    Resume: Some(Binding_Resume),
    SetPriority: Some(Binding_SetPriority),
    GetPriority: Some(Binding_GetPriority),
    GetBindResult: Some(Binding_GetBindResult),
};

/// binding.c:1184 `static const IInternetProtocolSinkVtbl InternetProtocolSinkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetProtocolSinkVtbl: IInternetProtocolSinkVtbl = IInternetProtocolSinkVtbl {
    QueryInterface: Some(InternetProtocolSink_QueryInterface),
    AddRef: Some(InternetProtocolSink_AddRef),
    Release: Some(InternetProtocolSink_Release),
    Switch: Some(InternetProtocolSink_Switch),
    ReportProgress: Some(InternetProtocolSink_ReportProgress),
    ReportData: Some(InternetProtocolSink_ReportData),
    ReportResult: Some(InternetProtocolSink_ReportResult),
};

/// binding.c:1278 `static const IInternetBindInfoVtbl InternetBindInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetBindInfoVtbl: IInternetBindInfoVtbl = IInternetBindInfoVtbl {
    QueryInterface: Some(InternetBindInfo_QueryInterface),
    AddRef: Some(InternetBindInfo_AddRef),
    Release: Some(InternetBindInfo_Release),
    GetBindInfo: Some(InternetBindInfo_GetBindInfo),
    GetBindString: Some(InternetBindInfo_GetBindString),
};

/// binding.c:1347 `static const IWinInetHttpInfoVtbl WinInetHttpInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WinInetHttpInfoVtbl: IWinInetHttpInfoVtbl = IWinInetHttpInfoVtbl {
    QueryInterface: Some(WinInetHttpInfo_QueryInterface),
    AddRef: Some(WinInetHttpInfo_AddRef),
    Release: Some(WinInetHttpInfo_Release),
    QueryOption: Some(WinInetHttpInfo_QueryOption),
    QueryInfo: Some(WinInetHttpInfo_QueryInfo),
};

/// binding.c:1398 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(ServiceProvider_QueryInterface),
    AddRef: Some(ServiceProvider_AddRef),
    Release: Some(ServiceProvider_Release),
    QueryService: Some(ServiceProvider_QueryService),
};
