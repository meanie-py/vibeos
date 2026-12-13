use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_9A3308A24A19: [WCHAR; 8] = [0x0053, 0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0073, 0x0000];

use core::ffi::c_void;












unsafe fn CopyTo__T0(Src: &DEFFOLDERSETTINGS, Dst: &mut SBFOLDERSETTINGS) {
    Dst.FolderSettings = Src.FolderSettings;
}

unsafe fn CopyTo__T1(Src: &SBFOLDERSETTINGS, Dst: &mut DEFFOLDERSETTINGS) {
    Dst.FolderSettings = Src.FolderSettings;
}

unsafe fn EnsureValid__0(fs: &mut FOLDERSETTINGS) {
    if (fs.ViewMode as i32) < FVM_AUTO || (fs.ViewMode as i32) > FVM_LAST {
        fs.ViewMode = SBFOLDERSETTINGS_DEF_FVM;
    }

    fs.fFlags &= !(FWF_OWNERDATA | FWF_DESKTOP | FWF_TRANSPARENT | FWF_NOCLIENTEDGE |
                   FWF_NOSUBFOLDERS | FWF_NOSCROLL | FWF_NOENUMREFRESH | FWF_NOVISIBLE);
}

unsafe fn EnsureValid__1(dfs: &mut DEFFOLDERSETTINGS) {
    EnsureValid__0(&mut dfs.FolderSettings);
}

unsafe fn InitializeDefaults(dfs: &mut DEFFOLDERSETTINGS) {
    C_ASSERT!(FIELD_OFFSET!(DEFFOLDERSETTINGS, FolderSettings) == 4);
    C_ASSERT!(FIELD_OFFSET!(DEFFOLDERSETTINGS, ViewPriority) == (DEFFOLDERSETTINGS_SIZE_IE4 as i32));
    C_ASSERT!(core::mem::size_of::<DEFFOLDERSETTINGS>() == (DEFFOLDERSETTINGS_SIZE_XP as _));

    *(dfs as *mut DEFFOLDERSETTINGS as *mut UINT) = FALSE; // Set all unknown flags to FALSE
    dfs.set_Statusbar((TRUE) as _);
    dfs.FolderSettings.ViewMode = SBFOLDERSETTINGS_DEF_FVM;
    dfs.FolderSettings.fFlags = SBFOLDERSETTINGS_DEF_FWF;
    dfs.vid = GUID_NULL; // We don't support WebView
    dfs.Version = CURRENT_VERSION;
    dfs.Counter = 0;
    dfs.ViewPriority = VIEW_PRIORITY_CACHEMISS;
}

impl SBFOLDERSETTINGS {
    pub unsafe fn Load(&mut self) {
        let this_: *mut Self = self;
        let mut dfs: DEFFOLDERSETTINGS = core::mem::zeroed();
        CGlobalFolderSettings::Load(&mut dfs);
        CopyTo__T0(&mut dfs, &mut *this_);
    }
}

impl CGlobalFolderSettings {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn ResetBrowserSettings() -> HRESULT {
        return CGlobalFolderSettings::Save(core::ptr::null_mut());
    }
    pub unsafe fn SaveBrowserSettings(sbfs: &SBFOLDERSETTINGS) -> HRESULT {
        let mut dfs: DEFFOLDERSETTINGS = core::mem::zeroed();
        InitializeDefaults(&mut dfs);
        CopyTo__T1(sbfs, &mut dfs);
        return CGlobalFolderSettings::Save(core::ptr::addr_of_mut!(dfs));
    }
    pub unsafe fn Load(dfs: &mut DEFFOLDERSETTINGS) -> HRESULT {
        let hStreamsKey: HKEY = SHGetShellKey(SHKEY_Key_Explorer, CPP_COM_WSTR_9A3308A24A19.as_ptr(), (FALSE) as BOOL);
        if !hStreamsKey.is_null() {
            let mut cb: DWORD = (core::mem::size_of::<DEFFOLDERSETTINGS>()) as DWORD;
            let err: DWORD = (SHRegGetValueW(hStreamsKey, core::ptr::null_mut(), DEFBROWSERSTREAM,
                                       (SRRF_RT_REG_BINARY) as SRRF, core::ptr::null_mut(), dfs as *mut DEFFOLDERSETTINGS as *mut core::ffi::c_void, core::ptr::addr_of_mut!(cb))) as DWORD;
            RegCloseKey(hStreamsKey);
            if err == 0 && cb >= DEFFOLDERSETTINGS_SIZE_NT4 {
                if cb < FIELD_OFFSET!(DEFFOLDERSETTINGS, vid) as DWORD {
                    dfs.FolderSettings.fFlags = SBFOLDERSETTINGS_DEF_FWF;
                }
                if cb < FIELD_OFFSET!(DEFFOLDERSETTINGS, Version) as DWORD {
                    dfs.vid = GUID_NULL; // We don't support WebView
                }
                if cb <= FIELD_OFFSET!(DEFFOLDERSETTINGS, ViewPriority) as DWORD {
                    dfs.Version = CURRENT_VERSION;
                }
                dfs.ViewPriority = VIEW_PRIORITY_STALECACHEHIT;
                EnsureValid__1(dfs);
                return S_OK;
            }
        }
        InitializeDefaults(dfs);
        return S_FALSE;
    }
    pub unsafe extern "system" fn Save(pFDS: *const DEFFOLDERSETTINGS) -> HRESULT {
        let hStreamsKey: HKEY = SHGetShellKey(SHKEY_Key_Explorer, CPP_COM_WSTR_9A3308A24A19.as_ptr(), (TRUE) as BOOL);
        if hStreamsKey.is_null() {
            return E_FAIL;
        }

        let mut hr: HRESULT = E_INVALIDARG;
        if pFDS.is_null() {
            let err: DWORD = SHDeleteValueW(hStreamsKey, core::ptr::null_mut(), DEFBROWSERSTREAM);
            if err == 0 || err == ERROR_FILE_NOT_FOUND {
                hr = S_OK;
            } else {
                hr = HResultFromWin32(err);
            }
        } else {
            let cb: DWORD = (core::mem::size_of::<DEFFOLDERSETTINGS>()) as DWORD;
            hr = HResultFromWin32(SHSetValueW(hStreamsKey, core::ptr::null_mut(), DEFBROWSERSTREAM, REG_BINARY, (pFDS).cast(), cb));
        }
        RegCloseKey(hStreamsKey);
        return hr;
    }
    pub unsafe fn Get(&mut self, pFDS: *mut DEFFOLDERSETTINGS, cb: UINT) -> HRESULT {
        let this_: *mut Self = self;
        if cb as usize != core::mem::size_of::<DEFFOLDERSETTINGS>() || pFDS.is_null() {
            return E_INVALIDARG;
        }
        return CGlobalFolderSettings::Load(&mut *pFDS);
    }
    pub unsafe fn Set(&mut self, pFDS: *const DEFFOLDERSETTINGS, cb: UINT, unknown: UINT) -> HRESULT {
        let this_: *mut Self = self;
        // NULL pFDS means reset
        if cb as usize != core::mem::size_of::<DEFFOLDERSETTINGS>() && !pFDS.is_null() {
            return E_INVALIDARG;
        }
        return CGlobalFolderSettings::Save(pFDS);
    }
}
