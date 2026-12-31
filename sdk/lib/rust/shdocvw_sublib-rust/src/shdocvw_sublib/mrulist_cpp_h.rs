use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_6C42D45B6244: [WCHAR; 19] = [0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x002E, 0x0043, 0x004D, 0x0072, 0x0075, 0x0050, 0x0069, 0x0064, 0x006C, 0x004C, 0x0069, 0x0073, 0x0074, 0x0000];
pub static CPP_COM_WSTR_A9EDBA2FC474: [WCHAR; 3] = [0x0025, 0x0064, 0x0000];
pub static CPP_COM_WSTR_ADE25CFFBC53: [WCHAR; 10] = [0x004E, 0x006F, 0x0064, 0x0065, 0x0053, 0x006C, 0x006F, 0x0074, 0x0073, 0x0000];
pub static CPP_COM_WSTR_BBAEC67C90FF: [WCHAR; 8] = [0x004D, 0x0052, 0x0055, 0x004C, 0x0069, 0x0073, 0x0074, 0x0000];
pub static CPP_COM_WSTR_E5F6302E3710: [WCHAR; 9] = [0x004E, 0x006F, 0x0064, 0x0065, 0x0053, 0x006C, 0x006F, 0x0074, 0x0000];
pub static CPP_COM_WSTR_F04E0099E721: [WCHAR; 10] = [0x004D, 0x0052, 0x0055, 0x004C, 0x0069, 0x0073, 0x0074, 0x0045, 0x0078, 0x0000];

use core::ffi::c_void;


















































































