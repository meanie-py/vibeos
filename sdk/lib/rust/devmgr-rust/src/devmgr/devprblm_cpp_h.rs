use crate::prelude::*;
use crate::devmgr::api_cpp_h::hDllInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_29EB7B921C45: [WCHAR; 6] = [0x0046, 0x0049, 0x0058, 0x004D, 0x0045, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// The IDS_* values are string-resource IDs from the C header, which were not
// provided. They are referenced by name and must be defined by the caller.
pub static ProblemStringId: [UINT; 51] = [
    IDS_DEV_NO_PROBLEM,
    IDS_DEV_DEVLOADER_FAILED,
    IDS_DEV_NOT_CONFIGURED,
    IDS_DEV_OUT_OF_MEMORY,
    IDS_DEV_ENTRY_IS_WRONG_TYPE,
    IDS_DEV_LACKED_ARBITRATOR,
    IDS_DEV_BOOT_CONFIG_CONFLICT,
    IDS_DEV_FAILED_FILTER,
    IDS_DEV_DEVLOADER_NOT_FOUND,
    IDS_DEV_INVALID_DATA,
    IDS_DEV_FAILED_START,
    IDS_DEV_LIAR,
    IDS_DEV_NORMAL_CONFLICT,
    IDS_DEV_NOT_VERIFIED,
    IDS_DEV_NEED_RESTART,
    IDS_DEV_REENUMERATION,
    IDS_DEV_PARTIAL_LOG_CONF,
    IDS_DEV_UNKNOWN_RESOURCE,
    IDS_DEV_REINSTALL,
    IDS_DEV_REGISTRY,
    IDS_UNKNOWN, // CM_PROB_VXDLDR, not used on NT
    IDS_DEV_WILL_BE_REMOVED,
    IDS_DEV_DISABLED,
    IDS_DEV_DEVLOADER_NOT_READY,
    IDS_DEV_DEVICE_NOT_THERE,
    IDS_DEV_MOVED,
    IDS_DEV_TOO_EARLY,
    IDS_DEV_NO_VALID_LOG_CONF,
    IDS_DEV_FAILED_INSTALL,
    IDS_DEV_HARDWARE_DISABLED,
    IDS_DEV_CANT_SHARE_IRQ,
    IDS_DEV_FAILED_ADD,
    IDS_DEV_DISABLED_SERVICE,
    IDS_DEV_TRANSLATION_FAILED,
    IDS_DEV_NO_SOFTCONFIG,
    IDS_DEV_BIOS_TABLE,
    IDS_DEV_IRQ_TRANSLATION_FAILED,
    IDS_DEV_FAILED_DRIVER_ENTRY,
    IDS_DEV_DRIVER_FAILED_PRIOR_UNLOAD,
    IDS_DEV_DRIVER_FAILED_LOAD,
    IDS_DEV_DRIVER_SERVICE_KEY_INVALID,
    IDS_DEV_LEGACY_SERVICE_NO_DEVICES,
    IDS_DEV_DUPLICATE_DEVICE,
    IDS_DEV_FAILED_POST_START,
    IDS_DEV_HALTED,
    IDS_DEV_PHANTOM,
    IDS_DEV_SYSTEM_SHUTDOWN,
    IDS_DEV_HELD_FOR_EJECT,
    IDS_DEV_DRIVER_BLOCKED,
    IDS_DEV_REGISTRY_TOO_LARGE,
    IDS_DEV_SETPROPERTIES_FAILED,
];
#[no_mangle]
pub unsafe extern "C" fn ShowDeviceProblemWizard(
    hWndParent: HWND,
    hDevInfo: HDEVINFO,
    DevInfoData: PSP_DEVINFO_DATA,
    hMachine: HMACHINE,
) -> BOOL {
    let mut szDeviceInstanceId: [WCHAR; 256] = core::mem::zeroed();
    let cr: CONFIGRET;
    let mut Status: ULONG = core::mem::zeroed();
    let mut ProblemNumber: ULONG = core::mem::zeroed();
    let mut dwReboot: DWORD = core::mem::zeroed();
    let mut Ret: BOOL = (FALSE) as BOOL;

    /* Get the device instance id */
    if !SetupDiGetDeviceInstanceId(
        hDevInfo,
        DevInfoData,
        szDeviceInstanceId.as_mut_ptr(),
        256,
        core::ptr::null_mut(),
    ) != 0
    {
        return (FALSE) as BOOL;
    }

    cr = CM_Get_DevNode_Status_Ex(
        core::ptr::addr_of_mut!(Status),
        core::ptr::addr_of_mut!(ProblemNumber),
        (*DevInfoData).DevInst,
        0,
        hMachine,
    );
    if cr == CR_SUCCESS && (Status & DN_HAS_PROBLEM) != 0 {
        match ProblemNumber {
            CM_PROB_DEVLOADER_FAILED => {
                /* FIXME - only if it's not a root bus devloader */
                /* FIXME - display the update driver wizard */
            }

            CM_PROB_OUT_OF_MEMORY
            | CM_PROB_ENTRY_IS_WRONG_TYPE
            | CM_PROB_LACKED_ARBITRATOR
            | CM_PROB_FAILED_START
            | CM_PROB_LIAR
            | CM_PROB_UNKNOWN_RESOURCE => {
                /* FIXME - display the update driver wizard */
                InstallDevInst(
                    hWndParent,
                    szDeviceInstanceId.as_mut_ptr(),
                    (TRUE) as BOOL,
                    core::ptr::addr_of_mut!(dwReboot),
                );
            }

            CM_PROB_BOOT_CONFIG_CONFLICT
            | CM_PROB_NORMAL_CONFLICT
            | CM_PROB_REENUMERATION => {
                /* FIXME - display the conflict wizard */
            }

            CM_PROB_FAILED_FILTER
            | CM_PROB_REINSTALL
            | CM_PROB_FAILED_INSTALL => {
                /* FIXME - display the driver (re)installation wizard */
                InstallDevInst(
                    hWndParent,
                    szDeviceInstanceId.as_mut_ptr(),
                    (TRUE) as BOOL,
                    core::ptr::addr_of_mut!(dwReboot),
                );
            }

            CM_PROB_DEVLOADER_NOT_FOUND => {
                /* FIXME - 4 cases:
                   1) if it's a missing system devloader:
                      - fail
                   2) if it's not a system devloader but still missing:
                      - display the driver reinstallation wizard
                   3) if it's not a system devloader but the file can be found:
                      - display the update driver wizard
                   4) if it's a missing or empty software key
                      - display the update driver wizard
                 */
            }

            CM_PROB_INVALID_DATA
            | CM_PROB_PARTIAL_LOG_CONF
            | CM_PROB_NO_VALID_LOG_CONF
            | CM_PROB_HARDWARE_DISABLED
            | CM_PROB_CANT_SHARE_IRQ
            | CM_PROB_TRANSLATION_FAILED
            | CM_PROB_SYSTEM_SHUTDOWN
            | CM_PROB_PHANTOM => {
                /* FIXME - do nothing */
            }

            CM_PROB_NOT_VERIFIED
            | CM_PROB_DEVICE_NOT_THERE => {
                /* FIXME - display search hardware wizard */
            }

            CM_PROB_NEED_RESTART
            | CM_PROB_WILL_BE_REMOVED
            | CM_PROB_MOVED
            | CM_PROB_TOO_EARLY
            | CM_PROB_DISABLED_SERVICE => {
                /* FIXME - reboot computer */
            }

            CM_PROB_REGISTRY => {
                /* FIXME - check registry */
            }

            CM_PROB_DISABLED => {
                /* FIXME - if device was disabled by user display the "Enable Device" wizard,
                           otherwise Troubleshoot because the device was disabled by the system */
            }

            CM_PROB_DEVLOADER_NOT_READY => {
                /* FIXME - if it's a graphics adapter:
                           - if it's a a secondary adapter and the main adapter
                             couldn't be found
                             - do nothing or default action
                           - else
                             - display the Properties
                         - else
                           - Update driver
                 */
            }

            CM_PROB_FAILED_ADD => {
                /* FIXME - display the properties of the sub-device */
            }

            CM_PROB_NO_SOFTCONFIG
            | CM_PROB_IRQ_TRANSLATION_FAILED
            | CM_PROB_FAILED_DRIVER_ENTRY
            | CM_PROB_DRIVER_FAILED_PRIOR_UNLOAD
            | CM_PROB_DRIVER_FAILED_LOAD
            | CM_PROB_DRIVER_SERVICE_KEY_INVALID
            | CM_PROB_LEGACY_SERVICE_NO_DEVICES
            | CM_PROB_DUPLICATE_DEVICE
            | CM_PROB_FAILED_POST_START
            | CM_PROB_HALTED
            | CM_PROB_HELD_FOR_EJECT
            | CM_PROB_DRIVER_BLOCKED
            | CM_PROB_REGISTRY_TOO_LARGE
            | _ => {
                /* FIXME - troubleshoot the device */
            }
        }
    }

    return Ret;
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProblemWizardA(hWndParent: HWND, lpMachineName: LPCSTR, lpDeviceID: LPCSTR) -> BOOL {
    let mut lpMachineNameW: LPWSTR = core::ptr::null_mut();
    let mut lpDeviceIDW: LPWSTR = core::ptr::null_mut();
    let mut Ret: BOOL = (FALSE) as BOOL;

    'Cleanup: {
        if !lpMachineName.is_null() {
            lpMachineNameW = ConvertMultiByteToUnicode(lpMachineName, CP_ACP);
            if lpMachineNameW.is_null() {
                break 'Cleanup;
            }
        }
        if !lpDeviceID.is_null() {
            lpDeviceIDW = ConvertMultiByteToUnicode(lpDeviceID, CP_ACP);
            if lpDeviceIDW.is_null() {
                break 'Cleanup;
            }
        }

        Ret = DeviceProblemWizardW(hWndParent, lpMachineNameW, lpDeviceIDW);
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
pub unsafe extern "system" fn DeviceProblemWizardW(hWndParent: HWND, lpMachineName: LPCWSTR, lpDeviceID: LPCWSTR) -> BOOL {
    let mut hDevInfo: HDEVINFO = core::ptr::null_mut();
    let mut DevInfoData: SP_DEVINFO_DATA = core::mem::zeroed();
    let mut hComCtl32: HINSTANCE = core::ptr::null_mut();
    let mut cr: CONFIGRET = 0;
    let mut hMachine: HMACHINE = core::ptr::null_mut();
    let mut Ret: BOOL = (FALSE) as BOOL;

    if lpDeviceID.is_null()
    {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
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
            cr = CM_Connect_Machine(lpMachineName,
                                    core::ptr::addr_of_mut!(hMachine));
            if cr == CR_SUCCESS
            {
                DevInfoData.cbSize = core::mem::size_of::<SP_DEVINFO_DATA>() as u32;
                if SetupDiOpenDeviceInfo(hDevInfo,
                                          lpDeviceID,
                                          hWndParent,
                                          0,
                                          core::ptr::addr_of_mut!(DevInfoData)) != 0
                {
                    Ret = ShowDeviceProblemWizard(hWndParent,
                                                  hDevInfo,
                                                  core::ptr::addr_of_mut!(DevInfoData),
                                                  hMachine);
                }

                CM_Disconnect_Machine(hMachine);
            }

            SetupDiDestroyDeviceInfoList(hDevInfo);
        }

        FreeLibrary(hComCtl32);
    }

    return Ret;
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProblemTextA(
    hMachine: HMACHINE,
    dnDevInst: DEVINST,
    uProblemId: ULONG,
    lpString: LPSTR,
    uMaxString: UINT,
) -> UINT {
    let mut lpBuffer: LPWSTR = core::ptr::null_mut();
    let mut Ret: UINT = 0;

    if uMaxString != 0 {
        lpBuffer = HeapAlloc(
            GetProcessHeap(),
            0,
            ((uMaxString.wrapping_add(1) as usize) * core::mem::size_of::<u16>()) as SIZE_T,
        ) as LPWSTR;
        if lpBuffer.is_null() {
            SetLastError(ERROR_NOT_ENOUGH_MEMORY);
            return 0;
        }
    }

    Ret = DeviceProblemTextW(
        hMachine,
        dnDevInst,
        uProblemId,
        lpBuffer,
        uMaxString,
    );

    if !lpBuffer.is_null() {
        if Ret != 0 {
            WideCharToMultiByte(
                CP_ACP,
                0,
                lpBuffer,
                Ret as i32,
                (lpString as *mut u8).cast(),
                uMaxString as i32,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
        }

        HeapFree(
            GetProcessHeap(),
            0,
            lpBuffer as *mut core::ffi::c_void,
        );
    }

    Ret
}

#[no_mangle]
pub unsafe extern "system" fn DeviceProblemTextW(hMachine: HMACHINE, dnDevInst: DEVINST, uProblemId: ULONG, lpString: LPWSTR, uMaxString: UINT) -> UINT {
    let mut MessageId: UINT = IDS_UNKNOWN;
    let mut Ret: UINT = 0;

    if (uProblemId as usize) < (core::mem::size_of_val(&ProblemStringId) / core::mem::size_of_val(&ProblemStringId[0])) {
        MessageId = ProblemStringId[uProblemId as usize];
    }

    if uProblemId == 0 {
        if uMaxString != 0 {
            Ret = LoadString(hDllInstance,
                             MessageId,
                             lpString,
                             uMaxString as i32) as UINT;
        } else {
            Ret = LengthOfStrResource(hDllInstance,
                                            MessageId) as UINT;
        }
    } else {
        let mut szProblem: LPWSTR = core::ptr::null_mut();
        let mut szInfo = CPP_COM_WSTR_29EB7B921C45.as_ptr() as LPWSTR;
        let mut dwRet: DWORD;
        let mut AdvFormat: BOOL = (FALSE) as BOOL;
        let mut StringIDs: [UINT; 2] = [
            MessageId,
            IDS_DEVCODE,
        ];

        match uProblemId {
            CM_PROB_DEVLOADER_FAILED => {
                /* FIXME - if not a root bus devloader then use IDS_DEV_DEVLOADER_FAILED2 */
                /* FIXME - get the type string (ie. ISAPNP, PCI or BIOS for root bus devloaders,
                           or FLOP, ESDI, SCSI, etc for others */
                AdvFormat = (TRUE) as BOOL;
            }

            CM_PROB_DEVLOADER_NOT_FOUND => {
                /* FIXME - 4 cases:
                   1) if it's a missing system devloader:
                      - get the system devloader name
                   2) if it's not a system devloader but still missing:
                      - get the devloader name (file name?)
                   3) if it's not a system devloader but the file can be found:
                      - use IDS_DEV_DEVLOADER_NOT_FOUND2
                   4) if it's a missing or empty software key
                      - use IDS_DEV_DEVLOADER_NOT_FOUND3
                      - AdvFormat = FALSE!
                 */
                AdvFormat = (TRUE) as BOOL;
            }

            CM_PROB_INVALID_DATA => {
                /* FIXME - if the device isn't enumerated by the BIOS/ACPI use IDS_DEV_INVALID_DATA2 */
                AdvFormat = (FALSE) as BOOL;
            }

            CM_PROB_NORMAL_CONFLICT => {
                /* FIXME - get resource type (IRQ, DMA, Memory or I/O) */
                AdvFormat = (TRUE) as BOOL;
            }

            CM_PROB_UNKNOWN_RESOURCE => {
                /* FIXME - get the .inf file name */
                AdvFormat = (TRUE) as BOOL;
            }

            CM_PROB_DISABLED => {
                /* FIXME - if the device was disabled by the system use IDS_DEV_DISABLED2 */
            }

            _ => {}
        }

        if AdvFormat != 0 {
            StringIDs[1 as usize] = IDS_DEVCODE2;
            dwRet = LoadAndFormatStringsCat(hDllInstance,
                                            StringIDs.as_mut_ptr(),
                                            (core::mem::size_of_val(&StringIDs) / core::mem::size_of_val(&StringIDs[0 as usize])) as UINT,
                                            core::ptr::addr_of_mut!(szProblem),
                                            szInfo,
                                            uProblemId);
        } else {
            dwRet = LoadAndFormatStringsCat(hDllInstance,
                                            StringIDs.as_mut_ptr(),
                                            (core::mem::size_of_val(&StringIDs) / core::mem::size_of_val(&StringIDs[0 as usize])) as UINT,
                                            core::ptr::addr_of_mut!(szProblem),
                                            uProblemId);
        }

        if dwRet != 0 {
            if uMaxString != 0 && uMaxString >= dwRet {
                wcscpy(lpString,
                       szProblem);
            }

            LocalFree(szProblem as HLOCAL);

            Ret = dwRet;
        }
    }

    return Ret;
}
