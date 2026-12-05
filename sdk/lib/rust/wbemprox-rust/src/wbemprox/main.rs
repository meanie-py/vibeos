use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut table_list: [*mut list; 5] = [::core::ptr::null::<list>() as *mut list; 5];

static mut wbem_locator_cf: wbemprox_cf = unsafe {
    wbemprox_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const wbemprox_cf_vtbl,
        },
        pfnCreateInstance: Some(
            WbemLocator_create as unsafe extern "C" fn(*mut LPVOID, *const IID) -> HRESULT,
        ),
    }
};

static mut wbem_context_cf: wbemprox_cf = unsafe {
    wbemprox_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const wbemprox_cf_vtbl,
        },
        pfnCreateInstance: Some(
            WbemContext_create
                as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void, *const IID) -> HRESULT,
        ),
    }
};

static mut instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// WINE_DEFAULT_DEBUG_CHANNEL(wbemprox): debug channel is provided by the crate's DPRINT macros.

pub type fnCreateInstance = Option<unsafe extern "C" fn(ppObj: *mut LPVOID, riid: REFIID) -> HRESULT>;

#[repr(C)]
pub struct wbemprox_cf {
    pub IClassFactory_iface: IClassFactory,
    pub pfnCreateInstance: fnCreateInstance,
}
pub type Pwbemprox_cf = *mut wbemprox_cf;


unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut wbemprox_cf {
    return CONTAINING_RECORD!(iface, wbemprox_cf, IClassFactory_iface);
}

unsafe extern "system" fn wbemprox_cf_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != false
    {
        IClassFactory_AddRef(iface);
        *ppobj = iface as LPVOID;
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn wbemprox_cf_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn wbemprox_cf_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn wbemprox_cf_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: LPUNKNOWN,
    riid: REFIID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut wbemprox_cf = impl_from_IClassFactory(iface);

    *ppobj = core::ptr::null_mut();

    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    return (*This)
        .pfnCreateInstance
        .unwrap_unchecked()(ppobj, riid);
}
unsafe extern "system" fn wbemprox_cf_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // FIXME("(%p)->(%d)\n", iface, dolock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        instance = hinstDLL;
        DisableThreadLibraryCalls(hinstDLL as HMODULE);
        init_table_list();
    } else if fdwReason == DLL_PROCESS_DETACH {
        if !lpvReserved.is_null() {
        } else {
            free_dynamic_tables();
        }
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    iid: *const IID,
    mut ppv: *mut LPVOID,
) -> HRESULT {
    let mut cf: *mut IClassFactory = ::core::ptr::null_mut::<IClassFactory>();
    WINE_TRACE!("%s %s %p\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(iid as *const _GUID), ppv);
    if IsEqualGUID!(rclsid, &raw const CLSID_WbemLocator)
        || IsEqualGUID!(rclsid, &raw const CLSID_WbemAdministrativeLocator)
    {
        cf = &raw mut wbem_locator_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_WbemContext) {
        cf = &raw mut wbem_context_cf.IClassFactory_iface;
    }
    if cf.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    return IClassFactory_QueryInterface(cf, iid, ppv as *mut *mut ::core::ffi::c_void);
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
    return __wine_unregister_resources(instance);
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:95 `static const IClassFactoryVtbl wbemprox_cf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static wbemprox_cf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(wbemprox_cf_QueryInterface),
    AddRef: Some(wbemprox_cf_AddRef),
    Release: Some(wbemprox_cf_Release),
    CreateInstance: Some(wbemprox_cf_CreateInstance),
    LockServer: Some(wbemprox_cf_LockServer),
};
