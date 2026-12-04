use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_B7FC02907B1F: [WCHAR; 2] = [0x005C, 0x0000];
pub static CPP_COM_WSTR_D4E75AE8C989: [WCHAR; 51] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0050, 0x006F, 0x006C, 0x0069, 0x0063, 0x0069, 0x0065, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type POLICY_STATE = i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SHPOLICY_RESULT {
    pub state: POLICY_STATE,
    pub dwValue: DWORD,
}
pub type PSHPOLICY_RESULT = *mut SHPOLICY_RESULT;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SHPOLICY_CONSTRAINT {
    pub wFlags: WORD,
    pub wMinSize: WORD,
    pub dwMin: DWORD,
    pub dwMax: DWORD,
}
pub type PSHPOLICY_CONSTRAINT = *mut SHPOLICY_CONSTRAINT;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SHPOLICY_ITEM {
    pub rpolid: REFGUID,
    pub pszKeyName: PCWSTR,
    pub pszValueName: PCWSTR,
    pub pConstraint: *const SHPOLICY_CONSTRAINT,
}
pub type PSHPOLICY_ITEM = *mut SHPOLICY_ITEM;

// Raw pointers are not Sync; the table is read-only static data.
unsafe impl Sync for SHPOLICY_ITEM {}


pub static c_Bool: SHPOLICY_CONSTRAINT = SHPOLICY_CONSTRAINT {
    wFlags: SRRF_RT_DWORD as WORD,
    wMinSize: core::mem::size_of::<DWORD>() as WORD,
    dwMin: 0,
    dwMax: 1,
};
pub static c_String: SHPOLICY_CONSTRAINT = SHPOLICY_CONSTRAINT {
    wFlags: SRRF_RT_REG_SZ as WORD,
    wMinSize: core::mem::size_of::<WCHAR>() as WORD,
    dwMin: 0,
    dwMax: 0,
};
pub static c_TriValue: SHPOLICY_CONSTRAINT = SHPOLICY_CONSTRAINT {
    wFlags: SRRF_RT_DWORD as WORD,
    wMinSize: core::mem::size_of::<DWORD>() as WORD,
    dwMin: 1,
    dwMax: 3,
};
pub static c_Special: SHPOLICY_CONSTRAINT = SHPOLICY_CONSTRAINT {
    wFlags: SRRF_RT_DWORD as WORD,
    wMinSize: core::mem::size_of::<DWORD>() as WORD,
    dwMin: 0x1806,
    dwMax: 0x1808,
};

