// Translation of dll/win32/urlmon/urlmon_main.c (the TU lib.rs declares as `urlmon_main`).
// Holds the module-level helpers the sibling modules share: debugstr_bindstatus (urlmon_main.h)
// and the BINDINFO/STGMEDIUM helpers exported from urlmon_main.c.
use crate::prelude::*;

extern "C" {
    // libwine's sprintf into its own rotating debug buffer (wine/debug.h).
    fn wine_dbg_sprintf(format: *const c_char, ...) -> *const c_char;
    // urlmon_main.c:60 get_tls_data(): the per-thread tls_data_t, owned by the C side
    // (its urlmon_tls / tls_list / tls_cs state and DllMain setup live there).
    pub fn get_tls_data() -> *mut tls_data_t;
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

// urlmon_main.c:561 ReleaseBindInfo. Not #[no_mangle]: urlmon_main.c still exports these
// names in this DLL, so a second definition here would collide at link time. (URLMON.@): release the resources of a BINDINFO.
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