#[no_mangle]
pub unsafe extern "C" fn CMruLongList_CreateInstance(dwUnused1: DWORD_PTR, ppv: *mut LPVOID, dwUnused3: DWORD_PTR) -> HRESULT {
    UNREFERENCED_PARAMETER!(dwUnused1);
    UNREFERENCED_PARAMETER!(dwUnused3);

    if ppv.is_null() {
        return E_POINTER;
    }

    let pMruList: *mut CMruLongList = CMruLongList__new_0();
    *ppv = core::ptr::addr_of_mut!((*pMruList).__base0.__base0) as *mut IMruDataList as LPVOID;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn CMruPidlList_CreateInstance(dwUnused1: DWORD_PTR, ppv: *mut *mut core::ffi::c_void, dwUnused3: DWORD_PTR) -> HRESULT {
    UNREFERENCED_PARAMETER!(dwUnused1);
    UNREFERENCED_PARAMETER!(dwUnused3);

    if ppv.is_null() {
        return E_POINTER;
    }

    *ppv = core::ptr::null_mut();

    let pMruList: *mut CMruPidlList = CMruPidlList__new_0();
    if pMruList.is_null() {
        return E_OUTOFMEMORY;
    }

    *ppv = core::ptr::addr_of_mut!((*pMruList).__base1) as *mut IMruPidlList as *mut core::ffi::c_void;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn CMruClassFactory_CreateInstance(
    pidl: bool,
    riid: &IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pFactory: *mut CMruClassFactory = CMruClassFactory__new_0();
    if pFactory.is_null() {
        return E_OUTOFMEMORY;
    }
    (*pFactory).m_pidl = pidl;

    let mut hr: HRESULT = (*pFactory).QueryInterface(riid, ppv);
    (*pFactory).Release();
    return hr;
}

impl CSafeMutex {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_hMutex = core::ptr::null_mut();
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hMutex.is_null() {
            ReleaseMutex((*this_).m_hMutex);
            (*this_).m_hMutex = core::ptr::null_mut();
        }
    }
    pub unsafe fn Enter(&mut self, hMutex: HANDLE) -> HRESULT {
        let this_: *mut Self = self;
        let wait: DWORD = WaitForSingleObject(hMutex, 500);
        if wait != WAIT_OBJECT_0 {
            return E_FAIL;
        }

        (*this_).m_hMutex = hMutex;
        return S_OK;
    }
}

impl CMruBase {
    pub unsafe fn _LoadItem(&mut self, iSlot: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut cbData: DWORD = 0;
        let mut szValue = [0u16; 12];

        let mut pItem: *mut SLOTITEMDATA = (*this_).m_pSlots.add(iSlot as usize);
        (*this_)._SlotString(iSlot, szValue.as_mut_ptr(), _countof!(szValue) as DWORD);

        if SHGetValueW(
            (*this_).m_hKey,
            core::ptr::null(),
            szValue.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(cbData),
        ) == ERROR_SUCCESS
            && cbData > 0
        {
            (*pItem).pvData = LocalAlloc(LPTR, (cbData) as SIZE_T);
            if !(*pItem).pvData.is_null() {
                (*pItem).cbData = cbData;
                if SHGetValueW(
                    (*this_).m_hKey,
                    core::ptr::null(),
                    szValue.as_ptr(),
                    core::ptr::null_mut(),
                    (*pItem).pvData,
                    core::ptr::addr_of_mut!(cbData),
                ) != ERROR_SUCCESS
                {
                    (*pItem).pvData = LocalFree((*pItem).pvData);
                }
            }
        }

        (*pItem).dwFlags |= (SLOT_LOADED as u32);
        if (*pItem).pvData.is_null() {
            return E_FAIL;
        }

        return S_OK;
    }
    pub unsafe fn _AddItem(&mut self, iSlot: UINT, pvData: LPCVOID, cbData: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let pItem: *mut SLOTITEMDATA = (*this_).m_pSlots.add(iSlot as usize);

        let mut szBuff: [WCHAR; 12] = [0; 12];
        (*this_)._SlotString(iSlot, szBuff.as_mut_ptr(), _countof!(szBuff) as DWORD);

        if SHSetValueW((*this_).m_hKey, core::ptr::null_mut(), szBuff.as_mut_ptr(), REG_BINARY, pvData, cbData) != ERROR_SUCCESS {
            return E_OUTOFMEMORY;
        }

        if cbData >= (*pItem).cbData || (*pItem).pvData.is_null() {
            LocalFree((*pItem).pvData);
            (*pItem).pvData = LocalAlloc(LPTR, (cbData) as SIZE_T);
        }

        if (*pItem).pvData.is_null() {
            return E_FAIL;
        }

        (*pItem).cbData = cbData;
        (*pItem).dwFlags = (((SLOT_LOADED | SLOT_SET)) as u32);
        CopyMemory!((*pItem).pvData, pvData, cbData as usize);
        return S_OK;
    }
    pub unsafe fn _GetItem(&mut self, mut iSlot: UINT, ppItem: *mut *mut SLOTITEMDATA) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = (*this_)._GetSlot(iSlot, core::ptr::addr_of_mut!(iSlot));
        if (hr) < 0 {
            return hr;
        }
        return (*this_)._GetSlotItem(iSlot, ppItem);
    }
    pub unsafe fn _DeleteItem(&mut self, iSlot: UINT) {
        let this_: *mut Self = self;
        let mut szBuff: [WCHAR; 12] = [0; 12];

        (*this_)._SlotString(iSlot, szBuff.as_mut_ptr(), _countof!(szBuff) as DWORD);
        (*this_)._DeleteValue(szBuff.as_ptr());

        (*(*this_).m_pSlots.add(iSlot as usize)).pvData = LocalFree((*(*this_).m_pSlots.add(iSlot as usize)).pvData);
    }
    pub unsafe fn _GetSlotItem(&mut self, iSlot: UINT, ppItem: *mut *mut SLOTITEMDATA) -> HRESULT {
        let this_: *mut Self = self;
        if ((*(*this_).m_pSlots.add(iSlot as usize)).dwFlags & (SLOT_LOADED as u32)) == 0 {
            (*this_)._LoadItem(iSlot);
        }

        let pItem: *mut SLOTITEMDATA = (*this_).m_pSlots.add(iSlot as usize);
        if (*pItem).pvData.is_null() {
            return E_OUTOFMEMORY;
        }

        *ppItem = pItem;
        return S_OK;
    }
    pub unsafe fn _CheckUsedSlots(&mut self) {
        let this_: *mut Self = self;
        let mut iGotSlot: UINT = 0;
        let mut iSlot: UINT = 0;
        while iSlot < (*this_).m_cSlots {
            (*this_)._GetSlot(iSlot, core::ptr::addr_of_mut!(iGotSlot));
            iSlot = iSlot.wrapping_add(1);
        }

        (*this_).m_bChecked = (TRUE as i32);
    }
    pub unsafe fn _UseEmptySlot(&mut self, piSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_bChecked == 0 {
            (*this_)._CheckUsedSlots();
        }

        if (*this_).m_cSlotRooms == 0 {
            return E_FAIL;
        }

        let mut iSlot: UINT = 0;
        let mut pItem: *mut SLOTITEMDATA = (*this_).m_pSlots;
        while ((*pItem).dwFlags & (SLOT_SET as u32)) != 0 {
            iSlot = iSlot.wrapping_add(1);
            if iSlot >= (*this_).m_cSlotRooms {
                return E_FAIL;
            }
            pItem = pItem.add(1);
        }

        (*(*this_).m_pSlots.add(iSlot as usize)).dwFlags |= (SLOT_SET as u32);
        *piSlot = iSlot;
        (*this_).m_cSlots = (*this_).m_cSlots.wrapping_add(1);

        return S_OK;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_cRefs = 1;
        (*this_).m_dwFlags = 0;
        (*this_).m_bNeedSave = (FALSE as i32);
        (*this_).m_bChecked = (FALSE as i32);
        (*this_).m_hKey = core::ptr::null_mut();
        (*this_).m_cSlotRooms = 0;
        (*this_).m_cSlots = 0;
        (*this_).m_fnCompare = core::mem::zeroed();
        (*this_).m_pSlots = core::ptr::null_mut();
        {
            SHDOCVW_LockModule();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hKey.is_null() {
            RegCloseKey((*this_).m_hKey);
            (*this_).m_hKey = core::ptr::null_mut();
        }

        if !(*this_).m_pSlots.is_null() {
            let mut iSlot: UINT = 0;
            while iSlot < (*this_).m_cSlots {
                (*(*this_).m_pSlots.add(iSlot as usize)).pvData =
                    LocalFree((*(*this_).m_pSlots.add(iSlot as usize)).pvData);
                iSlot += 1;
            }

            (*this_).m_pSlots = LocalFree(((*this_).m_pSlots).cast()) as *mut SLOTITEMDATA;
        }

        SHDOCVW_UnlockModule();
    }
    pub unsafe fn QueryInterface(&mut self, riid: &IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvObj.is_null() {
            return E_POINTER;
        }
        if IsEqualGUID!(riid, &IID_IMruDataList) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
            *ppvObj = core::ptr::addr_of_mut!((*this_).__base0) as *mut core::ffi::c_void;
            (*this_).AddRef();
            return S_OK;
        }

        return E_NOINTERFACE;
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_cRefs)) as ULONG;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_cRefs)) == 0 {
            (*this_)._SaveSlots();
            CMruBase__delete(this_);
            return 0;
        }
        return (*this_).m_cRefs as ULONG;
    }
    pub unsafe fn InitData(&mut self, cCapacity: UINT, flags: UINT, hKey: HKEY, pszSubKey: LPCWSTR, fnCompare: SLOTCOMPARE) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_dwFlags = flags;
        (*this_).m_fnCompare = fnCompare;
        (*this_).m_cSlotRooms = cCapacity;

        if !pszSubKey.is_null() {
            RegCreateKeyExWrapW(hKey, pszSubKey, 0, core::ptr::null_mut(), 0, MAXIMUM_ALLOWED, core::ptr::null_mut(), core::ptr::addr_of_mut!((*this_).m_hKey), core::ptr::null_mut());
        } else {
            (*this_).m_hKey = SHRegDuplicateHKey(hKey);
        }

        if (*this_).m_hKey.is_null() {
            return E_FAIL;
        }

        (*this_).m_pSlots = LocalAlloc(LPTR, ((*this_).m_cSlotRooms.wrapping_mul(core::mem::size_of::<SLOTITEMDATA>() as DWORD)) as SIZE_T) as *mut SLOTITEMDATA;
        if (*this_).m_pSlots.is_null() {
            return E_OUTOFMEMORY;
        }

        (*this_)._InitSlots()
    }
    pub unsafe fn AddData(&mut self, pvData: LPCVOID, cbData: DWORD, piSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut iSlot: UINT = 0;
        let mut hr: HRESULT = (*this_).FindData(pvData, cbData, core::ptr::addr_of_mut!(iSlot));
        if hr < 0
        {
            iSlot = (*this_)._UpdateSlots((*this_).m_cSlots);
            hr = (*this_)._AddItem(iSlot, pvData, cbData);
            if hr < 0
            {
                return hr;
            }
        }
        else
        {
            iSlot = (*this_)._UpdateSlots(iSlot);
            hr = S_OK;
        }

        if !piSlot.is_null()
        {
            *piSlot = iSlot;
        }

        return hr;
    }
    pub unsafe fn FindData(&mut self, pvData: LPCVOID, cbData: DWORD, piSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_cSlots <= 0 {
            return E_FAIL;
        }

        let mut iSlot: UINT = 0;
        let mut pItem: *mut SLOTITEMDATA = core::ptr::null_mut();
        while ((*this_)._GetItem(iSlot, core::ptr::addr_of_mut!(pItem)) < 0)
            || (*this_)._IsEqual(pItem, pvData, cbData) == 0
        {
            iSlot += 1;
            if iSlot >= (*this_).m_cSlots {
                return E_FAIL;
            }
        }

        *piSlot = iSlot;
        return S_OK;
    }
    pub unsafe fn GetData(&mut self, iSlot: UINT, pvData: LPVOID, cbData: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut pItem: *mut SLOTITEMDATA = core::ptr::null_mut();
        let hr: HRESULT = (*this_)._GetItem(iSlot, &mut pItem);
        if ((hr) < 0) {
            return hr;
        }

        if cbData < (*pItem).cbData {
            return HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER);
        }

        CopyMemory!(pvData, (*pItem).pvData, (*pItem).cbData);
        return hr;
    }
    pub unsafe fn QueryInfo(&mut self, iSlot: UINT, piGotSlot: *mut UINT, pcbData: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut iGotSlot: UINT = 0;
        let mut hr: HRESULT = (*this_)._GetSlot(iSlot, core::ptr::addr_of_mut!(iGotSlot));
        if ((hr) < 0) {
            return hr;
        }

        if !piGotSlot.is_null() {
            *piGotSlot = iGotSlot;
        }

        if !pcbData.is_null() {
            let mut pItem: *mut SLOTITEMDATA = core::ptr::null_mut();
            hr = (*this_)._GetSlotItem(iGotSlot, core::ptr::addr_of_mut!(pItem));
            if ((hr) >= 0) {
                *pcbData = (*pItem).cbData;
            }
        }

        return hr;
    }
    pub unsafe fn Delete(&mut self, iSlot: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut uSlot: UINT = core::mem::zeroed();
        let mut hr: HRESULT = (*this_)._RemoveSlot(iSlot, core::ptr::addr_of_mut!(uSlot));
        if (hr < 0) {
            return hr;
        }

        (*this_)._DeleteItem(uSlot);
        return hr;
    }
    pub unsafe fn _IsEqual__body(&mut self, pItem: *const SLOTITEMDATA, pvData: LPCVOID, cbData: UINT) -> BOOL {
        let this_: *mut Self = self;
        if !((*this_).m_fnCompare).is_none() {
            return ((((*this_).m_fnCompare).unwrap_unchecked())(pvData, (*pItem).pvData, cbData) == 0) as i32;
        }

        match ((*this_).m_dwFlags & (COMPARE_BY_MASK as u32)) as i32 {
            COMPARE_BY_MEMCMP => {
                if (*pItem).cbData != cbData {
                    return (FALSE) as BOOL;
                }
                return (memcmp(pvData, (*pItem).pvData, (cbData) as _) == 0) as i32;
            }

            COMPARE_BY_STRCMPIW => {
                return (StrCmpIW(pvData as LPCWSTR, (*pItem).pvData as LPCWSTR) == 0) as i32;
            }

            COMPARE_BY_STRCMPW => {
                return (StrCmpW(pvData as LPCWSTR, (*pItem).pvData as LPCWSTR) == 0) as i32;
            }

            COMPARE_BY_IEILISEQUAL => {
                return IEILIsEqual(pvData as LPCITEMIDLIST, (*pItem).pvData as LPCITEMIDLIST, (FALSE) as BOOL);
            }

            _ => {
                ERR!("0x%08X\n", (*this_).m_dwFlags);
                return (FALSE) as BOOL;
            }
        }
    }
    pub unsafe fn _DeleteValue__body(&mut self, pszValue: LPCWSTR) -> DWORD {
        let this_: *mut Self = self;
        return SHDeleteValueW((*this_).m_hKey, core::ptr::null_mut(), pszValue);
    }
    pub unsafe fn op_to_new(size: usize) -> *mut core::ffi::c_void {
        return LocalAlloc(LPTR, (size) as SIZE_T) as *mut core::ffi::c_void;
    }
    pub unsafe fn op_to_delete(ptr: LPVOID) {
        LocalFree(ptr);
    }
}

