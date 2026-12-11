use crate::wbemdisp::locator::SWbemLocator_create;
use crate::wbemdisp::locator::locator;
use crate::wbemdisp::locator::services;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut winmgmts: IParseDisplayName = unsafe {
    IParseDisplayName {
        lpVtbl: &raw const WinMGMTSVtbl,
    }
};

static mut swbem_locator_cf: factory = unsafe {
    factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const factory_vtbl,
        },
        fnCreateInstance: Some(SWbemLocator_create as unsafe extern "C" fn(*mut LPVOID) -> HRESULT),
    }
};

static mut winmgmts_cf: factory = unsafe {
    factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const factory_vtbl,
        },
        fnCreateInstance: Some(
            WinMGMTS_create as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct moniker {
    pub IMoniker_iface: IMoniker,
    pub refs: LONG,
    pub obj: *mut IUnknown,
}
pub type Pmoniker = *mut moniker;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct factory {
    pub IClassFactory_iface: IClassFactory,
    pub fnCreateInstance: Option<unsafe extern "C" fn(*mut LPVOID) -> HRESULT>,
}
pub type Pfactory = *mut factory;

unsafe extern "C" fn impl_from_IMoniker(iface: *mut IMoniker) -> *mut moniker {
    return CONTAINING_RECORD!(iface, moniker, IMoniker_iface);
}

unsafe extern "system" fn moniker_AddRef(iface: *mut IMoniker) -> ULONG {
    let moniker: *mut moniker = impl_from_IMoniker(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*moniker).refs) as *mut LONG) as ULONG;
}

