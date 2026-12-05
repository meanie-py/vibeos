use crate::prelude::*;
use crate::devmgr::api_cpp_h::hDllInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_069A7D4B45B6: [WCHAR; 15] = [0x0044, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0044, 0x0061, 0x0074, 0x0065, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000];
pub static CPP_COM_WSTR_30011E2091EB: [WCHAR; 9] = [0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0049, 0x0044, 0x0000];
pub static CPP_COM_WSTR_36B976A63B1A: [WCHAR; 14] = [0x0044, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static CPP_COM_WSTR_43BF41E33A35: [WCHAR; 28] = [0x004C, 0x006F, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0049, 0x006E, 0x0066, 0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x004F, 0x0076, 0x0065, 0x0072, 0x0072, 0x0069, 0x0064, 0x0065, 0x0000];
pub static CPP_COM_WSTR_88A26420BF90: [WCHAR; 13] = [0x0063, 0x006F, 0x006D, 0x0063, 0x0074, 0x006C, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_BCEA6969599A: [WCHAR; 12] = [0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];

use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn LengthOfStrResource(hInst: HINSTANCE, mut uID: UINT) -> INT {
    let mut hrSrc: HRSRC;
    let mut hRes: HGLOBAL;
    let mut lpName: LPWSTR;
    let mut lpStr: LPWSTR;

    if hInst.is_null() {
        return -1;
    }

    /* There are always blocks of 16 strings */
    lpName = MAKEINTRESOURCE!((uID >> 4) + 1) as LPWSTR;

    /* Find the string table block */
    hrSrc = FindResourceW(hInst, lpName, RT_STRING as LPWSTR);
    if !hrSrc.is_null() {
        hRes = LoadResource(hInst, hrSrc);
        if !hRes.is_null() {
            lpStr = LockResource(hRes) as LPWSTR;
            if !lpStr.is_null() {
                let mut x: UINT;

                /* Find the string we're looking for */
                uID &= 0xF; /* position in the block, same as % 16 */
                x = 0;
                while x < uID {
                    lpStr = lpStr.add(((*lpStr) as usize) + (1) as usize);
                    x += 1;
                }

                /* Found the string */
                return (*lpStr) as INT;
            }
        }
    }
    return -1;
}

unsafe extern "C" fn AllocAndLoadString(lpTarget: *mut LPWSTR, hInst: HINSTANCE, uID: UINT) -> INT {
    let mut ln: INT;
    ln = LengthOfStrResource(hInst, uID);
    let ln_old: INT = ln;
    ln = ln.wrapping_add(1);
    if ln_old > 0 {
        *lpTarget = LocalAlloc(LMEM_FIXED, ((ln as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
        if !(*lpTarget).is_null() {
            let mut Ret: INT;
            Ret = LoadStringW(hInst, uID, *lpTarget, ln);
            if Ret == 0 {
                LocalFree(*lpTarget as HLOCAL);
            }
            return Ret;
        }
    }
    return 0;
}

unsafe extern "C" fn AllocAndLoadStringsCat(lpTarget: *mut LPWSTR, hInst: HINSTANCE, uID: *mut UINT, nIDs: UINT) -> INT {
    let mut ln: INT = 0;
    let mut i: UINT;

    i = 0;
    while i != nIDs {
        ln += LengthOfStrResource(hInst, *uID.add(i as usize));
        i = i.wrapping_add(1);
    }

    if ln != 0 {
        *lpTarget = LocalAlloc(
            LMEM_FIXED,
            (((ln + 1) as usize * core::mem::size_of::<u16>()) as UINT) as SIZE_T,
        ) as LPWSTR;
        if !(*lpTarget).is_null() {
            let mut s: LPWSTR = *lpTarget;
            let mut Ret: INT = 0;

            i = 0;
            while i != nIDs {
                Ret = LoadStringW(hInst, *uID.add(i as usize), s, ln);
                if Ret == 0 {
                    LocalFree(*lpTarget as HLOCAL);
                    return 0;
                }

                s = s.offset(Ret as isize);
                i = i.wrapping_add(1);
            }

            return s.offset_from(*lpTarget) as INT;
        }
    }
    return 0;
}

#[no_mangle]
pub unsafe extern "C" fn LoadAndFormatString_v(hInstance: HINSTANCE, uID: UINT, lpTarget: *mut LPWSTR, ap_list: *mut ::core::ffi::c_void) -> DWORD {
    let mut Ret: DWORD = 0;
    let mut lpFormat: LPWSTR = core::mem::zeroed();
    let mut lArgs: va_list;

    if AllocAndLoadString(core::ptr::addr_of_mut!(lpFormat),
                           hInstance,
                           uID) != 0
    {
        lArgs = *(ap_list as *mut va_list);
        /* let's use FormatMessage to format it because it has the ability to allocate
           memory automatically */
        Ret = FormatMessageW(FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_STRING,
                             lpFormat as *const core::ffi::c_void,
                             0,
                             0,
                             lpTarget as LPWSTR,
                             0,
                             core::ptr::addr_of_mut!(lArgs));

        LocalFree(lpFormat as HLOCAL);
    }

    return Ret;
}



#[no_mangle]
pub unsafe extern "C" fn LoadAndFormatStringsCat_v(hInstance: HINSTANCE, uID: *mut UINT, nIDs: UINT, lpTarget: *mut LPWSTR, ap_list: *mut ::core::ffi::c_void) -> DWORD {
    let mut Ret: DWORD = 0;
    let mut lpFormat: LPWSTR = core::ptr::null_mut();
    let mut lArgs: va_list = *(ap_list as *mut va_list);

    if AllocAndLoadStringsCat(core::ptr::addr_of_mut!(lpFormat),
                               hInstance,
                               uID,
                               nIDs) != 0
    {

        /* let's use FormatMessage to format it because it has the ability to allocate
           memory automatically */
        Ret = FormatMessageW(FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_STRING,
                             lpFormat as *const core::ffi::c_void,
                             0,
                             0,
                             lpTarget as LPWSTR,
                             0,
                             core::ptr::addr_of_mut!(lArgs));


        LocalFree(lpFormat as HLOCAL);
    }

    Ret
}


#[no_mangle]
pub unsafe extern "C" fn ListViewGetSelectedItemData(hwnd: HWND) -> LPARAM {
    let mut Index: i32;

    Index = ListView_GetNextItem!(hwnd,
                                 -1,
                                 LVNI_SELECTED);
    if Index != -1
    {
        let mut li: LVITEM = core::mem::zeroed();

        li.mask = LVIF_PARAM;
        li.iItem = Index;
        li.iSubItem = 0;

        if ListView_GetItem!(hwnd,
                            &mut li as *mut LVITEM) != 0
        {
            return li.lParam;
        }
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn ConvertMultiByteToUnicode(lpMultiByteStr: LPCSTR, uCodePage: u32) -> LPWSTR {
    let mut lpUnicodeStr: LPWSTR;
    let mut nLength: i32;

    nLength = MultiByteToWideChar(
        uCodePage,
        0,
        lpMultiByteStr,
        -1,
        core::ptr::null_mut(),
        0,
    );
    if nLength == 0 {
        return core::ptr::null_mut();
    }

    lpUnicodeStr = HeapAlloc(
        GetProcessHeap(),
        0,
        ((nLength as usize) * core::mem::size_of::<u16>()) as SIZE_T,
    ) as LPWSTR;
    if lpUnicodeStr.is_null() {
        SetLastError(ERROR_NOT_ENOUGH_MEMORY);
        return core::ptr::null_mut();
    }

    if MultiByteToWideChar(
        uCodePage,
        0,
        lpMultiByteStr,
        nLength,
        lpUnicodeStr,
        nLength,
    ) == 0
    {
        HeapFree(
            GetProcessHeap(),
            0,
            lpUnicodeStr as *mut core::ffi::c_void,
        );
        return core::ptr::null_mut();
    }

    lpUnicodeStr
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceManufacturerString(DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, szBuffer: LPWSTR, BufferSize: DWORD) -> BOOL {
    let mut RegDataType: DWORD = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    if (SetupDiGetDeviceRegistryProperty(DeviceInfoSet,
                                          DeviceInfoData,
                                          SPDRP_MFG,
                                          &mut RegDataType,
                                          szBuffer as PBYTE,
                                          BufferSize * core::mem::size_of::<u16>() as DWORD,
                                          core::ptr::null_mut()) == 0) ||
        RegDataType != REG_SZ
    {
        *szBuffer.add(0 as usize) = 0x0000u16;
        if LoadString(hDllInstance,
                       IDS_UNKNOWN,
                       szBuffer,
                       (BufferSize) as i32) != 0
        {
            Ret = (TRUE) as BOOL;
        }
    }
    else
    {
        /* FIXME - check string for NULL termination! */
        Ret = (TRUE) as BOOL;
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceLocationString(
    DeviceInfoSet: HDEVINFO,
    DeviceInfoData: PSP_DEVINFO_DATA,
    dnParentDevInst: DEVINST,
    szBuffer: LPWSTR,
    BufferSize: DWORD,
) -> BOOL {
    let mut RegDataType: DWORD = 0;
    let mut DataSize: ULONG = 0;
    let mut cRet: CONFIGRET = 0;
    let mut szFormatted: LPWSTR = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwSize: DWORD = 0;
    let mut dwType: DWORD = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    DataSize = (BufferSize.wrapping_mul(core::mem::size_of::<u16>() as DWORD)) as ULONG;
    *szBuffer.offset(0 as isize) = 0x0000u16;

    hKey = SetupDiOpenDevRegKey(DeviceInfoSet,
                                DeviceInfoData,
                                DICS_FLAG_GLOBAL,
                                0,
                                DIREG_DRV,
                                KEY_QUERY_VALUE);
    if hKey != (INVALID_HANDLE_VALUE).cast()
    {
        /* query the LocationInformationOverride value */
        dwSize = BufferSize;
        if RegQueryValueEx(hKey,
                            CPP_COM_WSTR_43BF41E33A35.as_ptr(),
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            szBuffer as LPBYTE,
                            core::ptr::addr_of_mut!(dwSize)) == (ERROR_SUCCESS as i32) &&
            dwType == REG_SZ &&
            *szBuffer.offset(0 as isize) != 0x0000u16
        {
            Ret = (TRUE) as BOOL;
        }
        else
        {
            *szBuffer.offset(0 as isize) = 0x0000u16;
        }

        RegCloseKey(hKey);
    }

    if Ret == 0
    {
        if dnParentDevInst != 0
        {
            /* query the parent node name */
            if CM_Get_DevNode_Registry_Property(dnParentDevInst,
                                                 CM_DRP_DEVICEDESC,
                                                 core::ptr::addr_of_mut!(RegDataType),
                                                 (szBuffer).cast(),
                                                 core::ptr::addr_of_mut!(DataSize),
                                                 0) == CR_SUCCESS &&
                 RegDataType == REG_SZ &&
                 LoadAndFormatString(hDllInstance,
                                     IDS_DEVONPARENT,
                                     core::ptr::addr_of_mut!(szFormatted),
                                     szBuffer) != 0
            {
                wcsncpy(szBuffer,
                        szFormatted,
                        (BufferSize - 1) as usize);
                *szBuffer.offset((BufferSize - 1) as isize) = 0x0000u16;
                LocalFree(szFormatted as HLOCAL);
                Ret = (TRUE) as BOOL;
            }
        }
        else if (*DeviceInfoData).DevInst != 0
        {
            cRet = CM_Get_DevNode_Registry_Property((*DeviceInfoData).DevInst,
                                                    CM_DRP_LOCATION_INFORMATION,
                                                    core::ptr::addr_of_mut!(RegDataType),
                                                    (szBuffer).cast(),
                                                    core::ptr::addr_of_mut!(DataSize),
                                                    0);
            if cRet == CR_SUCCESS && RegDataType == REG_SZ
            {
                /* FIXME - check string for NULL termination! */
                Ret = (TRUE) as BOOL;
            }

            if Ret != 0 && *szBuffer.offset(0 as isize) >= 0x0030u16 && *szBuffer.offset(0 as isize) <= 0x0039u16
            {
                /* convert the string to an integer value and create a
                   formatted string */
                let ulLocation: ULONG = (wcstoul(szBuffer,
                                                  core::ptr::null_mut(),
                                                  10)) as ULONG;
                if LoadAndFormatString(hDllInstance,
                                        IDS_LOCATIONSTR,
                                        core::ptr::addr_of_mut!(szFormatted),
                                        ulLocation,
                                        szBuffer) != 0
                {
                    wcsncpy(szBuffer,
                            szFormatted,
                            (BufferSize - 1) as usize);
                    *szBuffer.offset((BufferSize - 1) as isize) = 0x0000u16;
                    LocalFree(szFormatted as HLOCAL);
                }
                else
                {
                    Ret = (FALSE) as BOOL;
                }
            }
        }
    }

    if Ret == 0 &&
        LoadString(hDllInstance,
                   IDS_UNKNOWN,
                   szBuffer,
                   (BufferSize) as i32) != 0
    {
        Ret = (TRUE) as BOOL;
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceStatusString(
    DevInst: DEVINST,
    hMachine: HMACHINE,
    szBuffer: LPWSTR,
    BufferSize: DWORD,
) -> BOOL {
    let mut cr: CONFIGRET;
    let mut Status: ULONG = 0;
    let mut ProblemNumber: ULONG = 0;
    let mut MessageId: UINT = IDS_UNKNOWN;
    let mut Ret: BOOL = (FALSE) as BOOL;

    *szBuffer.add(0 as usize) = 0x0000u16;
    cr = CM_Get_DevNode_Status_Ex(
        core::ptr::addr_of_mut!(Status),
        core::ptr::addr_of_mut!(ProblemNumber),
        DevInst,
        0,
        hMachine,
    );
    let mut skip_general: bool = false;
    if cr == CR_SUCCESS {
        if (Status & DN_HAS_PROBLEM) != 0 {
            let uRet: UINT;

            uRet = DeviceProblemTextW(
                hMachine,
                DevInst,
                ProblemNumber,
                szBuffer,
                if BufferSize != 0 {
                    BufferSize
                } else {
                    BufferSize.wrapping_sub(1)
                },
            );

            Ret = ((uRet != 0) && (uRet < BufferSize)) as BOOL;
            skip_general = true;
        } else {
            if !((Status & (DN_DRIVER_LOADED | DN_STARTED)) != 0) {
                MessageId = IDS_NODRIVERLOADED;
            } else {
                MessageId = IDS_DEV_NO_PROBLEM;
            }
        }
    }
    if !skip_general {
        if LoadString(
            hDllInstance,
            MessageId,
            szBuffer,
            BufferSize as i32,
        ) != 0
        {
            Ret = (TRUE) as BOOL;
        }
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn GetDriverProviderString(
    DeviceInfoSet: HDEVINFO,
    DeviceInfoData: PSP_DEVINFO_DATA,
    szBuffer: LPWSTR,
    BufferSize: DWORD,
) -> BOOL {
    let mut hKey: HKEY;
    let mut dwSize: DWORD = 0;
    let mut dwType: DWORD = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    *szBuffer.add(0 as usize) = 0x0000u16;

    /* get driver provider, date and version */
    hKey = SetupDiOpenDevRegKey(DeviceInfoSet,
                                DeviceInfoData,
                                DICS_FLAG_GLOBAL,
                                0,
                                DIREG_DRV,
                                KEY_QUERY_VALUE);
    if hKey != (INVALID_HANDLE_VALUE).cast()
    {
        /* query the driver provider */
        dwSize = BufferSize;
        if RegQueryValueEx(hKey,
                            REGSTR_VAL_PROVIDER_NAME,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            szBuffer as LPBYTE,
                            core::ptr::addr_of_mut!(dwSize)) == (ERROR_SUCCESS as i32) &&
            dwType == REG_SZ &&
            *szBuffer.add(0 as usize) != 0x0000u16
        {
            Ret = (TRUE) as BOOL;
        }
        else
        {
            *szBuffer.add(0 as usize) = 0x0000u16;
        }

        RegCloseKey(hKey);
    }

    if *szBuffer.add(0 as usize) == 0x0000u16
    {
        /* unable to query the information */
        if LoadString(hDllInstance,
                       IDS_UNKNOWN,
                       szBuffer,
                       BufferSize as i32) != 0
        {
            Ret = (TRUE) as BOOL;
        }
    }

    Ret
}
#[no_mangle]
pub unsafe extern "C" fn GetDriverVersionString(DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, szBuffer: LPWSTR, BufferSize: DWORD) -> BOOL {
    let mut hKey: HKEY;
    let mut dwSize: DWORD;
    let mut dwType: DWORD = core::mem::zeroed();
    let mut Ret: BOOL = (FALSE) as BOOL;

    *szBuffer.add(0) = 0x0000u16;

    /* get driver provider, date and version */
    hKey = SetupDiOpenDevRegKey(DeviceInfoSet,
                                DeviceInfoData,
                                DICS_FLAG_GLOBAL,
                                0,
                                DIREG_DRV,
                                KEY_QUERY_VALUE);
    if hKey != (INVALID_HANDLE_VALUE).cast()
    {
        /* query the driver provider */
        dwSize = BufferSize;
        if RegQueryValueEx(hKey,
                            CPP_COM_WSTR_36B976A63B1A.as_ptr(),
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            szBuffer as LPBYTE,
                            core::ptr::addr_of_mut!(dwSize)) == (ERROR_SUCCESS as i32) &&
            dwType == REG_SZ &&
            *szBuffer.add(0) != 0x0000u16
        {
            Ret = (TRUE) as BOOL;
        }
        else
        {
            *szBuffer.add(0) = 0x0000u16;
        }

        RegCloseKey(hKey);
    }

    if *szBuffer.add(0) == 0x0000u16
    {
        /* unable to query the information */
        if LoadString(hDllInstance,
                       IDS_NOTAVAILABLE,
                       szBuffer,
                       (BufferSize) as i32) != 0
        {
            Ret = (TRUE) as BOOL;
        }
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn IsDeviceHidden(DevInst: DEVINST, hMachine: HMACHINE, IsHidden: *mut BOOL) -> BOOL {
    let mut cr: CONFIGRET;
    let mut Status: ULONG = 0;
    let mut ProblemNumber: ULONG = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    cr = CM_Get_DevNode_Status_Ex(
        core::ptr::addr_of_mut!(Status),
        core::ptr::addr_of_mut!(ProblemNumber),
        DevInst,
        0,
        hMachine,
    );
    if cr == CR_SUCCESS {
        *IsHidden = ((Status & DN_NO_SHOW_IN_DM) != 0) as BOOL;
        Ret = (TRUE) as BOOL;
    }

    Ret
}
#[no_mangle]
pub unsafe extern "C" fn CanDisableDevice(DevInst: DEVINST, hMachine: HMACHINE, CanDisable: *mut BOOL) -> BOOL {
    let mut cr: CONFIGRET;
    let mut Status: ULONG = 0;
    let mut ProblemNumber: ULONG = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    cr = CM_Get_DevNode_Status_Ex(core::ptr::addr_of_mut!(Status),
                                  core::ptr::addr_of_mut!(ProblemNumber),
                                  DevInst,
                                  0,
                                  hMachine);
    if cr == CR_SUCCESS
    {
        *CanDisable = ((Status & DN_DISABLEABLE) != 0) as BOOL;
        Ret = (TRUE) as BOOL;
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn IsDeviceStarted(DevInst: DEVINST, hMachine: HMACHINE, IsStarted: *mut BOOL) -> BOOL {
    let mut cr: CONFIGRET;
    let mut Status: ULONG = 0;
    let mut ProblemNumber: ULONG = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    cr = CM_Get_DevNode_Status_Ex(core::ptr::addr_of_mut!(Status),
                                  core::ptr::addr_of_mut!(ProblemNumber),
                                  DevInst,
                                  0,
                                  hMachine);
    if cr == CR_SUCCESS
    {
        *IsStarted = ((Status & DN_STARTED) != 0) as BOOL;
        Ret = (TRUE) as BOOL;
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn IsDriverInstalled(DevInst: DEVINST, hMachine: HMACHINE, Installed: *mut BOOL) -> BOOL {
    let mut Status: ULONG = 0;
    let mut ProblemNumber: ULONG = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;
    let cr: CONFIGRET = CM_Get_DevNode_Status_Ex(
        core::ptr::addr_of_mut!(Status),
        core::ptr::addr_of_mut!(ProblemNumber),
        DevInst,
        0,
        hMachine,
    );
    if cr == CR_SUCCESS {
        *Installed = (((Status & DN_HAS_PROBLEM) != 0)
            || ((Status & (DN_DRIVER_LOADED | DN_STARTED)) != 0)) as BOOL;
        Ret = (TRUE) as BOOL;
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn EnableDevice(
    DeviceInfoSet: HDEVINFO,
    DevInfoData: PSP_DEVINFO_DATA,
    bEnable: BOOL,
    HardwareProfile: DWORD,
    bNeedReboot: *mut BOOL,
) -> BOOL {
    let mut pcp: SP_PROPCHANGE_PARAMS = core::mem::zeroed();
    let mut dp: SP_DEVINSTALL_PARAMS = core::mem::zeroed();
    let mut LastErr: DWORD;
    let mut Ret: BOOL = (FALSE) as BOOL;

    pcp.ClassInstallHeader.cbSize = core::mem::size_of::<SP_CLASSINSTALL_HEADER>() as DWORD;
    pcp.ClassInstallHeader.InstallFunction = DIF_PROPERTYCHANGE;
    pcp.HwProfile = HardwareProfile;

    if bEnable != 0 {
        /* try to enable the device on the global profile */
        pcp.StateChange = DICS_ENABLE;
        pcp.Scope = DICS_FLAG_GLOBAL;

        /* ignore errors */
        LastErr = GetLastError();
        if SetupDiSetClassInstallParams(
            DeviceInfoSet,
            DevInfoData,
            core::ptr::addr_of_mut!(pcp.ClassInstallHeader),
            core::mem::size_of::<SP_PROPCHANGE_PARAMS>() as DWORD,
        ) != 0
        {
            SetupDiCallClassInstaller(
                DIF_PROPERTYCHANGE,
                DeviceInfoSet,
                DevInfoData,
            );
        }
        SetLastError(LastErr);
    }

    /* try config-specific */
    pcp.StateChange = if bEnable != 0 {
        DICS_ENABLE
    } else {
        DICS_DISABLE
    };
    pcp.Scope = DICS_FLAG_CONFIGSPECIFIC;

    if SetupDiSetClassInstallParams(
        DeviceInfoSet,
        DevInfoData,
        core::ptr::addr_of_mut!(pcp.ClassInstallHeader),
        core::mem::size_of::<SP_PROPCHANGE_PARAMS>() as DWORD,
    ) != 0
        && SetupDiCallClassInstaller(
            DIF_PROPERTYCHANGE,
            DeviceInfoSet,
            DevInfoData,
        ) != 0
    {
        dp.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS>() as DWORD;
        if SetupDiGetDeviceInstallParams(
            DeviceInfoSet,
            DevInfoData,
            core::ptr::addr_of_mut!(dp),
        ) != 0
        {
            if !bNeedReboot.is_null() {
                *bNeedReboot = ((dp.Flags & (DI_NEEDRESTART | DI_NEEDREBOOT))
                    != 0) as BOOL;
            }

            Ret = (TRUE) as BOOL;
        }
    }
    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceTypeString(DeviceInfoData: PSP_DEVINFO_DATA, szBuffer: LPWSTR, BufferSize: DWORD) -> BOOL {
    let mut Ret: BOOL = (FALSE) as BOOL;

    if !SetupDiGetClassDescription(
        core::ptr::addr_of_mut!((*DeviceInfoData).ClassGuid),
        szBuffer,
        BufferSize,
        core::ptr::null_mut(),
    ) != 0
    {
        *szBuffer.add(0 as usize) = 0x0000u16;
        if LoadString(
            hDllInstance,
            IDS_UNKNOWN,
            szBuffer,
            BufferSize as i32,
        ) != 0
        {
            Ret = (TRUE) as BOOL;
        }
    } else {
        /* FIXME - check string for NULL termination! */
        Ret = (TRUE) as BOOL;
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceDescriptionString(DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, szBuffer: LPWSTR, BufferSize: DWORD) -> BOOL {
    let mut RegDataType: DWORD = 0;
    let mut Ret: BOOL = (FALSE) as BOOL;

    if (SetupDiGetDeviceRegistryProperty(DeviceInfoSet,
                                          DeviceInfoData,
                                          SPDRP_FRIENDLYNAME,
                                          core::ptr::addr_of_mut!(RegDataType),
                                          szBuffer as PBYTE,
                                          BufferSize * core::mem::size_of::<u16>() as DWORD,
                                          core::ptr::null_mut()) != 0
         || SetupDiGetDeviceRegistryProperty(DeviceInfoSet,
                                          DeviceInfoData,
                                          SPDRP_DEVICEDESC,
                                          core::ptr::addr_of_mut!(RegDataType),
                                          szBuffer as PBYTE,
                                          BufferSize * core::mem::size_of::<u16>() as DWORD,
                                          core::ptr::null_mut()) != 0)
        && RegDataType == REG_SZ
    {
        /* FIXME - check string for NULL termination! */
        Ret = (TRUE) as BOOL;
    }
    else
    {
        *szBuffer.add(0 as usize) = 0x0000u16;
        if LoadString(hDllInstance,
                       IDS_UNKNOWNDEVICE,
                       szBuffer,
                       (BufferSize) as i32) != 0
        {
            Ret = (TRUE) as BOOL;
        }
    }

    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn FindCurrentDriver(
    DeviceInfoSet: HDEVINFO,
    DeviceInfoData: PSP_DEVINFO_DATA,
    DriverInfoData: PSP_DRVINFO_DATA,
) -> BOOL {
    let mut hKey: HKEY = INVALID_HANDLE_VALUE as HKEY;
    let mut InstallParams: SP_DEVINSTALL_PARAMS = core::mem::zeroed();
    let mut DriverInfoDetailData: SP_DRVINFO_DETAIL_DATA = core::mem::zeroed();
    let mut InfPath: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];
    let mut InfSection: [WCHAR; (LINE_LEN) as _] = [0 as WCHAR; (LINE_LEN) as _];
    let mut dwType: DWORD = 0;
    let mut dwLength: DWORD = 0;
    let mut i: DWORD = 0 as DWORD;
    let mut rc: LONG = 0;
    let mut Ret: BOOL = FALSE as BOOL;

    'Cleanup: {
        /* 1) Get the install params */
        InstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS>() as DWORD;
        if SetupDiGetDeviceInstallParams(
            DeviceInfoSet,
            DeviceInfoData,
            core::ptr::addr_of_mut!(InstallParams),
        ) == 0
        {
            break 'Cleanup;
        }

        /* 2) Open the driver registry key */
        hKey = SetupDiOpenDevRegKey(
            DeviceInfoSet,
            DeviceInfoData,
            DICS_FLAG_GLOBAL as DWORD,
            0 as DWORD,
            DIREG_DRV as DWORD,
            KEY_QUERY_VALUE as DWORD,
        );
        if hKey == INVALID_HANDLE_VALUE as HKEY {
            break 'Cleanup;
        }

        /* 3) Read the .inf file name */
        dwLength = ((core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>()
            / core::mem::size_of::<WCHAR>()) as DWORD)
            - 1 as DWORD;
        rc = RegQueryValueEx(
            hKey,
            REGSTR_VAL_INFPATH as LPCWSTR,
            0 as LPDWORD,
            core::ptr::addr_of_mut!(dwType),
            core::ptr::addr_of_mut!(InfPath) as LPBYTE,
            core::ptr::addr_of_mut!(dwLength),
        );
        if rc != ERROR_SUCCESS as LONG {
            SetLastError(rc as DWORD);
            break 'Cleanup;
        } else if dwType != REG_SZ as DWORD {
            SetLastError(ERROR_GEN_FAILURE as DWORD);
            break 'Cleanup;
        }
        InfPath[((dwLength as usize) / core::mem::size_of::<WCHAR>())
            - (1 as usize)] = 0x0000u16;

        /* 4) Update install params, by setting DI_ENUMSINGLEINF and .inf file name */
        InstallParams.Flags |= DI_ENUMSINGLEINF as DWORD;
        InstallParams.FlagsEx |= DI_FLAGSEX_ALLOWEXCLUDEDDRVS as DWORD;
        wcscpy(
            core::ptr::addr_of_mut!(InstallParams.DriverPath) as *mut WCHAR,
            core::ptr::addr_of_mut!(InfPath) as *mut WCHAR,
        );
        if SetupDiSetDeviceInstallParams(
            DeviceInfoSet,
            DeviceInfoData,
            core::ptr::addr_of_mut!(InstallParams),
        ) == 0
        {
            break 'Cleanup;
        }

        /* 5) Build class driver list */
        if SetupDiBuildDriverInfoList(
            DeviceInfoSet,
            DeviceInfoData,
            SPDIT_CLASSDRIVER as DWORD,
        ) == 0
        {
            break 'Cleanup;
        }

        /* 6) Read inf section and from registry */
        dwLength = ((core::mem::size_of::<[WCHAR; (LINE_LEN) as _]>()
            / core::mem::size_of::<WCHAR>()) as DWORD)
            - 1 as DWORD;
        rc = RegQueryValueEx(
            hKey,
            REGSTR_VAL_INFSECTION as LPCWSTR,
            0 as LPDWORD,
            core::ptr::addr_of_mut!(dwType),
            core::ptr::addr_of_mut!(InfSection) as LPBYTE,
            core::ptr::addr_of_mut!(dwLength),
        );
        if rc != ERROR_SUCCESS as LONG {
            SetLastError(rc as DWORD);
            break 'Cleanup;
        } else if dwType != REG_SZ as DWORD {
            SetLastError(ERROR_GEN_FAILURE as DWORD);
            break 'Cleanup;
        }
        InfPath[((dwLength as usize) / core::mem::size_of::<WCHAR>())
            - (1 as usize)] = 0x0000u16;

        /* 7) Enumerate drivers */
        (*DriverInfoData).cbSize = core::mem::size_of::<SP_DRVINFO_DATA>() as DWORD;
        DriverInfoDetailData.cbSize = core::mem::size_of::<SP_DRVINFO_DETAIL_DATA>() as DWORD;
        while SetupDiEnumDriverInfo(
            DeviceInfoSet,
            DeviceInfoData,
            SPDIT_CLASSDRIVER as DWORD,
            i,
            DriverInfoData,
        ) != 0
        {
            /* 8) Find the one who is in the same section as current driver */
            if SetupDiGetDriverInfoDetail(
                DeviceInfoSet,
                DeviceInfoData,
                DriverInfoData,
                core::ptr::addr_of_mut!(DriverInfoDetailData),
                DriverInfoDetailData.cbSize,
                core::ptr::null_mut(),
            ) == 0
                && GetLastError() != ERROR_INSUFFICIENT_BUFFER as DWORD
            {
                break 'Cleanup;
            }
            if _wcsicmp(
                core::ptr::addr_of_mut!(DriverInfoDetailData.SectionName) as *mut WCHAR,
                core::ptr::addr_of_mut!(InfSection) as *mut WCHAR,
            ) == 0
            {
                /* We have found the right driver */
                Ret = TRUE as BOOL;
                break 'Cleanup;
            }

            i += 1;
        }
        if GetLastError() != ERROR_NO_MORE_ITEMS as DWORD {
            break 'Cleanup;
        }

        SetLastError(ERROR_NO_DRIVER_SELECTED as DWORD);
    }

    /* Cleanup: */
    if hKey != INVALID_HANDLE_VALUE as HKEY {
        RegCloseKey(hKey);
    }
    return Ret;
}
#[no_mangle]
pub unsafe extern "C" fn LoadAndInitComctl32() -> HINSTANCE {
    // C: the block-scoped `typedef VOID (WINAPI *PINITCOMMONCONTROLS)(VOID);` -- no params.
    // Not an Option: the address is null-checked as an integer before it becomes one.
    type PINITCOMMONCONTROLS = unsafe extern "system" fn();
    let pInitCommonControls: PINITCOMMONCONTROLS;
    let mut hComCtl32: HINSTANCE;

    hComCtl32 = LoadLibrary(CPP_COM_WSTR_88A26420BF90.as_ptr());
    if hComCtl32 != core::ptr::null_mut() {
        /* initialize the common controls */
        let raw: usize = core::mem::transmute(GetProcAddress(hComCtl32, b"InitCommonControls\0".as_ptr() as *const i8));
        if raw == 0 {
            FreeLibrary(hComCtl32);
            return core::ptr::null_mut();
        }
        pInitCommonControls = core::mem::transmute::<usize, PINITCOMMONCONTROLS>(raw);

        pInitCommonControls();
    }

    return hComCtl32;
}
#[no_mangle]
pub unsafe extern "C" fn GetDeviceAndComputerName(mut lpString: LPWSTR, szDeviceID: *mut WCHAR, szMachineName: *mut WCHAR) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;

    *szDeviceID.offset(((0) as isize)) = 0x0000u16;
    *szMachineName.offset(((0) as isize)) = 0x0000u16;

    while *lpString != 0x0000u16 {
        if *lpString == 0x002Fu16 {
            lpString = lpString.add(1);
            if (_wcsnicmp(lpString, CPP_COM_WSTR_30011E2091EB.as_ptr(), 8) == 0) {
                lpString = lpString.offset(((9) as isize));
                if *lpString != 0x0000u16 {
                    let mut i: i32 = 0;
                    while (*lpString != 0x0020u16)
                        && (*lpString != 0x0000u16)
                        && (i <= (MAX_DEVICE_ID_LEN as i32))
                    {
                        *szDeviceID.offset(i as isize) = *lpString;
                        i += 1;
                        lpString = lpString.add(1);
                    }
                    *szDeviceID.offset(i as isize) = 0x0000u16;
                    ret = (TRUE) as BOOL;
                }
            } else if _wcsnicmp(lpString, CPP_COM_WSTR_BCEA6969599A.as_ptr(), 11) == 0 {
                lpString = lpString.offset(((12) as isize));
                if *lpString != 0x0000u16 {
                    let mut i: i32 = 0;
                    while (*lpString != 0x0020u16)
                        && (*lpString != 0x0000u16)
                        && (i <= (MAX_COMPUTERNAME_LENGTH as i32))
                    {
                        *szMachineName.offset(i as isize) = *lpString;
                        i += 1;
                        lpString = lpString.add(1);
                    }
                    *szMachineName.offset(i as isize) = 0x0000u16;
                }
            }
            /* knock the pointer back one and let the next
            * pointer deal with incrementing, otherwise we
            * go past the end of the string */
            lpString = lpString.sub(1);
        }
        lpString = lpString.add(1);
    }

    ret
}

// Hand-ported: both paid samples dropped the C's outer `if (` and kept its `)`, so neither
// parsed (the same stray paren twice -- recall, not noise).
#[no_mangle]
pub unsafe extern "C" fn GetDriverDateString(
    DeviceInfoSet: HDEVINFO,
    DeviceInfoData: PSP_DEVINFO_DATA,
    szBuffer: LPWSTR,
    BufferSize: DWORD,
) -> BOOL {
    let hKey: HKEY;
    let mut DriverDate: FILETIME = core::mem::zeroed();
    let mut SystemTime: SYSTEMTIME = core::mem::zeroed();
    let mut LocalTime: SYSTEMTIME = core::mem::zeroed();
    let mut dwSize: DWORD;
    let mut dwType: DWORD = 0;
    let mut Ret: BOOL = (FALSE as i32);

    *szBuffer.add(0) = 0x0000u16;

    /* get driver provider, date and version */
    hKey = SetupDiOpenDevRegKey(DeviceInfoSet,
                                DeviceInfoData,
                                DICS_FLAG_GLOBAL,
                                0,
                                DIREG_DRV,
                                KEY_QUERY_VALUE);
    if hKey != (INVALID_HANDLE_VALUE).cast()
    {
        /* query the driver provider */
        dwSize = core::mem::size_of::<FILETIME>() as DWORD;
        if RegQueryValueEx(hKey,
                           CPP_COM_WSTR_069A7D4B45B6.as_ptr(),
                           core::ptr::null_mut(),
                           core::ptr::addr_of_mut!(dwType),
                           core::ptr::addr_of_mut!(DriverDate) as LPBYTE,
                           core::ptr::addr_of_mut!(dwSize)) == ERROR_SUCCESS as _ &&
            dwType == REG_BINARY &&
            dwSize == core::mem::size_of::<FILETIME>() as DWORD &&
            FileTimeToSystemTime(core::ptr::addr_of!(DriverDate),
                                 core::ptr::addr_of_mut!(SystemTime)) != 0 &&
            SystemTimeToTzSpecificLocalTime(core::ptr::null_mut(),
                                            core::ptr::addr_of!(SystemTime),
                                            core::ptr::addr_of_mut!(LocalTime)) != 0 &&
            GetDateFormat(LOCALE_USER_DEFAULT,
                          DATE_SHORTDATE,
                          core::ptr::addr_of!(LocalTime),
                          core::ptr::null(),
                          szBuffer,
                          BufferSize as i32) != 0
        {
            Ret = (TRUE as i32);
        }

        RegCloseKey(hKey);
    }

    if Ret == 0
    {
        /* unable to query the information */
        if LoadString(hDllInstance,
                      IDS_NOTAVAILABLE,
                      szBuffer,
                      BufferSize as i32) != 0
        {
            Ret = (TRUE as i32);
        }
    }

    Ret
}
