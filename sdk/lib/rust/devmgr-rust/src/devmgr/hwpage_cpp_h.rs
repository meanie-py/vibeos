use crate::prelude::*;
use crate::devmgr::advprop_cpp_h::DisplayDeviceAdvancedProperties;
use crate::devmgr::api_cpp_h::hDllInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_04CBD9FB6744: [WCHAR; 19] = [0x0044, 0x0065, 0x0076, 0x004D, 0x0067, 0x0072, 0x0053, 0x0075, 0x0062, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000];

use core::ffi::c_void;







unsafe extern "C" fn InitializeDevicesList(hpd: PHARDWARE_PAGE_DATA) {
    let mut lvc: LVCOLUMN = core::mem::zeroed();
    let mut rcClient: RECT = core::mem::zeroed();
    let mut szColName: [WCHAR; 255] = [0; 255];
    let mut iCol: i32 = 0;

    /* set the list view style */
    ListView_SetExtendedListViewStyle!((*hpd).hWndDevList,
                                      LVS_EX_FULLROWSELECT);

    /* set the list view image list */
    if !(*hpd).ClassImageListData.ImageList.is_null()
    {
        ListView_SetImageList!((*hpd).hWndDevList,
                              (*hpd).ClassImageListData.ImageList,
                              LVSIL_SMALL);
    }

    GetClientRect((*hpd).hWndDevList,
                  &mut rcClient);

    /* add the list view columns */
    lvc.mask = LVCF_TEXT | LVCF_WIDTH;
    lvc.fmt = (LVCFMT_LEFT as i32);
    lvc.pszText = szColName.as_mut_ptr();

    if LoadString(hDllInstance,
                   IDS_NAME,
                   szColName.as_mut_ptr(),
                   (core::mem::size_of_val(&szColName) / core::mem::size_of_val(&szColName[0])) as i32) != 0
    {
        lvc.cx = rcClient.right - CX_TYPECOLUMN_WIDTH -
                 GetSystemMetrics((SM_CXVSCROLL as i32));
        ListView_InsertColumn!((*hpd).hWndDevList,
                              { let v = iCol; iCol += 1; v },
                              core::ptr::addr_of_mut!(lvc)); // a pointer, not a reference: `as LPARAM`
    }
    if LoadString(hDllInstance,
                   IDS_TYPE,
                   szColName.as_mut_ptr(),
                   (core::mem::size_of_val(&szColName) / core::mem::size_of_val(&szColName[0])) as i32) != 0
    {
        lvc.cx = CX_TYPECOLUMN_WIDTH;
        ListView_InsertColumn!((*hpd).hWndDevList,
                              { let v = iCol; iCol += 1; v },
                              core::ptr::addr_of_mut!(lvc)); // a pointer, not a reference: `as LPARAM`
    }
}

unsafe extern "C" fn DisplaySelectedDeviceProperties(hpd: PHARDWARE_PAGE_DATA) -> i32 {
    let mut HwDevInfo: PHWDEVINFO;
    let mut DevInfoData: SP_DEVINFO_DATA;
    let mut Ret: i32 = (FALSE as i32);

    HwDevInfo = ListViewGetSelectedItemData((*hpd).hWndDevList) as PHWDEVINFO;
    if HwDevInfo != core::ptr::null_mut() {
        /* make a copy of the SP_DEVINFO_DATA structure on the stack, it may
           become invalid in case the devices are updated */
        DevInfoData = core::ptr::read(core::ptr::addr_of!((*HwDevInfo).DevInfoData));

        /* display the advanced properties */
        Ret = (DisplayDeviceAdvancedProperties(
            (*hpd).hWnd,
            core::ptr::null_mut(),
            (*(*HwDevInfo).ClassDevInfo).hDevInfo,
            core::ptr::addr_of_mut!(DevInfoData),
            (*hpd).hComCtl32,
            core::ptr::null_mut(),
            0,
        ) != -1) as i32;
    }

    return Ret;
}

