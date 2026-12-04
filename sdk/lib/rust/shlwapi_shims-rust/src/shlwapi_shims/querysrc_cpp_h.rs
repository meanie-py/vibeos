use crate::prelude::*;
use core::ffi::c_void;

const IID_IEnumString: IID = GUID { Data1: 0x00000101, Data2: 0x0000, Data3: 0x0000, Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };







































unsafe extern "C" fn SHAllocBlob(cbData: ULONG, pbData: *const BYTE, ppBlob: *mut *mut FLAGGED_BYTE_BLOB) -> HRESULT {
    let mut pBlob: *mut FLAGGED_BYTE_BLOB = CoTaskMemAlloc((core::mem::size_of::<FLAGGED_BYTE_BLOB>() + (cbData) as usize) as SIZE_T) as *mut FLAGGED_BYTE_BLOB;
    if pBlob.is_null() {
        return E_OUTOFMEMORY;
    }

    (*pBlob).clSize = cbData;
    if !pbData.is_null() {
        CopyMemory!(core::ptr::addr_of_mut!((*pBlob).abData) as *mut BYTE, pbData, cbData as usize);
    }

    *ppBlob = pBlob as *mut FLAGGED_BYTE_BLOB;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn QuerySourceCreateFromKey(hKey: HKEY, lpSubKey: PCWSTR, bCreate: BOOL, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    let pRS: *mut CRegistrySource = CRegistrySource__new_0();
    if pRS.is_null() {
        return E_OUTOFMEMORY;
    }

    let mut hr: HRESULT = (*pRS).Init(hKey, lpSubKey, bCreate);
    if hr >= 0 {
        hr = (*pRS).QueryInterface(riid, ppv);
    }

    (*pRS).Release();
    return hr;
}

impl CRegistryEnumBase {
    pub unsafe fn _Next(&mut self, ppwsz: *mut PWSTR) -> BOOL {
        let this_: *mut Self = self;
        return ((*this_)._RegNext((*this_).m_dwIndex) != 0 && (SHStrDupW((*this_).m_pszName, ppwsz) >= 0)) as BOOL;
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_pszName.is_null() && (*this_).m_pszName != (*this_).m_szBuf.as_mut_ptr() {
            LocalFree((*this_).m_pszName as *mut core::ffi::c_void);
        }
        if !(*this_).m_pSource.is_null() {
            (*(*this_).m_pSource).Release();
        }
    }
    pub unsafe fn Init(&mut self, hKey: HKEY, pSource: *mut CRegistrySource) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_hKey = hKey;
        (*this_).m_pSource = pSource;
        (*(*this_).m_pSource).AddRef();
        (*this_).m_cchNameMax = (*this_)._MaxLen();
        if (*this_).m_cchNameMax > (_countof!((*this_).m_szBuf) as DWORD) {
            (*this_).m_pszName = LocalAlloc(LPTR, (((*this_).m_cchNameMax as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as PWSTR;
        } else {
            (*this_).m_cchNameMax = _countof!((*this_).m_szBuf) as DWORD;
            (*this_).m_pszName = (*this_).m_szBuf.as_mut_ptr();
        }
        if !(*this_).m_pszName.is_null() {
            S_OK
        } else {
            E_OUTOFMEMORY
        }
    }
    pub unsafe fn QueryInterface(&mut self, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppv.is_null() {
            return E_POINTER;
        }

        if IsEqualGUID!(&(*riid), &(IID_IEnumString)) {
            *ppv = core::ptr::addr_of_mut!((*this_).__base0) as *mut core::ffi::c_void;
            (*this_).AddRef();
            return S_OK;
        }
        return E_NOINTERFACE;
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_cRefs))) as u32
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_cRefs));
        if refs == 0 {
            CRegistryEnumBase__delete(this_);
        }
        return refs as ULONG;
    }
    pub unsafe fn Next(&mut self, celt: ULONG, rgelt: *mut LPWSTR, pceltFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if rgelt.is_null() || (celt > 1 && pceltFetched.is_null()) {
            return E_INVALIDARG;
        }

        let mut cFetched: ULONG = 0;

        while cFetched < celt {
            if (*this_)._Next(rgelt.add(cFetched as usize)) == 0 {
                break;
            }
            (*this_).m_dwIndex = (*this_).m_dwIndex.wrapping_add(1);
            cFetched = cFetched.wrapping_add(1);
        }

        if !pceltFetched.is_null() {
            *pceltFetched = cFetched;
        }

        return if cFetched == celt { S_OK } else { S_FALSE };
    }
    pub unsafe fn Skip(&mut self, celt: ULONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_dwIndex = 0;
        return S_OK;
    }
    pub unsafe fn Clone(&mut self, ppenum: *mut *mut IEnumString,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_cRefs = 1;
        (*this_).m_dwIndex = 0;
        (*this_).m_pSource = core::ptr::null_mut();
        (*this_).m_hKey = core::ptr::null_mut();
        (*this_).m_pszName = core::ptr::null_mut();
        (*this_).m_szBuf = [0; 64];
        (*this_).m_cchNameMax = 0;
    }
}

