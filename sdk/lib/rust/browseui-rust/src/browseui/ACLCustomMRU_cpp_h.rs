use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_BBAEC67C90FF: [WCHAR; 8] = [0x004D, 0x0052, 0x0055, 0x004C, 0x0069, 0x0073, 0x0074, 0x0000];
pub static CPP_COM_WSTR_CBB4D5218890: [WCHAR; 7] = [0x0075, 0x0072, 0x006C, 0x0025, 0x006C, 0x0075, 0x0000];

use core::ffi::c_void;
















unsafe fn RegQueryCStringW(key: &mut CRegKey, pszValueName: LPCWSTR, str: &mut CStringW) -> LSTATUS {
    // Check type and size
    let mut dwType: DWORD = 0;
    let mut cbData: DWORD = 0;
    let mut ret: LSTATUS = key.QueryValue(pszValueName, core::ptr::addr_of_mut!(dwType), core::ptr::null_mut(), core::ptr::addr_of_mut!(cbData));
    if ret != (ERROR_SUCCESS as LSTATUS) {
        return ret;
    }
    if dwType != REG_SZ && dwType != REG_EXPAND_SZ {
        return (ERROR_INVALID_DATA) as LSTATUS;
    }

    // Allocate buffer
    let pszBuffer: LPWSTR = str.GetBuffer((cbData / core::mem::size_of::<WCHAR>() as DWORD + 1) as i32);
    if pszBuffer.is_null() {
        return (ERROR_OUTOFMEMORY) as LSTATUS;
    }

    // Get the data
    ret = key.QueryValue(pszValueName, core::ptr::null_mut(), pszBuffer as *mut core::ffi::c_void, core::ptr::addr_of_mut!(cbData));

    // Release buffer
    str.ReleaseBuffer();
    return ret;
}