unsafe extern "C" fn UpdateControlStates(hpd: PHARDWARE_PAGE_DATA) {
    let hBtnTroubleShoot: HWND = GetDlgItem((*hpd).hWnd, (IDC_TROUBLESHOOT as i32));
    let hBtnProperties: HWND = GetDlgItem((*hpd).hWnd, (IDC_PROPERTIES as i32));

    let mut HwDevInfo: PHWDEVINFO = ListViewGetSelectedItemData((*hpd).hWndDevList) as PHWDEVINFO;
    if !HwDevInfo.is_null() {
        /* update static controls */
        let mut szBuffer = [0u16; 256 as usize];
        let mut szFormatted: LPWSTR = core::ptr::null_mut();

        /* get the manufacturer string */
        if (GetDeviceManufacturerString(
            (*(*HwDevInfo).ClassDevInfo).hDevInfo,
            core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
            szBuffer.as_mut_ptr(),
            (core::mem::size_of_val(&szBuffer) / core::mem::size_of_val(&szBuffer[0 as usize])) as u32
        ) != 0)
            && (LoadAndFormatString(
                hDllInstance,
                IDS_MANUFACTURER,
                core::ptr::addr_of_mut!(szFormatted),
                szBuffer.as_mut_ptr()
            ) != 0)
        {
            SetDlgItemText(
                (*hpd).hWnd,
                (IDC_MANUFACTURER as i32),
                szFormatted
            );
            LocalFree(szFormatted as HLOCAL);
        }

        /* get the location string */
        if (GetDeviceLocationString(
            (*(*HwDevInfo).ClassDevInfo).hDevInfo,
            core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
            0,
            szBuffer.as_mut_ptr(),
            (core::mem::size_of_val(&szBuffer) / core::mem::size_of_val(&szBuffer[0 as usize])) as u32
        ) != 0)
            && (LoadAndFormatString(
                hDllInstance,
                IDS_LOCATION,
                core::ptr::addr_of_mut!(szFormatted),
                szBuffer.as_mut_ptr()
            ) != 0)
        {
            SetDlgItemText(
                (*hpd).hWnd,
                (IDC_LOCATION as i32),
                szFormatted
            );
            LocalFree(szFormatted as HLOCAL);
        }

        if (GetDeviceStatusString(
            (*HwDevInfo).DevInfoData.DevInst,
            core::ptr::null_mut(),
            szBuffer.as_mut_ptr(),
            (core::mem::size_of_val(&szBuffer) / core::mem::size_of_val(&szBuffer[0 as usize])) as u32
        ) != 0)
            && (LoadAndFormatString(
                hDllInstance,
                IDS_STATUS,
                core::ptr::addr_of_mut!(szFormatted),
                szBuffer.as_mut_ptr()
            ) != 0)
        {
            SetDlgItemText(
                (*hpd).hWnd,
                (IDC_STATUS as i32),
                szFormatted
            );
            LocalFree(szFormatted as HLOCAL);
        }
    } else {
        /* clear static controls */
        SetDlgItemText(
            (*hpd).hWnd,
            (IDC_MANUFACTURER as i32),
            core::ptr::null_mut()
        );
        SetDlgItemText(
            (*hpd).hWnd,
            (IDC_LOCATION as i32),
            core::ptr::null_mut()
        );
        SetDlgItemText(
            (*hpd).hWnd,
            (IDC_STATUS as i32),
            core::ptr::null_mut()
        );
    }

    EnableWindow(hBtnTroubleShoot, (!HwDevInfo.is_null()) as i32);
    EnableWindow(hBtnProperties, (!HwDevInfo.is_null()) as i32);
}

unsafe extern "C" fn FreeDevicesList(hpd: PHARDWARE_PAGE_DATA) {
    let mut ClassDevInfo: PHWCLASSDEVINFO;
    let mut LastClassDevInfo: PHWCLASSDEVINFO;

    ClassDevInfo = core::ptr::addr_of_mut!((*hpd).ClassDevInfo) as PHWCLASSDEVINFO;
    LastClassDevInfo = ClassDevInfo.add((*hpd).NumberOfGuids as usize);

    /* free the device info set handles and structures */
    while ClassDevInfo != LastClassDevInfo {
        if (*ClassDevInfo).hDevInfo != INVALID_HANDLE_VALUE {
            SetupDiDestroyDeviceInfoList((*ClassDevInfo).hDevInfo);
            (*ClassDevInfo).hDevInfo = INVALID_HANDLE_VALUE;
        }

        (*ClassDevInfo).ItemCount = 0;
        (*ClassDevInfo).ImageIndex = 0;

        if !(*ClassDevInfo).HwDevInfo.is_null() {
            HeapFree(
                GetProcessHeap(),
                0,
                (*ClassDevInfo).HwDevInfo as *mut core::ffi::c_void,
            );
            (*ClassDevInfo).HwDevInfo = core::ptr::null_mut();
        }

        ClassDevInfo = ClassDevInfo.add(1);
    }
}