impl CRegistryEnumValues {
    pub unsafe fn _RegNext__body(&mut self, dwIndex: DWORD) -> BOOL {
        let this_: *mut Self = self;
        let mut cchValueNameMax: DWORD = (*this_).__base0.m_cchNameMax;
        return (RegEnumValueW((*this_).__base0.m_hKey, dwIndex, (*this_).__base0.m_pszName, core::ptr::addr_of_mut!(cchValueNameMax), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) == (ERROR_SUCCESS as i32)) as BOOL;
    }
    pub unsafe fn _MaxLen__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        let mut cchValueNameMax: DWORD = 0;
        RegQueryInfoKeyW((*this_).__base0.m_hKey, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(cchValueNameMax),
                         core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
        return cchValueNameMax + 1; // Including NUL
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
    }
}

impl CRegistryEnumKeys {
    pub unsafe fn _RegNext__body(&mut self, dwIndex: DWORD) -> BOOL {
        let this_: *mut Self = self;
        return (RegEnumKeyW((*this_).__base0.m_hKey, dwIndex, (*this_).__base0.m_pszName, (*this_).__base0.m_cchNameMax) == (ERROR_SUCCESS as i32)) as BOOL;
    }
    pub unsafe fn _MaxLen__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        let mut cchKeyNameMax: DWORD = 0;
        RegQueryInfoKeyW((*this_).__base0.m_hKey, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(cchKeyNameMax), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(),
                         core::ptr::null_mut(), core::ptr::null_mut());
        return cchKeyNameMax + 1; // Including NUL
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
    }
}

