use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_D9DBF8D1039F: [WCHAR; 11] = [0x0072, 0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// PMENUBAND_CREATEINSTANCE
pub type PMENUBAND_CREATEINSTANCE =
    Option<unsafe extern "system" fn(riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT>;

// PMERGEDFOLDER_CREATEINSTANCE
pub type PMERGEDFOLDER_CREATEINSTANCE =
    Option<unsafe extern "system" fn(riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT>;

// CAtlWinModule is an ATL C++ class with no definition in this file.
// Placeholder opaque layout; the real size must come from the ATL headers.
#[repr(C)]
pub struct CAtlWinModule {
    _opaque: [u8; 0],
}

pub static mut gWinModule: CAtlWinModule = CAtlWinModule { _opaque: [] };
#[no_mangle]
pub unsafe extern "C" fn CAddressBand_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CAddressBand, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn CAddressEditBox_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CAddressEditBox, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn CBandProxy_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CBandProxy, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn CBrandBand_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CBrandBand, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn CSearchBar_CreateInstance(mut riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    return CSearchBar__extern_creator(core::ptr::null_mut(), (core::ptr::addr_of_mut!(riid)).cast_const().cast(), ppv);
}
#[no_mangle]
pub unsafe extern "C" fn CExplorerBand_CreateInstance(riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    return CoCreateInstance(core::ptr::addr_of!(CLSID_ExplorerBand), core::ptr::null_mut(), CLSCTX_INPROC_SERVER as _, core::ptr::addr_of!(riid) as _, ppv as _);
}
#[no_mangle]
pub unsafe extern "C" fn CInternetToolbar_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CInternetToolbar, riid, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn CMergedFolder_CreateInstance(riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut hRShell: HMODULE = GetModuleHandle(CPP_COM_WSTR_D9DBF8D1039F.as_ptr());
    if hRShell.is_null() {
        hRShell = (LoadLibrary(CPP_COM_WSTR_D9DBF8D1039F.as_ptr())).cast();
    }

    if !hRShell.is_null() {
        let raw: *const () = core::mem::transmute(
            GetProcAddress((hRShell).cast(), b"CMergedFolder_CreateInstance\0".as_ptr() as *const i8),
        );
        if !raw.is_null() {
            let pCMergedFolder_CreateInstance: PMERGEDFOLDER_CREATEINSTANCE =
                core::mem::transmute(raw);
            return (pCMergedFolder_CreateInstance.unwrap_unchecked())(riid, ppv);
        }
    }
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_MergedFolder) as _,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(riid) as _,
        ppv,
    );
}
#[no_mangle]
pub unsafe extern "C" fn CMenuBand_CreateInstance(iid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut hRShell: HMODULE = GetModuleHandleW(CPP_COM_WSTR_D9DBF8D1039F.as_ptr());

    if hRShell.is_null() {
        hRShell = (LoadLibraryW(CPP_COM_WSTR_D9DBF8D1039F.as_ptr())).cast();
    }

    if !hRShell.is_null() {
        let func = (GetProcAddress((hRShell).cast(), b"CMenuBand_CreateInstance\0".as_ptr() as *const i8)).map_or(core::ptr::null(), |f| f as *const core::ffi::c_void);
        if !func.is_null() {
            let func: PMENUBAND_CREATEINSTANCE = core::mem::transmute(func);
            return (func.unwrap_unchecked())(iid, ppv);
        }
    }
    return CoCreateInstance(
        core::ptr::addr_of!(CLSID_MenuBand),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(iid) as *const _,
        ppv as *mut _,
    );
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstance: HINSTANCE, dwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    __cxx_global_init();

    if dwReason == DLL_PROCESS_ATTACH {
        (*core::ptr::addr_of_mut!(gModule)).Init((ObjectMap).as_ptr(), hInstance, core::ptr::null_mut::<GUID>());
        DisableThreadLibraryCalls((hInstance).cast());
    } else if dwReason == DLL_PROCESS_DETACH {
        (*core::ptr::addr_of_mut!(gModule)).Term();
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    return gModule.DllCanUnloadNow();
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    return gModule.DllGetClassObject(rclsid, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    return gModule.DllRegisterServer((FALSE as i32));
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    return (*core::ptr::addr_of_mut!(gModule)).DllUnregisterServer((FALSE as i32));
}

#[no_mangle]
pub unsafe extern "system" fn DllGetVersion(info: *mut DLLVERSIONINFO) -> HRESULT {
    if (*info).cbSize != core::mem::size_of::<DLLVERSIONINFO>() as DWORD { FIXME!("support DLLVERSIONINFO2\n"); }

    /* this is what IE6 on Windows 98 reports */
    (*info).dwMajorVersion = 6;
    (*info).dwMinorVersion = 0;
    (*info).dwBuildNumber = 2600;
    (*info).dwPlatformID = DLLVER_PLATFORM_WINDOWS;

    return NOERROR;
}