impl CMruShortList {
    pub unsafe fn _InitSlots__body(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut cbData: DWORD = ((*this_).__base0.m_cSlotRooms + 1) * core::mem::size_of::<u16>() as DWORD;
        (*this_).m_pszSlotData = (LocalAlloc(LPTR, (cbData) as SIZE_T) as LPWSTR);
        if (*this_).m_pszSlotData.is_null() == true {
            return E_OUTOFMEMORY;
        }

        if SHGetValueW(
            (*this_).__base0.m_hKey,
            core::ptr::null(),
            CPP_COM_WSTR_BBAEC67C90FF.as_ptr(),
            core::ptr::null_mut(),
            (*this_).m_pszSlotData as LPVOID,
            core::ptr::addr_of_mut!(cbData),
        ) == ERROR_SUCCESS
        {
            (*this_).__base0.m_cSlots = (cbData / core::mem::size_of::<u16>() as DWORD) - 1;
        }

        *(*this_).m_pszSlotData.add((*this_).__base0.m_cSlots as usize) = UNICODE_NULL;
        return S_OK;
    }
    pub unsafe fn _SaveSlots__body(&mut self) {
        let this_: *mut Self = self;
        if (*this_).__base0.m_bNeedSave != 0 {
            let cbData: DWORD = (((*this_).__base0.m_cSlots + 1) as DWORD) * (core::mem::size_of::<WCHAR>() as DWORD);
            SHSetValueW((*this_).__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_BBAEC67C90FF.as_ptr(), REG_SZ, ((*this_).m_pszSlotData).cast_const().cast(), cbData);
            (*this_).__base0.m_bNeedSave = (FALSE as i32);
        }
    }
    pub unsafe fn _UpdateSlots__body(&mut self, iSlot: UINT) -> UINT {
        let this_: *mut Self = self;
        let mut iData: UINT = core::mem::zeroed();
        let mut cDataToMove: UINT = iSlot;

        if iSlot == (*this_).__base0.m_cSlots {
            if ((*this_).__base0._UseEmptySlot(core::ptr::addr_of_mut!(iData))) >= 0 {
                cDataToMove = cDataToMove.wrapping_add(1);
            } else {
                // This code is getting the item index from a lowercase letter.
                iData = ((*(*this_).m_pszSlotData.add(
                    (*this_).__base0.m_cSlots.wrapping_sub(1) as usize,
                )) as UINT)
                    .wrapping_sub(0x0061u16 as UINT);
                cDataToMove = cDataToMove.wrapping_sub(1);
            }
        } else {
            iData = ((*(*this_).m_pszSlotData.add(iSlot as usize)) as UINT).wrapping_sub(0x0061u16 as UINT);
        }

        if cDataToMove != 0 {
            MoveMemory!(
                (*this_).m_pszSlotData.add(1 as usize) as *mut core::ffi::c_void,
                (*this_).m_pszSlotData as *const core::ffi::c_void,
                (cDataToMove as usize) * core::mem::size_of::<WCHAR>(),
            );
            *(*this_).m_pszSlotData.add(0 as usize) =
                (0x0061u32.wrapping_add(iData)) as WCHAR;
            (*this_).__base0.m_bNeedSave = (TRUE as i32);
        }

        return iData;
    }
    pub unsafe fn _SlotString__body(&mut self, iSlot: UINT, psz: LPWSTR, cch: DWORD) {
        let this_: *mut Self = self;
        if cch >= 2
        {
            *psz.add(0) = (0x0061u32 + iSlot) as u16;
            *psz.add(1) = UNICODE_NULL;
        }
    }
    pub unsafe fn _GetSlot__body(&mut self, iSlot: UINT, puSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        if iSlot >= (*this_).__base0.m_cSlots {
            return E_FAIL;
        }

        let iData: UINT = ((*(*this_).m_pszSlotData.add(iSlot as usize)) as UINT).wrapping_sub(0x0061u16 as UINT);
        if iData >= (*this_).__base0.m_cSlotRooms {
            return E_FAIL;
        }

        *puSlot = iData;
        (*(*this_).__base0.m_pSlots.add(iData as usize)).dwFlags |= (SLOT_SET as u32);
        return S_OK;
    }
    pub unsafe fn _RemoveSlot__body(&mut self, iSlot: UINT, puSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let hr: HRESULT = (*this_)._GetSlot(iSlot, puSlot);
        if hr < 0 {
            return hr;
        }

        MoveMemory!(
            (*this_).m_pszSlotData.add((iSlot) as _) as *mut core::ffi::c_void,
            (*this_).m_pszSlotData.add((iSlot + 1) as _) as *const core::ffi::c_void,
            ((*this_).__base0.m_cSlots - iSlot) as usize * core::mem::size_of::<WCHAR>(),
        );
        (*this_).__base0.m_cSlots -= 1;
        (*(*this_).__base0.m_pSlots).dwFlags &= (!SLOT_SET) as u32;
        (*this_).__base0.m_bNeedSave = (TRUE as i32);

        return hr;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_pszSlotData = core::ptr::null_mut();
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_pszSlotData = LocalFree(((*this_).m_pszSlotData).cast()) as LPWSTR;
    }
}

