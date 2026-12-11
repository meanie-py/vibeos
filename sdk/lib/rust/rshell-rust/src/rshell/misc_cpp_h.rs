use crate::prelude::*;
use crate::rshell::CQuickLaunchBand_cpp_h::RegisterComCat;
use crate::rshell::CQuickLaunchBand_cpp_h::UnregisterComCat;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_0DC1C5F33375: [WCHAR; 15] = [0x0054, 0x0068, 0x0072, 0x0065, 0x0061, 0x0064, 0x0069, 0x006E, 0x0067, 0x004D, 0x006F, 0x0064, 0x0065, 0x006C, 0x0000];
pub static CPP_COM_WSTR_2139C7D0E50B: [WCHAR; 5] = [0x0042, 0x006F, 0x0074, 0x0068, 0x0000];
pub static CPP_COM_WSTR_804899D06140: [WCHAR; 9] = [0x0043, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_C79704442F74: [WCHAR; 13] = [0x0051, 0x0075, 0x0069, 0x0063, 0x006B, 0x0020, 0x004C, 0x0061, 0x0075, 0x006E, 0x0063, 0x0068, 0x0000];
pub static CPP_COM_WSTR_F685DFB536FF: [WCHAR; 15] = [0x0049, 0x006E, 0x0070, 0x0072, 0x006F, 0x0063, 0x0053, 0x0065, 0x0072, 0x0076, 0x0065, 0x0072, 0x0033, 0x0032, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// misc.cpp's `CAtlWinModule gWinModule` is not ported: nothing reads it. ATL's windows go
// through the `__declspec(selectany) _AtlWinModule` that the shellbars C++ TUs still emit.

// Factories that other archives linked into rshell.dll define (menuband-rust: the start menu,
// menu band, desk bar, site and merged folder; shellbars' CISFBand.cpp): link-time symbols,
// not imports, so resolve declines them.
extern "system" {
    pub fn RSHELL_CStartMenu_CreateInstance(riid: *const IID, ppv: *mut LPVOID) -> HRESULT;
    pub fn RSHELL_CMenuDeskBar_CreateInstance(riid: *const IID, ppv: *mut LPVOID) -> HRESULT;
    pub fn RSHELL_CMenuSite_CreateInstance(riid: *const IID, ppv: *mut LPVOID) -> HRESULT;
    pub fn RSHELL_CMenuBand_CreateInstance(riid: *const IID, ppv: *mut LPVOID) -> HRESULT;
    pub fn RSHELL_CMergedFolder_CreateInstance(riid: *const IID, ppv: *mut LPVOID) -> HRESULT;
    pub fn RSHELL_CISFBand_CreateInstance(riid: *const IID, ppv: *mut *mut c_void) -> HRESULT;
}
pub static mut shell32_hInstance: HINSTANCE = core::ptr::null_mut();






#[no_mangle]
pub unsafe extern "system" fn MenuBandRustModuleLock() {
    gModule.Lock();
}

#[no_mangle]
pub unsafe extern "system" fn MenuBandRustModuleUnlock() {
    gModule.Unlock();
}

unsafe extern "C" fn _RegSetStringValueW(hKey: HKEY, lpValueName: LPCWSTR, lpStringData: LPCWSTR) -> LSTATUS {
    let dwStringDataLen: DWORD = (lstrlenW(lpStringData)) as DWORD;

    return RegSetValueExW(hKey, lpValueName, 0, REG_SZ, lpStringData as *mut BYTE, 2 * (dwStringDataLen + 1));
}
unsafe extern "C" fn RegisterComponent(clsid: REFGUID, szDisplayName: LPCWSTR) -> HRESULT {
    let mut szFilename: [WCHAR; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut szClsid: [WCHAR; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut szRoot: [WCHAR; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];

    if StringFromGUID2(clsid, szClsid.as_mut_ptr(), (_countof!(szClsid)) as INT) == 0 {
        return E_FAIL;
    }

    if GetModuleFileNameW(shell32_hInstance, szFilename.as_mut_ptr(), _countof!(szFilename)) == 0 {
        return E_FAIL;
    }

    let hr: HRESULT = StringCchPrintfW!(szRoot.as_mut_ptr(), 0x104, CPP_COM_WSTR_804899D06140.as_ptr(), szClsid.as_ptr());
    if ((hr) < 0) {
        return hr;
    }

    let mut dwDisposition: DWORD = 0;
    let mut hkRoot: HKEY = core::ptr::null_mut();
    if RegCreateKeyExW(HKEY_CLASSES_ROOT, szRoot.as_ptr(), 0, core::ptr::null_mut(), 0, KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(hkRoot), core::ptr::addr_of_mut!(dwDisposition)) != 0 {
        return E_FAIL;
    }

    let mut hkServer: HKEY = core::ptr::null_mut();

    _RegSetStringValueW(hkRoot, core::ptr::null_mut(), szDisplayName);

    if RegCreateKeyExW(hkRoot, CPP_COM_WSTR_F685DFB536FF.as_ptr(), 0, core::ptr::null_mut(), 0, KEY_SET_VALUE, core::ptr::null_mut(), core::ptr::addr_of_mut!(hkServer), core::ptr::addr_of_mut!(dwDisposition)) != 0
    {
        RegCloseKey(hkRoot);
        return E_FAIL;
    }

    _RegSetStringValueW(hkServer, core::ptr::null_mut(), szFilename.as_ptr());
    _RegSetStringValueW(hkServer, CPP_COM_WSTR_0DC1C5F33375.as_ptr(), CPP_COM_WSTR_2139C7D0E50B.as_ptr());

    RegCloseKey(hkServer);
    RegCloseKey(hkRoot);
    return S_OK;
}

unsafe extern "C" fn UnregisterComponent(clsid: *const GUID) -> HRESULT {
    let mut szClsid: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szRoot: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hkRoot: HKEY = core::ptr::null_mut();

    if StringFromGUID2(clsid, szClsid.as_mut_ptr(), (core::mem::size_of_val(&szClsid) / core::mem::size_of::<WCHAR>()) as i32) == 0 {
        return E_FAIL;
    }

    let mut hr: HRESULT = StringCchPrintfW!(szRoot.as_mut_ptr(), 0x104, CPP_COM_WSTR_804899D06140.as_ptr(), szClsid.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    if RegOpenKeyExW(HKEY_CLASSES_ROOT, szRoot.as_mut_ptr(), 0, KEY_WRITE, core::ptr::addr_of_mut!(hkRoot)) != 0 {
        return E_FAIL;
    }

    RegDeleteKeyW(hkRoot, CPP_COM_WSTR_F685DFB536FF.as_ptr());
    RegCloseKey(hkRoot);

    RegDeleteKeyW(HKEY_CLASSES_ROOT, szRoot.as_mut_ptr());

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstance: HINSTANCE, dwReason: DWORD, fImpLoad: LPVOID) -> BOOL {
    if dwReason == DLL_PROCESS_ATTACH {
        shell32_hInstance = hInstance;

        gModule.Init(core::ptr::null(), hInstance, core::ptr::null::<GUID>());
        DisableThreadLibraryCalls(hInstance);
    } else if dwReason == DLL_PROCESS_DETACH {
        shell32_hInstance = core::ptr::null_mut();
        gModule.Term();
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    (*core::ptr::addr_of_mut!(gModule)).DllCanUnloadNow();
    return S_FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    RegisterComponent(core::ptr::addr_of!(CLSID_QuickLaunchBand), CPP_COM_WSTR_C79704442F74.as_ptr());
    RegisterComCat();
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    UnregisterComponent(core::ptr::addr_of!(CLSID_QuickLaunchBand));
    UnregisterComCat();
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: &GUID, riid: &IID, ppv: *mut LPVOID) -> HRESULT {
    if ppv.is_null() {
        return E_INVALIDARG;
    }

    *ppv = core::ptr::null_mut();

    return ShellObjectCreatorInit!(CRShellClassFactory, [rclsid], riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn ShowFolderOptionsDialog(Page: UINT, Async: BOOL) {
    let mut buf = [0i8; MAX_PATH as usize];
    wsprintfA(buf.as_mut_ptr(), b"rundll32.exe shell32.dll,Options_RunDLL %u\0".as_ptr() as *const i8, Page);
    WinExec(buf.as_mut_ptr(), SW_SHOW);
}

impl CRShellClassFactory {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn Initialize(&mut self, clsid: &GUID) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_Clsid = *clsid;
        return S_OK;
    }
    pub unsafe fn CreateInstance(&mut self, pUnkOuter: LPUNKNOWN, riid: &IID, ppvObject: *mut LPVOID) -> HRESULT {
        let this_: *mut Self = self;
        *ppvObject = core::ptr::null_mut();

        if IsEqualCLSID!(&(*this_).m_Clsid, &CLSID_StartMenu) != false {
            return RSHELL_CStartMenu_CreateInstance(riid, ppvObject);
        }

        if IsEqualCLSID!(&(*this_).m_Clsid, &CLSID_MenuDeskBar) != false {
            return RSHELL_CMenuDeskBar_CreateInstance(riid, ppvObject);
        }

        if IsEqualCLSID!(&(*this_).m_Clsid, &CLSID_MenuBand) != false {
            return RSHELL_CMenuBand_CreateInstance(riid, ppvObject);
        }

        if IsEqualCLSID!(&(*this_).m_Clsid, &CLSID_MenuBandSite) != false {
            return RSHELL_CMenuSite_CreateInstance(riid, ppvObject);
        }

        if IsEqualCLSID!(&(*this_).m_Clsid, &CLSID_MergedFolder) != false {
            return RSHELL_CMergedFolder_CreateInstance(riid, ppvObject);
        }

        if IsEqualCLSID!(&(*this_).m_Clsid, &CLSID_QuickLaunchBand) != false {
            return ShellObjectCreatorIid!(CQuickLaunchBand, riid, ppvObject);
        }

        E_NOINTERFACE
    }
    pub unsafe fn LockServer(&mut self, fLock: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
}
