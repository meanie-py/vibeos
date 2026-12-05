use crate::prelude::*;
use crate::devmgr::advprop_cpp_h::DisplayDeviceAdvancedProperties;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[no_mangle]
pub static mut hDllInstance: HINSTANCE = core::ptr::null_mut();

#[no_mangle]
pub unsafe extern "system" fn DeviceAdvancedPropertiesW(hWndParent: HWND, lpMachineName: LPCWSTR, lpDeviceID: LPCWSTR) -> INT_PTR {
    let mut hDevInfo: HDEVINFO = core::ptr::null_mut();
    let mut DevInfoData: SP_DEVINFO_DATA = core::mem::zeroed();
    let mut hComCtl32: HINSTANCE = core::ptr::null_mut();
    let mut Ret: INT_PTR = -1;

    if lpDeviceID == core::ptr::null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as INT_PTR;
    }

    /* dynamically load comctl32 */
    hComCtl32 = LoadAndInitComctl32();
    if hComCtl32 != core::ptr::null_mut() {
        hDevInfo = SetupDiCreateDeviceInfoListEx(core::ptr::null_mut(),
                                                 hWndParent,
                                                 lpMachineName,
                                                 core::ptr::null_mut());
        if hDevInfo != INVALID_HANDLE_VALUE {
            DevInfoData.cbSize = core::mem::size_of::<SP_DEVINFO_DATA>() as DWORD;
            if SetupDiOpenDeviceInfo(hDevInfo,
                                      lpDeviceID,
                                      hWndParent,
                                      0,
                                      core::ptr::addr_of_mut!(DevInfoData)) != 0
            {
                Ret = DisplayDeviceAdvancedProperties(hWndParent,
                                                      lpDeviceID,
                                                      hDevInfo,
                                                      core::ptr::addr_of_mut!(DevInfoData),
                                                      hComCtl32,
                                                      lpMachineName,
                                                      0);
            }

            SetupDiDestroyDeviceInfoList(hDevInfo);
        }

        FreeLibrary(hComCtl32);
    }

    Ret
}

#[no_mangle]
pub unsafe extern "system" fn DeviceAdvancedPropertiesA(hWndParent: HWND, lpMachineName: LPCSTR, lpDeviceID: LPCSTR) -> INT_PTR {
    let mut lpMachineNameW: LPWSTR = core::ptr::null_mut();
    let mut lpDeviceIDW: LPWSTR = core::ptr::null_mut();
    let mut Ret: INT_PTR = -1;

    'quit: {
        if !lpMachineName.is_null() {
            lpMachineNameW = ConvertMultiByteToUnicode(lpMachineName, CP_ACP);
            if (lpMachineNameW).is_null() {
                break 'quit;
            }
        }
        if !lpDeviceID.is_null() {
            lpDeviceIDW = ConvertMultiByteToUnicode(lpDeviceID, CP_ACP);
            if (lpDeviceIDW).is_null() {
                break 'quit;
            }
        }

        Ret = DeviceAdvancedPropertiesW(hWndParent, lpMachineNameW, lpDeviceIDW);
    }

    // Cleanup:
    if !lpMachineNameW.is_null() {
        HeapFree(GetProcessHeap(), 0, (lpMachineNameW).cast());
    }
    if !lpDeviceIDW.is_null() {
        HeapFree(GetProcessHeap(), 0, (lpDeviceIDW).cast());
    }

    Ret
}
#[no_mangle]
pub unsafe extern "system" fn DevicePropertiesExA(hWndParent: HWND, lpMachineName: LPCSTR, lpDeviceID: LPCSTR, dwFlags: DWORD, bShowDevMgr: BOOL) -> INT_PTR {
    let mut lpMachineNameW: LPWSTR = core::ptr::null_mut();
    let mut lpDeviceIDW: LPWSTR = core::ptr::null_mut();
    let mut Ret: INT_PTR = -1;

    'Cleanup: {
        if !lpMachineName.is_null() {
            lpMachineNameW = ConvertMultiByteToUnicode(lpMachineName,
                                                    CP_ACP);
            if lpMachineNameW.is_null() {
                break 'Cleanup;
            }
        }
        if !lpDeviceID.is_null() {
            lpDeviceIDW = ConvertMultiByteToUnicode(lpDeviceID,
                                                 CP_ACP);
            if lpDeviceIDW.is_null() {
                break 'Cleanup;
            }
        }

        Ret = DevicePropertiesExW(hWndParent,
                                     lpMachineNameW,
                                     lpDeviceIDW,
                                     dwFlags,
                                     bShowDevMgr);
    }

    // Cleanup:
    if !lpMachineNameW.is_null() {
        HeapFree(GetProcessHeap(),
                               0,
                               (lpMachineNameW).cast());
    }
    if !lpDeviceIDW.is_null() {
        HeapFree(GetProcessHeap(),
                               0,
                               (lpDeviceIDW).cast());
    }

    Ret
}