unsafe extern "C" fn BuildDevicesList(hpd: PHARDWARE_PAGE_DATA) {
    let mut ClassDevInfo: PHWCLASSDEVINFO;
    let mut LastClassDevInfo: PHWCLASSDEVINFO;
    let mut DevInfoData: SP_DEVINFO_DATA = core::mem::zeroed();

    DevInfoData.cbSize = (core::mem::size_of::<SP_DEVINFO_DATA>()) as _;

    ClassDevInfo = core::ptr::addr_of_mut!((*hpd).ClassDevInfo) as PHWCLASSDEVINFO;
    LastClassDevInfo = ClassDevInfo.add((*hpd).NumberOfGuids as usize);

    while ClassDevInfo != LastClassDevInfo {
        (*ClassDevInfo).ImageIndex = -1;

        /* open a class device handle for the GUID we're processing */
        (*ClassDevInfo).hDevInfo = SetupDiGetClassDevs(
            core::ptr::addr_of_mut!((*ClassDevInfo).Guid),
            core::ptr::null_mut(),
            (*hpd).hWnd,
            DIGCF_PRESENT | DIGCF_PROFILE,
        );
        if (*ClassDevInfo).hDevInfo != INVALID_HANDLE_VALUE {
            let mut MemberIndex: DWORD = 0;

            SetupDiGetClassImageIndex(
                core::ptr::addr_of_mut!((*hpd).ClassImageListData),
                core::ptr::addr_of_mut!((*ClassDevInfo).Guid),
                core::ptr::addr_of_mut!((*ClassDevInfo).ImageIndex),
            );

            /* enumerate all devices in the class */
            while SetupDiEnumDeviceInfo(
                (*ClassDevInfo).hDevInfo,
                {
                    let _t = MemberIndex;
                    MemberIndex = MemberIndex.wrapping_add(1);
                    _t
                },
                core::ptr::addr_of_mut!(DevInfoData),
            ) != 0
            {
                let mut HideDevice: BOOL = (FALSE) as BOOL;

                if !(*ClassDevInfo).HwDevInfo.is_null() {
                    let HwNewDevInfo: PHWDEVINFO = HeapReAlloc(
                        GetProcessHeap(),
                        0,
                        (*ClassDevInfo).HwDevInfo as LPVOID,
                        ((((*ClassDevInfo).ItemCount + 1) as usize)
                            * (core::mem::size_of::<HWDEVINFO>() as usize)) as SIZE_T,
                    ) as PHWDEVINFO;
                    if !HwNewDevInfo.is_null() {
                        (*ClassDevInfo).HwDevInfo = HwNewDevInfo;
                    } else {
                        break;
                    }
                } else {
                    (*ClassDevInfo).HwDevInfo = HeapAlloc(
                        GetProcessHeap(),
                        0,
                        (core::mem::size_of::<HWDEVINFO>()) as SIZE_T,
                    ) as PHWDEVINFO;
                    if (*ClassDevInfo).HwDevInfo.is_null() {
                        break;
                    }
                }

                /* Find out if the device should be hidden by default */
                IsDeviceHidden(
                    DevInfoData.DevInst,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(HideDevice),
                );

                /* save all information for the current device */
                (*(*ClassDevInfo).HwDevInfo.add((*ClassDevInfo).ItemCount as usize)).ClassDevInfo = ClassDevInfo;
                (*(*ClassDevInfo).HwDevInfo.add((*ClassDevInfo).ItemCount as usize)).DevInfoData = DevInfoData;
                let item = (*ClassDevInfo).ItemCount as usize;
                (*ClassDevInfo).ItemCount += 1;
                (*(*ClassDevInfo).HwDevInfo.add(item)).HideDevice = HideDevice;
            }
        }

        ClassDevInfo = ClassDevInfo.add(1);
    }
}

unsafe extern "C" fn DeviceIdMatch(DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, lpDeviceId: LPCWSTR) -> BOOL {
    let mut DevIdLen: DWORD = 0;
    let mut lpQueriedDeviceId: LPWSTR;
    let mut Ret: BOOL = (FALSE) as BOOL;

    if SetupDiGetDeviceInstanceId(DeviceInfoSet,
                                    DeviceInfoData,
                                    core::ptr::null_mut(),
                                    0,
                                    core::ptr::addr_of_mut!(DevIdLen)) == 0 &&
        GetLastError() == ERROR_INSUFFICIENT_BUFFER
    {
        if DevIdLen == (wcslen(lpDeviceId) as DWORD) + 1
        {
            lpQueriedDeviceId = HeapAlloc(GetProcessHeap(),
                                                  0,
                                                  ((DevIdLen as usize) * core::mem::size_of::<u16>()) as SIZE_T) as LPWSTR;
            if !lpQueriedDeviceId.is_null()
            {
                if SetupDiGetDeviceInstanceId(DeviceInfoSet,
                                               DeviceInfoData,
                                               lpQueriedDeviceId,
                                               DevIdLen,
                                               core::ptr::null_mut()) != 0
                {
                    Ret = (wcscmp(lpDeviceId,
                                  lpQueriedDeviceId) == 0) as BOOL;
                }

                HeapFree(GetProcessHeap(),
                         0,
                         lpQueriedDeviceId as *mut core::ffi::c_void);
            }
        }
    }

    return Ret;
}

