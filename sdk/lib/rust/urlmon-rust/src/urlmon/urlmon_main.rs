// Translation of dll/win32/urlmon/urlmon_main.c (the TU lib.rs declares as `urlmon_main`).
// The whole TU: DllMain and the per-thread tls_data_t list, the protocol/manager class
// factories DllGetClassObject hands out, the BINDINFO/STGMEDIUM helpers, and the exported
// stubs. The rpcproxy half (URLMON_DllMain & co., hProxyDll) stays C: it is the
// widl-generated proxy.dlldata.c, compiled with ENTRY_PREFIX=URLMON_.
use crate::prelude::*;
use crate::urlmon::bindprot::unregister_notif_wnd_class;
use crate::urlmon::file::FileProtocol_Construct;
use crate::urlmon::ftp::FtpProtocol_Construct;
use crate::urlmon::gopher::GopherProtocol_Construct;
use crate::urlmon::http::{HttpProtocol_Construct, HttpSProtocol_Construct};
use crate::urlmon::mimefilter::MimeFilter_Construct;
use crate::urlmon::mk::MkProtocol_Construct;
use crate::urlmon::protocol::get_internet_session;
use crate::urlmon::sec_mgr::{SecManagerImpl_Construct, ZoneMgrImpl_Construct};
use crate::urlmon::session::{free_session, register_namespace};
use crate::urlmon::umon::StdURLMoniker_Construct;
use crate::urlmon::uri::Uri_Construct;

extern "C" {
    // libwine's sprintf into its own rotating debug buffer (wine/debug.h).
    fn wine_dbg_sprintf(format: *const c_char, ...) -> *const c_char;
}

extern "system" {
    fn TlsAlloc() -> DWORD;
    fn TlsFree(index: DWORD) -> BOOL;
    fn TlsGetValue(index: DWORD) -> LPVOID;
    fn TlsSetValue(index: DWORD, value: LPVOID) -> BOOL;
    // proxy.dlldata.c, compiled with ENTRY_PREFIX=URLMON_ (rpcproxy.h's DLLMAIN_ENTRY & co.).
    fn URLMON_DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL;
    fn URLMON_DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT;
    fn URLMON_DllRegisterServer() -> HRESULT;
    fn URLMON_DllUnregisterServer() -> HRESULT;
}

// winbase.h / winnt.h / winerror.h values the island does not carry.
const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF;
const DLL_PROCESS_DETACH: DWORD = 0;
const DLL_PROCESS_ATTACH: DWORD = 1;
const DLL_THREAD_DETACH: DWORD = 3;
const CLASS_E_CLASSNOTAVAILABLE: HRESULT = 0x8004_0111u32 as HRESULT;

#[no_mangle]
pub static mut URLMON_refCount: LONG = 0;
#[no_mangle]
pub static mut urlmon_instance: HINSTANCE = core::ptr::null_mut();

static mut hCabinet: HMODULE = core::ptr::null_mut();
static mut urlmon_tls: DWORD = TLS_OUT_OF_INDEXES;

static mut tls_list: list = list {
    next: &raw const tls_list as *mut list,
    prev: &raw const tls_list as *mut list,
};

static mut tls_cs_dbg: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
    Type: 0,
    CreatorBackTraceIndex: 0,
    CriticalSection: &raw mut tls_cs,
    ProcessLocksList: _LIST_ENTRY {
        Flink: &raw mut tls_cs_dbg.ProcessLocksList,
        Blink: &raw mut tls_cs_dbg.ProcessLocksList,
    },
    EntryCount: 0,
    ContentionCount: 0,
    __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
} };

static mut tls_cs: CRITICAL_SECTION = _RTL_CRITICAL_SECTION {
    DebugInfo: &raw const tls_cs_dbg as PRTL_CRITICAL_SECTION_DEBUG,
    LockCount: -1,
    RecursionCount: 0,
    OwningThread: core::ptr::null_mut(),
    LockSemaphore: core::ptr::null_mut(),
    SpinCount: 0,
};

#[no_mangle]
pub unsafe extern "C" fn get_tls_data() -> *mut tls_data_t {
    if urlmon_tls == TLS_OUT_OF_INDEXES {
        let mut tls = TlsAlloc();
        if tls == TLS_OUT_OF_INDEXES {
            return core::ptr::null_mut();
        }
        let prev = InterlockedCompareExchange(
            addr_of_mut!(urlmon_tls) as *mut i32,
            tls as i32,
            TLS_OUT_OF_INDEXES as i32,
        ) as DWORD;
        // Diverges from the C, which overwrites `tls` with the previous value and frees that
        // when it differs from urlmon_tls: the winner calls TlsFree(TLS_OUT_OF_INDEXES) and a
        // thread that lost the race leaks its own slot. Free our slot exactly when we lost.
        if prev != TLS_OUT_OF_INDEXES {
            TlsFree(tls);
        }
    }

    let mut data = TlsGetValue(urlmon_tls) as *mut tls_data_t;
    if data.is_null() {
        data = calloc(1, core::mem::size_of::<tls_data_t>() as _) as *mut tls_data_t;
        if data.is_null() {
            return core::ptr::null_mut();
        }

        EnterCriticalSection(addr_of_mut!(tls_cs));
        list_add_tail(addr_of_mut!(tls_list), addr_of_mut!((*data).entry));
        LeaveCriticalSection(addr_of_mut!(tls_cs));

        TlsSetValue(urlmon_tls, data as LPVOID);
    }

    data
}