impl CMruLongList {
    pub unsafe fn _ImportShortList(&mut self) {
        let this_: *mut Self = self;
        let mut pShortList: *mut CMruShortList = CMruShortList__new_0();
        if pShortList.is_null() {
            return;
        }

        let mut hr: HRESULT = (*pShortList).__base0.InitData((*this_).__base0.m_cSlotRooms, 0, (*this_).__base0.m_hKey, core::ptr::null_mut(), None);
        if hr >= 0 {
            loop {
                let mut iSlot: UINT = 0;
                hr = (*pShortList)._GetSlot((*this_).__base0.m_cSlots, core::ptr::addr_of_mut!(iSlot));
                if hr < 0 {
                    break;
                }

                let mut pItem: *mut SLOTITEMDATA = core::ptr::null_mut();
                hr = (*pShortList).__base0._GetSlotItem(iSlot, core::ptr::addr_of_mut!(pItem));
                if hr < 0 {
                    break;
                }

                (*this_).__base0._AddItem(iSlot, (*pItem).pvData, (*pItem).cbData);
                (*pShortList).__base0._DeleteItem(iSlot);

                let Idx: usize = (*this_).__base0.m_cSlots as usize;
                (*this_).__base0.m_cSlots += 1;
                *(*this_).m_puSlotData.add(Idx) = iSlot;
            }

            (*this_).__base0.m_bNeedSave = (TRUE as i32);
        }

        SHDeleteValueW((*this_).__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_BBAEC67C90FF.as_ptr());
        (*pShortList).__base0.Release();
    }
    pub unsafe fn _InitSlots__body(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut cbData: DWORD = (((*this_).__base0.m_cSlotRooms + 1) as DWORD) * (core::mem::size_of::<UINT>() as DWORD);
        (*this_).m_puSlotData = LocalAlloc(LPTR, (cbData) as SIZE_T) as *mut UINT;
        if (*this_).m_puSlotData.is_null() {
            return E_OUTOFMEMORY;
        }

        if SHGetValueW((*this_).__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_F04E0099E721.as_ptr(), core::ptr::null_mut(), (*this_).m_puSlotData as LPVOID, core::ptr::addr_of_mut!(cbData)) == ERROR_SUCCESS {
            (*this_).__base0.m_cSlots = (cbData / (core::mem::size_of::<UINT>() as DWORD)) - 1;
        } else {
            (*this_)._ImportShortList();
        }

        *(*this_).m_puSlotData.add((*this_).__base0.m_cSlots as usize) = MAXDWORD;
        return S_OK;
    }
    pub unsafe fn _SaveSlots__body(&mut self) {
        let this_: *mut Self = self;
        if (*this_).__base0.m_bNeedSave != 0 {
            SHSetValueW((*this_).__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_F04E0099E721.as_ptr(), REG_BINARY, (*this_).m_puSlotData as LPCVOID,
                        ((*this_).__base0.m_cSlots + 1) * core::mem::size_of::<UINT>() as DWORD);
            (*this_).__base0.m_bNeedSave = (FALSE as i32);
        }
    }
    pub unsafe fn _UpdateSlots__body(&mut self, iSlot: UINT) -> UINT {
        let this_: *mut Self = self;
        let mut cSlotsToMove: UINT;
        let mut uSlotData: UINT = 0;

        cSlotsToMove = iSlot;
        if iSlot == (*this_).__base0.m_cSlots {
            if ((*this_).__base0._UseEmptySlot(core::ptr::addr_of_mut!(uSlotData))) >= 0 {
                cSlotsToMove += 1;
            } else {
                uSlotData = *(*this_).m_puSlotData.add(((*this_).__base0.m_cSlots - 1) as usize);
                cSlotsToMove -= 1;
            }
        } else {
            uSlotData = *(*this_).m_puSlotData.add(iSlot as usize);
        }

        if cSlotsToMove > 0 {
            MoveMemory!(
                (*this_).m_puSlotData.add(1 as usize) as *mut core::ffi::c_void,
                (*this_).m_puSlotData as *const core::ffi::c_void,
                cSlotsToMove as usize * core::mem::size_of::<UINT>(),
            );
            *(*this_).m_puSlotData.add(0 as usize) = uSlotData;
            (*this_).__base0.m_bNeedSave = (TRUE as i32);
        }

        uSlotData
    }
    pub unsafe fn _SlotString__body(&mut self, iSlot: UINT, psz: LPWSTR, cch: DWORD) {
        let this_: *mut Self = self;
        StringCchPrintfW!(psz, cch, CPP_COM_WSTR_A9EDBA2FC474.as_ptr(), iSlot);
    }
    pub unsafe fn _GetSlot__body(&mut self, iSlot: UINT, puSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        if iSlot >= (*this_).__base0.m_cSlots {
            return E_FAIL;
        }

        let uSlotData: UINT = *(*this_).m_puSlotData.add(iSlot as usize);
        if uSlotData >= (*this_).__base0.m_cSlotRooms {
            return E_FAIL;
        }

        *puSlot = uSlotData;
        (*(*this_).__base0.m_pSlots.add(uSlotData as usize)).dwFlags |= (SLOT_SET as u32);
        return S_OK;
    }
    pub unsafe fn _RemoveSlot__body(&mut self, iSlot: UINT, puSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = (*this_)._GetSlot(iSlot, puSlot);
        if ((hr) < 0) {
            return hr;
        }

        MoveMemory!(
            (*this_).m_puSlotData.add(iSlot as usize) as *mut _,
            (*this_).m_puSlotData.add((iSlot + 1) as usize) as *const _,
            (((*this_).__base0.m_cSlots - iSlot) as usize) * core::mem::size_of::<UINT>(),
        );
        (*this_).__base0.m_cSlots -= 1;
        (*(*this_).__base0.m_pSlots.add(0 as usize)).dwFlags &= (!(SLOT_SET)) as u32;
        (*this_).__base0.m_bNeedSave = (TRUE as i32);

        return hr;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_puSlotData = core::ptr::null_mut();
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
            (*this_).m_puSlotData = LocalFree(((*this_).m_puSlotData).cast()) as *mut UINT;
        }
}