unsafe extern "C" fn FillDevicesListViewControl(
    hpd: PHARDWARE_PAGE_DATA,
    lpSelectDeviceId: LPCWSTR,
    SelectedClassGuid: *mut GUID,
) {
    let mut ClassDevInfo: PHWCLASSDEVINFO;
    let mut LastClassDevInfo: PHWCLASSDEVINFO;
    let mut HwDevInfo: PHWDEVINFO;
    let mut LastHwDevInfo: PHWDEVINFO;
    let mut szBuffer: [u16; 255] = [0u16; 255];
    let mut SelectedInClass: BOOL;
    let mut ItemCount: INT = 0;

    BuildDevicesList(hpd);

    ClassDevInfo = core::ptr::addr_of_mut!((*hpd).ClassDevInfo) as PHWCLASSDEVINFO;
    LastClassDevInfo = ClassDevInfo.add((*hpd).NumberOfGuids as usize);

    while ClassDevInfo != LastClassDevInfo {
        if !(*ClassDevInfo).HwDevInfo.is_null() {
            HwDevInfo = (*ClassDevInfo).HwDevInfo;
            LastHwDevInfo = HwDevInfo.add((*ClassDevInfo).ItemCount as usize);

            SelectedInClass = (!SelectedClassGuid.is_null()
                && IsEqualGUID!(&*SelectedClassGuid, &(*ClassDevInfo).Guid) != false)
                as BOOL;
            while HwDevInfo != LastHwDevInfo {
                let mut iItem: INT;
                let mut li: LVITEM = core::mem::zeroed();

                /* get the device name */
                if (*HwDevInfo).HideDevice == 0
                    && GetDeviceDescriptionString(
                        (*ClassDevInfo).hDevInfo,
                        core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
                        szBuffer.as_mut_ptr(),
                        (core::mem::size_of_val(&szBuffer) / core::mem::size_of_val(&szBuffer[0])) as DWORD,
                    ) != 0
                {
                    li.mask = LVIF_PARAM | LVIF_STATE | LVIF_TEXT | LVIF_IMAGE;
                    li.iItem = ItemCount;
                    if (ItemCount == 0 && lpSelectDeviceId.is_null())
                        || (SelectedInClass != 0
                            && DeviceIdMatch(
                                (*ClassDevInfo).hDevInfo,
                                core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
                                lpSelectDeviceId,
                            ) != 0)
                    {
                        li.state = LVIS_SELECTED;
                    }
                    li.stateMask = LVIS_SELECTED;
                    li.pszText = szBuffer.as_mut_ptr();
                    li.iImage = (*ClassDevInfo).ImageIndex;
                    li.lParam = HwDevInfo as LPARAM;

                    iItem = ListView_InsertItem!(
                        (*hpd).hWndDevList,
                        core::ptr::addr_of_mut!(li),
                    );
                    if iItem != -(1) {
                        ItemCount += 1;

                        /* get the device type for the second column */
                        if GetDeviceTypeString(
                            core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
                            szBuffer.as_mut_ptr(),
                            (core::mem::size_of_val(&szBuffer) / core::mem::size_of_val(&szBuffer[0])) as DWORD,
                        ) != 0
                        {
                            li.mask = LVIF_TEXT;
                            li.iItem = iItem;
                            li.iSubItem = 1;

                            let _ = ListView_SetItem!(
                                (*hpd).hWndDevList,
                                core::ptr::addr_of_mut!(li),
                            );
                        }
                    }
                }

                HwDevInfo = HwDevInfo.add(1);
            }
        }

        ClassDevInfo = ClassDevInfo.add(1);
    }

    /* update the controls */
    UpdateControlStates(hpd);
}

