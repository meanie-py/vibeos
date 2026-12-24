use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut COMDLG32_hInstance: HINSTANCE =
    ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut COMDLG32_OpenFileLock: CRITICAL_SECTION = _RTL_CRITICAL_SECTION {
    DebugInfo: ::core::ptr::null::<_RTL_CRITICAL_SECTION_DEBUG>()
        as *mut _RTL_CRITICAL_SECTION_DEBUG,
    LockCount: 0,
    RecursionCount: 0,
    OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    SpinCount: 0,
};

#[no_mangle]
pub static mut COMDLG32_hActCtx: HANDLE = unsafe { INVALID_HANDLE_VALUE };

static mut COMDLG32_TlsIndex: DWORD = TLS_OUT_OF_INDEXES;

// WINE_DEFAULT_DEBUG_CHANNEL(commdlg): debug-channel registration, no Rust declaration emitted.

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub cf: unsafe extern "C" fn(*mut IUnknown, REFIID, *mut LPVOID) -> HRESULT,
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstance: HINSTANCE, Reason: DWORD, Reserved: LPVOID) -> BOOL {
    TRACE!("(%p, %ld, %p)\n", hInstance, Reason, Reserved);

    'sw: {
        match Reason {
            DLL_PROCESS_ATTACH => {
                let mut actctx: ACTCTXW = core::mem::zeroed();

                COMDLG32_hInstance = hInstance;
                DisableThreadLibraryCalls(hInstance);

                InitializeCriticalSection(core::ptr::addr_of_mut!(COMDLG32_OpenFileLock));

                actctx.cbSize = core::mem::size_of::<ACTCTXW>() as ULONG;
                actctx.hModule = COMDLG32_hInstance;
                actctx.lpResourceName = MAKEINTRESOURCEW!(123);
                actctx.dwFlags = ACTCTX_FLAG_HMODULE_VALID | ACTCTX_FLAG_RESOURCE_NAME_VALID;
                COMDLG32_hActCtx = CreateActCtxW(core::ptr::addr_of_mut!(actctx));
                if COMDLG32_hActCtx == INVALID_HANDLE_VALUE {
                    ERR!("failed to create activation context, last error %lu\n", GetLastError());
                }

                break 'sw;
            }
            DLL_PROCESS_DETACH => {
                if !Reserved.is_null() {
                    break 'sw;
                }
                if COMDLG32_TlsIndex != TLS_OUT_OF_INDEXES {
                    TlsFree(COMDLG32_TlsIndex);
                }
                if COMDLG32_hActCtx != INVALID_HANDLE_VALUE {
                    ReleaseActCtx(COMDLG32_hActCtx);
                }
                DeleteCriticalSection(core::ptr::addr_of_mut!(COMDLG32_OpenFileLock));

                break 'sw;
            }
            _ => {}
        }
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn COMDLG32_AllocMem(size: ::core::ffi::c_int) -> LPVOID {
    let mut ptr: *mut ::core::ffi::c_void = heap_alloc_zero((size as SIZE_T) as _);

    if ptr.is_null() {
        COMDLG32_SetCommDlgExtendedError(CDERR_MEMALLOCFAILURE as DWORD);
        return core::ptr::null_mut();
    }

    return ptr as LPVOID;
}
#[no_mangle]
pub unsafe extern "C" fn COMDLG32_SetCommDlgExtendedError(err: DWORD) {
    if COMDLG32_TlsIndex == TLS_OUT_OF_INDEXES {
        COMDLG32_TlsIndex = TlsAlloc();
    }
    if COMDLG32_TlsIndex != TLS_OUT_OF_INDEXES {
        TlsSetValue(COMDLG32_TlsIndex, err as DWORD_PTR as LPVOID);
    } else {
        FIXME!("No Tls Space\n");
    }
}

#[no_mangle]
pub unsafe extern "system" fn CommDlgExtendedError() -> DWORD {
    if COMDLG32_TlsIndex != TLS_OUT_OF_INDEXES {
        return TlsGetValue(COMDLG32_TlsIndex) as DWORD_PTR as DWORD;
    } else {
        return 0 as DWORD; /* we never set an error, so there isn't one */
    }
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return CONTAINING_RECORD!(iface, IClassFactoryImpl, IClassFactory_iface);
}

unsafe extern "system" fn CDLGCF_QueryInterface(
    iface: *mut IClassFactory,
    riid: REFIID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppobj.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false
    {
        *ppobj = iface as *mut core::ffi::c_void;
        IClassFactory_AddRef(iface);
        return S_OK;
    }

    WARN!("Interface not supported.\n");

    *ppobj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn CDLGCF_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn CDLGCF_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn CDLGCF_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: *mut IUnknown,
    riid: *const IID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    return ((*This).cf)(pOuter, riid, ppobj);
}
unsafe extern "system" fn CDLGCF_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("%p (%d)\n", iface, dolock);
    S_OK
}

// EMPTY-BY-DESIGN: the class factories are only built for Vista and later; see below.
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    // cdlg32.c guards the FileOpenDialog/FileSaveDialog factories with
    // `#if (DLL_EXPORT_VERSION >= _WIN32_WINNT_VISTA)`, dead in this build (itemdlg.c, which
    // defines their constructors, compiles to nothing): the live C is this one return.
    let _ = (rclsid, riid, ppv);
    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from cdlg32.c by vtbl_gen.py
/// cdlg32.c:228 `static const IClassFactoryVtbl CDLGCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static CDLGCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(CDLGCF_QueryInterface),
    AddRef: Some(CDLGCF_AddRef),
    Release: Some(CDLGCF_Release),
    CreateInstance: Some(CDLGCF_CreateInstance),
    LockServer: Some(CDLGCF_LockServer),
};