impl CACLCustomMRU {
    pub unsafe fn PersistMRU(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_bDirty || (*this_).m_bTypedURLs != 0 {
            return;
        }

        let mut Key = [0 as WCHAR; 2];
        Key[0] = 0 as WCHAR;
        Key[1] = 0 as WCHAR;

        (*this_).m_bDirty = false;

        if !(*this_).m_Key.m_hKey.is_null() {
            (*this_).m_Key.SetStringValue(
                CPP_COM_WSTR_BBAEC67C90FF.as_ptr(),
                (*this_).m_MRUList.GetString(),
                REG_SZ,
            );
            let mut Index: i32 = 0;
            while Index < (*this_).m_MRUList.GetLength() {
                Key[0] = (Index + 'a' as i32) as WCHAR;
                (*this_).m_Key.SetStringValue(
                    Key.as_ptr(),
                    (*(*this_).m_MRUData.GetAt(Index)).GetString(),
                    REG_SZ,
                );
                Index += 1;
            }
        }
    }
    pub unsafe fn LoadTypedURLs(&mut self, dwMax: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut dwMax = dwMax;
        dwMax = max!(0, dwMax);
        dwMax = min!(29, dwMax);

        let mut szName: [WCHAR; 32] = [0; 32];
        let mut status: LSTATUS;
        let mut i: DWORD = 1;
        while i <= dwMax {
            // Build a registry value name
            StringCbPrintfW!(
                szName.as_mut_ptr(),
                core::mem::size_of::<[WCHAR; 32]>(),
                CPP_COM_WSTR_CBB4D5218890.as_ptr(),
                i,
            );

            // Read a registry value
            let mut strData = CStringW::new();
            status = RegQueryCStringW(
                &mut (*this_).m_Key,
                szName.as_ptr(),
                &mut strData,
            );
            if status != (ERROR_SUCCESS as LSTATUS) {
                break;
            }

            (*this_).m_MRUData.Add(strData);
            i += 1;
        }

        return S_OK;
    }
    pub unsafe fn LoadMRUList(&mut self, mut dwMax: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        dwMax = max!(0, dwMax);
        dwMax = min!(29, dwMax);
        loop {
            let t = dwMax;
            dwMax = dwMax.wrapping_sub(1);
            if t == 0 {
                break;
            }
            let _ = (*this_).m_MRUData.Add(CStringW::new());
        }

        let mut MRUList: [u16; 40] = [0u16; 40];
        let mut nChars: ULONG = _countof!(MRUList) as ULONG;

        let mut Status: LSTATUS = (*this_).m_Key.QueryStringValue(
            CPP_COM_WSTR_BBAEC67C90FF.as_ptr(),
            MRUList.as_mut_ptr(),
            core::ptr::addr_of_mut!(nChars),
        );
        if Status != (ERROR_SUCCESS as LSTATUS) {
            return S_OK;
        }

        if nChars > 0 && MRUList[(nChars - 1) as usize] == 0u16 {
            nChars -= 1;
        }

        if nChars > (*this_).m_MRUData.GetSize() as ULONG {
            return S_OK;
        }

        let mut n: ULONG = 0;
        while n < nChars {
            if MRUList[n as usize] >= 'a' as u16
                && MRUList[n as usize] <= '}' as u16
                && (*this_).m_MRUList.Find(MRUList[n as usize], 0) < 0
            {
                let mut Key: [u16; 2] = [0u16; 2];
                Key[0] = MRUList[n as usize];
                let mut Value: [u16; (MAX_PATH * 2) as _] =
                    [0u16; (MAX_PATH * 2) as _];
                let mut nValueChars: ULONG = _countof!(Value) as ULONG;

                (*this_).m_MRUList.AppendChar(MRUList[n as usize]);
                let Index: i32 = MRUList[n as usize] as i32 - 'a' as i32;

                if Index < (*this_).m_MRUData.GetSize() {
                    Status = (*this_).m_Key.QueryStringValue(
                        Key.as_ptr(),
                        Value.as_mut_ptr(),
                        core::ptr::addr_of_mut!(nValueChars),
                    );
                    if Status == (ERROR_SUCCESS as LSTATUS) {
                        (*(*this_).m_MRUData.GetAt(Index)) =
                            CStringW::from_ptr_len(Value.as_ptr(), nValueChars as i32);
                    }
                }
            }
            n += 1;
        }

        return S_OK;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Key.__ctor_0();
        (*this_).m_bDirty = false;
        (*this_).m_bTypedURLs = (FALSE as i32);
        (*this_).m_ielt = 0;
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).PersistMRU();
    }
    pub unsafe fn Next(&mut self, celt: ULONG, rgelt: *mut LPWSTR, pceltFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if pceltFetched.is_null() || rgelt.is_null() {
            return E_POINTER;
        }

        *pceltFetched = 0;
        if celt == 0 {
            return S_OK;
        }

        *rgelt = core::ptr::null_mut();
        if ((*this_).m_ielt as i32) >= (*this_).m_MRUData.GetSize() {
            return S_FALSE;
        }

        let mut str = CStringW::from_ptr((*(*this_).m_MRUData.GetAt((*this_).m_ielt as i32)).GetString());

        if (*this_).m_bTypedURLs == 0 {
            // Erase the last "\\1" etc. (indicates SW_* value)
            let ich: i32 = str.ReverseFind(0x005Cu16);
            if ich >= 0 {
                str = str.Left(ich);
            }
        }

        let cb: usize = ((str.GetLength() + 1) as usize) * core::mem::size_of::<WCHAR>();
        let psz: LPWSTR = CoTaskMemAlloc((cb) as SIZE_T) as LPWSTR;
        if psz.is_null() {
            return S_FALSE;
        }

        CopyMemory!(psz as *mut core::ffi::c_void, str.GetString() as *const core::ffi::c_void, cb);
        *rgelt = psz;
        *pceltFetched = 1;
        (*this_).m_ielt += 1;
        return S_OK;
    }
    pub unsafe fn Skip(&mut self, celt: ULONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_ielt = 0;
        return S_OK;
    }
    pub unsafe fn Clone(&mut self, ppenum: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        *ppenum = core::ptr::null_mut();
        return E_NOTIMPL;
    }
    pub unsafe fn Expand(&mut self, pszExpand: LPCOLESTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Initialize(&mut self, pwszMRURegKey: LPCWSTR, dwMax: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_ielt = 0;

        let mut Status: LSTATUS = (*this_).m_Key.Create(HKEY_CURRENT_USER, pwszMRURegKey, core::ptr::null_mut(), REG_OPTION_NON_VOLATILE, KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::null_mut());
        if Status != (ERROR_SUCCESS as LSTATUS) {
            return HRESULT_FROM_WIN32!(Status);
        }

        (*this_).m_MRUData.RemoveAll();
        if lstrcmpiW(pwszMRURegKey, TYPED_URLS_KEY) == 0 {
            (*this_).m_bTypedURLs = (TRUE as i32);
            return (*this_).LoadTypedURLs(dwMax);
        } else {
            (*this_).m_bTypedURLs = (FALSE as i32);
            return (*this_).LoadMRUList(dwMax);
        }
    }
    pub unsafe fn AddMRUString(&mut self, pwszEntry: LPCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_bTypedURLs != 0 {
            return E_FAIL;
        }

        ATLASSERT!((*this_).m_MRUData.GetSize() <= (*this_).m_MRUList.GetLength());
        (*this_).m_bDirty = true;

        let mut NewElement = CStringW::from_ptr(pwszEntry);
        let mut Key: [WCHAR; 2] = [0 as WCHAR, 0 as WCHAR];
        let mut Index: i32 = (*this_).m_MRUData.Find(&NewElement);
        if Index >= 0 {
            /* Move the key to the front */
            Key[(0) as usize] = (Index + b'a' as i32) as WCHAR;
            (*this_).m_MRUList.ReplaceStr(Key.as_ptr(), CPP_COM_WSTR_96A296D224F2.as_ptr());
            let mut tmp = CStringW::from_ptr(Key.as_ptr());
            tmp.Append((*this_).m_MRUList.GetString());
            (*this_).m_MRUList = tmp;
            return S_OK;
        }

        let TotalLen: i32 = (*this_).m_MRUList.GetLength();
        if (*this_).m_MRUData.GetSize() == TotalLen {
            /* Find oldest element, move that to the front */
            Key[(0) as usize] = (*this_).m_MRUList.GetAt(TotalLen - 1);
            let mut tmp = CStringW::from_ptr(Key.as_ptr());
            tmp.Append((*this_).m_MRUList.Left(TotalLen - 1).GetString());
            (*this_).m_MRUList = tmp;
            Index = (Key[(0) as usize] as i32) - b'a' as i32;
        } else {
            /* Find the first empty entry */
            Index = 0;
            while Index < (*this_).m_MRUData.GetSize() {
                if (*(*this_).m_MRUData.GetAt(Index)).IsEmpty() {
                    break;
                }
                Index += 1;
            }
            Key[(0) as usize] = (Index + b'a' as i32) as WCHAR;
            let mut tmp = CStringW::from_ptr(Key.as_ptr());
            tmp.Append((*this_).m_MRUList.GetString());
            (*this_).m_MRUList = tmp;
        }
        *(*this_).m_MRUData.GetAt(Index) = NewElement;

        (*this_).PersistMRU();
        return S_OK;
    }
}