unsafe extern "system" fn moniker_Release(iface: *mut IMoniker) -> ULONG {
    let moniker: *mut moniker = impl_from_IMoniker(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*moniker).refs));
    if refs == 0 {
        IUnknown_Release((*moniker).obj);
        heap_free(moniker as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn moniker_QueryInterface(iface: *mut IMoniker, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let moniker: *mut moniker = impl_from_IMoniker(iface);

    if IsEqualGUID!(riid, &raw const IID_IMoniker) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IMoniker_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn moniker_GetClassID(
    iface: *mut IMoniker,
    pClassID: *mut CLSID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_IsDirty(iface: *mut IMoniker) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Load(iface: *mut IMoniker, pStm: *mut IStream) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Save(
    iface: *mut IMoniker,
    pStm: *mut IStream,
    fClearDirty: BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_GetSizeMax(
    iface: *mut IMoniker,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn moniker_BindToObject(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    riidResult: *const IID,
    ppvResult: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let moniker: *mut moniker = impl_from_IMoniker(iface);

    IUnknown_QueryInterface((*moniker).obj, riidResult, ppvResult)
}
unsafe extern "system" fn moniker_BindToStorage(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    riid: REFIID,
    ppvObj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Reduce(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    dwReduceHowFar: DWORD,
    ppmkToLeft: *mut *mut IMoniker,
    ppmkReduced: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_ComposeWith(
    iface: *mut IMoniker,
    pmkRight: *mut IMoniker,
    fOnlyIfNotGeneric: BOOL,
    ppmkComposite: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Enum(
    iface: *mut IMoniker,
    fForward: BOOL,
    ppenumMoniker: *mut *mut IEnumMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_IsEqual(
    iface: *mut IMoniker,
    pmkOtherMoniker: *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Hash(iface: *mut IMoniker, pdwHash: *mut DWORD) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_IsRunning(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pmkNewlyRunning: *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_GetTimeOfLastChange(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pFileTime: *mut FILETIME,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_Inverse(
    iface: *mut IMoniker,
    ppmk: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_CommonPrefixWith(
    iface: *mut IMoniker,
    pmkOther: *mut IMoniker,
    ppmkPrefix: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_RelativePathTo(
    iface: *mut IMoniker,
    pmkOther: *mut IMoniker,
    ppmkRelPath: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_GetDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    ppszDisplayName: *mut LPOLESTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_ParseDisplayName(
    iface: *mut IMoniker,
    pbc: *mut IBindCtx,
    pmkToLeft: *mut IMoniker,
    pszDisplayName: LPOLESTR,
    pchEaten: *mut ULONG,
    ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn moniker_IsSystemMoniker(
    iface: *mut IMoniker,
    pdwMksys: *mut DWORD,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Moniker_create(unk: *mut IUnknown, obj: *mut *mut IMoniker) -> HRESULT {
    TRACE!("%p, %p\n", unk, obj);
    let mut moniker: *mut moniker;

    moniker = heap_alloc((core::mem::size_of::<moniker>() as SIZE_T) as _) as *mut moniker;
    if moniker.is_null() {
        return E_OUTOFMEMORY;
    }
    (*moniker).IMoniker_iface.lpVtbl = &raw const moniker_vtbl;
    (*moniker).refs = 1;
    (*moniker).obj = unk;
    IUnknown_AddRef((*moniker).obj);

    *obj = &raw mut (*moniker).IMoniker_iface;

    return S_OK;
}

unsafe extern "system" fn WinMGMTS_QueryInterface(iface: *mut IParseDisplayName, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IParseDisplayName) {
        *ppv = iface as *mut core::ffi::c_void;
    } else {
        WARN!("Unsupported riid %s\n", debugstr_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn WinMGMTS_AddRef(iface: *mut IParseDisplayName) -> ULONG {
    2
}
unsafe extern "system" fn WinMGMTS_Release(iface: *mut IParseDisplayName) -> ULONG {
    1
}

unsafe extern "C" fn parse_path(
    str: *const WCHAR,
    server: *mut BSTR,
    namespace: *mut BSTR,
    relative: *mut BSTR,
) -> HRESULT {
    let mut path: *mut IWbemPath = core::ptr::null_mut();
    let mut len: ULONG;
    let mut hr: HRESULT;

    *relative = core::ptr::null_mut();
    *namespace = *relative;
    *server = *namespace;

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_WbemDefPath),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IWbemPath),
        &mut path as *mut *mut IWbemPath as *mut LPVOID,
    );
    if hr != S_OK {
        return hr;
    }

    hr = IWbemPath_SetText(path, WBEMPATH_CREATE_ACCEPT_ALL, str);
    'done: {
        if hr != S_OK {
            break 'done;
        }

        len = 0;
        hr = IWbemPath_GetServer(path, &mut len, core::ptr::null_mut());
        if hr == S_OK {
            *server = SysAllocStringLen(core::ptr::null_mut(), len);
            if (*server).is_null() {
                hr = E_OUTOFMEMORY;
                break 'done;
            }
            hr = IWbemPath_GetServer(path, &mut len, *server);
            if hr != S_OK {
                break 'done;
            }
        }

        len = 0;
        hr = IWbemPath_GetText(path, (WBEMPATH_GET_NAMESPACE_ONLY) as LONG, &mut len, core::ptr::null_mut());
        if hr == S_OK {
            *namespace = SysAllocStringLen(core::ptr::null_mut(), len);
            if (*namespace).is_null() {
                hr = E_OUTOFMEMORY;
                break 'done;
            }
            hr = IWbemPath_GetText(path, (WBEMPATH_GET_NAMESPACE_ONLY) as LONG, &mut len, *namespace);
            if hr != S_OK {
                break 'done;
            }
        }

        len = 0;
        hr = IWbemPath_GetText(path, (WBEMPATH_GET_RELATIVE_ONLY) as LONG, &mut len, core::ptr::null_mut());
        if hr == S_OK {
            *relative = SysAllocStringLen(core::ptr::null_mut(), len);
            if (*relative).is_null() {
                hr = E_OUTOFMEMORY;
                break 'done;
            }
            hr = IWbemPath_GetText(path, (WBEMPATH_GET_RELATIVE_ONLY) as LONG, &mut len, *relative);
        }
    }

    IWbemPath_Release(path);
    if hr != S_OK {
        SysFreeString(*server);
        SysFreeString(*namespace);
        SysFreeString(*relative);
    }
    hr
}

unsafe extern "system" fn WinMGMTS_ParseDisplayName(
    iface: *mut IParseDisplayName,
    pbc: *mut IBindCtx,
    pszDisplayName: LPOLESTR,
    pchEaten: *mut ULONG,
    ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    static prefixW: [u16; 10] = [0x0077u16, 0x0069, 0x006E, 0x006D, 0x0067, 0x006D, 0x0074, 0x0073, 0x003A, 0x0000];
    let prefix_len: DWORD = (ARRAY_SIZE!(prefixW) - 1) as DWORD;
    let mut locator: *mut ISWbemLocator = core::ptr::null_mut();
    let mut services: *mut ISWbemServices = core::ptr::null_mut();
    let mut obj: *mut ISWbemObject = core::ptr::null_mut();
    let mut server: BSTR = core::ptr::null_mut();
    let mut namespace: BSTR = core::ptr::null_mut();
    let mut relative: BSTR = core::ptr::null_mut();
    let mut p: *mut WCHAR;
    let mut hr: HRESULT;

    'done: {
        if _wcsnicmp(pszDisplayName, prefixW.as_ptr(), prefix_len as usize) != 0 {
            return MK_E_SYNTAX;
        }

        p = pszDisplayName.add(prefix_len as usize);
        if *p == '{' as WCHAR {
            while *p != 0 && *p != '}' as WCHAR {
                p = p.add(1);
            }
            if *p == '}' as WCHAR {
                p = p.add(1);
            }
            if *p == '!' as WCHAR {
                p = p.add(1);
            }
        }
        hr = parse_path(p, &mut server, &mut namespace, &mut relative);
        if hr != S_OK {
            return hr;
        }

        hr = SWbemLocator_create(&mut locator as *mut _ as *mut *mut core::ffi::c_void);
        if hr != S_OK {
            break 'done;
        }

        hr = ISWbemLocator_ConnectServer(
            locator,
            server,
            namespace,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
            &mut services,
        );
        if hr != S_OK {
            break 'done;
        }

        if relative.is_null() || *relative == 0 {
            Moniker_create(services as *mut IUnknown, ppmkOut);
        } else {
            hr = ISWbemServices_Get(
                services,
                relative,
                0,
                core::ptr::null_mut(),
                &mut obj,
            );
            if hr != S_OK {
                break 'done;
            }
            hr = Moniker_create(obj as *mut IUnknown, ppmkOut);
        }
    }

    // done:
    if !obj.is_null() {
        ISWbemObject_Release(obj);
    }
    if !services.is_null() {
        ISWbemServices_Release(services);
    }
    if !locator.is_null() {
        ISWbemLocator_Release(locator);
    }
    SysFreeString(server);
    SysFreeString(namespace);
    SysFreeString(relative);
    if hr == S_OK {
        *pchEaten = lstrlenW(pszDisplayName) as ULONG;
    }
    hr
}

unsafe extern "C" fn WinMGMTS_create(ppv: *mut LPVOID) -> HRESULT {
    *ppv = core::ptr::addr_of_mut!(winmgmts) as LPVOID;
    S_OK
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut factory {
    return CONTAINING_RECORD!(iface, factory, IClassFactory_iface);
}

unsafe extern "system" fn factory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, obj: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) || IsEqualGUID!(riid, &IID_IClassFactory) {
        IClassFactory_AddRef(iface);
        *obj = iface as LPVOID;
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn factory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn factory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn factory_CreateInstance(
    iface: *mut IClassFactory,
    outer: LPUNKNOWN,
    riid: *const IID,
    obj: *mut LPVOID,
) -> HRESULT {
    let factory: *mut factory = impl_from_IClassFactory(iface);
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;

    *obj = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    hr = (*factory).fnCreateInstance.unwrap_unchecked()(&raw mut unk as *mut LPVOID);
    if hr < 0 {
        return hr;
    }

    hr = IUnknown_QueryInterface(unk, riid, obj);
    IUnknown_Release(unk);
    return hr;
}
unsafe extern "system" fn factory_LockServer(
    iface: *mut IClassFactory,
    lock: BOOL,
) -> HRESULT {
    FIXME!("%p, %d\n", iface, lock);
    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    let _ = reserved;
    match reason {
        DLL_PROCESS_ATTACH => {
            instance = hinst;
            DisableThreadLibraryCalls(hinst);
        }
        _ => {}
    }
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    iid: *const IID,
    obj: *mut LPVOID,
) -> HRESULT {
    TRACE!("%s, %s, %p\n", debugstr_guid(rclsid), debugstr_guid(iid), obj);
    let mut cf: *mut IClassFactory = core::ptr::null_mut::<IClassFactory>();

    if IsEqualGUID!(rclsid, &raw const CLSID_SWbemLocator) {
        cf = &raw mut swbem_locator_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_WinMGMTS) {
        cf = &raw mut winmgmts_cf.IClassFactory_iface;
    } else {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    return IClassFactory_QueryInterface(cf, iid, obj);
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    return __wine_register_resources(instance);
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    __wine_unregister_resources(instance)
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:237 `static const IMonikerVtbl moniker_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static moniker_vtbl: IMonikerVtbl = IMonikerVtbl {
    QueryInterface: Some(moniker_QueryInterface),
    AddRef: Some(moniker_AddRef),
    Release: Some(moniker_Release),
    GetClassID: Some(moniker_GetClassID),
    IsDirty: Some(moniker_IsDirty),
    Load: Some(moniker_Load),
    Save: Some(moniker_Save),
    GetSizeMax: Some(moniker_GetSizeMax),
    BindToObject: Some(moniker_BindToObject),
    BindToStorage: Some(moniker_BindToStorage),
    Reduce: Some(moniker_Reduce),
    ComposeWith: Some(moniker_ComposeWith),
    Enum: Some(moniker_Enum),
    IsEqual: Some(moniker_IsEqual),
    Hash: Some(moniker_Hash),
    IsRunning: Some(moniker_IsRunning),
    GetTimeOfLastChange: Some(moniker_GetTimeOfLastChange),
    Inverse: Some(moniker_Inverse),
    CommonPrefixWith: Some(moniker_CommonPrefixWith),
    RelativePathTo: Some(moniker_RelativePathTo),
    GetDisplayName: Some(moniker_GetDisplayName),
    ParseDisplayName: Some(moniker_ParseDisplayName),
    IsSystemMoniker: Some(moniker_IsSystemMoniker),
};

/// main.c:423 `static const IParseDisplayNameVtbl WinMGMTSVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WinMGMTSVtbl: IParseDisplayNameVtbl = IParseDisplayNameVtbl {
    QueryInterface: Some(WinMGMTS_QueryInterface),
    AddRef: Some(WinMGMTS_AddRef),
    Release: Some(WinMGMTS_Release),
    ParseDisplayName: Some(WinMGMTS_ParseDisplayName),
};

/// main.c:498 `static const IClassFactoryVtbl factory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static factory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(factory_QueryInterface),
    AddRef: Some(factory_AddRef),
    Release: Some(factory_Release),
    CreateInstance: Some(factory_CreateInstance),
    LockServer: Some(factory_LockServer),
};
