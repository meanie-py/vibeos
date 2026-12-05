use crate::prelude::*;
use crate::devmgr::MainWindow_cpp_h::g_hThisInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_3B1FB459275C: [WCHAR; 9] = [0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0000];
pub static CPP_COM_WSTR_3F5D340B0C30: [WCHAR; 31] = [0x0053, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0053, 0x0065, 0x0074, 0x005C, 0x0045, 0x006E, 0x0075, 0x006D, 0x005C, 0x0000];
pub static CPP_COM_WSTR_A36BE06BF4E2: [WCHAR; 13] = [0x0048, 0x0054, 0x0052, 0x0045, 0x0045, 0x005C, 0x0052, 0x004F, 0x004F, 0x0054, 0x005C, 0x0030, 0x0000];
pub static CPP_COM_WSTR_E0274FE3A90E: [WCHAR; 12] = [0x0041, 0x006C, 0x006C, 0x006F, 0x0063, 0x0043, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0000];

use core::ffi::c_void;




















impl CDeviceNode {
    pub unsafe fn __ctor_0(&mut self, Device: DEVINST, ImageListData: PSP_CLASSIMAGELIST_DATA) {
        let this_: *mut Self = self;
        // C source names `DeviceNode` here, which is not in scope; the only DEVINST parameter is `Device`.
        (*this_).__base0.__ctor_0(Device, ImageListData);
        (*this_).__init_vtables();
        (*this_).m_DevInst = Device;
        (*this_).m_hDevInfo = core::ptr::null_mut();
        (*this_).m_Status = 0;
        (*this_).m_ProblemNumber = 0;
        (*this_).m_OverlayImage = 0;
        {
            ZeroMemory!(
                core::ptr::addr_of_mut!((*this_).m_DevinfoData) as *mut _,
                core::mem::size_of::<SP_DEVINFO_DATA>() as usize,
            );
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).Cleanup();
    }
    pub unsafe fn __ctor_1(&mut self, Node: &CDeviceNode) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_1(&Node.__base0);
        (*this_).__init_vtables();
        {
            (*this_).m_DevInst = Node.m_DevInst;
            (*this_).m_hDevInfo = Node.m_hDevInfo;
            (*this_).m_Status = Node.m_Status;
            (*this_).m_ProblemNumber = Node.m_ProblemNumber;
            (*this_).m_OverlayImage = Node.m_OverlayImage;
            CopyMemory!(
                core::ptr::addr_of_mut!((*this_).m_DevinfoData) as *mut core::ffi::c_void,
                core::ptr::addr_of!(Node.m_DevinfoData) as *const core::ffi::c_void,
                core::mem::size_of::<SP_DEVINFO_DATA>(),
            );

            let size: usize = (wcslen(Node.__base0.m_DeviceId as *const WCHAR) as usize)
                + (1 as usize);
            (*this_).__base0.m_DeviceId = cpp_new_array::<WCHAR>(size);
            StringCbCopyW(
                (*this_).__base0.m_DeviceId,
                size * core::mem::size_of::<WCHAR>(),
                Node.__base0.m_DeviceId as *const WCHAR,
            );
        }
    }
    pub unsafe fn SetupNode__body(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut ClassGuidString = [0 as WCHAR; MAX_GUID_STRING_LEN as usize];
        let mut ulLength: ULONG = core::mem::zeroed();
        let mut cr: CONFIGRET;

        // Get the length of the device id string
        cr = CM_Get_Device_ID_Size(core::ptr::addr_of_mut!(ulLength), (*this_).m_DevInst, 0);
        if cr == CR_SUCCESS {
            // We alloc heap here because this will be stored in the lParam of the TV
            (*this_).__base0.m_DeviceId = cpp_new_array::<WCHAR>(ulLength + 1);

            // Now get the actual device id
            cr = CM_Get_Device_IDW(
                (*this_).m_DevInst,
                (*this_).__base0.m_DeviceId,
                ulLength + 1,
                0,
            );
            if cr != CR_SUCCESS
                || wcscmp((*this_).__base0.m_DeviceId, CPP_COM_WSTR_A36BE06BF4E2.as_ptr()) == 0
            {
                cpp_delete_array((*this_).__base0.m_DeviceId);
                (*this_).__base0.m_DeviceId = core::ptr::null_mut();
            }
        }

        // Make sure we got the string
        if (*this_).__base0.m_DeviceId.is_null() {
            return false;
        }

        // Build up a handle a and devinfodata struct
        (*this_).m_hDevInfo = SetupDiCreateDeviceInfoListExW(
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if (*this_).m_hDevInfo != INVALID_HANDLE_VALUE {
            (*this_).m_DevinfoData.cbSize = core::mem::size_of::<SP_DEVINFO_DATA>() as DWORD;
            SetupDiOpenDeviceInfoW(
                (*this_).m_hDevInfo,
                (*this_).__base0.m_DeviceId,
                core::ptr::null_mut(),
                0,
                core::ptr::addr_of_mut!((*this_).m_DevinfoData),
            );
        }

        // Check if the device has a problem
        if (*this_).HasProblem() {
            if (*this_).IsDisabled() {
                (*this_).m_OverlayImage = (OverlayDisabled) as i32;
            } else {
                (*this_).m_OverlayImage = (OverlayProblem) as i32;
            }
        }

        // Get the class guid for this device
        ulLength = MAX_GUID_STRING_LEN * core::mem::size_of::<WCHAR>() as ULONG;
        cr = CM_Get_DevNode_Registry_PropertyW(
            (*this_).m_DevInst,
            CM_DRP_CLASSGUID,
            core::ptr::null_mut(),
            (ClassGuidString.as_mut_ptr()).cast(),
            core::ptr::addr_of_mut!(ulLength),
            0,
        );
        if cr == CR_SUCCESS {
            // Convert the string to a proper guid
            CLSIDFromString(ClassGuidString.as_mut_ptr(), core::ptr::addr_of_mut!((*this_).__base0.m_ClassGuid));
        } else {
            // It's a device with no driver
            (*this_).__base0.m_ClassGuid = GUID_DEVCLASS_UNKNOWN;
        }

        // Get the image for the class this device is in
        SetupDiGetClassImageIndex(
            (*this_).__base0.m_ImageListData,
            core::ptr::addr_of_mut!((*this_).__base0.m_ClassGuid),
            core::ptr::addr_of_mut!((*this_).__base0.m_ClassImage),
        );

        // Get the description for the device
        ulLength = core::mem::size_of_val(&(*this_).__base0.m_DisplayName) as ULONG;
        cr = CM_Get_DevNode_Registry_PropertyW(
            (*this_).m_DevInst,
            CM_DRP_FRIENDLYNAME,
            core::ptr::null_mut(),
            ((*this_).__base0.m_DisplayName.as_mut_ptr()).cast(),
            core::ptr::addr_of_mut!(ulLength),
            0,
        );
        if cr != CR_SUCCESS {
            ulLength = core::mem::size_of_val(&(*this_).__base0.m_DisplayName) as ULONG;
            cr = CM_Get_DevNode_Registry_PropertyW(
                (*this_).m_DevInst,
                CM_DRP_DEVICEDESC,
                core::ptr::null_mut(),
                ((*this_).__base0.m_DisplayName.as_mut_ptr()).cast(),
                core::ptr::addr_of_mut!(ulLength),
                0,
            );
        }

        if cr != CR_SUCCESS {
            let mut str_ = CStringW::new();
            if str_.LoadStringFrom((g_hThisInstance).cast(), IDS_UNKNOWNDEVICE) != 0 {
                StringCchCopyW(
                    (*this_).__base0.m_DisplayName.as_mut_ptr(),
                    (MAX_PATH) as _,
                    str_.GetBuffer(0),
                );
            }
        }

        return true;
    }
    pub unsafe fn HasProblem(&mut self) -> bool {
        let this_: *mut Self = self;
        let cr = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            return ((*this_).m_Status & (DN_HAS_PROBLEM | DN_PRIVATE_PROBLEM)) != 0;
        }

        return false;
    }
    pub unsafe fn IsHidden(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            if ((*this_).m_Status & DN_NO_SHOW_IN_DM) != 0 {
                return true;
            }
        }

        if IsEqualGUID!(&*(*this_).__base0.GetClassGuid(), &GUID_DEVCLASS_LEGACYDRIVER) != false
            || IsEqualGUID!(&*(*this_).__base0.GetClassGuid(), &GUID_DEVCLASS_VOLUME) != false
        {
            return true;
        }

        return false;
    }
    pub unsafe fn CanDisable(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            return ((*this_).m_Status & DN_DISABLEABLE) != 0;
        }

        return false;
    }
    pub unsafe fn IsDisabled__body(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            return ((*this_).m_ProblemNumber == CM_PROB_DISABLED) || ((*this_).m_ProblemNumber == CM_PROB_HARDWARE_DISABLED);
        }

        return false;
    }
    pub unsafe fn IsStarted(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            return ((*this_).m_Status & DN_STARTED) != 0;
        }

        return false;
    }
    pub unsafe fn IsInstalled(&mut self) -> bool {
        let this_: *mut Self = self;
        let cr: CONFIGRET = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            return ((*this_).m_Status & DN_HAS_PROBLEM) != 0
                || ((*this_).m_Status & (DN_DRIVER_LOADED | DN_STARTED)) != 0;
        }

        return false;
    }
    pub unsafe fn CanUninstall(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_DevNode_Status_Ex(
            core::ptr::addr_of_mut!((*this_).m_Status),
            core::ptr::addr_of_mut!((*this_).m_ProblemNumber),
            (*this_).m_DevInst,
            0,
            core::ptr::null_mut(),
        );
        if cr == CR_SUCCESS {
            if ((*this_).m_Status & DN_ROOT_ENUMERATED) != 0
                && ((*this_).m_Status & DN_DISABLEABLE) == 0
            {
                return false;
            }
        }

        return true;
    }
    pub unsafe fn EnableDevice(&mut self, Enable: bool, NeedsReboot: &mut bool) -> bool {
        let this_: *mut Self = self;
        let mut Canceled: bool = false;

        (*this_).SetFlags(DI_NODI_DEFAULTACTION, 0);

        let mut pcp: SP_PROPCHANGE_PARAMS = core::mem::zeroed();
        pcp.ClassInstallHeader.cbSize = core::mem::size_of::<SP_CLASSINSTALL_HEADER>() as DWORD;
        pcp.ClassInstallHeader.InstallFunction = DIF_PROPERTYCHANGE;
        pcp.StateChange = if Enable { DICS_ENABLE } else { DICS_DISABLE };
        pcp.HwProfile = 0;

        // check both scopes to make sure we can make the change
        let mut i: i32 = 0;
        while i < 2 {
            // Check globally first, then check config specific
            pcp.Scope = if i == 0 { DICS_FLAG_CONFIGGENERAL } else { DICS_FLAG_CONFIGSPECIFIC };

            if SetupDiSetClassInstallParamsW(
                (*this_).m_hDevInfo,
                core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                core::ptr::addr_of_mut!(pcp.ClassInstallHeader),
                core::mem::size_of::<SP_PROPCHANGE_PARAMS>() as DWORD,
            ) != 0
            {
                SetupDiCallClassInstaller(
                    DIF_PROPERTYCHANGE,
                    (*this_).m_hDevInfo,
                    core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                );
            }

            if GetLastError() == ERROR_CANCELLED
            {
                Canceled = true;
                break;
            }

            i += 1;
        }

        if Canceled == false
        {
            pcp.Scope = DICS_FLAG_CONFIGSPECIFIC;
            if SetupDiSetClassInstallParamsW(
                (*this_).m_hDevInfo,
                core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                core::ptr::addr_of_mut!(pcp.ClassInstallHeader),
                core::mem::size_of::<SP_PROPCHANGE_PARAMS>() as DWORD,
            ) != 0
            {
                SetupDiChangeState((*this_).m_hDevInfo, core::ptr::addr_of_mut!((*this_).m_DevinfoData));
            }

            if Enable
            {
                // config specific enabling first, then global enabling.
                // The global appears to be the one that starts the device
                pcp.Scope = DICS_FLAG_GLOBAL;
                if SetupDiSetClassInstallParamsW(
                    (*this_).m_hDevInfo,
                    core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                    core::ptr::addr_of_mut!(pcp.ClassInstallHeader),
                    core::mem::size_of::<SP_PROPCHANGE_PARAMS>() as DWORD,
                ) != 0
                {
                    SetupDiChangeState((*this_).m_hDevInfo, core::ptr::addr_of_mut!((*this_).m_DevinfoData));
                }
            }

            (*this_).SetFlags(DI_PROPERTIES_CHANGE, 0);

            *NeedsReboot = (((*this_).GetFlags() & (DI_NEEDRESTART | DI_NEEDREBOOT)) != 0);
        }

        (*this_).RemoveFlags(DI_NODI_DEFAULTACTION, 0);

        return true;
    }
    pub unsafe fn UninstallDevice(&mut self) -> bool {
        let this_: *mut Self = self;
        if (*this_).CanUninstall() == false {
            return false;
        }

        let mut RemoveDevParams: SP_REMOVEDEVICE_PARAMS = core::mem::zeroed();
        RemoveDevParams.ClassInstallHeader.cbSize = core::mem::size_of::<SP_CLASSINSTALL_HEADER>() as DWORD;
        RemoveDevParams.ClassInstallHeader.InstallFunction = DIF_REMOVE;
        RemoveDevParams.Scope = DI_REMOVEDEVICE_GLOBAL;
        RemoveDevParams.HwProfile = 0;

        //
        // We probably need to walk all the siblings of this
        // device and ask if they're happy with the uninstall
        //

        // Remove it
        SetupDiSetClassInstallParamsW(
            (*this_).m_hDevInfo,
            core::ptr::addr_of_mut!((*this_).m_DevinfoData),
            core::ptr::addr_of_mut!(RemoveDevParams.ClassInstallHeader),
            core::mem::size_of::<SP_REMOVEDEVICE_PARAMS>() as DWORD,
        );
        SetupDiCallClassInstaller(
            DIF_REMOVE,
            (*this_).m_hDevInfo,
            core::ptr::addr_of_mut!((*this_).m_DevinfoData),
        );

        // Clear the install params
        SetupDiSetClassInstallParamsW(
            (*this_).m_hDevInfo,
            core::ptr::addr_of_mut!((*this_).m_DevinfoData),
            core::ptr::null_mut(),
            0,
        );

        return true;
    }
    pub unsafe fn HasResources(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut hKey: HKEY = core::ptr::null_mut();
        let mut dwError: DWORD = 0;
        let mut dwSize: DWORD = 0;

        let mut keyName = CStringW::from_ptr(CPP_COM_WSTR_3F5D340B0C30.as_ptr());
        keyName += (*this_).__base0.m_DeviceId; // an LPWSTR, not a CStringW
        keyName += CStringW::from_ptr(CPP_COM_WSTR_3B1FB459275C.as_ptr()).GetString();

        dwError = (RegOpenKeyExW(HKEY_LOCAL_MACHINE, keyName.GetString(), 0, KEY_READ, core::ptr::addr_of_mut!(hKey))) as DWORD;
        if dwError == ERROR_SUCCESS {
            RegQueryValueExW(hKey, CPP_COM_WSTR_E0274FE3A90E.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dwSize));
            RegCloseKey(hKey);
        }

        return dwSize != 0;
    }
    pub unsafe fn Cleanup(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).__base0.m_DeviceId.is_null() {
            cpp_delete_array((*this_).__base0.m_DeviceId);
            (*this_).__base0.m_DeviceId = core::ptr::null_mut();
        }
        if !(*this_).m_hDevInfo.is_null() {
            SetupDiDestroyDeviceInfoList((*this_).m_hDevInfo);
            (*this_).m_hDevInfo = core::ptr::null_mut();
        }
    }
    pub unsafe fn SetFlags(&mut self, Flags: DWORD, FlagsEx: DWORD) -> bool {
        let this_: *mut Self = self;
        let mut DevInstallParams: SP_DEVINSTALL_PARAMS = core::mem::zeroed();
        DevInstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS>() as DWORD;
        if SetupDiGetDeviceInstallParamsW((*this_).m_hDevInfo,
                                           core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                                           core::ptr::addr_of_mut!(DevInstallParams)) != 0
        {
            DevInstallParams.Flags |= Flags;
            DevInstallParams.FlagsEx |= FlagsEx;
            return SetupDiSetDeviceInstallParamsW((*this_).m_hDevInfo,
                                                   core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                                                   core::ptr::addr_of_mut!(DevInstallParams)) != 0;
        }
        return false;
    }
    pub unsafe fn RemoveFlags(&mut self, Flags: DWORD, FlagsEx: DWORD) -> bool {
        let this_: *mut Self = self;
        let mut DevInstallParams: SP_DEVINSTALL_PARAMS = core::mem::zeroed();
        DevInstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS>() as DWORD;
        if SetupDiGetDeviceInstallParamsW(
            (*this_).m_hDevInfo,
            core::ptr::addr_of_mut!((*this_).m_DevinfoData),
            core::ptr::addr_of_mut!(DevInstallParams),
        ) != 0
        {
            DevInstallParams.Flags &= !Flags;
            DevInstallParams.FlagsEx &= !FlagsEx;
            return SetupDiSetDeviceInstallParamsW(
                (*this_).m_hDevInfo,
                core::ptr::addr_of_mut!((*this_).m_DevinfoData),
                core::ptr::addr_of_mut!(DevInstallParams),
            ) != 0;
        }
        return false;
    }
    pub unsafe fn GetFlags(&mut self) -> DWORD {
        let this_: *mut Self = self;
        let mut DevInstallParams: SP_DEVINSTALL_PARAMS = core::mem::zeroed();
        DevInstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS>() as DWORD;
        if SetupDiGetDeviceInstallParamsW(
            (*this_).m_hDevInfo,
            core::ptr::addr_of_mut!((*this_).m_DevinfoData),
            core::ptr::addr_of_mut!(DevInstallParams),
        ) != 0
        {
            return DevInstallParams.Flags;
        }
        return 0 as DWORD;
    }
}