unsafe fn free_tls_list() {
    if urlmon_tls == TLS_OUT_OF_INDEXES {
        return;
    }

    while list_empty(addr_of!(tls_list)) == 0 {
        let data = CONTAINING_RECORD!(list_head(addr_of!(tls_list)), tls_data_t, entry);
        list_remove(addr_of_mut!((*data).entry));
        free(data as *mut c_void);
    }

    TlsFree(urlmon_tls);
}

unsafe fn detach_thread() {
    if urlmon_tls == TLS_OUT_OF_INDEXES {
        return;
    }

    let data = TlsGetValue(urlmon_tls) as *mut tls_data_t;
    if data.is_null() {
        return;
    }

    EnterCriticalSection(addr_of_mut!(tls_cs));
    list_remove(addr_of_mut!((*data).entry));
    LeaveCriticalSection(addr_of_mut!(tls_cs));

    if !(*data).notif_hwnd.is_null() {
        WARN!("notif_hwnd not destroyed\n");
        DestroyWindow((*data).notif_hwnd);
    }

    free(data as *mut c_void);
}

unsafe fn process_detach() {
    let internet_session = get_internet_session(core::ptr::null_mut());
    if !internet_session.is_null() {
        InternetCloseHandle(internet_session);
    }

    if !hCabinet.is_null() {
        FreeLibrary(hCabinet);
    }

    free_session();
    free_tls_list();
    unregister_notif_wnd_class();
}

/// DllMain (URLMON.init)
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    TRACE!("%p 0x%lx %p\n", hinstDLL, fdwReason, fImpLoad);

    URLMON_DllMain(hinstDLL, fdwReason, fImpLoad);

    match fdwReason {
        DLL_PROCESS_ATTACH => {
            urlmon_instance = hinstDLL;
            init_session();
        }
        DLL_PROCESS_DETACH => {
            if fImpLoad.is_null() {
                process_detach();
                DeleteCriticalSection(addr_of_mut!(tls_cs));
            }
        }
        DLL_THREAD_DETACH => detach_thread(),
        _ => {}
    }
    TRUE as BOOL
}

