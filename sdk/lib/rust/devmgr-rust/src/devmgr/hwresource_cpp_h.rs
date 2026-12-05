use crate::prelude::*;
use crate::devmgr::api_cpp_h::hDllInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_081B3D30C807: [WCHAR; 14] = [0x0025, 0x0030, 0x0038, 0x006C, 0x0078, 0x0020, 0x002D, 0x0020, 0x0025, 0x0030, 0x0038, 0x006C, 0x0078, 0x0000];
pub static CPP_COM_WSTR_08A9E10E053A: [WCHAR; 11] = [0x0042, 0x006F, 0x006F, 0x0074, 0x0043, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0000];
pub static CPP_COM_WSTR_3B1FB459275C: [WCHAR; 9] = [0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0000];
pub static CPP_COM_WSTR_3F5D340B0C30: [WCHAR; 31] = [0x0053, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0053, 0x0065, 0x0074, 0x005C, 0x0045, 0x006E, 0x0075, 0x006D, 0x005C, 0x0000];
pub static CPP_COM_WSTR_7A2D42B9C51A: [WCHAR; 6] = [0x0025, 0x0030, 0x0038, 0x006C, 0x0064, 0x0000];
pub static CPP_COM_WSTR_8DB02C056061: [WCHAR; 9] = [0x005C, 0x004C, 0x006F, 0x0067, 0x0043, 0x006F, 0x006E, 0x0066, 0x0000];
pub static CPP_COM_WSTR_AC75CDD1960F: [WCHAR; 12] = [0x0030, 0x0078, 0x0025, 0x0030, 0x0038, 0x0078, 0x0020, 0x0028, 0x0025, 0x0064, 0x0029, 0x0000];
pub static CPP_COM_WSTR_E0274FE3A90E: [WCHAR; 12] = [0x0041, 0x006C, 0x006C, 0x006F, 0x0063, 0x0043, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0000];
pub static CPP_COM_WSTR_FB27191A64D1: [WCHAR; 18] = [0x0025, 0x0030, 0x0038, 0x0049, 0x0036, 0x0034, 0x0078, 0x0020, 0x002D, 0x0020, 0x0025, 0x0030, 0x0038, 0x0049, 0x0036, 0x0034, 0x0078, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct HARDWARE_RESOURCE_DATA {
    pub hWnd: HWND,
    pub hWndDevList: HWND,
}

pub type PHARDWARE_RESOURCE_DATA = *mut HARDWARE_RESOURCE_DATA;

unsafe extern "C" fn InitializeDevicesList__hwresource__1(hWndDevList: HWND) {
    let mut lvc: LVCOLUMN = core::mem::zeroed();
    let mut rcClient: RECT = core::mem::zeroed();
    let mut szColName: [u16; 255] = [0; 255];
    let mut iCol: i32 = 0;

    /* set the list view style */
    let _ = ListView_SetExtendedListViewStyle!(hWndDevList,
                                              LVS_EX_FULLROWSELECT);

    GetClientRect(hWndDevList,
                  core::ptr::addr_of_mut!(rcClient));

    /* add the list view columns */
    lvc.mask = LVCF_TEXT | LVCF_WIDTH;
    lvc.fmt = (LVCFMT_LEFT as i32);
    lvc.pszText = szColName.as_mut_ptr();

    if (LoadString(hDllInstance,
                   IDS_RESOURCE_COLUMN,
                   szColName.as_mut_ptr(),
                   (core::mem::size_of_val(&szColName) / core::mem::size_of_val(&szColName[0])) as i32)) != 0
    {
        lvc.cx = CX_TYPECOLUMN_WIDTH;
        let _ = ListView_InsertColumn!(hWndDevList,
                                      { let _t = iCol; iCol += 1; _t },
                                      core::ptr::addr_of_mut!(lvc));
    }
    if (LoadString(hDllInstance,
                   IDS_SETTING_COLUMN,
                   szColName.as_mut_ptr(),
                   (core::mem::size_of_val(&szColName) / core::mem::size_of_val(&szColName[0])) as i32)) != 0
    {
        lvc.cx = rcClient.right - CX_TYPECOLUMN_WIDTH -
                 GetSystemMetrics((SM_CXVSCROLL as i32));

        let _ = ListView_InsertColumn!(hWndDevList,
                                      { let _t = iCol; iCol += 1; _t },
                                      core::ptr::addr_of_mut!(lvc));
    }
}
#[no_mangle]
pub unsafe extern "C" fn InsertListItem(
    hWndDevList: HWND,
    ItemCount: INT,
    ResourceType: LPWSTR,
    ResourceDescription: LPWSTR,
) {
    let mut iItem: INT;
    let mut li: LVITEM = core::mem::zeroed();

    li.mask = LVIF_STATE | LVIF_TEXT;
    li.iItem = ItemCount;
    li.pszText = ResourceType;
    //li.iImage = ClassDevInfo->ImageIndex;
    iItem = ListView_InsertItem!(hWndDevList, core::ptr::addr_of_mut!(li));

    if iItem != -1 {
        li.mask = LVIF_TEXT;
        li.iItem = iItem;
        li.iSubItem = 1;
        li.pszText = ResourceDescription;
        let _ = ListView_SetItem!(hWndDevList, core::ptr::addr_of_mut!(li));
    }
}
#[no_mangle]
pub unsafe extern "C" fn AddResourceItems(dap: PDEVADVPROP_INFO, hWndDevList: HWND) {
    let mut szBuffer: [WCHAR; 100] = [0; 100];
    let mut szDetail: [WCHAR; 100] = [0; 100];
    let mut ResourceList: PCM_RESOURCE_LIST;
    let mut ItemCount: ULONG = 0;
    let mut Index: ULONG;

    ResourceList = (*dap).pResourceList as PCM_RESOURCE_LIST;

    Index = 0;
    while Index < (*ResourceList).List[0 as usize].PartialResourceList.Count {
        let Descriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR = core::ptr::addr_of_mut!(
            (*ResourceList).List[0 as usize].PartialResourceList.PartialDescriptors
        )
        // A flexible array (`[_; 1]` in bindgen): index it as the C does, unchecked.
        .cast::<CM_PARTIAL_RESOURCE_DESCRIPTOR>()
        .add(Index as usize);
        if (*Descriptor).Type == (CmResourceTypeInterrupt as u8) {
            if LoadString(
                hDllInstance,
                IDS_RESOURCE_INTERRUPT,
                szBuffer.as_mut_ptr(),
                (core::mem::size_of::<[WCHAR; 100]>()
                    / core::mem::size_of_val(&szBuffer[0 as usize])) as i32,
            ) != 0 {
                wsprintf(
                    szDetail.as_mut_ptr(),
                    CPP_COM_WSTR_AC75CDD1960F.as_ptr(),
                    (*Descriptor).u.Interrupt.Vector,
                    (*Descriptor).u.Interrupt.Vector,
                );
                InsertListItem(hWndDevList, ItemCount as i32, szBuffer.as_mut_ptr(), szDetail.as_mut_ptr());
                ItemCount += 1;
            }
        } else if (*Descriptor).Type == (CmResourceTypePort as u8) {
            if LoadString(
                hDllInstance,
                IDS_RESOURCE_PORT,
                szBuffer.as_mut_ptr(),
                (core::mem::size_of::<[WCHAR; 100]>()
                    / core::mem::size_of_val(&szBuffer[0 as usize])) as i32,
            ) != 0 {
                wsprintf(
                    szDetail.as_mut_ptr(),
                    CPP_COM_WSTR_081B3D30C807.as_ptr(),
                    (*Descriptor).u.Port.Start.__bindgen_anon_1.LowPart,
                    (*Descriptor).u.Port.Start.__bindgen_anon_1.LowPart + (*Descriptor).u.Port.Length - 1,
                );
                InsertListItem(hWndDevList, ItemCount as i32, szBuffer.as_mut_ptr(), szDetail.as_mut_ptr());
                ItemCount += 1;
            }
        } else if (*Descriptor).Type == (CmResourceTypeMemory as u8) {
            if LoadString(
                hDllInstance,
                IDS_RESOURCE_MEMORY_RANGE,
                szBuffer.as_mut_ptr(),
                (core::mem::size_of::<[WCHAR; 100]>()
                    / core::mem::size_of_val(&szBuffer[0 as usize])) as i32,
            ) != 0 {
                wsprintf(
                    szDetail.as_mut_ptr(),
                    CPP_COM_WSTR_FB27191A64D1.as_ptr(),
                    (*Descriptor).u.Memory.Start.QuadPart,
                    (*Descriptor).u.Memory.Start.QuadPart + (*Descriptor).u.Memory.Length as i64 - 1,
                );
                InsertListItem(hWndDevList, ItemCount as i32, szBuffer.as_mut_ptr(), szDetail.as_mut_ptr());
                ItemCount += 1;
            }
        } else if (*Descriptor).Type == (CmResourceTypeDma as u8) {
            if LoadString(
                hDllInstance,
                IDS_RESOURCE_DMA,
                szBuffer.as_mut_ptr(),
                (core::mem::size_of::<[WCHAR; 100]>()
                    / core::mem::size_of_val(&szBuffer[0 as usize])) as i32,
            ) != 0 {
                wsprintf(
                    szDetail.as_mut_ptr(),
                    CPP_COM_WSTR_7A2D42B9C51A.as_ptr(),
                    (*Descriptor).u.Dma.Channel,
                );
                InsertListItem(hWndDevList, ItemCount as i32, szBuffer.as_mut_ptr(), szDetail.as_mut_ptr());
                ItemCount += 1;
            }
        }
        Index += 1;
    }
}

unsafe extern "C" fn UpdateDriverResourceDlg(hwndDlg: HWND, dap: PDEVADVPROP_INFO) {
    /* set the device image */
    SendDlgItemMessage(
        hwndDlg,
        (IDC_DEVICON as i32),
        STM_SETICON,
        (*dap).hDevIcon as WPARAM,
        0,
    );

    /* set the device name edit control text */
    SetDlgItemText(
        hwndDlg,
        (IDC_DEVNAME as i32),
        (*dap).szDevName.as_ptr(),
    );
}
#[no_mangle]
pub unsafe extern "system" fn ResourcesProcDriverDlgProc(
    hwndDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut hpd: PDEVADVPROP_INFO;
    let mut hWndDevList: HWND;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    hpd = GetWindowLongPtr(hwndDlg, DWLP_USER) as PDEVADVPROP_INFO;

    if !hpd.is_null() || uMsg == WM_INITDIALOG {
        if uMsg == WM_INITDIALOG {
            /* init list */
            hWndDevList = GetDlgItem(hwndDlg, (IDC_DRIVERRESOURCES as i32));
            InitializeDevicesList__hwresource__1(hWndDevList);

            hpd = (*(lParam as LPPROPSHEETPAGE)).lParam as PDEVADVPROP_INFO;
            if !hpd.is_null() {
                SetWindowLongPtr(hwndDlg, DWLP_USER, (hpd as DWORD_PTR) as LONG_PTR);

                UpdateDriverResourceDlg(hwndDlg, hpd);
                AddResourceItems(hpd, hWndDevList);
            }

            Ret = (TRUE) as INT_PTR;
        }
    }

    Ret
}

unsafe extern "C" fn GetAllocatedResourceList(pszDeviceID: LPWSTR) -> PCM_RESOURCE_LIST {
    let mut pResourceList: PCM_RESOURCE_LIST = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwError: DWORD = 0;
    let mut dwSize: DWORD = 0;

    let mut keyName = CStringW::from_ptr(CPP_COM_WSTR_3F5D340B0C30.as_ptr());
    keyName += pszDeviceID;
    keyName += CPP_COM_WSTR_3B1FB459275C.as_ptr();

    dwError = (RegOpenKeyExW(HKEY_LOCAL_MACHINE, keyName.GetString(), 0, KEY_READ, core::ptr::addr_of_mut!(hKey))) as DWORD;
    if dwError != ERROR_SUCCESS {
        /* failed to open device instance log conf dir */
        return core::ptr::null_mut();
    }

    dwSize = 0;
    RegQueryValueExW(hKey, CPP_COM_WSTR_E0274FE3A90E.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dwSize));
    'done: {
        if dwSize == 0 {
            break 'done;
        }

        pResourceList = HeapAlloc(GetProcessHeap(), 0, (dwSize) as SIZE_T) as PCM_RESOURCE_LIST;
        if pResourceList.is_null() {
            break 'done;
        }

        dwError = (RegQueryValueExW(hKey, CPP_COM_WSTR_E0274FE3A90E.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), pResourceList as LPBYTE, core::ptr::addr_of_mut!(dwSize))) as DWORD;
        if dwError != ERROR_SUCCESS {
            HeapFree(GetProcessHeap(), 0, (pResourceList).cast());
            pResourceList = core::ptr::null_mut();
        }
    }
    // done:
    if hKey != core::ptr::null_mut() {
        RegCloseKey(hKey);
    }

    return pResourceList;
}

