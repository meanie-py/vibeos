use crate::inseng::icif::GetICifFileFromFile;
use crate::inseng::icif::component_get_id;
use crate::inseng::icif::component_set_downloaded;
use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}
// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IInstallEngine: GUID = _GUID {
    Data1: 0x6e449684 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc509 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IInstallEngine2: GUID = _GUID {
    Data1: 0x6e449689 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc509 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IInstallEngineTiming: GUID = _GUID {
    Data1: 0x6e449687 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc509 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_InstallEngine: GUID = _GUID {
    Data1: 0x6e449686 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc509 as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut InstallEngineCF: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const InstallEngineCFVtbl,
    }
};

// COBJMACROS: preprocessor flag, no declaration emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(inseng): debug-channel macro, no declaration emitted.

pub const OP_DOWNLOAD: i32 = 0;
pub const OP_INSTALL: i32 = 1;

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct thread_info {
    pub operation: DWORD,
    pub jobflags: DWORD,
    pub enum_comp: *mut IEnumCifComponents,

    pub download_size: DWORD,
    pub install_size: DWORD,

    pub downloaded_kb: DWORD,
    pub download_start: ULONGLONG,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct InstallEngine {
    pub IInstallEngine2_iface: IInstallEngine2,
    pub IInstallEngineTiming_iface: IInstallEngineTiming,
    pub ref_: LONG,

    pub callback: *mut IInstallEngineCallback,
    pub baseurl: *mut i8,
    pub downloaddir: *mut i8,
    pub icif: *mut ICifFile,
    pub status: DWORD,

    /* used for the installation thread */
    pub thread: thread_info,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct downloadcb {
    pub IBindStatusCallback_iface: IBindStatusCallback,
    pub ref_: LONG,

    pub file_name: *mut WCHAR,
    pub cache_file: *mut WCHAR,

    pub id: *mut i8,
    pub display: *mut i8,

    pub dl_size: DWORD,
    pub dl_previous_kb: DWORD,

    pub engine: *mut InstallEngine,
    pub event_done: HANDLE,
    pub hr: HRESULT,
}

// static const IBindStatusCallbackVtbl BindStatusCallbackVtbl: skipped (generated by vtbl_gen.py)
// static const IInstallEngine2Vtbl InstallEngine2Vtbl: skipped (generated by vtbl_gen.py)
// static const IInstallEngineTimingVtbl InstallEngineTimingVtbl: skipped (generated by vtbl_gen.py)
// static const IClassFactoryVtbl InstallEngineCFVtbl: skipped (generated by vtbl_gen.py)
// InstallEngineCF: defined by c2rust's file-scope data, not emitted here.

static InstallEngine_Suspend_FILE: &[u8] = b"dll/win32/inseng/inseng_main.c\0";
static InstallEngine_Suspend_FUNC: &[u8] = b"InstallEngine_Suspend\0";
static InstallEngine_Suspend_FMT: &[u8] = b"(%p): stub\n\0";

#[allow(non_upper_case_globals)]
const __WINE_DBCL_FIXME: u32 = 0; // __WINE_DBCL_FIXME

unsafe extern "C" fn impl_from_IInstallEngine2(iface: *mut IInstallEngine2) -> *mut InstallEngine {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(InstallEngine, IInstallEngine2_iface))
        as *mut InstallEngine;
}

unsafe extern "C" fn impl_from_IBindStatusCallback(
    iface: *mut IBindStatusCallback,
) -> *mut downloadcb {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(downloadcb, IBindStatusCallback_iface),
    ) as *mut downloadcb;
}

unsafe extern "C" fn impl_from_IInstallEngineTiming(iface: *mut IInstallEngineTiming) -> *mut InstallEngine {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(InstallEngine, IInstallEngineTiming_iface)) as *mut InstallEngine;
}