// urlmon_main.h: const char *debugstr_bindstatus(ULONG);
// The C returns a string literal for every known BINDSTATUS value, else a formatted one.
pub unsafe fn debugstr_bindstatus(status: ULONG) -> *const c_char {
    match status {
        BINDSTATUS_BINDSTATUS_FINDINGRESOURCE => c"BINDSTATUS_FINDINGRESOURCE".as_ptr(),
        BINDSTATUS_BINDSTATUS_CONNECTING => c"BINDSTATUS_CONNECTING".as_ptr(),
        BINDSTATUS_BINDSTATUS_REDIRECTING => c"BINDSTATUS_REDIRECTING".as_ptr(),
        BINDSTATUS_BINDSTATUS_BEGINDOWNLOADDATA => c"BINDSTATUS_BEGINDOWNLOADDATA".as_ptr(),
        BINDSTATUS_BINDSTATUS_DOWNLOADINGDATA => c"BINDSTATUS_DOWNLOADINGDATA".as_ptr(),
        BINDSTATUS_BINDSTATUS_ENDDOWNLOADDATA => c"BINDSTATUS_ENDDOWNLOADDATA".as_ptr(),
        BINDSTATUS_BINDSTATUS_BEGINDOWNLOADCOMPONENTS => c"BINDSTATUS_BEGINDOWNLOADCOMPONENTS".as_ptr(),
        BINDSTATUS_BINDSTATUS_INSTALLINGCOMPONENTS => c"BINDSTATUS_INSTALLINGCOMPONENTS".as_ptr(),
        BINDSTATUS_BINDSTATUS_ENDDOWNLOADCOMPONENTS => c"BINDSTATUS_ENDDOWNLOADCOMPONENTS".as_ptr(),
        BINDSTATUS_BINDSTATUS_USINGCACHEDCOPY => c"BINDSTATUS_USINGCACHEDCOPY".as_ptr(),
        BINDSTATUS_BINDSTATUS_SENDINGREQUEST => c"BINDSTATUS_SENDINGREQUEST".as_ptr(),
        BINDSTATUS_BINDSTATUS_CLASSIDAVAILABLE => c"BINDSTATUS_CLASSIDAVAILABLE".as_ptr(),
        BINDSTATUS_BINDSTATUS_MIMETYPEAVAILABLE => c"BINDSTATUS_MIMETYPEAVAILABLE".as_ptr(),
        BINDSTATUS_BINDSTATUS_CACHEFILENAMEAVAILABLE => c"BINDSTATUS_CACHEFILENAMEAVAILABLE".as_ptr(),
        BINDSTATUS_BINDSTATUS_BEGINSYNCOPERATION => c"BINDSTATUS_BEGINSYNCOPERATION".as_ptr(),
        BINDSTATUS_BINDSTATUS_ENDSYNCOPERATION => c"BINDSTATUS_ENDSYNCOPERATION".as_ptr(),
        BINDSTATUS_BINDSTATUS_BEGINUPLOADDATA => c"BINDSTATUS_BEGINUPLOADDATA".as_ptr(),
        BINDSTATUS_BINDSTATUS_UPLOADINGDATA => c"BINDSTATUS_UPLOADINGDATA".as_ptr(),
        BINDSTATUS_BINDSTATUS_ENDUPLOADINGDATA => c"BINDSTATUS_ENDUPLOADINGDATA".as_ptr(),
        BINDSTATUS_BINDSTATUS_PROTOCOLCLASSID => c"BINDSTATUS_PROTOCOLCLASSID".as_ptr(),
        BINDSTATUS_BINDSTATUS_ENCODING => c"BINDSTATUS_ENCODING".as_ptr(),
        BINDSTATUS_BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE => c"BINDSTATUS_VERIFIEDMIMETYPEAVAILABLE".as_ptr(),
        BINDSTATUS_BINDSTATUS_CLASSINSTALLLOCATION => c"BINDSTATUS_CLASSINSTALLLOCATION".as_ptr(),
        BINDSTATUS_BINDSTATUS_DECODING => c"BINDSTATUS_DECODING".as_ptr(),
        BINDSTATUS_BINDSTATUS_LOADINGMIMEHANDLER => c"BINDSTATUS_LOADINGMIMEHANDLER".as_ptr(),
        BINDSTATUS_BINDSTATUS_CONTENTDISPOSITIONATTACH => c"BINDSTATUS_CONTENTDISPOSITIONATTACH".as_ptr(),
        BINDSTATUS_BINDSTATUS_FILTERREPORTMIMETYPE => c"BINDSTATUS_FILTERREPORTMIMETYPE".as_ptr(),
        BINDSTATUS_BINDSTATUS_CLSIDCANINSTANTIATE => c"BINDSTATUS_CLSIDCANINSTANTIATE".as_ptr(),
        BINDSTATUS_BINDSTATUS_IUNKNOWNAVAILABLE => c"BINDSTATUS_IUNKNOWNAVAILABLE".as_ptr(),
        BINDSTATUS_BINDSTATUS_DIRECTBIND => c"BINDSTATUS_DIRECTBIND".as_ptr(),
        BINDSTATUS_BINDSTATUS_RAWMIMETYPE => c"BINDSTATUS_RAWMIMETYPE".as_ptr(),
        BINDSTATUS_BINDSTATUS_PROXYDETECTING => c"BINDSTATUS_PROXYDETECTING".as_ptr(),
        BINDSTATUS_BINDSTATUS_ACCEPTRANGES => c"BINDSTATUS_ACCEPTRANGES".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_SENT => c"BINDSTATUS_COOKIE_SENT".as_ptr(),
        BINDSTATUS_BINDSTATUS_COMPACT_POLICY_RECEIVED => c"BINDSTATUS_COMPACT_POLICY_RECEIVED".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_SUPPRESSED => c"BINDSTATUS_COOKIE_SUPPRESSED".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_STATE_UNKNOWN => c"BINDSTATUS_COOKIE_STATE_UNKNOWN".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_STATE_ACCEPT => c"BINDSTATUS_COOKIE_STATE_ACCEPT".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_STATE_REJECT => c"BINDSTATUS_COOKIE_STATE_REJECT".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_STATE_PROMPT => c"BINDSTATUS_COOKIE_STATE_PROMPT".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_STATE_LEASH => c"BINDSTATUS_COOKIE_STATE_LEASH".as_ptr(),
        BINDSTATUS_BINDSTATUS_COOKIE_STATE_DOWNGRADE => c"BINDSTATUS_COOKIE_STATE_DOWNGRADE".as_ptr(),
        BINDSTATUS_BINDSTATUS_POLICY_HREF => c"BINDSTATUS_POLICY_HREF".as_ptr(),
        BINDSTATUS_BINDSTATUS_P3P_HEADER => c"BINDSTATUS_P3P_HEADER".as_ptr(),
        BINDSTATUS_BINDSTATUS_SESSION_COOKIE_RECEIVED => c"BINDSTATUS_SESSION_COOKIE_RECEIVED".as_ptr(),
        BINDSTATUS_BINDSTATUS_PERSISTENT_COOKIE_RECEIVED => c"BINDSTATUS_PERSISTENT_COOKIE_RECEIVED".as_ptr(),
        BINDSTATUS_BINDSTATUS_SESSION_COOKIES_ALLOWED => c"BINDSTATUS_SESSION_COOKIES_ALLOWED".as_ptr(),
        BINDSTATUS_BINDSTATUS_CACHECONTROL => c"BINDSTATUS_CACHECONTROL".as_ptr(),
        BINDSTATUS_BINDSTATUS_CONTENTDISPOSITIONFILENAME => c"BINDSTATUS_CONTENTDISPOSITIONFILENAME".as_ptr(),
        BINDSTATUS_BINDSTATUS_MIMETEXTPLAINMISMATCH => c"BINDSTATUS_MIMETEXTPLAINMISMATCH".as_ptr(),
        BINDSTATUS_BINDSTATUS_PUBLISHERAVAILABLE => c"BINDSTATUS_PUBLISHERAVAILABLE".as_ptr(),
        BINDSTATUS_BINDSTATUS_DISPLAYNAMEAVAILABLE => c"BINDSTATUS_DISPLAYNAMEAVAILABLE".as_ptr(),
        _ => wine_dbg_sprintf(c"(invalid status %lu)".as_ptr(), status as core::ffi::c_ulong),
    }
}