impl CRegistrySource {
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hKey.is_null() {
            RegCloseKey((*this_).m_hKey);
        }
    }
    pub unsafe fn Init(&mut self, hKey: HKEY, pszSubKey: PCWSTR, bCreate: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut error: LSTATUS;
        if bCreate != 0 {
            error = RegCreateKeyExW(hKey, pszSubKey, 0, core::ptr::null_mut(), 0, MAXIMUM_ALLOWED, core::ptr::null_mut(), core::ptr::addr_of_mut!((*this_).m_hKey), core::ptr::null_mut());
        } else {
            error = RegOpenKeyExW(hKey, pszSubKey, 0, MAXIMUM_ALLOWED, core::ptr::addr_of_mut!((*this_).m_hKey));
        }

        return if error != 0 { HRESULT_FROM_WIN32!(error) } else { S_OK };
    }
    pub unsafe fn QueryInterface(&mut self, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvObject.is_null() {
            return E_POINTER;
        }

        if IsEqualGUID!(&((*riid)), &(IID_IUnknown)) {
            *ppvObject = core::ptr::addr_of_mut!((*this_).__base0) as *mut core::ffi::c_void;
            (*this_).AddRef();
            return S_OK;
        }

        if CRegistrySource_ExposeFeature::<0x0501>() /* _WIN32_WINNT_WINXP */ {
            if IsEqualGUID!(&((*riid)), &(IID_IQuerySourceOld)) {
                *ppvObject = core::ptr::addr_of_mut!((*this_).__base0) as *mut core::ffi::c_void;
                (*this_).AddRef();
                return S_OK;
            }

            if IsEqualGUID!(&((*riid)), &(IID_IObjectWithRegistryKeyOld)) {
                *ppvObject = core::ptr::addr_of_mut!((*this_).__base2) as *mut core::ffi::c_void;
                (*this_).AddRef();
                return S_OK;
            }
        }

        if CRegistrySource_ExposeFeature::<0x0600>() /* _WIN32_WINNT_VISTA */ {
            if IsEqualGUID!(&((*riid)), &(IID_IQuerySource)) {
                *ppvObject = core::ptr::addr_of_mut!((*this_).__base1) as *mut core::ffi::c_void;
                (*this_).AddRef();
                return S_OK;
            }

            if IsEqualGUID!(&((*riid)), &(IID_IObjectWithRegistryKey)) {
                *ppvObject = core::ptr::addr_of_mut!((*this_).__base3) as *mut core::ffi::c_void;
                (*this_).AddRef();
                return S_OK;
            }
        }

        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_cRefs))) as ULONG;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_cRefs));
        if refs == 0 {
            CRegistrySource__delete(this_);
        }
        return refs as ULONG;
    }
    pub unsafe fn EnumValues(&mut self, ppEnum: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        let mut pEnum: *mut CRegistryEnumValues = CRegistryEnumValues__new_0();
        if pEnum.is_null() {
            return E_OUTOFMEMORY;
        }
        let mut hr: HRESULT = (*pEnum).__base0.Init((*this_).m_hKey, this_);
        if hr < 0 {
            (*pEnum).__base0.Release();
            pEnum = core::ptr::null_mut();
        }
        *ppEnum = core::ptr::addr_of_mut!((*pEnum).__base0.__base0) as *mut IEnumString;
        return if !pEnum.is_null() { S_OK } else { E_OUTOFMEMORY };
    }
    pub unsafe fn EnumSources(&mut self, ppEnum: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        let mut pEnum: *mut CRegistryEnumKeys = CRegistryEnumKeys__new_0();
        if pEnum.is_null() {
            return E_OUTOFMEMORY;
        }
        let mut hr: HRESULT = (*pEnum).__base0.Init((*this_).m_hKey, this_);
        if hr < 0 {
            (*pEnum).__base0.Release();
            pEnum = core::ptr::null_mut();
        }
        *ppEnum = core::ptr::addr_of_mut!((*pEnum).__base0.__base0) as *mut IEnumString;
        return if !pEnum.is_null() { S_OK } else { E_OUTOFMEMORY };
    }
    pub unsafe fn QueryValueString(&mut self, keyName: PCWSTR, valueName: PCWSTR, ppszValue: *mut PWSTR) -> HRESULT {
        let this_: *mut Self = self;
        *ppszValue = core::ptr::null_mut();

        let mut szData = [0u16; 128];
        let mut dwType: DWORD = REG_NONE;
        let mut cbData: DWORD = core::mem::size_of_val(&szData) as DWORD;
        let mut error: LSTATUS = (SHGetValueW((*this_).m_hKey, keyName, valueName, &mut dwType as *mut DWORD, (szData.as_mut_ptr()).cast(), &mut cbData as *mut DWORD)) as i32;
        if error == (ERROR_SUCCESS as LSTATUS) {
            if dwType != REG_SZ {
                return E_DATATYPE_MISMATCH;
            }
            if valueName.is_null() && szData[0 as usize] == 0 {
                return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
            }
            return SHStrDupW(szData.as_ptr(), ppszValue);
        }

        if error != (ERROR_MORE_DATA as LSTATUS) {
            return if error != 0 { HRESULT_FROM_WIN32!(error) } else { S_OK };
        }

        *ppszValue = CoTaskMemAlloc((cbData) as SIZE_T) as PWSTR;
        if (*ppszValue).is_null() {
            return E_OUTOFMEMORY;
        }

        let mut hr: HRESULT = S_OK;
        error = (SHGetValueW((*this_).m_hKey, keyName, valueName, &mut dwType as *mut DWORD, (*ppszValue).cast(), &mut cbData as *mut DWORD)) as i32;
        if error != 0 {
            CoTaskMemFree(*ppszValue as LPVOID);
            *ppszValue = core::ptr::null_mut();
            hr = HRESULT_FROM_WIN32!(error);
        }

        if (hr >= 0) && dwType != REG_SZ {
            CoTaskMemFree(*ppszValue as LPVOID);
            *ppszValue = core::ptr::null_mut();
            hr = E_DATATYPE_MISMATCH;
        }

        return hr;
    }
    pub unsafe fn QueryValueDword(&mut self, keyName: PCWSTR, valueName: PCWSTR, pdwValue: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut dwType: DWORD = 0;
        let mut cbValue: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        let error: LSTATUS = (SHGetValueW((*this_).m_hKey, keyName, valueName, core::ptr::addr_of_mut!(dwType), pdwValue as LPVOID, core::ptr::addr_of_mut!(cbValue))) as i32;
        if error != 0 {
            return HRESULT_FROM_WIN32!(error);
        }
        if dwType != REG_DWORD {
            return E_DATATYPE_MISMATCH;
        }
        return S_OK;
    }
    pub unsafe fn QueryValueExists(&mut self, keyName: PCWSTR, valueName: PCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let error: LSTATUS = (SHGetValueW((*this_).m_hKey, keyName, valueName, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut())) as i32;
        if error != 0 {
            return HRESULT_FROM_WIN32!(error);
        }
        return S_OK;
    }
    pub unsafe fn QueryValueDirect(&mut self, keyName: PCWSTR, valueName: PCWSTR, ppBlob: *mut *mut FLAGGED_BYTE_BLOB) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = E_FAIL;
        let mut hKey: HKEY = (*this_).m_hKey;
        let mut dwType: DWORD = REG_NONE;
        let mut cbData: DWORD = 256;
        let mut abData: [BYTE; 256] = [0u8; 256];

        *ppBlob = core::ptr::null_mut();

        if !keyName.is_null() && *keyName != 0 &&
            RegOpenKeyExW((*this_).m_hKey, keyName, 0, KEY_READ, core::ptr::addr_of_mut!(hKey)) != (ERROR_SUCCESS as i32)
        {
            return E_FAIL;
        }

        let mut error: LSTATUS = RegQueryValueExW(hKey, valueName, core::ptr::null_mut(), core::ptr::addr_of_mut!(dwType), core::ptr::addr_of_mut!(abData) as *mut BYTE, core::ptr::addr_of_mut!(cbData));
        if error == (ERROR_SUCCESS as LSTATUS)
        {
            hr = SHAllocBlob(cbData, core::ptr::addr_of_mut!(abData) as *const BYTE, ppBlob);
        }
        else if error == (ERROR_MORE_DATA as LSTATUS)
        {
            hr = SHAllocBlob(cbData, core::ptr::null(), ppBlob);
            if hr >= 0
            {
                error = RegQueryValueExW(hKey, valueName, core::ptr::null_mut(), core::ptr::addr_of_mut!(dwType), core::ptr::addr_of_mut!((**ppBlob).abData) as *mut BYTE, core::ptr::addr_of_mut!(cbData));
                if error != (ERROR_SUCCESS as LSTATUS)
                {
                    CoTaskMemFree(*ppBlob as *mut core::ffi::c_void);
                    *ppBlob = core::ptr::null_mut();
                    hr = if error != 0 { HRESULT_FROM_WIN32!(error) } else { S_OK };
                }
            }
        }
        else
        {
            hr = HRESULT_FROM_WIN32!(error);
        }

        if hKey != (*this_).m_hKey
        {
            RegCloseKey(hKey);
        }

        if hr >= 0
        {
            (**ppBlob).fFlags = dwType;
        }

        hr
    }
    pub unsafe fn OpenSource__0(&mut self, keyName: PCWSTR, bCreate: BOOL, ppSource: *mut *mut IQuerySourceOld) -> HRESULT {
        let this_: *mut Self = self;
        return QuerySourceCreateFromKey((*this_).m_hKey, keyName, bCreate, &IID_IQuerySourceOld, ppSource as *mut PVOID);
    }
    pub unsafe fn SetValueDirect(&mut self, keyName: PCWSTR, valueName: PCWSTR, dwType: DWORD, cbData: DWORD, pvData: LPCVOID) -> HRESULT {
        let this_: *mut Self = self;
        let error: LSTATUS = (SHSetValueW((*this_).m_hKey, keyName, valueName, dwType, pvData, cbData)) as i32;
        if error != 0 {
            return HRESULT_FROM_WIN32!(error);
        }
        return S_OK;
    }
    pub unsafe fn QueryValueGuid(&mut self, keyName: PCWSTR, valueName: PCWSTR, guid: *mut GUID) -> HRESULT {
        let this_: *mut Self = self;
        let mut str: PWSTR = core::ptr::null_mut();
        let mut hr: HRESULT = (*this_).QueryValueString(keyName, valueName, core::ptr::addr_of_mut!(str));
        if hr < 0 {
            return hr;
        }
        hr = if !guid.is_null() {
            if GUIDFromStringW(str, guid) != 0 { S_OK } else { E_DATATYPE_MISMATCH }
        } else {
            E_INVALIDARG
        };
        CoTaskMemFree(str as *mut core::ffi::c_void);
        return hr;
    }
    pub unsafe fn OpenSource__1(&mut self, keyName: PCWSTR, ppSource: *mut *mut IQuerySource) -> HRESULT {
        let this_: *mut Self = self;
        return QuerySourceCreateFromKey((*this_).m_hKey, keyName, (TRUE) as BOOL, &IID_IQuerySource, ppSource as *mut *mut core::ffi::c_void);
    }
    pub unsafe fn SetKey(&mut self, hKey: HKEY) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).m_hKey.is_null() {
            return E_UNEXPECTED;
        }

        (*this_).m_hKey = SHRegDuplicateHKey(hKey);
        if !(*this_).m_hKey.is_null() { S_OK } else { E_UNEXPECTED }
    }
    pub unsafe fn GetKey__0(&mut self, phKey: *mut HKEY) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_hKey.is_null() {
            return E_UNEXPECTED;
        }

        *phKey = SHRegDuplicateHKey((*this_).m_hKey);
        if (*phKey).is_null() {
            return E_UNEXPECTED;
        }

        return S_OK;
    }
    pub unsafe fn GetKey__1(&mut self, samDesired: REGSAM, phKey: *mut HKEY) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_hKey.is_null() || (*phKey).is_null() {
            return E_UNEXPECTED;
        }

        let err: LONG = RegOpenKeyExW((*this_).m_hKey, core::ptr::null_mut(), 0, samDesired, phKey);
        return HRESULT_FROM_WIN32!(err);
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_cRefs = 1;
        (*this_).m_hKey = core::ptr::null_mut();
    }
}

