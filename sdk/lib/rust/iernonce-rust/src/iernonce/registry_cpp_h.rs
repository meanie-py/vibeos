use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_3BAC45FDAD1C: [WCHAR; 6] = [0x0054, 0x0069, 0x0074, 0x006C, 0x0065, 0x0000];
pub static CPP_COM_WSTR_4928BE03934B: [WCHAR; 6] = [0x0046, 0x006C, 0x0061, 0x0067, 0x0073, 0x0000];
pub static CPP_COM_WSTR_5BD936E65F1D: [WCHAR; 53] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0052, 0x0075, 0x006E, 0x004F, 0x006E, 0x0063, 0x0065, 0x0045, 0x0078, 0x005C, 0x0000];
pub static CPP_COM_WSTR_A03E9EF81E70: [WCHAR; 3] = [0x007C, 0x007C, 0x0000];

use core::ffi::c_void;














#[no_mangle]
pub unsafe extern "C" fn RunOnceExEntryCmp(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> i32 {
    return lstrcmpW((*(a as *const RunOnceExEntry)).m_Name.GetString(),
                    (*(b as *const RunOnceExEntry)).m_Name.GetString());
}
#[no_mangle]
pub unsafe extern "C" fn RunOnceExSectionCmp(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> i32 {
    return lstrcmpW((*(a as *const RunOnceExSection)).m_SectionName.GetString(), (*(b as *const RunOnceExSection)).m_SectionName.GetString());
}

impl CRegKeyEx {
    pub unsafe fn EnumValueName(&mut self, iIndex: DWORD, pszName: LPTSTR, pnNameLength: LPDWORD) -> LONG {
        let this_: *mut Self = self;
        return RegEnumValueW((*this_).__base0.m_hKey, iIndex, pszName, pnNameLength, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
    }
}

impl RunOnceExEntry {
    pub unsafe fn __ctor_0(&mut self, Name: &CStringW, Value: &CStringW) {
        let this_: *mut Self = self;
        (*this_).m_Value = Value.clone();
        (*this_).m_Name = Name.clone();
        { ; }
    }
    pub unsafe fn Delete(&mut self, hParentKey: &mut CRegKeyEx) -> BOOL {
        let this_: *mut Self = self;
        (hParentKey.__base0.DeleteValue((*this_).m_Name.GetString()) == (ERROR_SUCCESS as i32)) as BOOL
    }
    pub unsafe fn Exec(&mut self) -> BOOL {
        let this_: *mut Self = self;
        let mut CommandLine = CStringW::new();
        if wcsncmp((*this_).m_Value.GetString(), CPP_COM_WSTR_A03E9EF81E70.as_ptr(), 2) == 0
        {
            // Remove the prefix.
            CommandLine = CStringW::from_ptr((*this_).m_Value.GetString().add(2 as usize));
        }
        else
        {
            CommandLine = CStringW::from_ptr((*this_).m_Value.GetString());
        }

        // FIXME: SHEvaluateSystemCommandTemplate is not implemented
        //        using PathGetArgsW, PathRemoveArgsW as a workaround.
        let szCommandLine: LPWSTR = CommandLine.GetBuffer(0);
        let szParam: LPCWSTR = PathGetArgsW(szCommandLine);
        PathRemoveArgsW(szCommandLine);

        let mut Info: SHELLEXECUTEINFOW = core::mem::zeroed();
        Info.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
        Info.fMask = SEE_MASK_NOCLOSEPROCESS;
        Info.lpFile = szCommandLine as LPCWSTR;
        Info.lpParameters = szParam;
        Info.nShow = (SW_SHOWNORMAL as i32);

        let bSuccess: BOOL = ShellExecuteExW(core::ptr::addr_of_mut!(Info));

        CommandLine.ReleaseBuffer();

        if bSuccess == 0
        {
            return (FALSE) as BOOL;
        }

        if !Info.hProcess.is_null()
        {
            WaitForSingleObject(Info.hProcess, INFINITE);
            CloseHandle(Info.hProcess);
        }

        return (TRUE) as BOOL;
    }
}

impl RunOnceExSection {
    pub unsafe fn HandleValue(&mut self, hKey: &mut CRegKeyEx, ValueName: &CStringW) -> BOOL {
        let this_: *mut Self = self;
        let mut dwType: DWORD = 0;
        let mut cbData: DWORD = 0;

        // Query data size
        if hKey.__base0.QueryValue(ValueName.GetString(), core::ptr::addr_of_mut!(dwType), core::ptr::null_mut(), core::ptr::addr_of_mut!(cbData)) != (ERROR_SUCCESS as i32) {
            return (FALSE) as BOOL;
        }

        // Validate its format and size.
        if dwType != REG_SZ {
            return (TRUE) as BOOL;
        }

        if cbData % (core::mem::size_of::<WCHAR>() as DWORD) != 0 {
            return (FALSE) as BOOL;
        }

        let mut Buffer = CStringW::new();
        let szBuffer: LPWSTR = Buffer.GetBuffer(((cbData / (core::mem::size_of::<WCHAR>() as DWORD)) + 1) as i32);

        if hKey.__base0.QueryValue(ValueName.GetString(), core::ptr::addr_of_mut!(dwType), szBuffer as *mut core::ffi::c_void, core::ptr::addr_of_mut!(cbData)) != (ERROR_SUCCESS as i32) {
            Buffer.ReleaseBuffer();
            return (FALSE) as BOOL;
        }
        *szBuffer.add((cbData / (core::mem::size_of::<WCHAR>() as DWORD)) as usize) = 0x0000u16;
        Buffer.ReleaseBuffer();

        let mut ExpandStr = CStringW::new();
        let dwcchExpand: DWORD = ExpandEnvironmentStringsW(Buffer.GetString(), core::ptr::null_mut(), 0);
        ExpandEnvironmentStringsW(Buffer.GetString(), ExpandStr.GetBuffer((dwcchExpand + 1) as i32), dwcchExpand);
        ExpandStr.ReleaseBuffer();

        if ValueName.IsEmpty() {
            // The default value specifies the section title.
            (*this_).m_SectionTitle = Buffer;
        } else {
            (*this_).m_EntryList.Add(RunOnceExEntry__make_0(ValueName, &ExpandStr));
        }

        return (TRUE) as BOOL;
    }
    pub unsafe fn __ctor_0(&mut self, hParentKey: &mut CRegKeyEx, lpSubKeyName: &CStringW) {
        let this_: *mut Self = self;
        (*this_).m_SectionName = CStringW::from_ptr(lpSubKeyName.GetString());
        (*this_).m_RegKey.__ctor_0();
        {
            (*this_).m_bSuccess = (FALSE as i32);
            let mut dwValueNum: DWORD = 0;
            let mut dwMaxValueNameLen: DWORD = 0;
            let mut Error: LSTATUS;
            let mut ValueName = CStringW::new();

            if (*this_).m_RegKey.__base0.Open(hParentKey.op_to_HKEY(), lpSubKeyName.GetString(), KEY_READ | KEY_WRITE) != (ERROR_SUCCESS as i32) {
                return;
            }

            Error = RegQueryInfoKeyW(
                (*this_).m_RegKey.op_to_HKEY(),
                core::ptr::null_mut(),
                0 as LPDWORD,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(dwValueNum),
                core::ptr::addr_of_mut!(dwMaxValueNameLen),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if Error != (ERROR_SUCCESS as LSTATUS) {
                return;
            }

            let mut i: DWORD = 0;
            while i < dwValueNum {
                let mut szValueName: LPWSTR;
                let mut dwcchName: DWORD = dwMaxValueNameLen + 1;

                szValueName = ValueName.GetBuffer((dwMaxValueNameLen + 1) as i32);
                Error = (*this_).m_RegKey.EnumValueName(i, szValueName, core::ptr::addr_of_mut!(dwcchName));
                ValueName.ReleaseBuffer();

                if Error != (ERROR_SUCCESS as LSTATUS) {
                    // TODO: error handling
                    return;
                }

                let hk: *mut CRegKeyEx = core::ptr::addr_of_mut!((*this_).m_RegKey);
                if (*this_).HandleValue(&mut *hk, &ValueName) == 0 {
                    return;
                }

                i += 1;
            }

            // Sort entries by name in string order.
            qsort(
                (*this_).m_EntryList.GetData() as *mut c_void,
                (*this_).m_EntryList.GetSize() as usize,
                core::mem::size_of::<RunOnceExEntry>(),
                Some(RunOnceExEntryCmp),
            );

            (*this_).m_bSuccess = (TRUE as i32);
            return;
        }
    }
    // C++: `RunOnceExSection(_In_ const RunOnceExSection& Section)` -- a const reference.
    pub unsafe fn __ctor_1(&mut self, Section: &RunOnceExSection) {
        let this_: *mut Self = self;
        (*this_).m_SectionName = CStringW::from_ptr((*Section).m_SectionName.GetString());
        (*this_).m_RegKey.__ctor_0();
        (*this_).m_bSuccess = (*Section).m_bSuccess;
        (*this_).m_SectionTitle = CStringW::from_ptr((*Section).m_SectionTitle.GetString());
        (*this_).m_EntryList.RemoveAll();
        let n: i32 = (*Section).m_EntryList.GetSize();
        let mut i: i32 = 0;
        while i < n {
            let e = (*Section).m_EntryList.GetAt(i);
            // CSimpleArray's copy copy-constructs each element: CStringW copies (refcount),
            // not a bitwise `ptr::read`, which would drop the same buffers twice.
            (*this_).m_EntryList.Add(RunOnceExEntry { m_Value: (*e).m_Value.clone(), m_Name: (*e).m_Name.clone() });
            i += 1;
        }
        {
            // `operator HKEY() const` reads m_hKey.
            (*this_).m_RegKey.__base0.Attach((*Section).m_RegKey.__base0.m_hKey);
        }
    }
    pub unsafe fn CloseAndDelete(&mut self, hParentKey: &mut CRegKeyEx) -> BOOL {
        let this_: *mut Self = self;
        (*this_).m_RegKey.__base0.Close();
        if hParentKey.__base0.RecurseDeleteKey((*this_).m_SectionName.GetString()) == (ERROR_SUCCESS as i32) { 1 } else { 0 }
    }
    pub unsafe fn GetEntryCnt(&mut self) -> UINT {
        let this_: *mut Self = self;
        return (*this_).m_EntryList.GetSize() as UINT;
    }
    pub unsafe fn Exec(&mut self, iCompleteCnt: &mut UINT, iTotalCnt: UINT) -> BOOL {
        let this_: *mut Self = self;
        let mut bSuccess: BOOL = (TRUE) as BOOL;
        let mut i: i32 = 0;
        while i < (*this_).m_EntryList.GetSize() {
            (*(*this_).m_EntryList.GetAt(i)).Delete(&mut (*this_).m_RegKey);
            bSuccess &= (*(*this_).m_EntryList.GetAt(i)).Exec();
            *iCompleteCnt += 1;
            // TODO: the meaning of the third param is still unknown, seems it's always 0.
            if (g_Callback).map_or(0, |f| f as usize) as usize != 0 {
                // C++ passes NULL for the DWORD_PTR dwReserved: 0.
                (g_Callback.unwrap_unchecked())(*iCompleteCnt, iTotalCnt, 0);
            }
            i += 1;
        }
        return bSuccess;
    }
}

impl RunOnceExInstance {
    pub unsafe fn HandleSubKey(&mut self, hKey: &mut CRegKeyEx, SubKeyName: &CStringW) -> BOOL {
        let this_: *mut Self = self;
        let mut Section = RunOnceExSection__make_0(hKey, SubKeyName);
        if Section.m_bSuccess == 0 {
            return (FALSE) as BOOL;
        }

        if !Section.m_SectionTitle.IsEmpty() {
            (*this_).m_bShowDialog = (TRUE as i32);
        }
        // Copy-construct the section for the array (the C++ copy constructor).
        let mut Copy = RunOnceExSection__zeroed();
        Copy.__ctor_1(&Section);
        (*this_).m_SectionList.Add(Copy);

        // The copy constructor of RunOnceExSection didn't detach
        // the m_RegKey while it's attached to the one in the array.
        // So we have to detach it manually.
        Section.m_RegKey.__base0.Detach();
        return (TRUE) as BOOL;
    }
    pub unsafe fn __ctor_0(&mut self, BaseKey: HKEY) {
        let this_: *mut Self = self;
        (*this_).m_RegKey.__ctor_0();
        {
            (*this_).m_bSuccess = (FALSE as i32);
            let mut dwSubKeyNum: DWORD = 0;
            let mut dwMaxSubKeyNameLen: DWORD = 0;
            let mut Error: LSTATUS = 0;
            let mut SubKeyName: CStringW = CStringW::new();

            Error = (*this_).m_RegKey.__base0.Open(
                BaseKey,
                CPP_COM_WSTR_5BD936E65F1D.as_ptr(),
                KEY_READ | KEY_WRITE,
            );
            if Error != (ERROR_SUCCESS as LSTATUS) {
                return;
            }

            let mut cchTitle: ULONG = 0;
            Error = (*this_).m_RegKey.__base0.QueryStringValue(
                CPP_COM_WSTR_3BAC45FDAD1C.as_ptr(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(cchTitle),
            );
            if Error == (ERROR_SUCCESS as LSTATUS) {
                Error = (*this_).m_RegKey.__base0.QueryStringValue(
                    CPP_COM_WSTR_3BAC45FDAD1C.as_ptr(),
                    (*this_).m_Title.GetBuffer((cchTitle + 1) as i32),
                    core::ptr::addr_of_mut!(cchTitle),
                );
                (*this_).m_Title.ReleaseBuffer();
                if Error != (ERROR_SUCCESS as LSTATUS) {
                    return;
                }
            }

            Error = (*this_).m_RegKey.__base0.QueryDWORDValue(
                CPP_COM_WSTR_4928BE03934B.as_ptr(),
                &mut (*this_).m_dwFlags,
            );
            if Error != (ERROR_SUCCESS as LSTATUS) {
                (*this_).m_dwFlags = 0;
            }

            Error = RegQueryInfoKeyW(
                (*this_).m_RegKey.op_to_HKEY(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(dwSubKeyNum),
                core::ptr::addr_of_mut!(dwMaxSubKeyNameLen),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if Error != (ERROR_SUCCESS as LSTATUS) {
                return;
            }

            (*this_).m_bShowDialog = (FALSE as i32);

            let mut i: DWORD = 0;
            while i < dwSubKeyNum {
                let mut szSubKeyName: LPWSTR;
                let mut dwcchName: DWORD = dwMaxSubKeyNameLen + 1;

                szSubKeyName = SubKeyName.GetBuffer((dwMaxSubKeyNameLen + 1) as i32);
                Error = (*this_).m_RegKey.__base0.EnumKey(
                    i,
                    szSubKeyName,
                    core::ptr::addr_of_mut!(dwcchName),
                    core::ptr::null_mut(),
                );
                SubKeyName.ReleaseBuffer();

                if Error != (ERROR_SUCCESS as LSTATUS) {
                    // TODO: error handling
                    return;
                }

                if (*this_).HandleSubKey(&mut (*this_).m_RegKey, &SubKeyName) == 0 {
                    return;
                }

                i += 1;
            }

            // Sort sections by name in string order.
            qsort(
                (*this_).m_SectionList.GetData() as *mut core::ffi::c_void,
                (*this_).m_SectionList.GetSize() as usize,
                core::mem::size_of::<RunOnceExSection>(),
                Some(RunOnceExSectionCmp),
            );

            (*this_).m_bSuccess = (TRUE as i32);
            return;
        }
    }
    pub unsafe fn Exec(&mut self, hwnd: HWND) -> BOOL {
        let this_: *mut Self = self;
        let mut bSuccess: BOOL = (TRUE) as BOOL;

        let mut TotalCnt: u32 = 0;
        let mut CompleteCnt: u32 = 0;
        let mut i: i32 = 0;
        while i < (*this_).m_SectionList.GetSize() {
            TotalCnt += (*(*this_).m_SectionList.GetAt(i)).GetEntryCnt();
            i += 1;
        }

        // Execute items from registry one by one, and remove them.
        i = 0;
        while i < (*this_).m_SectionList.GetSize() {
            if !hwnd.is_null() {
                SendMessageW(hwnd, WM_SETINDEX, (i) as WPARAM, 0);
            }

            bSuccess &= (*(*this_).m_SectionList.GetAt(i)).Exec(&mut CompleteCnt, TotalCnt);
            (*(*this_).m_SectionList.GetAt(i)).CloseAndDelete(&mut (*this_).m_RegKey);
            i += 1;
        }

        if (!((*this_).m_RegKey.op_to_HKEY()).is_null()) {
            (*this_).m_RegKey.__base0.DeleteValue(CPP_COM_WSTR_3BAC45FDAD1C.as_ptr());
            (*this_).m_RegKey.__base0.DeleteValue(CPP_COM_WSTR_4928BE03934B.as_ptr());
        }

        // Notify the dialog all sections are handled.
        if !hwnd.is_null() {
            SendMessageW(hwnd, WM_SETINDEX, ((*this_).m_SectionList.GetSize()) as WPARAM, (bSuccess) as LPARAM);
        }
        return bSuccess;
    }
    pub unsafe fn Run(&mut self, bSilence: BOOL) -> BOOL {
        let this_: *mut Self = self;
        if bSilence != 0
            || ((*this_).m_dwFlags & FLAGS_NO_STAT_DIALOG) != 0
            || (*this_).m_bShowDialog == 0
        {
            return (*this_).Exec(core::ptr::null_mut());
        } else {
            // The dialog is responsible to create a thread and execute.
            let mut dlg: ProgressDlg = ProgressDlg__make_0(&mut *this_);
            return dlg.RunDialogBox();
        }
    }
}