// urlmon_main.c:561 ReleaseBindInfo (URLMON.@): release the resources of a BINDINFO.
#[no_mangle]
pub unsafe extern "system" fn ReleaseBindInfo(pbindinfo: *mut BINDINFO) {
    let mut size: DWORD;

    TRACE!("(%p)\n", pbindinfo);

    if pbindinfo.is_null() {
        return;
    }
    size = (*pbindinfo).cbSize;
    if size == 0 {
        return;
    }

    CoTaskMemFree((*pbindinfo).szExtraInfo as *mut c_void);
    ReleaseStgMedium(core::ptr::addr_of_mut!((*pbindinfo).stgmedData));

    if core::mem::offset_of!(BINDINFO, szExtraInfo) < size as usize {
        CoTaskMemFree((*pbindinfo).szCustomVerb as *mut c_void);
    }

    if !(*pbindinfo).pUnk.is_null() && core::mem::offset_of!(BINDINFO, pUnk) < size as usize {
        IUnknown_Release((*pbindinfo).pUnk);
    }

    memset(pbindinfo as *mut c_void, 0, size as usize);
    (*pbindinfo).cbSize = size;
}

// urlmon_main.c:610 CopyStgMedium (URLMON.@): deep-copy a STGMEDIUM.
#[no_mangle]
pub unsafe extern "system" fn CopyStgMedium(src: *const STGMEDIUM, dst: *mut STGMEDIUM) -> HRESULT {
    TRACE!("(%p %p)\n", src, dst);

    if src.is_null() || dst.is_null() {
        return E_POINTER;
    }

    *dst = *src;

    match (*dst).tymed {
        t if t == TYMED_NULL as DWORD => {}
        t if t == TYMED_FILE as DWORD => {
            if !(*src).__bindgen_anon_1.lpszFileName.is_null() && (*src).pUnkForRelease.is_null() {
                let size: DWORD = ((lstrlenW((*src).__bindgen_anon_1.lpszFileName) + 1) as usize
                    * core::mem::size_of::<WCHAR>()) as DWORD;
                (*dst).__bindgen_anon_1.lpszFileName = CoTaskMemAlloc(size as SIZE_T) as LPOLESTR;
                if (*dst).__bindgen_anon_1.lpszFileName.is_null() {
                    return E_OUTOFMEMORY;
                }
                memcpy((*dst).__bindgen_anon_1.lpszFileName as *mut c_void, (*src).__bindgen_anon_1.lpszFileName as *const c_void, size as usize);
            }
        }
        t if t == TYMED_ISTREAM as DWORD => {
            if !(*dst).__bindgen_anon_1.pstm.is_null() {
                IStream_AddRef((*dst).__bindgen_anon_1.pstm);
            }
        }
        t if t == TYMED_ISTORAGE as DWORD => {
            if !(*dst).__bindgen_anon_1.pstg.is_null() {
                IStorage_AddRef((*dst).__bindgen_anon_1.pstg);
            }
        }
        t if t == TYMED_HGLOBAL as DWORD => {
            if !(*dst).__bindgen_anon_1.hGlobal.is_null() {
                let size: SIZE_T = GlobalSize((*src).__bindgen_anon_1.hGlobal);
                let dst_ptr: *mut c_void;
                let src_ptr: *mut c_void;

                (*dst).__bindgen_anon_1.hGlobal = GlobalAlloc(GMEM_FIXED, size);
                if (*dst).__bindgen_anon_1.hGlobal.is_null() {
                    return E_OUTOFMEMORY;
                }
                dst_ptr = GlobalLock((*dst).__bindgen_anon_1.hGlobal);
                src_ptr = GlobalLock((*src).__bindgen_anon_1.hGlobal);
                memcpy(dst_ptr, src_ptr, size as usize);
                GlobalUnlock(src_ptr);
                GlobalUnlock(dst_ptr);
            }
        }
        _ => {
            FIXME!("Unimplemented tymed %ld\n", (*src).tymed);
        }
    }

    if !(*dst).pUnkForRelease.is_null() {
        IUnknown_AddRef((*dst).pUnkForRelease);
    }

    S_OK
}