unsafe extern "system" fn downloadcb_QueryInterface(
    iface: *mut IBindStatusCallback,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IBindStatusCallback, riid) != false {
        WINE_TRACE!("(%p)->(IID_IBindStatusCallback %p)\n", This, ppv);
        *ppv = &raw mut (*This).IBindStatusCallback_iface as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("(%p)->(%s %p) not found\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn downloadcb_AddRef(mut iface: *mut IBindStatusCallback) -> ULONG {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as LONG;
    WINE_TRACE!("(%p) ref = %d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn downloadcb_Release(iface: *mut IBindStatusCallback) -> ULONG {
    let This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    let r#ref: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    TRACE!("(%p) ref = %d\n", This, r#ref);

    if r#ref == 0 {
        heap_free((*This).file_name as *mut core::ffi::c_void);
        heap_free((*This).cache_file as *mut core::ffi::c_void);

        IInstallEngine2_Release(core::ptr::addr_of_mut!((*(*This).engine).IInstallEngine2_iface));
        heap_free(This as *mut core::ffi::c_void);
    }

    r#ref as ULONG
}

unsafe extern "system" fn downloadcb_OnStartBinding(iface: *mut IBindStatusCallback, reserved: DWORD, pbind: *mut IBinding) -> HRESULT {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    WINE_TRACE!("(%p)->(%u %p)\n", This, reserved, pbind);
    return S_OK;
}

unsafe extern "system" fn downloadcb_GetPriority(iface: *mut IBindStatusCallback, priority: *mut LONG) -> HRESULT {
    let This: *mut downloadcb = impl_from_IBindStatusCallback(iface);

    FIXME!("(%p)->(%p): stub\n", This, priority);

    return E_NOTIMPL;
}
unsafe extern "system" fn downloadcb_OnLowResource(
    iface: *mut IBindStatusCallback,
    reserved: DWORD,
) -> HRESULT {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: u32 = __WINE_DBCL_FIXME;
        ros_dbg_log(
            (__dbcl) as __wine_debug_class,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/win32/inseng/inseng_main.c\0"
                .as_ptr() as *const core::ffi::c_char,
            b"downloadcb_OnLowResource\0".as_ptr() as *const core::ffi::c_char,
            192 as core::ffi::c_int,
            b"(%p)->(%u): stub\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            reserved,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn downloadcb_OnProgress(iface: *mut IBindStatusCallback, progress: ULONG, progress_max: ULONG, status: ULONG, status_text: *const WCHAR) -> HRESULT {
    let This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    let mut hr: HRESULT = S_OK;

    TRACE!("%p)->(%u %u %u %s)\n", This, progress, progress_max, status, debugstr_w(status_text));

    let mut do_progress: bool = false;
    match status {
        BINDSTATUS_BEGINDOWNLOADDATA => {
            if (*(*This).engine).thread.download_start == 0 {
                (*(*This).engine).thread.download_start = GetTickCount64();
            }
            do_progress = true;
        }
        BINDSTATUS_DOWNLOADINGDATA | BINDSTATUS_ENDDOWNLOADDATA => {
            do_progress = true;
        }
        BINDSTATUS_CACHEFILENAMEAVAILABLE => {
            (*This).cache_file = strdupW(status_text);
            if (*This).cache_file.is_null() {
                ERR!("Failed to allocate memory for cache file\n");
                hr = E_OUTOFMEMORY;
            }
        }
        BINDSTATUS_CONNECTING | BINDSTATUS_SENDINGREQUEST | BINDSTATUS_MIMETYPEAVAILABLE | BINDSTATUS_FINDINGRESOURCE => {
        }
        _ => {
            FIXME!("Unsupported status %u\n", status);
        }
    }

    if do_progress {
        (*(*This).engine).thread.downloaded_kb = ((*This).dl_previous_kb as ULONG)
            .wrapping_add(progress / 1024) as DWORD;
        if !(*(*This).engine).callback.is_null() {
            hr = IInstallEngineCallback_OnComponentProgress(
                (*(*This).engine).callback,
                (*This).id,
                INSTALLSTATUS_DOWNLOADING as DWORD,
                (*This).display,
                core::ptr::null_mut(),
                progress / 1024,
                (*This).dl_size as ULONG,
            );
        }
    }

    return hr;
}

unsafe extern "system" fn downloadcb_OnStopBinding(iface: *mut IBindStatusCallback, hresult: HRESULT, szError: LPCWSTR) -> HRESULT {
    let This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    'done: {
        if hresult < 0 {
            (*This).hr = hresult;
            break 'done;
        }
        if (*This).cache_file.is_null() {
            (*This).hr = E_FAIL;
            break 'done;
        }
        if CopyFileW((*This).cache_file as LPCWSTR, (*This).file_name as LPCWSTR, (FALSE) as BOOL) != 0 {
            (*This).hr = S_OK;
        } else {
            ERR!("CopyFile failed: %u\n", GetLastError());
            (*This).hr = E_FAIL;
        }
    }
    SetEvent((*This).event_done);
    return S_OK;
}

unsafe extern "system" fn downloadcb_GetBindInfo(
    iface: *mut IBindStatusCallback,
    grfBINDF: *mut DWORD,
    pbindinfo: *mut BINDINFO,
) -> HRESULT {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);

    *grfBINDF = BINDF_PULLDATA | BINDF_NEEDFILE;
    return S_OK;
}

unsafe extern "system" fn downloadcb_OnDataAvailable(iface: *mut IBindStatusCallback, grfBSCF: DWORD, dwSize: DWORD, pformatetc: *mut FORMATETC, pstgmed: *mut STGMEDIUM) -> HRESULT {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);
    TRACE!("(%p)->(%08x %u %p %p)\n", This, grfBSCF, dwSize, pformatetc, pstgmed);
    return S_OK;
}
unsafe extern "system" fn downloadcb_OnObjectAvailable(iface: *mut IBindStatusCallback, riid: REFIID, punk: *mut IUnknown) -> HRESULT {
    let mut This: *mut downloadcb = impl_from_IBindStatusCallback(iface);

    return E_NOTIMPL;
}