unsafe extern "C" fn UpdateDevicesListViewControl(hpd: *mut HARDWARE_PAGE_DATA) {
    let mut HwDevInfo: *mut HWDEVINFO;
    let mut SelectedClassGuid: GUID = core::mem::zeroed();
    let mut lpDeviceId: LPWSTR = core::ptr::null_mut();

    /* if a device currently is selected, remember the device id so we can
       select the device after the update if still present */
    HwDevInfo = ListViewGetSelectedItemData((*hpd).hWndDevList) as *mut HWDEVINFO;
    if !HwDevInfo.is_null() {
        let mut DevIdLen: DWORD = 0;
        if SetupDiGetDeviceInstanceId(
            (*(*HwDevInfo).ClassDevInfo).hDevInfo,
            core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(DevIdLen),
        ) == 0
            && GetLastError() == ERROR_INSUFFICIENT_BUFFER
        {
            SelectedClassGuid = (*HwDevInfo).DevInfoData.ClassGuid;
            lpDeviceId = HeapAlloc(
                GetProcessHeap(),
                0,
                (DevIdLen as usize * core::mem::size_of::<u16>()) as SIZE_T,
            ) as LPWSTR;
            if !lpDeviceId.is_null()
                && SetupDiGetDeviceInstanceId(
                    (*(*HwDevInfo).ClassDevInfo).hDevInfo,
                    core::ptr::addr_of_mut!((*HwDevInfo).DevInfoData),
                    lpDeviceId,
                    DevIdLen,
                    core::ptr::null_mut(),
                ) == 0
            {
                HeapFree(
                    GetProcessHeap(),
                    0,
                    lpDeviceId as LPVOID,
                );
                lpDeviceId = core::ptr::null_mut();
            }
        }
    }

    /* clear the devices list view control */
    let _ = ListView_DeleteAllItems!((*hpd).hWndDevList);

    /* free the device list */
    FreeDevicesList(hpd);

    /* build rebuild the device list and fill the list box again */
    FillDevicesListViewControl(
        hpd,
        lpDeviceId,
        if !lpDeviceId.is_null() {
            core::ptr::addr_of_mut!(SelectedClassGuid)
        } else {
            core::ptr::null_mut()
        },
    );

    if !lpDeviceId.is_null() {
        HeapFree(
            GetProcessHeap(),
            0,
            lpDeviceId as LPVOID,
        );
    }
}

unsafe extern "system" fn ParentSubWndProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut hpd: PHARDWARE_PAGE_DATA;

    hpd = GetProp(hwnd, CPP_COM_WSTR_04CBD9FB6744.as_ptr()) as PHARDWARE_PAGE_DATA;
    if !hpd.is_null() {
        if uMsg == WM_SIZE {
            /* resize the hardware page */
            SetWindowPos(
                (*hpd).hWnd,
                core::ptr::null_mut(),
                0,
                0,
                (LOWORD!(lParam)) as _,
                (HIWORD!(lParam)) as _,
                SWP_NOZORDER,
            );
        } else if uMsg == WM_DEVICECHANGE && IsWindowVisible((*hpd).hWnd) != 0 {
            /* forward a WM_DEVICECHANGE message to the hardware
               page which wouldn't get the message itself as it is
               a child window */
            SendMessage(
                (*hpd).hWnd,
                WM_DEVICECHANGE,
                wParam,
                lParam,
            );
        }

        /* pass the message the the old window proc */
        return CallWindowProc(
            (*hpd).ParentOldWndProc,
            hwnd,
            uMsg,
            wParam,
            lParam,
        );
    } else {
        /* this is not a good idea if the subclassed window was an ansi
           window, but we failed finding out the previous window proc
           so we can't use CallWindowProc. This should rarely - if ever -
           happen. */

        return DefWindowProc(hwnd, uMsg, wParam, lParam);
    }
}

