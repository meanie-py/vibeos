use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut g_Callback: RUNONCEEX_CALLBACK = None;
pub static mut g_bSilence: BOOL = 0;

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, dwReason: DWORD, reserved: LPVOID) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL);
        }
        DLL_PROCESS_DETACH => {
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RunOnceExProcess(hwnd: HWND, hInst: HINSTANCE, pszCmdLine: LPCSTR, nCmdShow: i32) {
    // iernonce may use shell32 API.
    let mut Result: HRESULT = CoInitialize(core::ptr::null_mut());
    if Result != S_OK && Result != S_FALSE {
        return;
    }

    let mut RootKeys: [HKEY; 2] = [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER];
    let mut i: UINT = 0;
    while (i as usize) < _countof!(RootKeys) as usize {
        let mut Instance: RunOnceExInstance = RunOnceExInstance__make_0(RootKeys[i as usize]);
        Instance.Run(g_bSilence);
        i += 1;
    }

    CoUninitialize();
}

#[no_mangle]
pub unsafe extern "system" fn InitCallback(Callback: RUNONCEEX_CALLBACK, bSilence: BOOL) {
    g_Callback = Callback;
    g_bSilence = bSilence;
}
