use crate::hnetcfg::port::IUPnPNAT_create;
use crate::hnetcfg::apps::NetFwAuthorizedApplication_create;
use crate::hnetcfg::manager::NetFwMgr_create;
use crate::hnetcfg::port::NetFwOpenPort_create;
use crate::hnetcfg::policy::NetFwPolicy2_create;
use crate::hnetcfg::policy::NetFwRule_create;
use crate::hnetcfg::apps::release_typelib;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut fw_manager_cf: hnetcfg_cf = unsafe {
    hnetcfg_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const hnetcfg_cf_vtbl,
        },
        pfnCreateInstance: Some(
            NetFwMgr_create as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }
};

static mut fw_app_cf: hnetcfg_cf = unsafe {
    hnetcfg_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const hnetcfg_cf_vtbl,
        },
        pfnCreateInstance: Some(
            NetFwAuthorizedApplication_create
                as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }
};

static mut fw_openport_cf: hnetcfg_cf = unsafe {
    hnetcfg_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const hnetcfg_cf_vtbl,
        },
        pfnCreateInstance: Some(
            NetFwOpenPort_create as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }
};

static mut fw_policy2_cf: hnetcfg_cf = unsafe {
    hnetcfg_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const hnetcfg_cf_vtbl,
        },
        pfnCreateInstance: Some(
            NetFwPolicy2_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut fw_rule_cf: hnetcfg_cf = unsafe {
    hnetcfg_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const hnetcfg_cf_vtbl,
        },
        pfnCreateInstance: Some(
            NetFwRule_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut upnpnat_cf: hnetcfg_cf = unsafe {
    hnetcfg_cf {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const hnetcfg_cf_vtbl,
        },
        pfnCreateInstance: Some(
            IUPnPNAT_create
                as unsafe extern "C" fn(*mut IUnknown, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

#[repr(C)]
pub struct hnetcfg_cf {
    pub IClassFactory_iface: IClassFactory,
    pub pfnCreateInstance: fnCreateInstance,
}

pub type Phnetcfg_cf = *mut hnetcfg_cf;

pub type fnCreateInstance =
    Option<unsafe extern "C" fn(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT>;

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut hnetcfg_cf {
    CONTAINING_RECORD!(iface, hnetcfg_cf, IClassFactory_iface)
}
unsafe extern "system" fn hnetcfg_cf_QueryInterface(
    iface: *mut IClassFactory,
    riid: *const IID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
        || IsEqualGUID!(riid, &raw const IID_IClassFactory) != false
    {
        IClassFactory_AddRef(iface);
        *ppobj = iface as LPVOID;
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn hnetcfg_cf_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn hnetcfg_cf_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn hnetcfg_cf_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: LPUNKNOWN,
    riid: REFIID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut hnetcfg_cf = impl_from_IClassFactory(iface);
    let mut r: HRESULT;
    let mut punk: *mut IUnknown = core::mem::zeroed();

    *ppobj = core::ptr::null_mut();

    if !pOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    r = (*This).pfnCreateInstance.unwrap_unchecked()(
        pOuter as *mut IUnknown,
        &raw mut punk as *mut LPVOID,
    );
    if r < 0 {
        return r;
    }

    r = IUnknown_QueryInterface(punk, riid, ppobj);
    if r < 0 {
        return r;
    }

    IUnknown_Release(punk);
    return r;
}
unsafe extern "system" fn hnetcfg_cf_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    FIXME!("(%p)->(%d)\n", iface, dolock);
    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, reserved: LPVOID) -> BOOL {
    TRACE!("(0x%p, %ld, %p)\n", hInstDLL, fdwReason, reserved);
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL);
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
            } else {
                release_typelib();
            }
        }
        _ => {}
    }
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    iid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    TRACE!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(iid), ppv);
    let mut cf: *mut IClassFactory = core::ptr::null_mut::<IClassFactory>();

    if IsEqualGUID!(rclsid, &raw const CLSID_NetFwMgr) {
        cf = &raw mut fw_manager_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_NetFwAuthorizedApplication) {
        cf = &raw mut fw_app_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_NetFwOpenPort) {
        cf = &raw mut fw_openport_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_NetFwPolicy2) {
        cf = &raw mut fw_policy2_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_NetFwRule) {
        cf = &raw mut fw_rule_cf.IClassFactory_iface;
    } else if IsEqualGUID!(rclsid, &raw const CLSID_UPnPNAT) {
        cf = &raw mut upnpnat_cf.IClassFactory_iface;
    }

    if cf.is_null() {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    return IClassFactory_QueryInterface(cf, iid, ppv as *mut *mut core::ffi::c_void);
}

// COM vtable tables — generated from hnetcfg.c by vtbl_gen.py
/// hnetcfg.c:103 `static const IClassFactoryVtbl hnetcfg_cf_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static hnetcfg_cf_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(hnetcfg_cf_QueryInterface),
    AddRef: Some(hnetcfg_cf_AddRef),
    Release: Some(hnetcfg_cf_Release),
    CreateInstance: Some(hnetcfg_cf_CreateInstance),
    LockServer: Some(hnetcfg_cf_LockServer),
};