unsafe extern "C" fn HardwareDlgResize(hpd: PHARDWARE_PAGE_DATA, cx: INT, cy: INT) {
    let mut dwp: HDWP = core::mem::zeroed();
    let mut hControl: HWND = core::mem::zeroed();
    let mut hButton: HWND = core::mem::zeroed();
    let mut Width: INT = 0;
    let mut x: INT = 0;
    let mut y: INT = 0;
    let mut rc: RECT = core::mem::zeroed();
    let mut rcButton: RECT = core::mem::zeroed();
    let mut pt: POINT = core::mem::zeroed();
    let mut ptMargin: POINT = core::mem::zeroed();
    let mut ptMarginGroup: POINT = core::mem::zeroed();

    /* use left margin of the IDC_DEVICES label as the right
       margin of all controls outside the group box */
    hControl = GetDlgItem((*hpd).hWnd,
                          (IDC_DEVICES as i32));
    GetWindowRect(hControl,
                  core::ptr::addr_of_mut!(rc));
    MapWindowPoints(hControl,
                    (*hpd).hWnd,
                    core::ptr::addr_of_mut!(ptMargin),
                    1);

    Width = cx - (2 * ptMargin.x);

    dwp = BeginDeferWindowPos(8);
    if (dwp as usize) != 0 {
        /* rc already has the window rect of IDC_DEVICES! */
        dwp = DeferWindowPos(dwp,
                                   hControl,
                                   core::ptr::null_mut(),
                                   0,
                                   0,
                                   Width,
                                   rc.bottom - rc.top,
                                   SWP_NOMOVE | SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }

        /* resize the devices list view control */
        GetWindowRect((*hpd).hWndDevList,
                      core::ptr::addr_of_mut!(rc));
        MapWindowPoints((*hpd).hWndDevList,
                        (*hpd).hWnd,
                        core::ptr::addr_of_mut!(pt),
                        1);
        y = pt.y + (*hpd).DevListViewHeight + ptMargin.y;
        dwp = DeferWindowPos(dwp,
                                   (*hpd).hWndDevList,
                                   core::ptr::null_mut(),
                                   0,
                                   0,
                                   Width,
                                   (*hpd).DevListViewHeight,
                                   SWP_NOMOVE | SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }

        /* resize the group box control */
        hControl = GetDlgItem((*hpd).hWnd,
                              (IDC_PROPERTIESGROUP as i32));
        GetWindowRect(hControl,
                      core::ptr::addr_of_mut!(rc));
        dwp = DeferWindowPos(dwp,
                                   hControl,
                                   core::ptr::null_mut(),
                                   ptMargin.x,
                                   y,
                                   Width,
                                   cy - y - ptMargin.y,
                                   SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }

        /* use left margin of the IDC_MANUFACTURER label as the right
           margin of all controls inside the group box */
        hControl = GetDlgItem((*hpd).hWnd,
                              (IDC_MANUFACTURER as i32));
        GetWindowRect(hControl,
                      core::ptr::addr_of_mut!(rc));
        MapWindowPoints(hControl,
                        (*hpd).hWnd,
                        core::ptr::addr_of_mut!(ptMarginGroup),
                        1);

        ptMarginGroup.y = ptMargin.y * 2;
        Width = cx - (2 * ptMarginGroup.x);
        y += ptMarginGroup.y;
        dwp = DeferWindowPos(dwp,
                                   hControl,
                                   core::ptr::null_mut(),
                                   ptMarginGroup.x,
                                   y,
                                   Width,
                                   rc.bottom - rc.top,
                                   SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }
        y += rc.bottom - rc.top + (ptMargin.y / 2);

        /* resize the IDC_LOCATION label */
        hControl = GetDlgItem((*hpd).hWnd,
                              (IDC_LOCATION as i32));
        GetWindowRect(hControl,
                      core::ptr::addr_of_mut!(rc));
        dwp = DeferWindowPos(dwp,
                                   hControl,
                                   core::ptr::null_mut(),
                                   ptMarginGroup.x,
                                   y,
                                   Width,
                                   rc.bottom - rc.top,
                                   SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }
        y += rc.bottom - rc.top + (ptMargin.y / 2);

        /* measure the size of the buttons */
        hButton = GetDlgItem((*hpd).hWnd,
                             (IDC_PROPERTIES as i32));
        GetWindowRect(hButton,
                      core::ptr::addr_of_mut!(rcButton));

        /* resize the IDC_STATUS label */
        hControl = GetDlgItem((*hpd).hWnd,
                              (IDC_STATUS as i32));
        GetWindowRect(hControl,
                      core::ptr::addr_of_mut!(rc));
        dwp = DeferWindowPos(dwp,
                                   hControl,
                                   core::ptr::null_mut(),
                                   ptMarginGroup.x,
                                   y,
                                   Width,
                                   cy - y - (3 * ptMargin.y) -
                                       (rcButton.bottom - rcButton.top),
                                   SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }

        /* move the IDC_PROPERTIES button */
        y = cy - (2 * ptMargin.y) - (rcButton.bottom - rcButton.top);
        x = cx - ptMarginGroup.x - (rcButton.right - rcButton.left);
        dwp = DeferWindowPos(dwp,
                                   hButton,
                                   core::ptr::null_mut(),
                                   x,
                                   y,
                                   0,
                                   0,
                                   SWP_NOSIZE | SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }

        /* move the IDC_TROUBLESHOOT button */
        hButton = GetDlgItem((*hpd).hWnd,
                             (IDC_TROUBLESHOOT as i32));
        GetWindowRect(hButton,
                      core::ptr::addr_of_mut!(rcButton));
        x -= (ptMargin.x / 2) + (rcButton.right - rcButton.left);
        dwp = DeferWindowPos(dwp,
                                   hButton,
                                   core::ptr::null_mut(),
                                   x,
                                   y,
                                   0,
                                   0,
                                   SWP_NOSIZE | SWP_NOZORDER);
        if (dwp as usize) == 0 {
            return;
        }

        EndDeferWindowPos(dwp);
    }
}