#[no_mangle]
pub unsafe extern "system" fn DevicePropertiesExW(hWndParent: HWND, lpMachineName: LPCWSTR, lpDeviceID: LPCWSTR, dwFlags: DWORD, bShowDevMgr: BOOL) -> INT_PTR {
    let mut Ret: INT_PTR = -1;

    if dwFlags & !(DPF_EXTENDED | DPF_DEVICE_STATUS_ACTION) != 0
    {
        SetLastError(ERROR_INVALID_FLAGS);
        return -1;
    }

    if bShowDevMgr != 0
    {
        SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    }
    else
    {
        let mut hDevInfo: HDEVINFO;
        let mut DevInfoData: SP_DEVINFO_DATA = core::mem::zeroed();
        let mut hComCtl32: HINSTANCE;

        if lpDeviceID.is_null()
        {
            SetLastError(ERROR_INVALID_PARAMETER);
            return -1;
        }

        /* dynamically load comctl32 */
        hComCtl32 = LoadAndInitComctl32();
        if !hComCtl32.is_null()
        {
            hDevInfo = SetupDiCreateDeviceInfoListEx(core::ptr::null_mut(),
                                                     hWndParent,
                                                     lpMachineName,
                                                     core::ptr::null_mut());
            if hDevInfo != INVALID_HANDLE_VALUE
            {
                DevInfoData.cbSize = (core::mem::size_of::<SP_DEVINFO_DATA>()) as _;
                if SetupDiOpenDeviceInfo(hDevInfo,
                                          lpDeviceID,
                                          hWndParent,
                                          0,
                                          &mut DevInfoData) != 0
                {
                    Ret = DisplayDeviceAdvancedProperties(hWndParent,
                                                          lpDeviceID,
                                                          hDevInfo,
                                                          &mut DevInfoData,
                                                          hComCtl32,
                                                          lpMachineName,
                                                          dwFlags);
                }

                SetupDiDestroyDeviceInfoList(hDevInfo);
            }

            FreeLibrary(hComCtl32);
        }
    }

    return Ret;
}