unsafe extern "C" fn downloadcb_create(engine: *mut InstallEngine, event: HANDLE, file_name: *mut ::core::ffi::c_char, id: *mut ::core::ffi::c_char, display: *mut ::core::ffi::c_char, dl_size: DWORD, callback: *mut *mut downloadcb) -> HRESULT {
    let mut cb: *mut downloadcb;
    cb = heap_alloc_zero((::core::mem::size_of::<downloadcb>() as SIZE_T) as _) as *mut downloadcb;
    if cb.is_null() {
        return E_OUTOFMEMORY;
    }

    (*cb).IBindStatusCallback_iface.lpVtbl = core::ptr::addr_of!(BindStatusCallbackVtbl);
    (*cb).ref_ = 1;
    (*cb).hr = E_FAIL;
    (*cb).id = id;
    (*cb).display = display;
    (*cb).engine = engine;
    (*cb).dl_size = dl_size;
    (*cb).dl_previous_kb = (*engine).thread.downloaded_kb;
    (*cb).event_done = event;
    (*cb).file_name = strAtoW(file_name) as *mut WCHAR;
    if (*cb).file_name.is_null() {
        heap_free(cb as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    IInstallEngine2_AddRef(core::ptr::addr_of_mut!((*engine).IInstallEngine2_iface));

    *callback = cb;
    return S_OK;
}

unsafe extern "system" fn InstallEngine_QueryInterface(iface: *mut IInstallEngine2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInstallEngine2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInstallEngine), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInstallEngine2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInstallEngine2), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInstallEngine2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInstallEngineTiming), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IInstallEngineTiming_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn InstallEngine_AddRef(mut iface: *mut IInstallEngine2) -> ULONG {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn InstallEngine_Release(iface: *mut IInstallEngine2) -> ULONG {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        if !(*This).icif.is_null() {
            ICifFile_Release((*This).icif);
        }

        heap_free((*This).baseurl as *mut core::ffi::c_void);
        heap_free((*This).downloaddir as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "C" fn set_status(mut This: *mut InstallEngine, mut status: DWORD) {
    (*This).status = status;
    if !(*This).callback.is_null() {
        IInstallEngineCallback_OnEngineStatusChange((*This).callback, status, 0);
    }
}

unsafe extern "C" fn calc_sizes(enum_comp: *mut IEnumCifComponents, operation: DWORD, size_download: *mut DWORD, size_install: *mut DWORD) -> HRESULT {
    let mut comp: *mut ICifComponent = core::ptr::null_mut();
    let mut download: DWORD = 0;
    let mut install: DWORD = 0;
    let mut hr: HRESULT;

    /* FIXME: what about inactive dependencies and how does
     * INSTALLOPTIONS_FORCEDEPENDENCIES play into this ?*/

    hr = IEnumCifComponents_Reset(enum_comp);
    if hr < 0 {
        return hr;
    }

    while IEnumCifComponents_Next(enum_comp, core::ptr::addr_of_mut!(comp)) >= 0 {
        if ICifComponent_GetInstallQueueState(comp) != ActionInstall as DWORD {
            continue;
        }

        /* FIXME: handle install options and find out the default options*/
        if operation == (OP_DOWNLOAD as DWORD) && ICifComponent_IsComponentDownloaded(comp) == S_FALSE {
            download = ICifComponent_GetDownloadSize(comp);
        }
        /*
        if (operation == OP_INSTALL && ICifComponent_IsComponentInstalled(comp) == S_FALSE)
            install = ICifComponent_GetInstalledSize(comp);
        */
    }

    *size_download = download;
    *size_install = install;

    return S_OK;
}

unsafe extern "C" fn get_next_component(
    enum_comp: *mut IEnumCifComponents,
    operation: DWORD,
    ret_comp: *mut *mut ICifComponent,
) -> HRESULT {
    let mut comp: *mut ICifComponent = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IEnumCifComponents_Reset(enum_comp);
    if hr < 0 {
        return hr;
    }

    while IEnumCifComponents_Next(enum_comp, core::ptr::addr_of_mut!(comp)) >= 0 {
        if ICifComponent_GetInstallQueueState(comp) != ActionInstall as DWORD {
            continue;
        }

        /* FIXME: handle install options and find out the default options*/
        if operation == (OP_DOWNLOAD as DWORD) && ICifComponent_IsComponentDownloaded(comp) != S_FALSE {
            continue;
        }
        if operation == (OP_INSTALL as DWORD) && ICifComponent_IsComponentInstalled(comp) != (S_FALSE) as u32 {
            continue;
        }

        *ret_comp = comp;
        return S_OK;
    }

    return S_FALSE;
}

unsafe extern "C" fn get_url(
    comp: *mut ICifComponent,
    index: ::core::ffi::c_int,
    url: *mut *mut ::core::ffi::c_char,
    flags: *mut DWORD,
) -> HRESULT {
    let mut url_temp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut size: ::core::ffi::c_int = MAX_PATH as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    let mut hr: HRESULT = 0;

    /* check if there is an url with such an index */
    hr = ICifComponent_GetUrl(
        comp,
        index as UINT,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as DWORD,
        flags,
    );
    if hr < 0 as HRESULT {
        *url = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *flags = 0 as DWORD;
        return S_OK as HRESULT;
    }

    loop {
        size *= 2 as ::core::ffi::c_int;
        heap_free(url_temp as *mut ::core::ffi::c_void);
        url_temp = heap_alloc((size as SIZE_T) as _) as *mut ::core::ffi::c_char;
        if url_temp.is_null() {
            return E_OUTOFMEMORY as HRESULT;
        }

        hr = ICifComponent_GetUrl(comp, index as UINT, url_temp, size as DWORD, flags);
        if hr < 0 as HRESULT {
            heap_free(url_temp as *mut ::core::ffi::c_void);
            return hr;
        }
        if !(strlen(url_temp) == (size - 1 as ::core::ffi::c_int) as size_t) {
            break;
        }
    }
    *url = url_temp;
    return S_OK as HRESULT;
}

unsafe extern "C" fn combine_url(mut baseurl: *mut ::core::ffi::c_char, mut url: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut len_base: ::core::ffi::c_int = strlen(baseurl) as ::core::ffi::c_int;
    let mut len_url: ::core::ffi::c_int = strlen(url) as ::core::ffi::c_int;
    let mut combined: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    combined = heap_alloc(((len_base + len_url + 2) as SIZE_T) as _) as *mut ::core::ffi::c_char;
    if combined.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    strcpy(combined, baseurl);
    if len_base != 0
        && *combined.offset((len_base - 1) as isize) as ::core::ffi::c_int
            != b'/' as ::core::ffi::c_int
    {
        strcat(combined, b"/\0".as_ptr() as *const ::core::ffi::c_char);
    }
    strcat(combined, url);
    return combined;
}

unsafe extern "C" fn generate_moniker(
    mut baseurl: *mut ::core::ffi::c_char,
    mut url: *mut ::core::ffi::c_char,
    mut flags: DWORD,
    mut moniker: *mut *mut IMoniker,
) -> HRESULT {
    let mut urlW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    if flags & URLF_RELATIVEURL as DWORD != 0 {
        let mut combined: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if baseurl.is_null() {
            return E_FAIL;
        }
        combined = combine_url(baseurl, url);
        if combined.is_null() {
            return E_OUTOFMEMORY;
        }
        urlW = strAtoW(combined) as *mut WCHAR;
        heap_free(combined as *mut ::core::ffi::c_void);
        if urlW.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        urlW = strAtoW(url) as *mut WCHAR;
        if urlW.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    hr = CreateURLMoniker(
        ::core::ptr::null_mut::<IMoniker>(),
        urlW as LPCWSTR,
        moniker,
    );
    heap_free(urlW as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn merge_path(path1: *mut c_char, path2: *mut c_char) -> *mut c_char {
    let len: c_int = strlen(path1)
        .wrapping_add(strlen(path2))
        .wrapping_add(2 as usize) as c_int;
    let combined: *mut c_char = heap_alloc(len as usize) as *mut c_char;

    if combined.is_null() {
        return core::ptr::null_mut();
    }
    strcpy(combined, path1);
    strcat(combined, b"\\\0".as_ptr() as *const c_char);
    strcat(combined, path2);

    return combined;
}

unsafe extern "C" fn download_url(
    mut This: *mut InstallEngine,
    mut id: *mut ::core::ffi::c_char,
    mut display: *mut ::core::ffi::c_char,
    mut url: *mut ::core::ffi::c_char,
    mut flags: DWORD,
    mut dl_size: DWORD,
) -> HRESULT {
    let mut callback: *mut downloadcb = core::ptr::null_mut();
    let mut filename: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut bindctx: *mut IBindCtx = core::ptr::null_mut();
    let mut event: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*This).downloaddir.is_null() {
        WARN!("No download directory set\n");
        return E_FAIL;
    }

    hr = generate_moniker((*This).baseurl, url, flags, core::ptr::addr_of_mut!(mon));
    if hr < 0 {
        return hr;
    }

    event = CreateEventW(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );
    if event.is_null() {
        IMoniker_Release(mon);
        return E_FAIL;
    }

    filename = strrchr(url, '/' as ::core::ffi::c_int);
    if filename.is_null() {
        filename = url;
    }

    filename = merge_path((*This).downloaddir, filename);
    'error: {
        if filename.is_null() {
            hr = E_OUTOFMEMORY;
            break 'error;
        }

        hr = downloadcb_create(
            This,
            event,
            filename,
            id,
            display,
            dl_size,
            core::ptr::addr_of_mut!(callback),
        );
        if hr < 0 {
            break 'error;
        }

        hr = CreateAsyncBindCtx(
            0,
            core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(bindctx),
        );
        if hr < 0 {
            break 'error;
        }

        hr = IMoniker_BindToStorage(
            mon,
            bindctx,
            core::ptr::null_mut(),
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!(unk) as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'error;
        }
        if !unk.is_null() {
            IUnknown_Release(unk);
        }

        heap_free(filename as *mut ::core::ffi::c_void);
        IMoniker_Release(mon);
        IBindCtx_Release(bindctx);

        WaitForSingleObject(event, INFINITE);
        hr = (*callback).hr;

        CloseHandle(event);
        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface));
        return hr;
    }

    // error:
    if !mon.is_null() {
        IMoniker_Release(mon);
    }
    if !event.is_null() {
        CloseHandle(event);
    }
    if !callback.is_null() {
        IBindStatusCallback_Release(core::ptr::addr_of_mut!((*callback).IBindStatusCallback_iface));
    }
    if !bindctx.is_null() {
        IBindCtx_Release(bindctx);
    }
    if !filename.is_null() {
        heap_free(filename as *mut ::core::ffi::c_void);
    }
    return hr;
}

unsafe extern "C" fn process_component_dependencies(
    This: *mut InstallEngine,
    comp: *mut ICifComponent,
) -> HRESULT {
    let mut id: [::core::ffi::c_char; (MAX_ID_LENGTH + 1) as usize] =
        [0; (MAX_ID_LENGTH + 1) as usize];
    let mut type_: ::core::ffi::c_char = 0;
    let mut ver: DWORD = 0;
    let mut build: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    loop {
        hr = ICifComponent_GetDependency(
            comp,
            i as UINT,
            core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
            core::mem::size_of::<
                [::core::ffi::c_char; (MAX_ID_LENGTH + 1) as usize],
            >() as DWORD,
            core::ptr::addr_of_mut!(type_),
            core::ptr::addr_of_mut!(ver),
            core::ptr::addr_of_mut!(build),
        );
        if hr >= 0 as HRESULT {
            FIXME!(
                b"Can't handle dependencies yet: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                debugstr_a(core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char),
            );
        } else {
            break;
        }
        i += 1;
    }

    return S_OK;
}

unsafe extern "C" fn process_component(This: *mut InstallEngine, comp: *mut ICifComponent) -> HRESULT {
    let mut size_dl: DWORD = 0;
    let mut size_install: DWORD = 0;
    let mut phase: DWORD = 0;
    let mut display: [::core::ffi::c_char; (MAX_DISPLAYNAME_LENGTH + 1) as _] =
        [0; (MAX_DISPLAYNAME_LENGTH + 1) as _];
    let mut id: [::core::ffi::c_char; (MAX_ID_LENGTH + 1) as _] =
        [0; (MAX_ID_LENGTH + 1) as _];
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;

    hr = ICifComponent_GetID(
        comp,
        core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
        core::mem::size_of::<[::core::ffi::c_char; (MAX_ID_LENGTH + 1) as _]>() as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    hr = ICifComponent_GetDescription(
        comp,
        core::ptr::addr_of_mut!(display) as *mut ::core::ffi::c_char,
        core::mem::size_of::<[::core::ffi::c_char; (MAX_DISPLAYNAME_LENGTH + 1) as _]>() as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    size_dl = if (*This).thread.operation == (OP_DOWNLOAD as DWORD) {
        ICifComponent_GetDownloadSize(comp)
    } else {
        0
    };
    size_install = 0; /* (This->thread.operation == OP_INSTALL) ? ICifComponent_GetInstalledSize(comp) : 0; */

    if !(*This).callback.is_null() {
        IInstallEngineCallback_OnStartComponent(
            (*This).callback,
            core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
            size_dl,
            size_install,
            core::ptr::addr_of_mut!(display) as *mut ::core::ffi::c_char,
        );
        IInstallEngineCallback_OnComponentProgress(
            (*This).callback,
            core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
            INSTALLSTATUS_INITIALIZING,
            core::ptr::addr_of_mut!(display) as *mut ::core::ffi::c_char,
            core::ptr::null_mut(),
            0,
            0,
        );
        phase = INSTALLSTATUS_INITIALIZING;
    }

    hr = process_component_dependencies(This, comp);
    if hr < 0 {
        return hr;
    }

    'done: {
        if (*This).thread.operation == (OP_DOWNLOAD as DWORD) {
            i = 0;
            loop {
                let mut flags: DWORD = 0;
                let mut url: *mut ::core::ffi::c_char = core::ptr::null_mut();

                phase = INSTALLSTATUS_DOWNLOADING;

                hr = get_url(
                    comp,
                    i,
                    core::ptr::addr_of_mut!(url),
                    core::ptr::addr_of_mut!(flags),
                );
                if hr < 0 {
                    break 'done;
                }
                if url.is_null() {
                    break;
                }

                hr = download_url(
                    This,
                    core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(display) as *mut ::core::ffi::c_char,
                    url,
                    flags,
                    size_dl,
                );
                heap_free(url as *mut ::core::ffi::c_void);
                if hr < 0 {
                    let mut retry: DWORD = 0;

                    if !(*This).callback.is_null() {
                        IInstallEngineCallback_OnEngineProblem(
                            (*This).callback,
                            ENGINEPROBLEM_DOWNLOADFAIL,
                            core::ptr::addr_of_mut!(retry),
                        );
                    }
                    if retry == 0 {
                        break 'done;
                    }

                    i -= 1;
                } else {
                    phase = INSTALLSTATUS_CHECKINGTRUST;
                    /* FIXME: check trust */
                    IInstallEngineCallback_OnComponentProgress(
                        (*This).callback,
                        core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
                        INSTALLSTATUS_CHECKINGTRUST,
                        core::ptr::addr_of_mut!(display) as *mut ::core::ffi::c_char,
                        core::ptr::null_mut(),
                        0,
                        0,
                    );
                }
                i += 1;
            }

            component_set_downloaded(comp, (TRUE) as BOOL);
            phase = INSTALLSTATUS_DOWNLOADFINISHED;
        } else {
            FIXME!("Installation not yet implemented\n");
        }
    }

    IInstallEngineCallback_OnStopComponent(
        (*This).callback,
        core::ptr::addr_of_mut!(id) as *mut ::core::ffi::c_char,
        hr,
        phase,
        core::ptr::addr_of_mut!(display) as *mut ::core::ffi::c_char,
        0,
    );
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn thread_installation(param: LPVOID) -> DWORD {
    let mut This: *mut InstallEngine = param as *mut InstallEngine;
    let mut comp: *mut ICifComponent = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !(*This).callback.is_null() {
        IInstallEngineCallback_OnStartInstall(
            (*This).callback,
            (*This).thread.download_size,
            (*This).thread.install_size,
        );
    }

    loop {
        hr = get_next_component(
            (*This).thread.enum_comp,
            (*This).thread.operation,
            core::ptr::addr_of_mut!(comp),
        );
        if hr < 0 {
            break;
        }
        if hr == S_FALSE {
            hr = S_OK;
            break;
        }

        hr = process_component(This, comp);
        if hr < 0 {
            break;
        }
    }

    if !(*This).callback.is_null() {
        IInstallEngineCallback_OnStopInstall(
            (*This).callback,
            hr,
            core::ptr::null::<core::ffi::c_char>(),
            0 as DWORD,
        );
    }

    IEnumCifComponents_Release((*This).thread.enum_comp);
    IInstallEngine2_Release(core::ptr::addr_of_mut!((*This).IInstallEngine2_iface));

    set_status(This, ENGINESTATUS_READY as DWORD);
    return 0 as DWORD;
}

unsafe extern "C" fn start_installation(This: *mut InstallEngine, operation: DWORD, jobflags: DWORD) -> HRESULT {
    let mut thread: HANDLE;
    let mut hr: HRESULT = 0;

    (*This).thread.operation = operation;
    (*This).thread.jobflags = jobflags;
    (*This).thread.downloaded_kb = 0;
    (*This).thread.download_start = 0;

    /* Windows sends the OnStartInstall event from a different thread,
     * but OnStartInstall already contains the required download and install size.
     * The only way to signal an error from the thread is to send an OnStopComponent /
     * OnStopInstall signal which can only occur after OnStartInstall. We need to
     * precompute the sizes here to be able inform the application about errors while
     * calculating the required sizes. */

    hr = ICifFile_EnumComponents((*This).icif, core::ptr::addr_of_mut!((*This).thread.enum_comp), 0, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    'error: {
        hr = calc_sizes(
            (*This).thread.enum_comp,
            operation,
            core::ptr::addr_of_mut!((*This).thread.download_size),
            core::ptr::addr_of_mut!((*This).thread.install_size),
        );
        if hr < 0 {
            break 'error;
        }

        IInstallEngine2_AddRef(core::ptr::addr_of_mut!((*This).IInstallEngine2_iface));

        thread = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(thread_installation),
            This as PVOID,
            0,
            core::ptr::null_mut(),
        );
        if thread.is_null() {
            IInstallEngine2_Release(core::ptr::addr_of_mut!((*This).IInstallEngine2_iface));
            hr = E_FAIL;
            break 'error;
        }

        CloseHandle(thread);
        return S_OK;
    }

    IEnumCifComponents_Release((*This).thread.enum_comp);
    return hr;
}

unsafe extern "system" fn InstallEngine_GetEngineStatus(iface: *mut IInstallEngine2, status: *mut DWORD) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    if status.is_null() {
        return E_FAIL;
    }

    *status = (*This).status;
    return S_OK;
}
unsafe extern "system" fn InstallEngine_SetCifFile(
    mut iface: *mut IInstallEngine2,
    mut cab_name: *const ::core::ffi::c_char,
    mut cif_name: *const ::core::ffi::c_char,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%s %s): stub\n", This, debugstr_a(cab_name), debugstr_a(cif_name));
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_DownloadComponents(iface: *mut IInstallEngine2, flags: DWORD) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    /* The interface is not really threadsafe on windows, but we can at least prevent multiple installations */
    if InterlockedCompareExchange(&raw mut (*This).status as *mut LONG, ENGINESTATUS_INSTALLING as LONG, ENGINESTATUS_READY as LONG) != ENGINESTATUS_READY as LONG {
        return E_FAIL;
    }

    if !(*This).callback.is_null() {
        IInstallEngineCallback_OnEngineStatusChange((*This).callback, ENGINESTATUS_INSTALLING as DWORD, 0 as DWORD);
    }

    return start_installation(This, OP_DOWNLOAD as DWORD, flags);
}

unsafe extern "system" fn InstallEngine_InstallComponents(iface: *mut IInstallEngine2, flags: DWORD) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let _ = This;
    let _ = flags;

    return E_NOTIMPL;
}
unsafe extern "system" fn InstallEngine_EnumInstallIDs(
    mut iface: *mut IInstallEngine2,
    mut index: UINT,
    mut id: *mut *mut ::core::ffi::c_char,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%u %p): stub\n", This, index, id);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_EnumDownloadIDs(iface: *mut IInstallEngine2, mut index: UINT, id: *mut *mut c_char) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let mut enum_components: *mut IEnumCifComponents = core::ptr::null_mut();
    let mut comp: *mut ICifComponent = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*This).icif.is_null() || id.is_null() {
        return E_FAIL;
    }

    hr = ICifFile_EnumComponents((*This).icif, core::ptr::addr_of_mut!(enum_components), 0, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    'done: {
        loop {
            hr = IEnumCifComponents_Next(enum_components, core::ptr::addr_of_mut!(comp));
            if hr < 0 {
                break 'done;
            }

            if ICifComponent_GetInstallQueueState(comp) != ActionInstall as DWORD {
                continue;
            }

            if ICifComponent_IsComponentDownloaded(comp) != S_FALSE {
                continue;
            }

            if index == 0 {
                let id_src: *mut c_char = component_get_id(comp);
                *id = CoTaskMemAlloc((strlen(id_src) as SIZE_T).wrapping_add(1 as SIZE_T)) as *mut c_char;

                if !(*id).is_null() {
                    strcpy(*id, id_src);
                } else {
                    hr = E_OUTOFMEMORY;
                }
                break 'done;
            }

            index = index.wrapping_sub(1);
        }
    }

    IEnumCifComponents_Release(enum_components);
    return hr;
}
unsafe extern "system" fn InstallEngine_IsComponentInstalled(
    mut iface: *mut IInstallEngine2,
    mut id: *const ::core::ffi::c_char,
    mut status: *mut DWORD,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%s %p): stub\n", This, debugstr_a(id), status);
    return E_NOTIMPL;
}
unsafe extern "system" fn InstallEngine_RegisterInstallEngineCallback(iface: *mut IInstallEngine2, callback: *mut IInstallEngineCallback) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    (*This).callback = callback;
    return S_OK;
}