impl CMruNode {
    pub unsafe fn _InitLate(&mut self) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pShellFolder.is_null() {
            if !(*this_).m_pParent.is_null() {
                (*(*this_).m_pParent).BindToSlot((*this_).m_iSlot, core::ptr::addr_of_mut!((*this_).m_pShellFolder));
            } else {
                SHGetDesktopFolder(core::ptr::addr_of_mut!((*this_).m_pShellFolder));
            }
        }
        return (!(*this_).m_pShellFolder.is_null()) as BOOL;
    }
    pub unsafe fn _IsEqual(&mut self, pItem: *mut SLOTITEMDATA, pvData: LPCVOID, cbData: UINT) -> BOOL {
        let this_: *mut Self = self;
        return ((*(*this_).m_pShellFolder).CompareIDs(0x10000000,
                                          (*pItem).pvData as LPITEMIDLIST,
                                          pvData as LPCITEMIDLIST) == 0) as BOOL;
    }
    pub unsafe fn _DeleteValue__body(&mut self, pszValue: LPCWSTR) -> DWORD {
        let this_: *mut Self = self;
        (*this_).__base0.__base0._DeleteValue__body(pszValue);
        return SHDeleteKeyW((*this_).__base0.__base0.m_hKey, pszValue);
    }
    pub unsafe fn _CreateNode(&mut self, iSlot: UINT, ppNewNode: *mut *mut CMruNode) -> HRESULT {
        let this_: *mut Self = self;
        let mut pNewNode: *mut CMruNode = CMruNode__new_1(this_, iSlot);
        if pNewNode.is_null() {
            return E_OUTOFMEMORY;
        }

        let mut szSubKey: [WCHAR; 12] = [0; 12];
        (*this_).__base0._SlotString(iSlot, szSubKey.as_mut_ptr(), _countof!(szSubKey));

        let mut hr: HRESULT = (*pNewNode).__base0.__base0.InitData(
            (*this_).__base0.__base0.m_cSlotRooms,
            0,
            (*this_).__base0.__base0.m_hKey,
            szSubKey.as_mut_ptr(),
            None,
        );
        if (hr < 0) {
            (*pNewNode).__base0.__base0.Release();
        } else {
            *ppNewNode = pNewNode;
        }

        return hr;
    }
    pub unsafe fn _AddPidl(&mut self, iSlot: UINT, pidl: LPCITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).__base0.__base0._AddItem(iSlot, (pidl).cast(), core::mem::size_of::<WORD>() as UINT + (*pidl).mkid.cb as UINT);
    }
    pub unsafe fn _FindPidl(&mut self, pidl: LPCITEMIDLIST, piSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).__base0.__base0.FindData((pidl).cast(), core::mem::size_of::<WORD>() as UINT + (*pidl).mkid.cb as UINT, piSlot);
    }
    pub unsafe fn _GetPidlSlot(&mut self, pidl: LPCITEMIDLIST, bAdd: BOOL, piSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let pidlFirst: LPITEMIDLIST = ILCloneFirst(pidl);
        if pidlFirst.is_null() {
            return E_OUTOFMEMORY;
        }

        let mut iSlot: UINT = 0;
        let mut hr: HRESULT = (*this_)._FindPidl(pidlFirst, core::ptr::addr_of_mut!(iSlot));
        if hr >= 0 {
            *piSlot = (*this_).__base0._UpdateSlots(iSlot);
            hr = S_OK;
        } else if bAdd != 0 {
            *piSlot = (*this_).__base0._UpdateSlots((*this_).__base0.__base0.m_cSlots);
            hr = (*this_)._AddPidl(*piSlot, pidlFirst);
        }

        ILFree(pidlFirst);
        return hr;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_iSlot = 0;
        (*this_).m_pParent = core::ptr::null_mut();
        (*this_).m_pShellFolder = core::ptr::null_mut();
        {}
    }
    pub unsafe fn __ctor_1(&mut self, pParent: *mut CMruNode, iSlot: UINT) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_iSlot = 0;
        (*this_).m_pParent = core::ptr::null_mut();
        (*this_).m_pShellFolder = core::ptr::null_mut();
        {
            (*this_).m_iSlot = iSlot;
            (*this_).m_pParent = pParent;
            (*pParent).__base0.__base0.AddRef();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_pParent.is_null() {
            (*(*this_).m_pParent).__base0.__base0.Release();
            (*this_).m_pParent = core::ptr::null_mut();
        }

        if !(*this_).m_pShellFolder.is_null() {
            (*(*this_).m_pShellFolder).Release();
            (*this_).m_pShellFolder = core::ptr::null_mut();
        }
    }
    pub unsafe fn GetParent(&mut self) -> *mut CMruNode {
        let this_: *mut Self = self;
        if !(*this_).m_pParent.is_null() {
            (*(*this_).m_pParent).__base0.__base0.AddRef();
        }
        return (*this_).m_pParent;
    }
    pub unsafe fn BindToSlot(&mut self, iSlot: UINT, ppSF: *mut *mut IShellFolder) -> HRESULT {
        let this_: *mut Self = self;
        let mut pItem: *mut SLOTITEMDATA = core::ptr::null_mut();
        let mut hr: HRESULT = (*this_).__base0.__base0._GetSlotItem(iSlot, core::ptr::addr_of_mut!(pItem));
        if hr < 0 {
            return hr;
        }

        return (*(*this_).m_pShellFolder).BindToObject(
            (*pItem).pvData as LPITEMIDLIST,
            core::ptr::null_mut(),
            &IID_IShellFolder,
            ppSF as *mut *mut core::ffi::c_void,
        );
    }
    pub unsafe fn GetNode(&mut self, bAdd: BOOL, pidl: LPCITEMIDLIST, ppNewNode: *mut *mut CMruNode) -> HRESULT {
        let this_: *mut Self = self;
        if pidl.is_null() || (*pidl).mkid.cb == 0 {
            *ppNewNode = this_;
            (*this_).__base0.__base0.AddRef();
            return S_OK;
        }

        if (*this_)._InitLate() == 0 {
            return E_FAIL;
        }

        let mut iSlot: UINT = 0;
        let mut hr: HRESULT = (*this_)._GetPidlSlot(pidl, bAdd, core::ptr::addr_of_mut!(iSlot));
        if hr < 0 {
            if bAdd == 0 {
                *ppNewNode = this_;
                (*this_).__base0.__base0.AddRef();
                return S_FALSE;
            }
            return hr;
        }

        let mut pNewNode: *mut CMruNode = core::ptr::null_mut();
        hr = (*this_)._CreateNode(iSlot, core::ptr::addr_of_mut!(pNewNode));
        if hr >= 0 {
            (*this_).__base0._SaveSlots();

            let pidl2: LPCITEMIDLIST = ((pidl as LPBYTE).add((*pidl).mkid.cb as usize)) as LPCITEMIDLIST;
            (*pNewNode).GetNode(bAdd, pidl2, ppNewNode);
            (*pNewNode).__base0.__base0.Release();
        }

        return hr;
    }
    pub unsafe fn GetNodeSlot(&mut self, pnNodeSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut dwData: DWORD = 0;
        let mut cbData: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        let error: DWORD = SHGetValueW((*this_).__base0.__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_E5F6302E3710.as_ptr(), core::ptr::null_mut(), (core::ptr::addr_of_mut!(dwData)).cast(), if !pnNodeSlot.is_null() { core::ptr::addr_of_mut!(cbData) } else { core::ptr::null_mut::<DWORD>() });
        if error != ERROR_SUCCESS {
            return E_FAIL;
        }
        *pnNodeSlot = dwData as UINT;
        return S_OK;
    }
    pub unsafe fn SetNodeSlot(&mut self, nNodeSlot: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut dwData: DWORD = nNodeSlot;
        if SHSetValueW((*this_).__base0.__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_E5F6302E3710.as_ptr(), REG_DWORD, core::ptr::addr_of_mut!(dwData) as *mut core::ffi::c_void, core::mem::size_of::<DWORD>() as DWORD) != ERROR_SUCCESS {
            return E_FAIL;
        }
        return S_OK;
    }
    pub unsafe fn RemoveLeast(&mut self, pnNodeSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        if ((*this_).__base0.__base0.m_cSlots) != 0 {
        }
        if (*this_).__base0.__base0.m_cSlots == 0 {
            (*this_).GetNodeSlot(pnNodeSlot);
            return S_FALSE;
        }

        let mut uSlot: UINT = 0;
        let mut hr: HRESULT = (*this_).__base0._GetSlot((*this_).__base0.__base0.m_cSlots - 1, core::ptr::addr_of_mut!(uSlot));
        if hr < 0 {
            return hr;
        }

        let mut pNode: *mut CMruNode = core::ptr::null_mut();
        hr = (*this_)._CreateNode(uSlot, core::ptr::addr_of_mut!(pNode));
        if hr >= 0 {
            hr = (*pNode).RemoveLeast(pnNodeSlot);
            (*pNode).__base0.__base0.Release();
        }

        if hr == S_FALSE {
            (*this_).__base0.__base0.Delete((*this_).__base0.__base0.m_cSlots - 1);
            if (*this_).__base0.__base0.m_cSlots != 0 || ((*this_).GetNodeSlot(core::ptr::null_mut())) >= 0 {
                return S_OK;
            }
        }

        return hr;
    }
    pub unsafe fn Clear(&mut self, pList: *mut CMruPidlList) -> HRESULT {
        let this_: *mut Self = self;
        let mut uSlot: UINT = 0;
        let mut nNodeSlot: UINT = 0;
        let mut hr: HRESULT = 0;

        while ((*this_).__base0._GetSlot(0, core::ptr::addr_of_mut!(uSlot)) >= 0) {
            let mut pNode: *mut CMruNode = core::ptr::null_mut();
            hr = (*this_)._CreateNode(uSlot, core::ptr::addr_of_mut!(pNode));
            if (hr >= 0) {
                hr = (*pNode).GetNodeSlot(core::ptr::addr_of_mut!(nNodeSlot));
                if (hr >= 0) {
                    (*pList).EmptyNodeSlot(nNodeSlot);
                }

                (*pNode).Clear(pList);
                (*pNode).__base0.__base0.Release();
            }
            (*this_).__base0.__base0.Delete(0);
        }

        return S_OK;
    }
}