// urlmon_main.c:643 CopyBindInfo (URLMON.@): copy a BINDINFO, honouring the caller's cbSize.
#[no_mangle]
pub unsafe extern "system" fn CopyBindInfo(pcbiSrc: *const BINDINFO, pcbiDest: *mut BINDINFO) -> HRESULT {
    let mut size: DWORD;
    let mut hres: HRESULT;

    TRACE!("(%p %p)\n", pcbiSrc, pcbiDest);

    if pcbiSrc.is_null() || pcbiDest.is_null() {
        return E_POINTER;
    }
    if (*pcbiSrc).cbSize == 0 || (*pcbiDest).cbSize == 0 {
        return E_INVALIDARG;
    }

    size = (*pcbiDest).cbSize;
    if size > (*pcbiSrc).cbSize {
        memcpy(pcbiDest as *mut c_void, pcbiSrc as *const c_void, (*pcbiSrc).cbSize as usize);
        memset(
            (pcbiDest as *mut u8).add((*pcbiSrc).cbSize as usize) as *mut c_void,
            0,
            (size - (*pcbiSrc).cbSize) as usize,
        );
    } else {
        memcpy(pcbiDest as *mut c_void, pcbiSrc as *const c_void, size as usize);
    }
    (*pcbiDest).cbSize = size;

    size = core::mem::offset_of!(BINDINFO, szExtraInfo) as DWORD + core::mem::size_of::<*mut c_void>() as DWORD;
    if (*pcbiSrc).cbSize >= size && (*pcbiDest).cbSize >= size && !(*pcbiSrc).szExtraInfo.is_null() {
        size = ((lstrlenW((*pcbiSrc).szExtraInfo) + 1) as usize * core::mem::size_of::<WCHAR>()) as DWORD;
        (*pcbiDest).szExtraInfo = CoTaskMemAlloc(size as SIZE_T) as LPWSTR;
        if (*pcbiDest).szExtraInfo.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy((*pcbiDest).szExtraInfo as *mut c_void, (*pcbiSrc).szExtraInfo as *const c_void, size as usize);
    }

    size = core::mem::offset_of!(BINDINFO, stgmedData) as DWORD + core::mem::size_of::<STGMEDIUM>() as DWORD;
    if (*pcbiSrc).cbSize >= size && (*pcbiDest).cbSize >= size {
        hres = CopyStgMedium(core::ptr::addr_of!((*pcbiSrc).stgmedData), core::ptr::addr_of_mut!((*pcbiDest).stgmedData));
        if hres < 0 {
            CoTaskMemFree((*pcbiDest).szExtraInfo as *mut c_void);
            return hres;
        }
    }

    size = core::mem::offset_of!(BINDINFO, szCustomVerb) as DWORD + core::mem::size_of::<*mut c_void>() as DWORD;
    if (*pcbiSrc).cbSize >= size && (*pcbiDest).cbSize >= size && !(*pcbiSrc).szCustomVerb.is_null() {
        size = ((lstrlenW((*pcbiSrc).szCustomVerb) + 1) as usize * core::mem::size_of::<WCHAR>()) as DWORD;
        (*pcbiDest).szCustomVerb = CoTaskMemAlloc(size as SIZE_T) as LPWSTR;
        if (*pcbiDest).szCustomVerb.is_null() {
            CoTaskMemFree((*pcbiDest).szExtraInfo as *mut c_void);
            ReleaseStgMedium(core::ptr::addr_of_mut!((*pcbiDest).stgmedData));
            return E_OUTOFMEMORY;
        }
        memcpy((*pcbiDest).szCustomVerb as *mut c_void, (*pcbiSrc).szCustomVerb as *const c_void, size as usize);
    }

    size = core::mem::offset_of!(BINDINFO, securityAttributes) as DWORD + core::mem::size_of::<SECURITY_ATTRIBUTES>() as DWORD;
    if (*pcbiDest).cbSize >= size {
        memset(core::ptr::addr_of_mut!((*pcbiDest).securityAttributes) as *mut c_void, 0, core::mem::size_of::<SECURITY_ATTRIBUTES>());
    }

    if !(*pcbiSrc).pUnk.is_null() {
        IUnknown_AddRef((*pcbiDest).pUnk);
    }
    S_OK
}

/// DllInstall (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn DllInstall(bInstall: BOOL, cmdline: LPCWSTR) -> HRESULT {
    FIXME!(
        "(%s, %s): stub\n",
        if bInstall != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() },
        debugstr_w(cmdline)
    );
    S_OK
}

/// DllCanUnloadNow (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if URLMON_refCount != 0 { S_FALSE } else { S_OK }
}

// ---- Urlmon ClassFactory ----

type ConstructFn = unsafe extern "C" fn(outer: *mut IUnknown, ppobj: *mut LPVOID) -> HRESULT;

#[repr(C)]
struct ClassFactory {
    IClassFactory_iface: IClassFactory,
    pfnCreateInstance: ConstructFn,
}

unsafe fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut ClassFactory {
    CONTAINING_RECORD!(iface, ClassFactory, IClassFactory_iface)
}

