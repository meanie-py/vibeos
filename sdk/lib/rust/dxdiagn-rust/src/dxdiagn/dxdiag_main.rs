use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_DxDiagProvider: GUID = _GUID {
    Data1: 0xa65b8071 as ::core::ffi::c_uint,
    Data2: 0x3bfe as ::core::ffi::c_ushort,
    Data3: 0x4213 as ::core::ffi::c_ushort,
    Data4: [
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut dxdiagn_instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut DXDIAGN_refCount: LONG = 0 as LONG;

static mut DXDiag_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const DXDiagCF_Vtbl,
        },
    }
};

// #define COBJMACROS: object-like macro with no value; no Rust declaration needed.

// WINE_DEFAULT_DEBUG_CHANNEL(dxdiag): Wine debug-channel registration for this file.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
}

pub type PIClassFactoryImpl = *mut IClassFactoryImpl;
#[no_mangle]
pub unsafe extern "system" fn DllMain(mut hInstDLL: HINSTANCE, mut fdwReason: DWORD, mut lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH as DWORD {
        dxdiagn_instance = hInstDLL;
        DisableThreadLibraryCalls(hInstDLL as HMODULE);
    }
    return TRUE as BOOL;
}

unsafe extern "system" fn DXDiagCF_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
  if ppv.is_null() {
    return E_POINTER;
  }

  if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) {
    TRACE!("(%p)->(IID_IUnknown %p)\n", iface, ppv);
  } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) {
    TRACE!("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
  } else if IsEqualGUID!(core::ptr::addr_of!(IID_IExternalConnection), riid)
    || IsEqualGUID!(core::ptr::addr_of!(IID_IMarshal), riid)
  {
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
  } else {
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
  }

  *ppv = iface as LPVOID;
  IClassFactory_AddRef(iface);
  return S_OK;
}
unsafe extern "system" fn DXDiagCF_AddRef(iface: *mut IClassFactory) -> ULONG {
    DXDIAGN_LockModule();

    return 2; /* non-heap based object */
}

unsafe extern "system" fn DXDiagCF_Release(iface: *mut IClassFactory) -> ULONG {
    let _ = iface;
    DXDIAGN_UnlockModule();

    return 1; /* non-heap based object */
}
unsafe extern "system" fn DXDiagCF_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: *mut IUnknown,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    // TRACE("(%p)->(%p,%s,%p)\n", iface, pOuter, debugstr_guid(riid), ppv);
    DXDiag_CreateDXDiagProvider(iface, pOuter, riid, ppv)
}
unsafe extern "system" fn DXDiagCF_LockServer(iface: *mut IClassFactory, dolock: BOOL) -> HRESULT {
    if dolock != 0 {
        DXDIAGN_LockModule();
    } else {
        DXDIAGN_UnlockModule();
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    return if DXDIAGN_refCount != 0 {
        S_FALSE
    } else {
        S_OK
    };
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(rclsid, core::ptr::addr_of!(CLSID_DxDiagProvider)) != false {
        IClassFactory_AddRef(core::ptr::addr_of_mut!(DXDiag_CF.IClassFactory_iface));
        *ppv = core::ptr::addr_of_mut!(DXDiag_CF.IClassFactory_iface) as LPVOID;
        return S_OK;
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from dxdiag_main.c by vtbl_gen.py
/// dxdiag_main.c:120 `static const IClassFactoryVtbl DXDiagCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DXDiagCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(DXDiagCF_QueryInterface),
    AddRef: Some(DXDiagCF_AddRef),
    Release: Some(DXDiagCF_Release),
    CreateInstance: Some(DXDiagCF_CreateInstance),
    LockServer: Some(DXDiagCF_LockServer),
};
