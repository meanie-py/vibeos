use crate::prelude::*;
use core::ffi::c_void;


















impl CRegKey {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_hKey = core::ptr::null_mut();
        {
        }
    }
    pub unsafe fn __ctor_1(&mut self, key: *mut CRegKey) {
        let this_: *mut Self = self;
        (*this_).m_hKey = (*key).Detach();
        {
        }
    }
    pub unsafe fn __ctor_2(&mut self, hKey: HKEY) {
        let this_: *mut Self = self;
        (*this_).m_hKey = hKey;
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).Close();
    }
    pub unsafe fn Attach(&mut self, hKey: HKEY) {
        let this_: *mut Self = self;
        (*this_).m_hKey = hKey;
    }
    pub unsafe fn Close(&mut self) -> LONG {
        let this_: *mut Self = self;
        if !(*this_).m_hKey.is_null() {
            let hKey: HKEY = (*this_).Detach();
            return RegCloseKey(hKey);
        }
        return (ERROR_SUCCESS) as LONG;
    }
    pub unsafe fn Detach(&mut self) -> HKEY {
        let this_: *mut Self = self;
        let hKey: HKEY = (*this_).m_hKey;
        (*this_).m_hKey = core::ptr::null_mut();
        return hKey;
    }
    pub unsafe fn Open(&mut self, hKeyParent: HKEY, lpszKeyName: LPCTSTR, samDesired: REGSAM) -> LONG {
        let this_: *mut Self = self;
            ATLASSERT!(hKeyParent as usize != 0);
            ATLASSERT!(lpszKeyName as usize != 0);

            let mut hKey: HKEY = core::ptr::null_mut();
            let mut lRes: LONG = RegOpenKeyEx(hKeyParent, lpszKeyName, 0, samDesired, core::ptr::addr_of_mut!(hKey));
            if lRes == (ERROR_SUCCESS as LONG) {
                (*this_).Close();
                (*this_).m_hKey = hKey;
            }
            return lRes;
        }
    pub unsafe fn QueryValue(&mut self, pszValueName: LPCTSTR, pdwType: *mut DWORD, pData: *mut core::ffi::c_void, pnBytes: *mut ULONG) -> LONG {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).m_hKey);
        return RegQueryValueEx((*this_).m_hKey, pszValueName, core::ptr::null_mut(), pdwType, pData as LPBYTE, pnBytes);
    }
    pub unsafe fn QueryDWORDValue(&mut self, pszValueName: LPCTSTR, dwValue: &mut DWORD) -> LONG {
        let this_: *mut Self = self;
        let mut size: ULONG = core::mem::size_of::<DWORD>() as ULONG;
        let mut type_: DWORD = 0;
        let mut lRet: LONG = (*this_).QueryValue(
            pszValueName,
            core::ptr::addr_of_mut!(type_),
            dwValue as *mut DWORD as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        );

        if lRet == (ERROR_SUCCESS as LONG) && type_ != REG_DWORD {
            lRet = (ERROR_INVALID_DATA) as LONG;
        }

        return lRet;
    }
    pub unsafe fn QueryStringValue(&mut self, pszValueName: LPCTSTR, pszValue: LPTSTR, pnChars: *mut ULONG) -> LONG {
        let this_: *mut Self = self;
        let mut size: ULONG = (*pnChars) * (core::mem::size_of::<TCHAR>() as ULONG);
        let mut type_: DWORD = 0;
        let mut lRet: LONG = (*this_).QueryValue(pszValueName, core::ptr::addr_of_mut!(type_), pszValue as *mut core::ffi::c_void, core::ptr::addr_of_mut!(size));

        if lRet == (ERROR_SUCCESS as LONG) && type_ != REG_SZ && type_ != REG_EXPAND_SZ {
            lRet = (ERROR_INVALID_DATA) as LONG;
        }

        *pnChars = size / (core::mem::size_of::<TCHAR>() as ULONG);
        return lRet;
    }
    pub unsafe fn DeleteValue(&mut self, lpszValue: LPCTSTR) -> LONG {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).m_hKey);
        return RegDeleteValue((*this_).m_hKey, lpszValue);
    }
    pub unsafe fn RecurseDeleteKey(&mut self, lpszKey: LPCTSTR) -> LONG {
        let this_: *mut Self = self;
        ATLASSERT!(((*this_).m_hKey as usize) != 0);
        ATLASSERT!(!lpszKey.is_null());
        return CRegKey::_DoDeleteKeyTree((*this_).m_hKey, lpszKey);
    }
    pub unsafe fn EnumKey(&mut self, iIndex: DWORD, pszName: LPTSTR, pnNameLength: LPDWORD, pftLastWriteTime: *mut FILETIME) -> LONG {
        let this_: *mut Self = self;
            ATLASSERT!((*this_).m_hKey);
            let ret: LONG = RegEnumKeyEx((*this_).m_hKey, iIndex, pszName, pnNameLength, core::ptr::null_mut(),
                                      core::ptr::null_mut(), core::ptr::null_mut(), pftLastWriteTime);
            return ret;
        }
    pub unsafe fn op_to_HKEY(&mut self) -> HKEY {
        let this_: *mut Self = self;
        return (*this_).m_hKey;
    }
    pub unsafe fn _DoDeleteKeyTree(hParentKey: HKEY, lpszKey: LPCTSTR) -> LONG {
        ATLASSERT!(hParentKey as usize != 0);
        ATLASSERT!(lpszKey as usize != 0);

        // open the key
        let mut key = CRegKey__make_0();
        let mut ret: LONG = key.Open(hParentKey, lpszKey, KEY_READ | KEY_WRITE);
        if ret != (ERROR_SUCCESS as LONG) {
            return ret; // failure
        }

        // get the longest length of subkey names
        let mut NameMax: DWORD = core::mem::zeroed();
        ret = RegQueryInfoKey(
            (key).op_to_HKEY(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(NameMax),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if ret != (ERROR_SUCCESS as LONG) {
            return ret; // failure
        }
        NameMax += 1; // for NUL

        // allocate the string buffer for names if necessary
        let mut szNameBuf: [TCHAR; (MAX_PATH) as _] = [0 as TCHAR; (MAX_PATH) as _];
        let mut pszName: *mut TCHAR;
        if NameMax > MAX_PATH {
            pszName = malloc((NameMax as usize) * core::mem::size_of::<TCHAR>()) as *mut TCHAR;
            ATLASSERT!(pszName as usize != 0);
            if pszName.is_null() {
                return (ERROR_OUTOFMEMORY) as LONG; // failure
            }
        } else {
            NameMax = MAX_PATH;
            pszName = core::ptr::addr_of_mut!(szNameBuf) as *mut TCHAR;
        }

        // enumerate every subkey and delete
        loop {
            let mut Count: DWORD = NameMax;
            ret = key.EnumKey(
                0,
                pszName,
                core::ptr::addr_of_mut!(Count),
                core::ptr::null_mut(),
            );
            if ret != (ERROR_SUCCESS as LONG) {
                if ret == (ERROR_NO_MORE_ITEMS as LONG) {
                    ret = (ERROR_SUCCESS) as LONG;
                }
                break;
            }

            ret = CRegKey::_DoDeleteKeyTree((key).op_to_HKEY(), pszName);
            if ret != (ERROR_SUCCESS as LONG) {
                break;
            }
        }

        // close key
        key.Close();

        // delete the subkey
        if ret == (ERROR_SUCCESS as LONG) {
            ret = RegDeleteKey(hParentKey, lpszKey);
        }

        // delete the buffer if any
        if pszName != (core::ptr::addr_of_mut!(szNameBuf) as *mut TCHAR) {
            free(pszName as *mut core::ffi::c_void);
        }

        return ret;
    }
}