unsafe extern "system" fn CF_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(riid, &IID_IUnknown) {
        TRACE!("(%p)->(IID_IUnknown %p)\n", iface, ppv);
        *ppv = iface as LPVOID;
    } else if IsEqualGUID!(riid, &IID_IClassFactory) {
        TRACE!("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
        *ppv = iface as LPVOID;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WARN!("(%p)->(%s,%p),not found\n", iface, debugstr_guid(riid), ppv);
    E_NOINTERFACE
}

unsafe extern "system" fn CF_AddRef(_iface: *mut IClassFactory) -> ULONG {
    URLMON_LockModule();
    2
}

unsafe extern "system" fn CF_Release(_iface: *mut IClassFactory) -> ULONG {
    URLMON_UnlockModule();
    1
}

unsafe extern "system" fn CF_CreateInstance(
    iface: *mut IClassFactory,
    outer: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let This = impl_from_IClassFactory(iface);
    let mut unk: *mut IUnknown = core::ptr::null_mut();

    TRACE!("(%p)->(%p %s %p)\n", This, outer, debugstr_guid(riid), ppv);

    if !outer.is_null() && !IsEqualGUID!(riid, &IID_IUnknown) {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    let mut hres = ((*This).pfnCreateInstance)(outer, addr_of_mut!(unk) as *mut LPVOID);
    if hres < 0 {
        *ppv = core::ptr::null_mut();
        return hres;
    }

    if !IsEqualGUID!(riid, &IID_IUnknown) {
        hres = IUnknown_QueryInterface(unk, riid, ppv);
        IUnknown_Release(unk);
    } else {
        *ppv = unk as *mut c_void;
    }
    hres
}

unsafe extern "system" fn CF_LockServer(_iface: *mut IClassFactory, dolock: BOOL) -> HRESULT {
    TRACE!("(%d)\n", dolock);

    if dolock != 0 {
        URLMON_LockModule();
    } else {
        URLMON_UnlockModule();
    }
    S_OK
}

static ClassFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(CF_QueryInterface),
    AddRef: Some(CF_AddRef),
    Release: Some(CF_Release),
    CreateInstance: Some(CF_CreateInstance),
    LockServer: Some(CF_LockServer),
};

macro_rules! class_factory {
    ($name:ident, $ctor:expr) => {
        static mut $name: ClassFactory = ClassFactory {
            IClassFactory_iface: IClassFactory { lpVtbl: &raw const ClassFactoryVtbl },
            pfnCreateInstance: $ctor,
        };
    };
}

class_factory!(FileProtocolCF, FileProtocol_Construct);
class_factory!(FtpProtocolCF, FtpProtocol_Construct);
class_factory!(GopherProtocolCF, GopherProtocol_Construct);
class_factory!(HttpProtocolCF, HttpProtocol_Construct);
class_factory!(HttpSProtocolCF, HttpSProtocol_Construct);
class_factory!(MkProtocolCF, MkProtocol_Construct);
class_factory!(SecurityManagerCF, SecManagerImpl_Construct);
class_factory!(ZoneManagerCF, ZoneMgrImpl_Construct);
class_factory!(StdURLMonikerCF, StdURLMoniker_Construct);
class_factory!(MimeFilterCF, MimeFilter_Construct);
class_factory!(CUriCF, Uri_Construct);

struct object_creation_info {
    clsid: *const CLSID,
    cf: *mut IClassFactory,
    protocol: LPCWSTR,
}

const fn wz<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = s[i] as u16;
        i += 1;
    }
    out
}
static PROTO_FILE: [u16; 5] = wz(b"file\0");
static PROTO_FTP: [u16; 4] = wz(b"ftp\0");
static PROTO_GOPHER: [u16; 7] = wz(b"gopher\0");
static PROTO_HTTP: [u16; 5] = wz(b"http\0");
static PROTO_HTTPS: [u16; 6] = wz(b"https\0");
static PROTO_MK: [u16; 3] = wz(b"mk\0");

/// The C's `object_creation[]`, in its order (DllGetClassObject's first match wins). Built
/// on demand: the CLSIDs are uuid-library externs, and the factories are `static mut`.
unsafe fn object_creation() -> [object_creation_info; 11] {
    let none = core::ptr::null::<u16>();
    [
        object_creation_info { clsid: addr_of!(CLSID_FileProtocol), cf: addr_of_mut!(FileProtocolCF.IClassFactory_iface), protocol: PROTO_FILE.as_ptr() },
        object_creation_info { clsid: addr_of!(CLSID_FtpProtocol), cf: addr_of_mut!(FtpProtocolCF.IClassFactory_iface), protocol: PROTO_FTP.as_ptr() },
        object_creation_info { clsid: addr_of!(CLSID_GopherProtocol), cf: addr_of_mut!(GopherProtocolCF.IClassFactory_iface), protocol: PROTO_GOPHER.as_ptr() },
        object_creation_info { clsid: addr_of!(CLSID_HttpProtocol), cf: addr_of_mut!(HttpProtocolCF.IClassFactory_iface), protocol: PROTO_HTTP.as_ptr() },
        object_creation_info { clsid: addr_of!(CLSID_HttpSProtocol), cf: addr_of_mut!(HttpSProtocolCF.IClassFactory_iface), protocol: PROTO_HTTPS.as_ptr() },
        object_creation_info { clsid: addr_of!(CLSID_MkProtocol), cf: addr_of_mut!(MkProtocolCF.IClassFactory_iface), protocol: PROTO_MK.as_ptr() },
        object_creation_info { clsid: addr_of!(CLSID_InternetSecurityManager), cf: addr_of_mut!(SecurityManagerCF.IClassFactory_iface), protocol: none },
        object_creation_info { clsid: addr_of!(CLSID_InternetZoneManager), cf: addr_of_mut!(ZoneManagerCF.IClassFactory_iface), protocol: none },
        object_creation_info { clsid: addr_of!(CLSID_StdURLMoniker), cf: addr_of_mut!(StdURLMonikerCF.IClassFactory_iface), protocol: none },
        object_creation_info { clsid: addr_of!(CLSID_DeCompMimeFilter), cf: addr_of_mut!(MimeFilterCF.IClassFactory_iface), protocol: none },
        object_creation_info { clsid: addr_of!(CLSID_CUri), cf: addr_of_mut!(CUriCF.IClassFactory_iface), protocol: none },
    ]
}