unsafe extern "system" fn InstallEngine_UnregisterInstallEngineCallback(iface: *mut IInstallEngine2) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    TRACE!("(%p)\n", This);
    (*This).callback = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "system" fn InstallEngine_SetAction(iface: *mut IInstallEngine2, id: *const i8, action: DWORD, priority: DWORD) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let mut comp: *mut ICifComponent = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p)->(%s %u %u)\n", This, debugstr_a(id), action, priority);

    if (*This).icif.is_null() {
        return E_FAIL; /* FIXME: check error code */
    }

    hr = ICifFile_FindComponent((*This).icif, id, core::ptr::addr_of_mut!(comp));
    if hr < 0 {
        return hr;
    }

    hr = ICifComponent_SetInstallQueueState(comp, action);
    if hr < 0 {
        return hr;
    }

    hr = ICifComponent_SetCurrentPriority(comp, priority);
    return hr;
}

unsafe extern "system" fn InstallEngine_GetSizes(
    iface: *mut IInstallEngine2,
    id: *const core::ffi::c_char,
    sizes: *mut COMPONENT_SIZES,
) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%s %p): stub\n", This, debugstr_a(id), sizes);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_LaunchExtraCommand(
    iface: *mut IInstallEngine2,
    inf_name: *const ::core::ffi::c_char,
    section: *const ::core::ffi::c_char,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    WINE_FIXME!("(%p)->(%s %s): stub\n", This, debugstr_a(inf_name), debugstr_a(section));

    return E_NOTIMPL;
}
unsafe extern "system" fn InstallEngine_GetDisplayName(
    mut iface: *mut IInstallEngine2,
    mut id: *const ::core::ffi::c_char,
    mut name: *const ::core::ffi::c_char,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%s %s): stub\n", This, debugstr_a(id), debugstr_a(name));
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_SetBaseUrl(iface: *mut IInstallEngine2, base_name: *const core::ffi::c_char) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    if !(*This).baseurl.is_null() {
        heap_free((*This).baseurl as *mut core::ffi::c_void);
    }

    (*This).baseurl = strdupA(base_name);
    return if !(*This).baseurl.is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn InstallEngine_SetDownloadDir(
    iface: *mut IInstallEngine2,
    download_dir: *const ::core::ffi::c_char,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_a(download_dir));
    if !(*This).downloaddir.is_null() {
        heap_free((*This).downloaddir as *mut ::core::ffi::c_void);
    }
    (*This).downloaddir = strdupA(download_dir);
    return if !(*This).downloaddir.is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn InstallEngine_SetInstallDrive(iface: *mut IInstallEngine2, drive: ::core::ffi::c_char) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%c): stub\n", This, drive as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_SetInstallOptions(iface: *mut IInstallEngine2, flags: DWORD) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let _ = flags;

    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_SetHWND(iface: *mut IInstallEngine2, hwnd: HWND) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, hwnd);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_SetIStream(iface: *mut IInstallEngine2, stream: *mut IStream) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, stream);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_Abort(iface: *mut IInstallEngine2, flags: DWORD) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let _ = flags;
    let _ = This;

    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_Suspend(iface: *mut IInstallEngine2) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);

    if (*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = (__WINE_DBCL_FIXME) as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            InstallEngine_Suspend_FILE.as_ptr() as *const i8,
            InstallEngine_Suspend_FUNC.as_ptr() as *const i8,
            1060 as i32,
            InstallEngine_Suspend_FMT.as_ptr() as *const i8,
            This,
        );
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine_Resume(mut iface: *mut IInstallEngine2) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn InstallEngine2_SetLocalCif(iface: *mut IInstallEngine2, cif: *const i8) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    let mut hr: HRESULT;

    if !(*This).icif.is_null() {
        ICifFile_Release((*This).icif);
    }

    set_status(This, ENGINESTATUS_LOADING as DWORD);

    hr = GetICifFileFromFile(core::ptr::addr_of_mut!((*This).icif), cif);
    if hr >= 0 {
        set_status(This, ENGINESTATUS_READY as DWORD);
    } else {
        (*This).icif = core::ptr::null_mut();
        set_status(This, ENGINESTATUS_NOTREADY as DWORD);
    }
    return hr;
}
unsafe extern "system" fn InstallEngine2_GetICifFile(
    mut iface: *mut IInstallEngine2,
    mut cif_file: *mut *mut ICifFile,
) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngine2(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, cif_file);
    if (*This).icif.is_null() || cif_file.is_null() {
        return E_FAIL;
    }
    ICifFile_AddRef((*This).icif);
    *cif_file = (*This).icif;
    return S_OK;
}

