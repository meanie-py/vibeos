use crate::ieframe::inetfolder::CInternetFolder_CreateInstance;
use crate::ieframe::urlhist::CUrlHistory_Create;
use crate::ieframe::iexplore::InternetExplorerManager_Create;
use crate::ieframe::iexplore::InternetExplorer_Create;
use crate::ieframe::intshcut::InternetShortcut_Create;
use crate::ieframe::webbrowser::WebBrowserV1_Create;
use crate::ieframe::webbrowser::WebBrowser_Create;
use crate::ieframe::iexplore::register_iewindow_class;
use crate::ieframe::iexplore::unregister_iewindow_class;
use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut module_ref: LONG = 0 as LONG;

#[no_mangle]
pub static mut ieframe_instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut typeinfos: [*mut ITypeInfo; 3] = [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 3];

static mut tid_ids: [*const IID; 3] = unsafe {
    [
        &raw const CLSID_WebBrowser,
        &raw const CLSID_WebBrowser_V1,
        &raw const IID_IWebBrowser2,
    ]
};

static mut WebBrowserFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const WebBrowserFactoryVtbl,
    }
};

static mut WebBrowserV1Factory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const WebBrowserV1FactoryVtbl,
    }
};

static mut InternetShortcutFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const InternetShortcutFactoryVtbl,
    }
};

static mut CUrlHistoryFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const CUrlHistoryFactoryVtbl,
    }
};

static mut CInternetFolderFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const CInternetFolderFactoryVtbl,
    }
};

#[no_mangle]
pub static mut InternetExplorerFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const InternetExplorerFactoryVtbl,
    }
};

#[no_mangle]
pub static mut InternetExplorerManagerFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const InternetExplorerManagerFactoryVtbl,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(ieframe);

unsafe extern "C" fn load_typelib() -> HRESULT {
    let mut hres: HRESULT;
    let mut tl: *mut ITypeLib = core::ptr::null_mut();

    hres = LoadRegTypeLib(
        &raw const LIBID_SHDocVw,
        1,
        1,
        LOCALE_SYSTEM_DEFAULT,
        &raw mut tl,
    );
    if hres < 0 {
        ERR!("LoadRegTypeLib failed: %08lx\n", hres);
        return hres;
    }

    if !InterlockedCompareExchangePointer(
        &raw mut typelib as *mut *mut core::ffi::c_void,
        tl as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        ITypeLib_Release(tl);
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_typeinfo(tid: tid_t, typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hres: HRESULT;

    if typelib.is_null() {
        hres = load_typelib();
    }
    if typelib.is_null() {
        return hres;
    }

    if typeinfos[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut();

        hres = ITypeLib_GetTypeInfoOfGuid(typelib, tid_ids[tid as usize], &mut ti);
        if hres < 0 {
            ERR!(
                "GetTypeInfoOfGuid(%s) failed: %08lx\n",
                debugstr_guid(tid_ids[tid as usize]),
                hres
            );
            return hres;
        }

        if InterlockedCompareExchangePointer(
            (&raw mut typeinfos as *mut *mut ITypeInfo).add(tid as usize) as *mut *mut core::ffi::c_void,
            ti as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        ) != 0
        {
            ITypeInfo_Release(ti);
        }
    }

    *typeinfo = typeinfos[tid as usize];
    S_OK
}

unsafe extern "C" fn release_typelib() {
    let mut i: u32;

    if typelib.is_null() {
        return;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE(typeinfos) {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    ITypeLib_Release(typelib);
}
unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&IID_IUnknown, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IClassFactory, riid) != 0 {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    E_NOINTERFACE
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, fLock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, lpv: LPVOID) -> BOOL {
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/ieframe_main.c\0"
                .as_ptr() as *const i8,
            b"DllMain\0".as_ptr() as *const i8,
            200i32,
            b"(%p %ld %p)\n\0".as_ptr() as *const i8,
            hInstDLL,
            fdwReason,
            lpv,
        );
    }
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            ieframe_instance = hInstDLL;
            register_iewindow_class();
            DisableThreadLibraryCalls(ieframe_instance);
        }
        DLL_PROCESS_DETACH => {
            if !lpv.is_null() {
            } else {
                unregister_iewindow_class();
                release_typelib();
            }
        }
        _ => {}
    }
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualGUID(&CLSID_WebBrowser, rclsid) {
        return IClassFactory_QueryInterface(&raw mut WebBrowserFactory, riid, ppv);
    }

    if IsEqualGUID(&CLSID_WebBrowser_V1, rclsid) {
        return IClassFactory_QueryInterface(&raw mut WebBrowserV1Factory, riid, ppv);
    }

    if IsEqualGUID(rclsid, &CLSID_InternetShortcut) {
        return IClassFactory_QueryInterface(&raw mut InternetShortcutFactory, riid, ppv);
    }

    if IsEqualGUID(&CLSID_CUrlHistory, rclsid) {
        return IClassFactory_QueryInterface(&raw mut CUrlHistoryFactory, riid, ppv);
    }

    if IsEqualGUID(&CLSID_Internet, rclsid) {
        return IClassFactory_QueryInterface(&raw mut CInternetFolderFactory, riid, ppv);
    }

    FIXME!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(riid), ppv);
    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    return if module_ref != 0 { S_FALSE } else { S_OK };
}

#[no_mangle]
pub unsafe extern "system" fn IEGetWriteableHKCU(pkey: *mut HKEY) -> HRESULT {
    // FIXME("(%p) stub\n", pkey);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn SetQueryNetSessionCount(session_op: DWORD) -> LONG {
    static mut session_count: LONG = 0;

    match session_op {
        SESSION_QUERY => {
            return session_count;
        }
        SESSION_INCREMENT => {
            return InterlockedIncrement(&raw mut session_count as *mut LONG);
        }
        SESSION_DECREMENT => {
            return InterlockedDecrement(&raw mut session_count as *mut LONG);
        }
        _ => {}
    }

    return 0;
}

// COM vtable tables — generated from ieframe_main.c by vtbl_gen.py
/// ieframe_main.c:141 `static const IClassFactoryVtbl WebBrowserFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WebBrowserFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(WebBrowser_Create),
    LockServer: Some(ClassFactory_LockServer),
};

/// ieframe_main.c:151 `static const IClassFactoryVtbl WebBrowserV1FactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WebBrowserV1FactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(WebBrowserV1_Create),
    LockServer: Some(ClassFactory_LockServer),
};

/// ieframe_main.c:161 `static const IClassFactoryVtbl InternetShortcutFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetShortcutFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(InternetShortcut_Create),
    LockServer: Some(ClassFactory_LockServer),
};

/// ieframe_main.c:171 `static const IClassFactoryVtbl CUrlHistoryFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static CUrlHistoryFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(CUrlHistory_Create),
    LockServer: Some(ClassFactory_LockServer),
};

/// ieframe_main.c:184 `static const IClassFactoryVtbl CInternetFolderFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static CInternetFolderFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(CInternetFolder_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// ieframe_main.c:254 `static const IClassFactoryVtbl InternetExplorerFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetExplorerFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(InternetExplorer_Create),
    LockServer: Some(ClassFactory_LockServer),
};

/// ieframe_main.c:264 `static const IClassFactoryVtbl InternetExplorerManagerFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetExplorerManagerFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(InternetExplorerManager_Create),
    LockServer: Some(ClassFactory_LockServer),
};