unsafe fn init_session() {
    for info in object_creation().iter() {
        if !info.protocol.is_null() {
            register_namespace(info.cf, info.clsid, info.protocol, TRUE as BOOL);
        }
    }
}

/// DllGetClassObject [URLMON.@]: the class object for `rclsid`, else the rpcproxy's.
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    TRACE!("(%s,%s,%p)\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);

    for info in object_creation().iter() {
        if IsEqualGUID!(info.clsid, rclsid) {
            return IClassFactory_QueryInterface(info.cf, riid, ppv as *mut *mut c_void);
        }
    }

    let hr = URLMON_DllGetClassObject(rclsid, riid, ppv);
    if hr >= 0 {
        return hr;
    }

    FIXME!("%s: no class found.\n", debugstr_guid(rclsid));
    CLASS_E_CLASSNOTAVAILABLE
}

type RegInstallFn = unsafe extern "system" fn(hm: HMODULE, section: LPCSTR, table: *const STRTABLEA) -> HRESULT;
static ADVPACK_DLL: [u16; 12] = wz(b"advpack.dll\0");

unsafe fn register_inf(doregister: BOOL) -> HRESULT {
    let hAdvpack = LoadLibraryW(ADVPACK_DLL.as_ptr());
    // The C calls the pointer unchecked, so a missing advpack faults there too; keep that
    // shape rather than invent an error code the C never returns.
    let pRegInstall: RegInstallFn = core::mem::transmute(GetProcAddress(hAdvpack, c"RegInstall".as_ptr()));
    pRegInstall(
        hProxyDll as HMODULE,
        if doregister != 0 { c"RegisterDll".as_ptr() } else { c"UnregisterDll".as_ptr() },
        core::ptr::null(),
    )
}

/// DllRegisterServer (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    TRACE!("\n");
    let hr = URLMON_DllRegisterServer();
    if hr >= 0 { register_inf(TRUE as BOOL) } else { hr }
}

/// DllUnregisterServer (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    TRACE!("\n");
    let hr = URLMON_DllUnregisterServer();
    if hr >= 0 { register_inf(FALSE as BOOL) } else { hr }
}

/// DllRegisterServerEx (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn DllRegisterServerEx() -> HRESULT {
    FIXME!("(void): stub\n");
    E_FAIL
}

/// IsValidURL (URLMON.@): a stub that only validates its arguments.
#[no_mangle]
pub unsafe extern "system" fn IsValidURL(pBC: LPBC, szURL: LPCWSTR, dwReserved: DWORD) -> HRESULT {
    FIXME!("(%p, %s, %ld): stub\n", pBC, debugstr_w(szURL), dwReserved);

    if dwReserved != 0 || szURL.is_null() {
        return E_INVALIDARG;
    }
    S_OK
}

/// FaultInIEFeature (URLMON.@): undocumented, used by native shdocvw.dll.
#[no_mangle]
pub unsafe extern "system" fn FaultInIEFeature(
    hwnd: HWND,
    pClassSpec: *mut uCLSSPEC,
    pQuery: *mut QUERYCONTEXT,
    flags: DWORD,
) -> HRESULT {
    FIXME!("%p %p %p %08lx\n", hwnd, pClassSpec, pQuery, flags);
    E_NOTIMPL
}

/// CoGetClassObjectFromURL (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn CoGetClassObjectFromURL(
    rclsid: REFCLSID,
    szCodeURL: LPCWSTR,
    dwFileVersionMS: DWORD,
    dwFileVersionLS: DWORD,
    szContentType: LPCWSTR,
    pBindCtx: LPBINDCTX,
    dwClsContext: DWORD,
    pvReserved: LPVOID,
    riid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    FIXME!(
        "(%s %s %ld %ld %s %p %ld %p %s %p) Stub!\n",
        debugstr_guid(rclsid),
        debugstr_w(szCodeURL),
        dwFileVersionMS,
        dwFileVersionLS,
        debugstr_w(szContentType),
        pBindCtx,
        dwClsContext,
        pvReserved,
        debugstr_guid(riid),
        ppv
    );
    E_NOINTERFACE
}