/// querysrc.cpp's `template<WORD Ver> static bool CRegistrySource::ExposeFeature()`, by hand:
/// cppapp renders no member template. Which of the XP (IQuerySourceOld) and Vista
/// (IQuerySource) interface sets QueryInterface exposes. evalcmd.h pins
/// SHELL32_CAssocElement_Version to _WIN32_WINNT_WINXP (its Vista arm is `#if /*TODO*/0`).
pub unsafe fn CRegistrySource_ExposeFeature<const VER: WORD>() -> bool {
    const _WIN32_WINNT_VISTA: WORD = 0x0600;
    const SHELL32_CAssocElement_Version: WORD = 0x0501;
    if VER >= _WIN32_WINNT_VISTA && SHELL32_CAssocElement_Version >= _WIN32_WINNT_VISTA {
        return true;
    }
    if VER < _WIN32_WINNT_VISTA && SHELL32_CAssocElement_Version < _WIN32_WINNT_VISTA {
        return true;
    }

    let packed: DWORD = GetVersion();
    // MAKEWORD(HIBYTE(packed), LOBYTE(packed)): GetVersion's low word is major | minor << 8.
    let W32Nt: WORD = (((packed >> 8) & 0xFF) | ((packed & 0xFF) << 8)) as WORD;
    if VER >= _WIN32_WINNT_VISTA {
        return W32Nt >= _WIN32_WINNT_VISTA;
    }
    // The C's `#else` arm: "FIXME: The apitest currently only uses the NT5 interface".
    VER < _WIN32_WINNT_VISTA
}