impl CMruPidlList {
    pub unsafe fn _LoadNodeSlots(&mut self) -> BOOL {
        let this_: *mut Self = self;
        let mut cbNodeSlots: DWORD = (*this_).__base0.__base0.__base0.m_cSlotRooms * core::mem::size_of::<u8>() as DWORD;
        if SHGetValueW((*this_).__base0.__base0.__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_ADE25CFFBC53.as_ptr(), core::ptr::null_mut(), ((*this_).m_pbNodeSlots).cast(), core::ptr::addr_of_mut!(cbNodeSlots)) != ERROR_SUCCESS {
            return (FALSE) as BOOL;
        }
        (*this_).m_cMaxNodeSlots = cbNodeSlots / core::mem::size_of::<u8>() as DWORD;
        return (TRUE) as BOOL;
    }
    pub unsafe fn _SaveNodeSlots(&mut self) {
        let this_: *mut Self = self;
        let cbNodeSlots: DWORD = (*this_).m_cMaxNodeSlots * core::mem::size_of::<BYTE>() as DWORD;
        SHSetValueW((*this_).__base0.__base0.__base0.m_hKey, core::ptr::null_mut(), CPP_COM_WSTR_ADE25CFFBC53.as_ptr(), REG_BINARY, ((*this_).m_pbNodeSlots).cast_const().cast(), cbNodeSlots);
    }
    pub unsafe fn _InitNodeSlots(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pbNodeSlots = LocalAlloc(LPTR, ((*this_).__base0.__base0.__base0.m_cSlotRooms as SIZE_T) * core::mem::size_of::<u8>() as SIZE_T) as LPBYTE;
        if (*this_).m_pbNodeSlots.is_null() {
            return E_OUTOFMEMORY;
        }

        (*this_)._LoadNodeSlots();
        (*this_).__base0.__base0.__base0.m_bNeedSave = TRUE as BOOL;
        (*this_)._SaveNodeSlots();

        return S_OK;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_pbNodeSlots = core::ptr::null_mut();
        (*this_).m_cMaxNodeSlots = 0;
        (*this_).m_hMutex = core::ptr::null_mut();
        {}
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_pbNodeSlots = LocalFree((*this_).m_pbNodeSlots as *mut core::ffi::c_void) as LPBYTE;
        if !(*this_).m_hMutex.is_null() {
            CloseHandle((*this_).m_hMutex);
            (*this_).m_hMutex = core::ptr::null_mut();
        }
    }
    pub unsafe fn GetEmptySlot(&mut self, pnNodeSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        *pnNodeSlot = 0;

        if (*this_)._LoadNodeSlots() == 0 {
            return E_FAIL;
        }

        if (*this_).m_cMaxNodeSlots < (*this_).__base0.__base0.__base0.m_cSlotRooms {
            *(*this_).m_pbNodeSlots.add((*this_).m_cMaxNodeSlots as usize) = (SLOT_SET as u8);
            (*this_).m_cMaxNodeSlots += 1;
            *pnNodeSlot = (*this_).m_cMaxNodeSlots;
            (*this_)._SaveNodeSlots();
            return S_OK;
        }

        let mut iNodeSlot: UINT = 0;
        while iNodeSlot < (*this_).m_cMaxNodeSlots {
            if (*(*this_).m_pbNodeSlots.add(iNodeSlot as usize) & (SLOT_SET as u8)) != 0 {
                iNodeSlot += 1;
                continue;
            }

            *(*this_).m_pbNodeSlots.add(iNodeSlot as usize) = (SLOT_SET as u8);
            *pnNodeSlot = iNodeSlot + 1; // nNodeSlot is 1-base
            (*this_)._SaveNodeSlots();
            return S_OK;
        }

        let mut hr: HRESULT = E_FAIL;
        if ((*this_).__base0.RemoveLeast(pnNodeSlot) >= 0) && *pnNodeSlot != 0 {
            hr = S_OK;
        }

        (*this_)._SaveNodeSlots();
        hr
    }
    pub unsafe fn EmptyNodeSlot(&mut self, nNodeSlot: UINT) {
        let this_: *mut Self = self;
        *(*this_).m_pbNodeSlots.add((nNodeSlot - 1) as usize) = 0 as u8; // nNodeSlot is 1-base
        (*this_).__base0.__base0.__base0.m_bNeedSave = TRUE as BOOL;
    }
    pub unsafe fn QueryInterface(&mut self, riid: &IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvObj.is_null() {
            return E_POINTER;
        }

        if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMruPidlList)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
            *ppvObj = core::ptr::addr_of_mut!((*this_).__base1) as *mut core::ffi::c_void;
            (*this_).AddRef();
            return S_OK;
        }

        return E_NOINTERFACE;
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // mrulist.cpp: `CMruBase::AddRef()`, qualified (non-virtual): the IMruPidlList
        // subobject's vtable would re-enter this method.
        return (*this_).__base0.__base0.__base0.AddRef();
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // mrulist.cpp: `CMruBase::Release()`, qualified (non-virtual).
        return (*this_).__base0.__base0.__base0.Release();
    }
    pub unsafe fn InitList(&mut self, cMRUSize: UINT, hKey: HKEY, pszSubKey: LPCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = (*this_).__base0.__base0.__base0.InitData(cMRUSize, 0, hKey, pszSubKey, None);
        if hr < 0 {
            return hr;
        }

        hr = (*this_)._InitNodeSlots();
        if hr < 0 {
            return hr;
        }

        (*this_).m_hMutex = CreateMutexW(core::ptr::null_mut(), (FALSE) as BOOL, CPP_COM_WSTR_6C42D45B6244.as_ptr());
        if (*this_).m_hMutex.is_null() {
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }

        return hr;
    }
    pub unsafe fn UsePidl(&mut self, pidl: LPCITEMIDLIST, pnNodeSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut mutex: CSafeMutex = CSafeMutex__make_0();
        let mut hr: HRESULT = mutex.Enter((*this_).m_hMutex);
        if hr < 0
        {
            return hr;
        }

        *pnNodeSlot = 0;

        let mut pNode: *mut CMruNode = core::ptr::null_mut();
        hr = (*this_).__base0.GetNode((TRUE) as BOOL, pidl, core::ptr::addr_of_mut!(pNode));
        if hr < 0
        {
            return hr;
        }

        hr = (*pNode).GetNodeSlot(pnNodeSlot);
        if hr < 0
        {
            hr = (*this_).GetEmptySlot(pnNodeSlot);
            if hr >= 0
            {
                hr = (*pNode).SetNodeSlot(*pnNodeSlot);
            }
        }

        (*pNode).__base0.__base0.Release();
        return hr;
    }
    pub unsafe fn QueryPidl(&mut self, pidl: LPCITEMIDLIST, cSlots: UINT, pnNodeSlots: *mut UINT, pcNodeSlots: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut mutex: CSafeMutex = CSafeMutex__make_0();
        let mut hr: HRESULT = mutex.Enter((*this_).m_hMutex);
        if hr < 0
        {
            return hr;
        }

        *pcNodeSlots = 0;

        let mut pNode: *mut CMruNode = core::ptr::null_mut();
        hr = (*this_).__base0.GetNode((FALSE) as BOOL, pidl, core::ptr::addr_of_mut!(pNode));
        if hr < 0
        {
            return hr;
        }

        while !pNode.is_null() && *pcNodeSlots < cSlots
        {
            let pParent: *mut CMruNode = (*pNode).GetParent();
            if (*pNode).GetNodeSlot(pnNodeSlots.add(*pcNodeSlots as usize)) >= 0
            {
                *pcNodeSlots += 1;
            }
            else if hr == S_OK && *pcNodeSlots == 0
            {
                hr = S_FALSE;
            }

            (*pNode).__base0.__base0.Release();
            pNode = pParent;
        }

        if !pNode.is_null()
        {
            (*pNode).__base0.__base0.Release();
        }

        if hr >= 0 && *pcNodeSlots == 0
        {
            hr = E_FAIL;
        }

        return hr;
    }
    pub unsafe fn PruneKids(&mut self, pidl: LPCITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        let mut mutex = CSafeMutex__make_0();
        let mut hr: HRESULT = mutex.Enter((*this_).m_hMutex);
        if hr < 0 {
            return hr;
        }

        if (*this_)._LoadNodeSlots() == 0 {
            return hr;
        }

        let mut pNode: *mut CMruNode = core::ptr::null_mut();
        hr = (*this_).__base0.GetNode((FALSE) as BOOL, pidl, core::ptr::addr_of_mut!(pNode));
        if hr < 0 {
            return hr;
        }

        if hr == S_OK {
            hr = (*pNode).Clear(this_);
        } else {
            hr = E_FAIL;
        }

        (*pNode).__base0.__base0.Release();

        (*this_)._SaveNodeSlots();
        return hr;
    }
}