/// GetClassFileOrMime (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn GetClassFileOrMime(
    pBC: LPBC,
    pszFilename: LPCWSTR,
    pBuffer: LPVOID,
    cbBuffer: DWORD,
    pszMimeType: LPCWSTR,
    dwReserved: DWORD,
    pclsid: *mut CLSID,
) -> HRESULT {
    FIXME!(
        "(%p, %s, %p, %ld, %s, 0x%08lx, %p): stub\n",
        pBC,
        debugstr_w(pszFilename),
        pBuffer,
        cbBuffer,
        debugstr_w(pszMimeType),
        dwReserved,
        pclsid
    );
    E_NOTIMPL
}

type ExtractFn = unsafe extern "system" fn(dest: *mut c_void, cab: LPCSTR) -> HRESULT;

/// Extract (URLMON.@): forwarded to cabinet.dll's Extract.
#[no_mangle]
pub unsafe extern "system" fn Extract(dest: *mut c_void, szCabName: LPCSTR) -> HRESULT {
    if hCabinet.is_null() {
        hCabinet = LoadLibraryA(c"cabinet.dll".as_ptr());
    }
    if hCabinet.is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    let p = GetProcAddress(hCabinet, c"Extract".as_ptr());
    let Some(p) = p else {
        return HRESULT_FROM_WIN32!(GetLastError());
    };
    let pExtract: ExtractFn = core::mem::transmute(p);
    pExtract(dest, szCabName)
}

/// IsLoggingEnabledA (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn IsLoggingEnabledA(url: LPCSTR) -> BOOL {
    FIXME!("(%s)\n", debugstr_a(url));
    FALSE as BOOL
}

/// IsLoggingEnabledW (URLMON.@)
#[no_mangle]
pub unsafe extern "system" fn IsLoggingEnabledW(url: LPCWSTR) -> BOOL {
    FIXME!("(%s)\n", debugstr_w(url));
    FALSE as BOOL
}

/// IsProtectedModeURL (URLMON.111): undocumented, added in IE7.
#[no_mangle]
pub unsafe extern "system" fn IsProtectedModeURL(url: *const WCHAR) -> BOOL {
    FIXME!("stub: %s\n", debugstr_w(url));
    TRUE as BOOL
}

/// LogSqmBits (URLMON.410): undocumented, added in IE8.
#[no_mangle]
pub unsafe extern "system" fn LogSqmBits(unk1: DWORD, unk2: DWORD) -> c_int {
    FIXME!("stub: %ld %ld\n", unk1, unk2);
    0
}

/// LogSqmIncrement (URLMON.414): undocumented, added in IE8.
#[no_mangle]
pub unsafe extern "system" fn LogSqmIncrement(unk1: DWORD, unk2: DWORD) -> c_int {
    FIXME!("stub: %ld %ld\n", unk1, unk2);
    0
}

/// LogSqmUXCommandOffsetInternal (URLMON.423): undocumented, added in IE8.
#[no_mangle]
pub unsafe extern "system" fn LogSqmUXCommandOffsetInternal(unk1: DWORD, unk2: DWORD, unk3: DWORD, unk4: DWORD) {
    FIXME!("stub: %ld %ld %ld %ld\n", unk1, unk2, unk3, unk4);
}

/// MapUriToBrowserEmulationState (URLMON.444): undocumented, added in IE8.
#[no_mangle]
pub unsafe extern "system" fn MapUriToBrowserEmulationState(unk1: DWORD, unk2: DWORD, unk3: DWORD) -> c_int {
    FIXME!("stub: %ld %ld %ld\n", unk1, unk2, unk3);
    0
}

/// CoInternetGetBrowserProfile (URLMON.446): undocumented, added in IE8.
#[no_mangle]
pub unsafe extern "system" fn CoInternetGetBrowserProfile(unk: DWORD) -> HRESULT {
    FIXME!("%lx: stub\n", unk);
    E_NOTIMPL
}

/// FlushUrlmonZonesCache (URLMON.455): undocumented, added in IE8.
#[no_mangle]
pub unsafe extern "system" fn FlushUrlmonZonesCache() {
    FIXME!("stub\n");
}

/// RegisterMediaTypes: added in IE3, registers known MIME-type strings.
#[no_mangle]
pub unsafe extern "system" fn RegisterMediaTypes(types: UINT, szTypes: *mut LPCSTR, cfTypes: *mut CLIPFORMAT) -> HRESULT {
    FIXME!("stub: %u %p %p\n", types, szTypes, cfTypes);
    E_INVALIDARG
}

/// ShouldShowIntranetWarningSecband: undocumented, added in IE7.
#[no_mangle]
pub unsafe extern "system" fn ShouldShowIntranetWarningSecband(unk: DWORD) -> BOOL {
    FIXME!("%lx: stub\n", unk);
    FALSE as BOOL
}

/// GetIUriPriv (urlmon.@): not documented.
#[no_mangle]
pub unsafe extern "system" fn GetIUriPriv(uri: *mut IUri, p: *mut *mut c_void) -> HRESULT {
    FIXME!("(%p,%p): stub\n", uri, p);
    *p = core::ptr::null_mut();
    E_NOTIMPL
}