// Wide-string literals (null-terminated UTF-16).
pub static WS_Explorer: [u16; 9] = [b'E' as u16, b'x' as u16, b'p' as u16, b'l' as u16, b'o' as u16, b'r' as u16, b'e' as u16, b'r' as u16, 0];
pub static WS_Attachments: [u16; 12] = [b'A' as u16, b't' as u16, b't' as u16, b'a' as u16, b'c' as u16, b'h' as u16, b'm' as u16, b'e' as u16, b'n' as u16, b't' as u16, b's' as u16, 0];
pub static WS_Associations: [u16; 13] = [b'A' as u16, b's' as u16, b's' as u16, b'o' as u16, b'c' as u16, b'i' as u16, b'a' as u16, b't' as u16, b'i' as u16, b'o' as u16, b'n' as u16, b's' as u16, 0];
pub static WS_UsePathEnvVarForCommandTemplates: [u16; 33] = [
    b'U' as u16, b's' as u16, b'e' as u16, b'P' as u16, b'a' as u16, b't' as u16, b'h' as u16,
    b'E' as u16, b'n' as u16, b'v' as u16, b'V' as u16, b'a' as u16, b'r' as u16,
    b'F' as u16, b'o' as u16, b'r' as u16, b'C' as u16, b'o' as u16, b'm' as u16, b'm' as u16,
    b'a' as u16, b'n' as u16, b'd' as u16, b'T' as u16, b'e' as u16, b'm' as u16, b'p' as u16,
    b'l' as u16, b'a' as u16, b't' as u16, b'e' as u16, b's' as u16, 0,
];
pub static WS_ScanWithAntiVirus: [u16; 18] = [b'S' as u16, b'c' as u16, b'a' as u16, b'n' as u16, b'W' as u16, b'i' as u16, b't' as u16, b'h' as u16, b'A' as u16, b'n' as u16, b't' as u16, b'i' as u16, b'V' as u16, b'i' as u16, b'r' as u16, b'u' as u16, b's' as u16, 0];
pub static WS_SaveZoneInformation: [u16; 20] = [b'S' as u16, b'a' as u16, b'v' as u16, b'e' as u16, b'Z' as u16, b'o' as u16, b'n' as u16, b'e' as u16, b'I' as u16, b'n' as u16, b'f' as u16, b'o' as u16, b'r' as u16, b'm' as u16, b'a' as u16, b't' as u16, b'i' as u16, b'o' as u16, b'n' as u16, 0];
pub static WS_UseTrustedHandlers: [u16; 19] = [b'U' as u16, b's' as u16, b'e' as u16, b'T' as u16, b'r' as u16, b'u' as u16, b's' as u16, b't' as u16, b'e' as u16, b'd' as u16, b'H' as u16, b'a' as u16, b'n' as u16, b'd' as u16, b'l' as u16, b'e' as u16, b'r' as u16, b's' as u16, 0];
pub static WS_HideZoneInfoOnProperties: [u16; 25] = [b'H' as u16, b'i' as u16, b'd' as u16, b'e' as u16, b'Z' as u16, b'o' as u16, b'n' as u16, b'e' as u16, b'I' as u16, b'n' as u16, b'f' as u16, b'o' as u16, b'O' as u16, b'n' as u16, b'P' as u16, b'r' as u16, b'o' as u16, b'p' as u16, b'e' as u16, b'r' as u16, b't' as u16, b'i' as u16, b'e' as u16, b's' as u16, 0];
pub static WS_DefaultFileTypeRisk: [u16; 20] = [b'D' as u16, b'e' as u16, b'f' as u16, b'a' as u16, b'u' as u16, b'l' as u16, b't' as u16, b'F' as u16, b'i' as u16, b'l' as u16, b'e' as u16, b'T' as u16, b'y' as u16, b'p' as u16, b'e' as u16, b'R' as u16, b'i' as u16, b's' as u16, b'k' as u16, 0];
pub static WS_HighRiskFileTypes: [u16; 18] = [b'H' as u16, b'i' as u16, b'g' as u16, b'h' as u16, b'R' as u16, b'i' as u16, b's' as u16, b'k' as u16, b'F' as u16, b'i' as u16, b'l' as u16, b'e' as u16, b'T' as u16, b'y' as u16, b'p' as u16, b'e' as u16, b's' as u16, 0];
pub static WS_ModRiskFileTypes: [u16; 17] = [b'M' as u16, b'o' as u16, b'd' as u16, b'R' as u16, b'i' as u16, b's' as u16, b'k' as u16, b'F' as u16, b'i' as u16, b'l' as u16, b'e' as u16, b'T' as u16, b'y' as u16, b'p' as u16, b'e' as u16, b's' as u16, 0];
pub static WS_LowRiskFileTypes: [u16; 17] = [b'L' as u16, b'o' as u16, b'w' as u16, b'R' as u16, b'i' as u16, b's' as u16, b'k' as u16, b'F' as u16, b'i' as u16, b'l' as u16, b'e' as u16, b'T' as u16, b'y' as u16, b'p' as u16, b'e' as u16, b's' as u16, 0];
pub static WS_PreXPSP2ShellProtocolBehavior: [u16; 30] = [b'P' as u16, b'r' as u16, b'e' as u16, b'X' as u16, b'P' as u16, b'S' as u16, b'P' as u16, b'2' as u16, b'S' as u16, b'h' as u16, b'e' as u16, b'l' as u16, b'l' as u16, b'P' as u16, b'r' as u16, b'o' as u16, b't' as u16, b'o' as u16, b'c' as u16, b'o' as u16, b'l' as u16, b'B' as u16, b'e' as u16, b'h' as u16, b'a' as u16, b'v' as u16, b'i' as u16, b'o' as u16, b'r' as u16, 0];
pub static WS_CompareJunctionness: [u16; 20] = [b'C' as u16, b'o' as u16, b'm' as u16, b'p' as u16, b'a' as u16, b'r' as u16, b'e' as u16, b'J' as u16, b'u' as u16, b'n' as u16, b'c' as u16, b't' as u16, b'i' as u16, b'o' as u16, b'n' as u16, b'n' as u16, b'e' as u16, b's' as u16, b's' as u16, 0];

