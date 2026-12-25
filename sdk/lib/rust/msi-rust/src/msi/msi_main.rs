use crate::msi::automation::create_msiserver;
use crate::msi::dialog::msi_dialog_unregister_class;
use crate::msi::handle::msi_free_handle_table;
use crate::msi::automation::release_typelib;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut dll_count: LONG = 0;

#[no_mangle]
pub static mut gUILevel: INSTALLUILEVEL = INSTALLUILEVEL_DEFAULT;

#[no_mangle]
pub static mut gUIhwnd: HWND = ::core::ptr::null::<HWND__>() as *mut HWND__;

#[no_mangle]
pub static mut gUIHandlerA: INSTALLUI_HANDLERA = None;

#[no_mangle]
pub static mut gUIHandlerW: INSTALLUI_HANDLERW = None;

#[no_mangle]
pub static mut gUIHandlerRecord: INSTALLUI_HANDLER_RECORD = None;

#[no_mangle]
pub static mut gUIFilter: DWORD = 0 as DWORD;

#[no_mangle]
pub static mut gUIFilterRecord: DWORD = 0 as DWORD;

#[no_mangle]
pub static mut gUIContext: LPVOID = NULL;

#[no_mangle]
pub static mut gUIContextRecord: LPVOID = NULL;

#[no_mangle]
pub static mut gszLogFile: *mut WCHAR = ::core::ptr::null::<WCHAR>() as *mut WCHAR;

#[no_mangle]
pub static mut msi_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut MsiServer_CF: class_factory =
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const MsiCF_Vtbl,
        },
        create_object: Some(
            create_msiserver as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    };

// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug channel is provided by the DPRINT1!/TRACE! macros in this crate.

#[repr(C)]
pub struct class_factory {
    pub IClassFactory_iface: IClassFactory,
    pub create_object: Option<
        unsafe extern "C" fn(
            *mut IUnknown,
            *mut *mut core::ffi::c_void,
        ) -> HRESULT,
    >,
}

pub type Pclass_factory = *mut class_factory;

unsafe extern "C" fn LockModule() {
    InterlockedIncrement(core::ptr::addr_of_mut!(dll_count));
}

unsafe extern "C" fn UnlockModule() {
    InterlockedDecrement(core::ptr::addr_of_mut!(dll_count));
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        msi_hInstance = hinstDLL;
        DisableThreadLibraryCalls(hinstDLL as HMODULE);
        IsWow64Process(GetCurrentProcess(), core::ptr::addr_of_mut!(is_wow64));
    } else if fdwReason == DLL_PROCESS_DETACH {
        if !lpvReserved.is_null() {
        } else {
            msi_dialog_unregister_class();
            // the fusion caches are process-wide since Wine 138d9da3
            crate::msi::assembly::msi_destroy_assembly_caches();
            msi_free_handle_table();
            free(gszLogFile as *mut ::core::ffi::c_void);
            release_typelib();
            if !rpc_handle.is_null() {
                RpcBindingFree(&raw mut rpc_handle); // Wine d1c23af1
            }
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut class_factory {
    return CONTAINING_RECORD!(iface, class_factory, IClassFactory_iface);
}

unsafe extern "system" fn MsiCF_QueryInterface(
    mut iface: LPCLASSFACTORY,
    riid: *const IID,
    mut ppobj: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut class_factory = impl_from_IClassFactory(iface as *mut IClassFactory);

    if ((IsEqualCLSID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualCLSID!(riid, core::ptr::addr_of!(IID_IClassFactory))) != 0)
    {
        IClassFactory_AddRef(iface as *mut IClassFactory);
        *ppobj = iface as LPVOID;
        return S_OK;
    }
    return E_NOINTERFACE;
}

unsafe extern "system" fn MsiCF_AddRef(iface: LPCLASSFACTORY) -> ULONG {
    LockModule();
    return 2;
}

unsafe extern "system" fn MsiCF_Release(iface: LPCLASSFACTORY) -> ULONG {
    let _ = iface;
    UnlockModule();
    return 1;
}
unsafe extern "system" fn MsiCF_CreateInstance(iface: LPCLASSFACTORY, pOuter: LPUNKNOWN, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    let mut This: *mut class_factory = impl_from_IClassFactory(iface as *mut IClassFactory);
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut r: HRESULT;

    r = (((*This).create_object).unwrap_unchecked())(pOuter, core::ptr::addr_of_mut!(unk) as *mut LPVOID);
    if r >= 0 {
        r = IUnknown_QueryInterface(unk, riid, ppobj);
        IUnknown_Release(unk);
    }
    return r;
}

unsafe extern "system" fn MsiCF_LockServer(iface: LPCLASSFACTORY, dolock: BOOL) -> HRESULT {
    TRACE!("%p %d\n", iface, dolock);

    if dolock != 0 {
        LockModule();
    } else {
        UnlockModule();
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualCLSID!(rclsid, &raw const CLSID_MsiInstaller) != 0 {
        *ppv = &raw mut MsiServer_CF as LPVOID;
        return S_OK;
    }

    if IsEqualCLSID!(rclsid, &raw const CLSID_MsiServerMessage) != 0
        || IsEqualCLSID!(rclsid, &raw const CLSID_MsiServer) != 0
        || IsEqualCLSID!(rclsid, &raw const CLSID_PSFactoryBuffer) != 0
        || IsEqualCLSID!(rclsid, &raw const CLSID_MsiServerX3) != 0
    {
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetVersion(pdvi: *mut DLLVERSIONINFO) -> HRESULT {
    if ((*pdvi).cbSize as usize) < core::mem::size_of::<DLLVERSIONINFO>() {
        return E_INVALIDARG;
    }

    (*pdvi).dwMajorVersion = MSI_MAJORVERSION as DWORD;
    (*pdvi).dwMinorVersion = MSI_MINORVERSION as DWORD;
    (*pdvi).dwBuildNumber = MSI_BUILDNUMBER as DWORD;
    (*pdvi).dwPlatformID = DLLVER_PLATFORM_WINDOWS as DWORD;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    return if dll_count == 0 {
        S_OK
    } else {
        S_FALSE
    };
}

// COM vtable tables — generated from msi_main.c by vtbl_gen.py
/// msi_main.c:160 `static const IClassFactoryVtbl MsiCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MsiCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(MsiCF_QueryInterface),
    AddRef: Some(MsiCF_AddRef),
    Release: Some(MsiCF_Release),
    CreateInstance: Some(MsiCF_CreateInstance),
    LockServer: Some(MsiCF_LockServer),
};