unsafe extern "system" fn InstallEngineTiming_QueryInterface(iface: *mut IInstallEngineTiming, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut InstallEngine = impl_from_IInstallEngineTiming(iface);
    return IInstallEngine2_QueryInterface(core::ptr::addr_of_mut!((*This).IInstallEngine2_iface), riid, ppv);
}

unsafe extern "system" fn InstallEngineTiming_AddRef(iface: *mut IInstallEngineTiming) -> ULONG {
    let mut This: *mut InstallEngine = impl_from_IInstallEngineTiming(iface);
    return IInstallEngine2_AddRef(core::ptr::addr_of_mut!((*This).IInstallEngine2_iface));
}

unsafe extern "system" fn InstallEngineTiming_Release(iface: *mut IInstallEngineTiming) -> ULONG {
    let mut This: *mut InstallEngine = impl_from_IInstallEngineTiming(iface);
    return IInstallEngine2_Release(core::ptr::addr_of_mut!((*This).IInstallEngine2_iface));
}

unsafe extern "system" fn InstallEngineTiming_GetRates(iface: *mut IInstallEngineTiming, download: *mut DWORD, install: *mut DWORD) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngineTiming(iface);

    *download = 0;
    *install = 0;

    return S_OK;
}
unsafe extern "system" fn InstallEngineTiming_GetInstallProgress(iface: *mut IInstallEngineTiming, progress: *mut INSTALLPROGRESS) -> HRESULT {
    let mut This: *mut InstallEngine = impl_from_IInstallEngineTiming(iface);
    let mut elapsed: ULONGLONG = 0;
    static mut once: ::core::ffi::c_int = 0;

    if once == 0 {
        FIXME!("(%p)->(%p): semi-stub\n", This, progress);
    } else {
        TRACE!("(%p)->(%p): semi-stub\n", This, progress);
    }

    (*progress).dwDownloadKBRemaining = max!((*This).thread.download_size, (*This).thread.downloaded_kb).wrapping_sub((*This).thread.downloaded_kb);

    elapsed = GetTickCount64().wrapping_sub((*This).thread.download_start);
    if (*This).thread.download_start != 0 && (*This).thread.downloaded_kb != 0 && elapsed > 100 as ULONGLONG {
        (*progress).dwDownloadSecsRemaining = ((*progress).dwDownloadKBRemaining as ULONGLONG)
            .wrapping_mul(elapsed)
            .wrapping_div((*This).thread.downloaded_kb.wrapping_mul(1000 as DWORD) as ULONGLONG)
            as DWORD;
    } else {
        (*progress).dwDownloadSecsRemaining = -(1 as ::core::ffi::c_int) as DWORD;
    }

    (*progress).dwInstallKBRemaining = 0 as DWORD;
    (*progress).dwInstallSecsRemaining = -(1 as ::core::ffi::c_int) as DWORD;

    return S_OK;
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", iface, ppv);
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        WINE_TRACE!("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    WINE_FIXME!("(%p)->(%s %p)\n", iface, debugstr_guid(riid as *const _GUID), ppv);
    return E_NOINTERFACE;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn InstallEngineCF_CreateInstance(
    mut iface: *mut IClassFactory,
    mut outer: *mut IUnknown,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut engine: *mut InstallEngine = ::core::ptr::null_mut::<InstallEngine>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p %s %p)\n", outer, debugstr_guid(riid as *const _GUID), ppv);
    engine = heap_alloc_zero((core::mem::size_of::<InstallEngine>() as SIZE_T) as _)
        as *mut InstallEngine;
    if engine.is_null() {
        return E_OUTOFMEMORY;
    }
    (*engine).IInstallEngine2_iface.lpVtbl = &raw const InstallEngine2Vtbl;
    (*engine).IInstallEngineTiming_iface.lpVtbl = &raw const InstallEngineTimingVtbl;
    (*engine).ref_ = 1 as LONG;
    (*engine).status = ENGINESTATUS_NOTREADY as DWORD;
    hres = IInstallEngine2_QueryInterface(&raw mut (*engine).IInstallEngine2_iface, riid, ppv);
    IInstallEngine2_Release(&raw mut (*engine).IInstallEngine2_iface);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(mut hInstDLL: HINSTANCE, mut fdwReason: DWORD, mut lpv: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            instance = hInstDLL;
            DisableThreadLibraryCalls(hInstDLL);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, iid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(rclsid, core::ptr::addr_of!(CLSID_InstallEngine)) != false {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(InstallEngineCF), iid, ppv);
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    return __wine_register_resources(instance as HMODULE);
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    return __wine_unregister_resources(instance as HMODULE);
}

#[no_mangle]
pub unsafe extern "system" fn CheckTrustEx(
    a: LPVOID,
    b: LPVOID,
    c: LPVOID,
    d: LPVOID,
    e: LPVOID,
) -> BOOL {
    FIXME!("%p %p %p %p %p\n", a, b, c, d, e );
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllInstall(bInstall: BOOL, cmdline: LPCWSTR) -> HRESULT {
    FIXME!("(%s, %s): stub\n", if bInstall != 0 { c"TRUE".as_ptr() } else { c"FALSE".as_ptr() }, debugstr_w(cmdline));
    S_OK
}

// COM vtable tables — generated from inseng_main.c by vtbl_gen.py
/// inseng_main.c:305 `static const IBindStatusCallbackVtbl BindStatusCallbackVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BindStatusCallbackVtbl: IBindStatusCallbackVtbl = IBindStatusCallbackVtbl {
    QueryInterface: Some(downloadcb_QueryInterface),
    AddRef: Some(downloadcb_AddRef),
    Release: Some(downloadcb_Release),
    OnStartBinding: Some(downloadcb_OnStartBinding),
    GetPriority: Some(downloadcb_GetPriority),
    OnLowResource: Some(downloadcb_OnLowResource),
    OnProgress: Some(downloadcb_OnProgress),
    OnStopBinding: Some(downloadcb_OnStopBinding),
    GetBindInfo: Some(downloadcb_GetBindInfo),
    OnDataAvailable: Some(downloadcb_OnDataAvailable),
    OnObjectAvailable: Some(downloadcb_OnObjectAvailable),
};

/// inseng_main.c:1111 `static const IInstallEngine2Vtbl InstallEngine2Vtbl`  (slot order: rust:types_amd64.rs)
pub static InstallEngine2Vtbl: IInstallEngine2Vtbl = IInstallEngine2Vtbl {
    QueryInterface: Some(InstallEngine_QueryInterface),
    AddRef: Some(InstallEngine_AddRef),
    Release: Some(InstallEngine_Release),
    GetEngineStatus: Some(InstallEngine_GetEngineStatus),
    SetCifFile: Some(InstallEngine_SetCifFile),
    DownloadComponents: Some(InstallEngine_DownloadComponents),
    InstallComponents: Some(InstallEngine_InstallComponents),
    EnumInstallIDs: Some(InstallEngine_EnumInstallIDs),
    EnumDownloadIDs: Some(InstallEngine_EnumDownloadIDs),
    IsComponentInstalled: Some(InstallEngine_IsComponentInstalled),
    RegisterInstallEngineCallback: Some(InstallEngine_RegisterInstallEngineCallback),
    UnregisterInstallEngineCallback: Some(InstallEngine_UnregisterInstallEngineCallback),
    SetAction: Some(InstallEngine_SetAction),
    GetSizes: Some(InstallEngine_GetSizes),
    LaunchExtraCommand: Some(InstallEngine_LaunchExtraCommand),
    GetDisplayName: Some(InstallEngine_GetDisplayName),
    SetBaseUrl: Some(InstallEngine_SetBaseUrl),
    SetDownloadDir: Some(InstallEngine_SetDownloadDir),
    SetInstallDrive: Some(InstallEngine_SetInstallDrive),
    SetInstallOptions: Some(InstallEngine_SetInstallOptions),
    SetHWND: Some(InstallEngine_SetHWND),
    SetIStream: Some(InstallEngine_SetIStream),
    Abort: Some(InstallEngine_Abort),
    Suspend: Some(InstallEngine_Suspend),
    Resume: Some(InstallEngine_Resume),
    SetLocalCif: Some(InstallEngine2_SetLocalCif),
    GetICifFile: Some(InstallEngine2_GetICifFile),
};

/// inseng_main.c:1197 `static const IInstallEngineTimingVtbl InstallEngineTimingVtbl`  (slot order: rust:types_amd64.rs)
pub static InstallEngineTimingVtbl: IInstallEngineTimingVtbl = IInstallEngineTimingVtbl {
    QueryInterface: Some(InstallEngineTiming_QueryInterface),
    AddRef: Some(InstallEngineTiming_AddRef),
    Release: Some(InstallEngineTiming_Release),
    GetRates: Some(InstallEngineTiming_GetRates),
    GetInstallProgress: Some(InstallEngineTiming_GetInstallProgress),
};

/// inseng_main.c:1264 `static const IClassFactoryVtbl InstallEngineCFVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InstallEngineCFVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(InstallEngineCF_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