impl CMruClassFactory {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_cRefs = 1;
        {
            SHDOCVW_LockModule();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        SHDOCVW_UnlockModule();
    }
    pub unsafe fn QueryInterface(&mut self, riid: &IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvObj.is_null() {
            return E_POINTER;
        }
        if IsEqualGUID!(riid, &IID_IClassFactory) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
            *ppvObj = core::ptr::addr_of_mut!((*this_).__base0) as *mut core::ffi::c_void;
            (*this_).AddRef();
            return S_OK;
        }

        return E_NOINTERFACE;
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_cRefs))) as ULONG;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_cRefs)) == 0 {
                CMruClassFactory__delete(this_);
                return 0;
            }
            return ((*this_).m_cRefs) as ULONG;
        }
    pub unsafe fn CreateInstance(&mut self, pUnkOuter: *mut IUnknown, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if !pUnkOuter.is_null() {
            return CLASS_E_NOAGGREGATION;
        }

        if ppvObject.is_null() {
            return E_POINTER;
        }
        *ppvObject = core::ptr::null_mut();

        // The C++ chooses the class by the interface asked for, so it refuses IUnknown.
        let mut object: *mut core::ffi::c_void = core::ptr::null_mut();
        let mut hr: HRESULT = if (*this_).m_pidl {
            CMruPidlList_CreateInstance(0, &mut object, 0)
        } else {
            CMruLongList_CreateInstance(0, &mut object, 0)
        };
        if hr < 0 {
            return hr;
        }
        let unknown = object as *mut IUnknown;
        let (Some(query), Some(release)) = (
            (*(*unknown).lpVtbl).QueryInterface,
            (*(*unknown).lpVtbl).Release,
        ) else {
            return E_FAIL;
        };
        hr = query(unknown, riid, ppvObject);
        release(unknown);
        return hr;
    }
    pub unsafe fn LockServer(&mut self, fLock: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        if fLock != 0 {
            SHDOCVW_LockModule();
        } else {
            SHDOCVW_UnlockModule();
        }
        return S_OK;
    }
    pub unsafe fn op_to_new(size: usize) -> *mut core::ffi::c_void {
        return LocalAlloc(LPTR, (size) as SIZE_T) as *mut core::ffi::c_void;
    }
    pub unsafe fn op_to_delete(ptr: LPVOID) {
        LocalFree(ptr);
    }
}