unsafe extern "C" fn GetBootResourceList(pszDeviceID: LPWSTR) -> PCM_RESOURCE_LIST {
    let mut pResourceList: PCM_RESOURCE_LIST = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwError: DWORD;
    let mut dwSize: DWORD;

    let mut keyName = CStringW::from_ptr(CPP_COM_WSTR_3F5D340B0C30.as_ptr());
    keyName += pszDeviceID;
    keyName += CPP_COM_WSTR_8DB02C056061.as_ptr();

    dwError = (RegOpenKeyExW(HKEY_LOCAL_MACHINE, keyName.GetString(), 0, KEY_READ, core::ptr::addr_of_mut!(hKey))) as DWORD;
    if dwError != ERROR_SUCCESS {
        /* failed to open device instance log conf dir */
        return core::ptr::null_mut();
    }

    dwSize = 0;
    RegQueryValueExW(hKey, CPP_COM_WSTR_08A9E10E053A.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dwSize));
    'done: {
        if dwSize == 0 {
            break 'done;
        }

        pResourceList = HeapAlloc(GetProcessHeap(), 0, (dwSize) as SIZE_T) as PCM_RESOURCE_LIST;
        if pResourceList.is_null() {
            break 'done;
        }

        dwError = (RegQueryValueExW(hKey, CPP_COM_WSTR_08A9E10E053A.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), pResourceList as LPBYTE, core::ptr::addr_of_mut!(dwSize))) as DWORD;
        if dwError != ERROR_SUCCESS {
            HeapFree(GetProcessHeap(), 0, pResourceList as *mut core::ffi::c_void);
            pResourceList = core::ptr::null_mut();
        }
    }

    // done:
    if !hKey.is_null() {
        RegCloseKey(hKey);
    }

    pResourceList
}
#[no_mangle]
pub unsafe extern "C" fn GetResourceList(pszDeviceID: LPWSTR) -> PVOID {
    let mut pResourceList: PCM_RESOURCE_LIST = core::ptr::null_mut();

    pResourceList = GetAllocatedResourceList(pszDeviceID);
    if pResourceList.is_null() {
        pResourceList = GetBootResourceList(pszDeviceID);
    }

    return pResourceList as PVOID;
}