#[no_mangle]
pub unsafe extern "system" fn DevicePropertiesA(hWndParent: HWND, lpMachineName: LPCSTR, lpDeviceID: LPCSTR, bShowDevMgr: i32) -> i32 {
    return DevicePropertiesExA(hWndParent,
                               lpMachineName,
                               lpDeviceID,
                               DPF_EXTENDED,
                               bShowDevMgr) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn DevicePropertiesW(hWndParent: HWND, lpMachineName: LPCWSTR, lpDeviceID: LPCWSTR, bShowDevMgr: BOOL) -> i32 {
    return DevicePropertiesExW(hWndParent, lpMachineName, lpDeviceID, DPF_EXTENDED, bShowDevMgr) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProperties_RunDLLA(hWndParent: HWND, hInst: HINSTANCE, lpDeviceCmd: LPCSTR, nCmdShow: i32) {
    let mut lpDeviceCmdW: LPWSTR = core::ptr::null_mut();

    if !lpDeviceCmd.is_null() {
        lpDeviceCmdW = ConvertMultiByteToUnicode(lpDeviceCmd, CP_ACP);
        if !lpDeviceCmdW.is_null() {
            DeviceProperties_RunDLLW(hWndParent, hInst, lpDeviceCmdW, nCmdShow);
        }
    }

    if !lpDeviceCmdW.is_null() {
        HeapFree(GetProcessHeap(), 0, lpDeviceCmdW as LPVOID);
    }
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProperties_RunDLLW(hWndParent: HWND, hInst: HINSTANCE, lpDeviceCmd: LPCWSTR, nCmdShow: i32) {
    let mut szDeviceID: [u16; (MAX_DEVICE_ID_LEN + 1) as usize] = [0u16; (MAX_DEVICE_ID_LEN + 1) as usize];
    let mut szMachineName: [u16; (MAX_COMPUTERNAME_LENGTH + 1) as usize] = [0u16; (MAX_COMPUTERNAME_LENGTH + 1) as usize];
    let lpString: LPWSTR = lpDeviceCmd as LPWSTR;

    if GetDeviceAndComputerName(lpString,
                                  szDeviceID.as_mut_ptr(),
                                  szMachineName.as_mut_ptr()) == 0
    {
        return;
    }

    DevicePropertiesW(hWndParent,
                      szMachineName.as_mut_ptr(),
                      szDeviceID.as_mut_ptr(),
                      (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn DeviceManager_ExecuteA(hWndParent: HWND, hInst: HINSTANCE, lpMachineName: LPCSTR, nCmdShow: i32) -> i32 {
    let mut lpMachineNameW: LPWSTR = core::ptr::null_mut();
    let mut Ret: i32;

    if !lpMachineName.is_null() {
        lpMachineNameW = ConvertMultiByteToUnicode(lpMachineName,
                                                 CP_ACP);
        if lpMachineNameW.is_null() {
            return (FALSE as i32);
        }
    }

    Ret = DeviceManager_ExecuteW(hWndParent,
                                 hInst,
                                 lpMachineNameW,
                                 nCmdShow);

    if !lpMachineNameW.is_null() {
        HeapFree(GetProcessHeap(),
                 0,
                 lpMachineNameW as LPVOID);
    }

    Ret
}

#[no_mangle]
pub unsafe extern "system" fn DeviceManager_ExecuteW(hWndParent: HWND, hInst: HINSTANCE, lpMachineName: LPCWSTR, nCmdShow: i32) -> BOOL {
    // FIXME: Call mmc with devmgmt.msc

    let mut DevMgr = CDeviceManager__make_0();
    if DevMgr.Create(hWndParent, hInst, lpMachineName, nCmdShow) { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProblemWizard_RunDLLA(
    hWndParent: HWND,
    hInst: HINSTANCE,
    lpDeviceCmd: LPCSTR,
    nCmdShow: i32,
) {
    // UNIMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProblemWizard_RunDLLW(
    hWndParent: HWND,
    hInst: HINSTANCE,
    lpDeviceCmd: LPCWSTR,
    nCmdShow: i32,
) {
    // UNIMPLEMENTED;
}

#[no_mangle]
pub unsafe extern "system" fn DeviceManagerPrintA(
    lpMachineName: LPCSTR,
    lpPrinter: LPCSTR,
    nPrintMode: i32,
    uNumberOfGuids: UINT,
    lpGuids: LPGUID,
) -> BOOL {
    // UNIMPLEMENTED;
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DeviceManagerPrintW(
    lpMachineName: LPCWSTR,
    lpPrinter: LPCWSTR,
    nPrintMode: i32,
    uNumberOfGuids: UINT,
    lpGuids: LPGUID,
) -> BOOL {
    // UNIMPLEMENTED;
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    return gModule.DllCanUnloadNow();
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    return (*core::ptr::addr_of_mut!(gModule)).DllGetClassObject(rclsid, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    return (*core::ptr::addr_of_mut!(gModule)).DllRegisterServer((FALSE as i32));
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    return gModule.DllUnregisterServer((FALSE as i32));
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, dwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if dwReason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hinstDLL);
        hDllInstance = hinstDLL;
    }

    return (TRUE) as BOOL;
}