pub static g_PolicyItems: [SHPOLICY_ITEM; 11] = [
    SHPOLICY_ITEM { rpolid: &raw const POLID_UsePathEnvVarForCommandTemplates, pszKeyName: WS_Explorer.as_ptr(), pszValueName: WS_UsePathEnvVarForCommandTemplates.as_ptr(), pConstraint: &c_Bool as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_ScanWithAntiVirus, pszKeyName: WS_Attachments.as_ptr(), pszValueName: WS_ScanWithAntiVirus.as_ptr(), pConstraint: &c_TriValue as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_SaveZoneInformation, pszKeyName: WS_Attachments.as_ptr(), pszValueName: WS_SaveZoneInformation.as_ptr(), pConstraint: &c_TriValue as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_UseTrustedHandlers, pszKeyName: WS_Attachments.as_ptr(), pszValueName: WS_UseTrustedHandlers.as_ptr(), pConstraint: &c_TriValue as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_HideZoneInfoOnProperties, pszKeyName: WS_Attachments.as_ptr(), pszValueName: WS_HideZoneInfoOnProperties.as_ptr(), pConstraint: &c_Bool as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_DefaultFileTypeRisk, pszKeyName: WS_Associations.as_ptr(), pszValueName: WS_DefaultFileTypeRisk.as_ptr(), pConstraint: &c_Special as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_HighRiskFileTypes, pszKeyName: WS_Associations.as_ptr(), pszValueName: WS_HighRiskFileTypes.as_ptr(), pConstraint: &c_String as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_ModRiskFileTypes, pszKeyName: WS_Associations.as_ptr(), pszValueName: WS_ModRiskFileTypes.as_ptr(), pConstraint: &c_String as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_LowRiskFileTypes, pszKeyName: WS_Associations.as_ptr(), pszValueName: WS_LowRiskFileTypes.as_ptr(), pConstraint: &c_String as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_PreXPSP2ShellProtocolBehavior, pszKeyName: WS_Explorer.as_ptr(), pszValueName: WS_PreXPSP2ShellProtocolBehavior.as_ptr(), pConstraint: &c_Bool as *const SHPOLICY_CONSTRAINT },
    SHPOLICY_ITEM { rpolid: &raw const POLID_CompareJunctionness, pszKeyName: WS_Explorer.as_ptr(), pszValueName: WS_CompareJunctionness.as_ptr(), pConstraint: &c_Bool as *const SHPOLICY_CONSTRAINT },
];

pub static mut g_pPolicyCache: *mut CPolicyCache = core::ptr::null_mut();
pub static mut g_csPolicyLock: CRITICAL_SECTION = unsafe { core::mem::zeroed() };















