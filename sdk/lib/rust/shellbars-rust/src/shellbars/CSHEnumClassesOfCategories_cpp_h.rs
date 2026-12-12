use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_714123A8AF14: [WCHAR; 9] = [0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_B1584BCB4A27: [WCHAR; 5] = [0x0045, 0x006E, 0x0075, 0x006D, 0x0000];

use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn SHEnumClassesOfCategories(cImplemented: ULONG, pImplemented: *mut CATID, cRequired: ULONG, pRequired: *mut CATID, out: *mut *mut IEnumGUID) -> HRESULT {
    let hr: HRESULT;

    if out.is_null() {
        return E_INVALIDARG;
    }
    // IID_PPV_ARG(IEnumGUID, out): riid = IID_IEnumGUID, ppv = out
    hr = ShellObjectCreatorInit!(CSHEnumClassesOfCategories, [cImplemented, pImplemented, cRequired, pRequired], &IID_IEnumGUID, out as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }
    return S_OK;
}

impl categoryCacheHeader {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CComCatCachedCategory {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).fLocalDsa = DSA_Create(core::mem::size_of::<GUID>() as i32, 5);
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        DSA_Destroy((*this_).fLocalDsa);
    }
    pub unsafe fn WriteCacheToDSA(&mut self, pDest: HDSA) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: i32 = 0;
        while i < DSA_GetItemCount!((*this_).fLocalDsa) {
            if DSA_InsertItem(pDest, (DSA_APPEND as i32), DSA_GetItemPtr((*this_).fLocalDsa, i)) == DSA_ERR {
                return E_OUTOFMEMORY;
            }
            i += 1;
        }
        return S_OK;
    }
    pub unsafe fn Initialize(&mut self, catID: &mut CATID, reloadCache: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;

        (*this_).fCategory = *catID;
        if reloadCache != 0 || (*this_).LoadFromRegistry() == 0 {
            hr = (*this_).LoadFromComCatMgr();
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }

            hr = (*this_).CacheDSA();
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        }
        return S_OK;
    }
    pub unsafe fn LoadFromRegistry(&mut self) -> BOOL {
        let this_: *mut Self = self;
        let mut bufKey: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut guidStr: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut dataSize: DWORD;
        let mut i: DWORD;
        let mut buffer: CHeapPtr<CATCACHEHDR> = CHeapPtr::new();
        let mut guidArray: *mut GUID;

        if (*this_).fLocalDsa.is_null() {
            return (FALSE) as BOOL;
        }

        dataSize = 0;
        if StringFromGUID2(core::ptr::addr_of_mut!((*this_).fCategory), guidStr.as_mut_ptr(), (MAX_PATH) as INT) == 0 {
            return (FALSE) as BOOL;
        }

        wsprintf(bufKey.as_mut_ptr(), CPP_COM_WSTR_714123A8AF14.as_ptr(), REGPATH, guidStr.as_ptr(), CPP_COM_WSTR_B1584BCB4A27.as_ptr());

        // Try to read key and get proper value size
        if SHGetValue(HKEY_CURRENT_USER, bufKey.as_ptr(), IMPLEMENTING, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dataSize)) != 0 {
            return (FALSE) as BOOL;
        }

        buffer.Attach(CoTaskMemAlloc((dataSize) as SIZE_T) as *mut CATCACHEHDR);

        SHGetValue(HKEY_CURRENT_USER, bufKey.as_ptr(), IMPLEMENTING, core::ptr::null_mut(), buffer.Get() as *mut core::ffi::c_void, core::ptr::addr_of_mut!(dataSize));
        guidArray = buffer.Get().add(1) as *mut GUID;
        i = 0;
        while i < (*buffer.Get()).classCount {
            // Add class to cache
            DSA_InsertItem((*this_).fLocalDsa, (DSA_APPEND as i32), (guidArray.add(i as usize)).cast());
            i += 1;
        }

        return (TRUE) as BOOL;
    }
    pub unsafe fn LoadFromComCatMgr(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut pCatInformation: CComPtr<ICatInformation> = CComPtr::new();
        let mut pEnumGUID: CComPtr<IEnumGUID> = CComPtr::new();
        let mut pFetched: ULONG;
        let mut tmp: CLSID = core::mem::zeroed();

        // Get component categories manager instance
        hr = CoCreateInstance(
            &CLSID_StdComponentCategoriesMgr as *const CLSID as *mut CLSID,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ICatInformation as *const GUID as *mut GUID,
            pCatInformation.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        // Get the proper enumerator
        hr = (*pCatInformation.Get()).EnumClassesOfCategories(
            1,
            core::ptr::addr_of_mut!((*this_).fCategory),
            0,
            core::ptr::null_mut(),
            pEnumGUID.GetAddressOf(),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        // Enumerate elements
        loop {
            pFetched = 0;
            (*pEnumGUID.Get()).Next(1, core::ptr::addr_of_mut!(tmp), &mut pFetched);
            if pFetched != 0 {
                if DSA_InsertItem(
                    (*this_).fLocalDsa,
                    (DSA_APPEND as i32),
                    (core::ptr::addr_of_mut!(tmp)).cast(),
                ) == E_OUTOFMEMORY
                {
                    return E_OUTOFMEMORY;
                }
            }
            if !(pFetched > 0) {
                break;
            }
        }
        return S_OK;
    }
    pub unsafe fn CacheDSA(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut bufKey: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
        let mut guidStr: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
        let mut elemCount: UINT;
        let mut i: UINT;
        let mut bufferSize: UINT;
        let mut buffer: CComHeapPtr<CATCACHEHDR> = CComHeapPtr::<CATCACHEHDR>::new();
        let mut guidArray: *mut GUID = core::ptr::null_mut();
        let mut tmp: *mut GUID;

        elemCount = (DSA_GetItemCount!((*this_).fLocalDsa)) as u32;
        bufferSize = (core::mem::size_of::<CATCACHEHDR>() as UINT)
            + elemCount * (core::mem::size_of::<GUID>() as UINT);
        if !(StringFromGUID2(
            core::ptr::addr_of_mut!((*this_).fCategory),
            guidStr.as_mut_ptr(),
            (MAX_PATH) as INT,
        ) != 0)
        {
            return E_FAIL;
        }

        buffer.Attach(CoTaskMemAlloc((bufferSize) as SIZE_T) as PCATCACHEHDR);
        if buffer.is_null() {
            return E_OUTOFMEMORY;
        }

        // Correctly fill cache header
        (*buffer.as_ptr()).dwSize = core::mem::size_of::<CATCACHEHDR>() as DWORD;
        (*buffer.as_ptr()).version = 1;
        GetSystemTime(core::ptr::addr_of_mut!((*buffer.as_ptr()).writeTime));
        (*buffer.as_ptr()).classCount = elemCount as DWORD;

        guidArray = buffer.as_ptr().add(1 as usize) as *mut GUID;
        wsprintf(
            bufKey.as_mut_ptr(),
            CPP_COM_WSTR_714123A8AF14.as_ptr(),
            REGPATH,
            guidStr.as_mut_ptr(),
            CPP_COM_WSTR_B1584BCB4A27.as_ptr(),
        );

        // Write DSA contents inside the memory buffer allocated
        i = 0;
        while i < elemCount {
            tmp = DSA_GetItemPtr((*this_).fLocalDsa, (i) as i32) as *mut GUID;
            if !tmp.is_null() {
                *guidArray.add(i as usize) = *tmp;
            }
            i += 1;
        }

        // Save items to registry
        SHSetValue(
            HKEY_CURRENT_USER,
            bufKey.as_ptr(),
            IMPLEMENTING,
            REG_BINARY,
            (buffer.as_ptr()).cast_const().cast(),
            bufferSize,
        );

        guidArray = core::ptr::null_mut();
        return S_OK;
    }
}

impl CSHEnumClassesOfCategories {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).fCursor = 0;
            (*this_).fDsa = DSA_Create(core::mem::size_of::<GUID>() as i32, 5);
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).fDsa.is_null() {
            DSA_Destroy((*this_).fDsa);
        }
    }
    pub unsafe fn Initialize__body(&mut self, cImplemented: ULONG, pImplemented: *mut CATID, cRequired: ULONG, pRequired: *mut CATID) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: UINT;
        let mut hr: HRESULT;

        if (*this_).fDsa.is_null() {
            return E_FAIL;
        }

        // Parameter validation:
        // - We must have at least one category to manage.
        // - The array pointers must not be NULL if there is a non-zero
        //   element count specified for them.
        if cImplemented == 0 && cRequired == 0 {
            return E_INVALIDARG;
        }
        if (cImplemented != 0 && pImplemented.is_null()) || (cRequired != 0 && pRequired.is_null()) {
            return E_INVALIDARG;
        }

        // For each implemented category, create a cache and add it to our local DSA.
        i = 0;
        while i < cImplemented {
            let mut cachedCat = CComCatCachedCategory__make_0();
            hr = cachedCat.Initialize(&mut *pImplemented.add(i as usize), (FALSE as i32));
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
            cachedCat.WriteCacheToDSA((*this_).fDsa);
            i += 1;
        }

        // TODO: Implement caching of the required categories.
        if cRequired > 0 {

            // Only fail in case we didn't look at the implemented categories.
            if cImplemented == 0 {
                return E_NOTIMPL;
            }
        }

        return S_OK;
    }
    pub unsafe fn Clone(&mut self, ppvOut: *mut *mut IEnumGUID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Next(&mut self, cElt: ULONG, pElts: *mut CLSID, pFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: ULONG;
        let mut read: ULONG;
        let mut tmp: *mut GUID;

        if pElts.is_null() {
            return E_INVALIDARG;
        }
        read = 0;
        i = 0;
        while i < cElt && ((*this_).fCursor < (DSA_GetItemCount!((*this_).fDsa) as ULONG)) {
            tmp = DSA_GetItemPtr((*this_).fDsa, ((*this_).fCursor.wrapping_add(i)) as i32) as *mut GUID;
            if tmp.is_null() {
                break;
            }
            *pElts.add(i as usize) = *tmp;
            read = read.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        (*this_).fCursor = (*this_).fCursor.wrapping_add(read);
        if !pFetched.is_null() {
            *pFetched = read;
        }
        return S_OK;
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fCursor = 0;
        return S_OK;
    }
    pub unsafe fn Skip(&mut self, nbElts: ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fCursor.wrapping_add(nbElts) >= (DSA_GetItemCount!((*this_).fDsa) as ULONG) {
            return E_INVALIDARG;
        }
        (*this_).fCursor = (*this_).fCursor.wrapping_add(nbElts);
        return S_OK;
    }
}