unsafe extern "C" fn EnableTroubleShoot(hpd: PHARDWARE_PAGE_DATA, Enable: BOOL) {
    let hBtnTroubleShoot: HWND = GetDlgItem((*hpd).hWnd, (IDC_TROUBLESHOOT as i32));

    ShowWindow(
        hBtnTroubleShoot,
        if Enable != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) },
    );
}
unsafe extern "system" fn HardwareDlgProc(hwndDlg: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut hpd: PHARDWARE_PAGE_DATA;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    hpd = GetWindowLongPtr(hwndDlg, DWLP_USER) as PHARDWARE_PAGE_DATA;

    if !hpd.is_null() || uMsg == WM_INITDIALOG {
        match uMsg {
            WM_NOTIFY => {
                let pnmh: *mut NMHDR = lParam as *mut NMHDR;
                if (*pnmh).hwndFrom == (*hpd).hWndDevList {
                    match (((*pnmh).code) as i32) as u32 {
                        __c if __c == LVN_ITEMCHANGED as u32 => {
                            let pnmv: LPNMLISTVIEW = lParam as LPNMLISTVIEW;

                            if ((*pnmv).uChanged & LVIF_STATE) != 0
                                && (((*pnmv).uOldState & (LVIS_FOCUSED | LVIS_SELECTED)) != 0
                                    || ((*pnmv).uNewState & (LVIS_FOCUSED | LVIS_SELECTED)) != 0)
                            {
                                UpdateControlStates(hpd);
                            }
                        }

                        NM_DBLCLK => {
                            DisplaySelectedDeviceProperties(hpd);
                        }

                        _ => {}
                    }
                }
            }

            WM_COMMAND => {
                match (LOWORD!(wParam)) as u32 {
                    IDC_TROUBLESHOOT => {
                        /* FIXME - start the help using the command in the window text */
                    }

                    IDC_PROPERTIES => {
                        DisplaySelectedDeviceProperties(hpd);
                    }

                    _ => {}
                }
            }

            WM_SIZE => {
                HardwareDlgResize(hpd,
                                  LOWORD!(lParam) as INT,
                                  HIWORD!(lParam) as INT);
            }

            WM_SETTEXT => {
                let szWndText: LPCWSTR = lParam as LPCWSTR;
                EnableTroubleShoot(hpd,
                                   ((!szWndText.is_null()) && (*szWndText.offset(0 as isize) != 0x0000u16)) as BOOL);
            }

            WM_DEVICECHANGE => {
                /* FIXME - don't call UpdateDevicesListViewControl for all events */
                UpdateDevicesListViewControl(hpd);
                Ret = (TRUE) as INT_PTR;
            }

            WM_INITDIALOG => {
                hpd = lParam as PHARDWARE_PAGE_DATA;
                if !hpd.is_null() {
                    let hWndParent: HWND;

                    (*hpd).hWnd = hwndDlg;
                    SetWindowLongPtr(hwndDlg, DWLP_USER, (hpd as DWORD_PTR) as LONG_PTR);

                    (*hpd).ClassImageListData.cbSize = core::mem::size_of::<SP_CLASSIMAGELIST_DATA>() as _;

                    SetupDiGetClassImageList(core::ptr::addr_of_mut!((*hpd).ClassImageListData));

                    /* calculate the size of the devices list view control */
                    (*hpd).hWndDevList = GetDlgItem(hwndDlg,
                                                  (IDC_LV_DEVICES as i32));
                    if !(*hpd).hWndDevList.is_null() {
                        let mut rcClient: RECT = core::mem::zeroed();
                        GetClientRect((*hpd).hWndDevList,
                                      core::ptr::addr_of_mut!(rcClient));
                        (*hpd).DevListViewHeight = rcClient.bottom;

                        if (*hpd).DisplayMode == HWPD_LARGELIST {
                            (*hpd).DevListViewHeight = ((*hpd).DevListViewHeight * 3) / 2;
                        }
                    }

                    /* subclass the parent window */
                    hWndParent = GetAncestor(hwndDlg,
                                             GA_PARENT);
                    if !hWndParent.is_null() {
                        let mut rcClient: RECT = core::mem::zeroed();

                        if GetClientRect(hWndParent,
                                          core::ptr::addr_of_mut!(rcClient)) != 0
                            && SetWindowPos(hwndDlg,
                                         core::ptr::null_mut(),
                                         0,
                                         0,
                                         rcClient.right,
                                         rcClient.bottom,
                                         SWP_NOZORDER) != 0
                        {
                            /* subclass the parent window. This is not safe
                               if the parent window belongs to another thread! */
                            (*hpd).ParentOldWndProc = core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtr(hWndParent,
                                                                              GWLP_WNDPROC,
                                                                              ParentSubWndProc as usize as LONG_PTR));

                            if ((*hpd).ParentOldWndProc).map_or(0, |f| f as usize) as usize != 0
                                && SetProp(hWndParent,
                                        CPP_COM_WSTR_04CBD9FB6744.as_ptr(),
                                        hpd as HANDLE) != 0
                            {
                                (*hpd).hWndParent = hWndParent;
                            }
                        }
                    }

                    /* initialize the devices list view control */
                    InitializeDevicesList(hpd);

                    /* fill the devices list view control */
                    FillDevicesListViewControl(hpd,
                                               core::ptr::null(),
                                               core::ptr::null_mut());

                    /* decide whether to show or hide the troubleshoot button */
                    EnableTroubleShoot(hpd,
                                       (GetWindowTextLength(hwndDlg) != 0) as BOOL);
                }
                Ret = (TRUE) as INT_PTR;
            }

            WM_DESTROY => {
                /* zero hpd pointer in window data, because it can be used later (WM_DESTROY has not to be last message) */
                SetWindowLongPtr(hwndDlg, DWLP_USER, (0 as DWORD_PTR) as LONG_PTR);

                /* free devices list */
                FreeDevicesList(hpd);

                /* restore the old window proc of the subclassed parent window */
                if !(*hpd).hWndParent.is_null() && ((*hpd).ParentOldWndProc).map_or(0, |f| f as usize) as usize != 0 {
                    SetWindowLongPtr((*hpd).hWndParent,
                                     GWLP_WNDPROC,
                                     core::mem::transmute::<WNDPROC, LONG_PTR>((*hpd).ParentOldWndProc));
                }

                if !(*hpd).ClassImageListData.ImageList.is_null() {
                    SetupDiDestroyClassImageList(core::ptr::addr_of_mut!((*hpd).ClassImageListData));
                }

                /* free the reference to comctl32 */
                FreeLibrary((*hpd).hComCtl32);
                (*hpd).hComCtl32 = core::ptr::null_mut();

                /* free the allocated resources */
                HeapFree(GetProcessHeap(),
                         0,
                         hpd as LPVOID);
            }

            _ => {}
        }
    }

    Ret
}