unsafe extern "C" fn SHPolicyCache_Create() -> BOOL {
    if !g_pPolicyCache.is_null() {
        return (TRUE) as BOOL;
    }

    let mut pCache: *mut CPolicyCache = CPolicyCache__new_0();
    if pCache.is_null() {
        return (FALSE) as BOOL;
    }

    if (*pCache).Initialize(
        core::ptr::addr_of!(g_PolicyItems) as *const SHPOLICY_ITEM,
        _countof!(g_PolicyItems),
    ) == 0
    {
        CPolicyCache__delete(pCache);
        return (FALSE) as BOOL;
    }

    g_pPolicyCache = pCache;
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn SHPolicyCache_DllProcessAttach() {
    InitializeCriticalSection(core::ptr::addr_of_mut!(g_csPolicyLock));
}
#[no_mangle]
pub unsafe extern "C" fn SHPolicyCache_DllProcessDetach() {
    let mut pCache: *mut CPolicyCache;

    EnterCriticalSection(core::ptr::addr_of_mut!(g_csPolicyLock));
    pCache = g_pPolicyCache;
    g_pPolicyCache = core::ptr::null_mut();
    LeaveCriticalSection(core::ptr::addr_of_mut!(g_csPolicyLock));

    CPolicyCache__delete(pCache);
    DeleteCriticalSection(core::ptr::addr_of_mut!(g_csPolicyLock));
}

#[no_mangle]
pub unsafe extern "system" fn SHWindowsPolicyGetValue(rpolid: *const GUID, pvValue: *mut core::ffi::c_void, pcbValue: PDWORD) -> HRESULT {
    let mut hr: HRESULT = E_FAIL;

    EnterCriticalSection(core::ptr::addr_of_mut!(g_csPolicyLock));
    if SHPolicyCache_Create() != 0 {
        hr = (*g_pPolicyCache).GetValue(&*(rpolid), pvValue, pcbValue);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(g_csPolicyLock));
    return hr;
}

impl tagSHPOLICY_RESULT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl tagSHPOLICY_CONSTRAINT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl tagSHPOLICY_ITEM {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CPolicyCache {
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        LocalFree(((*this_).m_pResults).cast());

        if !(*this_).m_hGlobalCounter.is_null() {
            CloseHandle((*this_).m_hGlobalCounter);
        }
    }
    pub unsafe fn Initialize(&mut self, pItems: *const SHPOLICY_ITEM, cItems: UINT) -> BOOL {
        let this_: *mut Self = self;
            (*this_).m_nCounterValue = (MINLONG) as i32;
            (*this_).m_pszRootKey = CPP_COM_WSTR_D4E75AE8C989.as_ptr();
            (*this_).m_pItems = pItems;
            (*this_).m_cItems = cItems;
            (*this_).m_pResults = LocalAlloc(LPTR, (cItems as usize * core::mem::size_of::<SHPOLICY_RESULT>()) as SIZE_T) as PSHPOLICY_RESULT;
            if (*this_).m_pResults.is_null() {
                return (FALSE) as BOOL;
            }
            (*this_).m_hGlobalCounter = SHGlobalCounterCreate(&GUID_Restrictions);
            if (*this_).m_hGlobalCounter.is_null() {
                LocalFree((*this_).m_pResults as *mut core::ffi::c_void);
                (*this_).m_pResults = core::ptr::null_mut();
                return (FALSE) as BOOL;
            }
            return (TRUE) as BOOL;
    }
    pub unsafe fn GetValue(&mut self, rpolid: &GUID, pvValue: PVOID, pcbValue: PDWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_)._ValidateCachedResults();

        if (*this_).m_cItems == 0 {
            return E_UNEXPECTED;
        }

        let mut iItem: UINT = 0;
        while iItem < (*this_).m_cItems {
            if IsEqualGUID!((*(*this_).m_pItems.add(iItem as usize)).rpolid, rpolid) != false {
                break;
            }
            iItem += 1;
        }

        if iItem >= (*this_).m_cItems {
            return E_UNEXPECTED;
        }

        let pItem: *const SHPOLICY_ITEM = (*this_).m_pItems.add(iItem as usize);
        let pResult: PSHPOLICY_RESULT = (*this_).m_pResults.add(iItem as usize);

        if (*pResult).state == POLICY_STATE_NOT_FOUND {
            return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
        }

        // Use caching only when dealing with DWORD value
        if !pvValue.is_null() && !pcbValue.is_null() && *pcbValue == core::mem::size_of::<DWORD>() as DWORD && (*pResult).state == POLICY_STATE_CACHED {
            *(pvValue as PDWORD) = (*pResult).dwValue;
            return S_OK;
        }

        let hr: HRESULT = (*this_)._GetValue((*pItem).pszKeyName, (*pItem).pszValueName, (*pItem).pConstraint, core::ptr::null_mut(), pvValue, pcbValue);
        if hr == HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND) {
            (*pResult).state = POLICY_STATE_NOT_FOUND;
        } else if (hr >= 0) && !pvValue.is_null() {
            CPolicyCache::_CacheResult((*pItem).pConstraint, pvValue, pcbValue, pResult);
        }

        return hr;
    }
    pub unsafe fn _ValidateCachedResults(&mut self) {
        let this_: *mut Self = self;
        let Value: LONG = SHGlobalCounterGetValue((*this_).m_hGlobalCounter);
        if (*this_).m_nCounterValue != Value {
            (*this_).m_nCounterValue = Value;
            ZeroMemory!((*this_).m_pResults as *mut core::ffi::c_void, (*this_).m_cItems as usize * core::mem::size_of::<SHPOLICY_RESULT>());
        }
    }
    pub unsafe fn _GetValue(&mut self, pszSubKey: LPCWSTR, pszValueName: LPCWSTR, pConstraint: *const SHPOLICY_CONSTRAINT, pdwType: PDWORD, pvData: PVOID, pcbData: PDWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut szFullKey = CStringW::from_ptr((*this_).m_pszRootKey);
        szFullKey += CPP_COM_WSTR_B7FC02907B1F.as_ptr();
        szFullKey += pszSubKey;

        let cbDataSaved: DWORD = if !pcbData.is_null() { *pcbData } else { 0 };
        let wFlags: WORD = (*pConstraint).wFlags;

        let mut error: LSTATUS = RegGetValueW(HKEY_LOCAL_MACHINE, szFullKey.GetString(), pszValueName, wFlags as DWORD, pdwType, pvData, pcbData);
        if error == (ERROR_FILE_NOT_FOUND as LSTATUS) {
            if !pcbData.is_null() {
                *pcbData = cbDataSaved;
            }
            error = RegGetValueW(HKEY_CURRENT_USER, szFullKey.GetString(), pszValueName, wFlags as DWORD, pdwType, pvData, pcbData);
        }

        if error != 0 {
            return HRESULT_FROM_WIN32!(error);
        }

        if pvData.is_null() {
            return S_OK;
        }

        if (*pConstraint).wFlags == (SRRF_RT_DWORD as WORD) && ((*pConstraint).wMinSize as usize) == core::mem::size_of::<DWORD>() {
            let dwValue: DWORD = *(pvData as PDWORD);
            if dwValue < (*pConstraint).dwMin || (*pConstraint).dwMax < dwValue {
                return E_DATATYPE_MISMATCH;
            }
        }

        S_OK
    }
    pub unsafe fn _CacheResult(pConstraint: *const SHPOLICY_CONSTRAINT, pvValue: PVOID, pcbValue: PDWORD, pResult: PSHPOLICY_RESULT) {
        UNREFERENCED_PARAMETER!(pcbValue); // Reserved for future use

        // Use caching only when dealing with DWORD value
        if (*pConstraint).wFlags == (SRRF_RT_DWORD as WORD) {
            (*pResult).dwValue = *(pvValue as PDWORD);
            (*pResult).state = POLICY_STATE_CACHED;
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