#[no_mangle]
pub unsafe extern "system" fn DeviceCreateHardwarePageEx(hWndParent: HWND, lpGuids: LPGUID, uNumberOfGuids: UINT, DisplayMode: HWPAGE_DISPLAYMODE) -> HWND {
    let mut hpd: PHARDWARE_PAGE_DATA;

    /* allocate the HARDWARE_PAGE_DATA structure. Make sure it is
       zeroed because the initialization code assumes that in
       failure cases! */
    hpd = HeapAlloc(GetProcessHeap(),
                                         HEAP_ZERO_MEMORY,
                                         (DYNAMIC_FIELD_OFFSET!(HARDWARE_PAGE_DATA, ClassDevInfo, uNumberOfGuids)) as SIZE_T) as PHARDWARE_PAGE_DATA;
    if !hpd.is_null()
    {
        let mut hWnd: HWND;
        let mut i: UINT;

        (*hpd).DisplayMode = if DisplayMode > HWPD_MAX { HWPD_STANDARDLIST } else { DisplayMode };

        /* initialize the HARDWARE_PAGE_DATA structure */
        (*hpd).NumberOfGuids = uNumberOfGuids;
        i = 0;
        while i < uNumberOfGuids
        {
            let cdi = (*hpd).ClassDevInfo.as_mut_ptr().add(i as usize);
            (*cdi).hDevInfo = INVALID_HANDLE_VALUE;
            (*cdi).Guid = *lpGuids.add(i as usize);
            i += 1;
        }

        'cleanup: {
            /* load comctl32.dll dynamically */
            (*hpd).hComCtl32 = LoadAndInitComctl32();
            if (*hpd).hComCtl32.is_null()
            {
                break 'cleanup;
            }

            /* create the dialog */
            hWnd = CreateDialogParam(hDllInstance,
                                     MAKEINTRESOURCE!(IDD_HARDWARE),
                                     hWndParent,
                                     Some(HardwareDlgProc),
                                     hpd as LPARAM);
            if !hWnd.is_null()
            {
                return hWnd;
            }
        }

        /* oops, something went wrong... */
        if !(*hpd).hComCtl32.is_null()
        {
            FreeLibrary((*hpd).hComCtl32);
        }

        HeapFree(GetProcessHeap(),
                 0,
                 hpd as LPVOID);
    }

    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn DeviceCreateHardwarePage(hWndParent: HWND, lpGuid: LPGUID) -> HWND {
    return DeviceCreateHardwarePageEx(hWndParent, lpGuid, 1, HWPD_LARGELIST);
}

impl _HWDEVINFO {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _HWCLASSDEVINFO {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _HARDWARE_PAGE_DATA {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
