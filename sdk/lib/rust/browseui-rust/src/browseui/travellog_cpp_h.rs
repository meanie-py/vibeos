use crate::prelude::*;
use core::ffi::c_void;




























unsafe extern "C" fn FixAmpersands(buffer: *mut wchar_t) {
    let mut tempBuffer: [wchar_t; (MAX_PATH * 2) as _] = [0 as wchar_t; (MAX_PATH * 2) as _];
    let mut ch: wchar_t;
    let mut srcPtr: *mut wchar_t;
    let mut dstPtr: *mut wchar_t;

    srcPtr = buffer;
    dstPtr = tempBuffer.as_mut_ptr();
    while *srcPtr != (0 as wchar_t) {
        ch = *srcPtr;
        srcPtr = srcPtr.add(1);
        *dstPtr = ch;
        dstPtr = dstPtr.add(1);
        if ch == ('&' as wchar_t) {
            *dstPtr = '&' as wchar_t;
            dstPtr = dstPtr.add(1);
        }
    }
    *dstPtr = 0 as wchar_t;
    wcscpy(buffer, tempBuffer.as_mut_ptr());
}
#[no_mangle]
pub unsafe extern "C" fn CTravelLog_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorInit!(CTravelLog, [], riid, ppv);
}

impl CTravelEntry {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).fNextEntry = core::ptr::null_mut();
            (*this_).fPreviousEntry = core::ptr::null_mut();
            (*this_).fPIDL = core::ptr::null_mut();
            (*this_).fPersistState = core::ptr::null_mut();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        ILFree((*this_).fPIDL);
        GlobalFree((*this_).fPersistState);
    }
    pub unsafe fn GetToolTipText(&mut self, punk: *mut IUnknown, pwzText: LPWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;

        hResult = if ILGetDisplayNameEx(core::ptr::null_mut(), (*this_).fPIDL, (pwzText).cast(), ILGDN_NORMAL) != 0 { S_OK } else { E_FAIL };
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        return S_OK;
    }
    pub unsafe fn GetSize(&mut self) -> i32 {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn Invoke(&mut self, punk: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut persistHistory: CComPtr<IPersistHistory> = CComPtr::new();
        let mut globalStream: CComPtr<IStream> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*punk).QueryInterface(&IID_IPersistHistory, persistHistory.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = CreateStreamOnHGlobal((*this_).fPersistState, (FALSE) as BOOL, globalStream.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*persistHistory.Get()).LoadHistory(globalStream.Get(), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn Update(&mut self, punk: *mut IUnknown, fIsLocalAnchor: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut travelLogClient: CComPtr<ITravelLogClient> = CComPtr::new();
        let mut persistHistory: CComPtr<IPersistHistory> = CComPtr::new();
        let mut globalStream: CComPtr<IStream> = CComPtr::new();
        let mut windowData: WINDOWDATA = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        if ((TRACE_ON!(__wine_dbch_browseui)) != 0) {
            let mut wch: [u16; (MAX_PATH * 2) as _] = [0u16; (MAX_PATH * 2) as _];
            (*this_).GetToolTipText(punk, wch.as_mut_ptr());
        }

        ZeroMemory!(core::ptr::addr_of_mut!(windowData) as *mut core::ffi::c_void, core::mem::size_of::<WINDOWDATA>());
        ILFree((*this_).fPIDL);
        (*this_).fPIDL = core::ptr::null_mut();
        GlobalFree((*this_).fPersistState);
        (*this_).fPersistState = core::ptr::null_mut();
        hResult = (*punk).QueryInterface(&IID_ITravelLogClient, travelLogClient.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*punk).QueryInterface(&IID_IPersistHistory, persistHistory.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = CreateStreamOnHGlobal(core::ptr::null_mut(), (FALSE) as BOOL, globalStream.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*persistHistory.Get()).SaveHistory(globalStream.Get());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*travelLogClient.Get()).GetWindowData(globalStream.Get(), core::ptr::addr_of_mut!(windowData));
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).fPIDL = windowData.pidl;
        // TODO: Properly free the windowData
        hResult = GetHGlobalFromStream(globalStream.Get(), core::ptr::addr_of_mut!((*this_).fPersistState));
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        if ((TRACE_ON!(__wine_dbch_browseui)) != 0) {
            let mut wch: [u16; (MAX_PATH * 2) as _] = [0u16; (MAX_PATH * 2) as _];
            (*this_).GetToolTipText(punk, wch.as_mut_ptr());
        }

        return S_OK;
    }
    pub unsafe fn GetPidl(&mut self, ppidl: *mut LPITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        if ppidl.is_null() {
            return E_POINTER;
        }
        *ppidl = ILClone((*this_).fPIDL);
        if (*ppidl).is_null() {
            return E_OUTOFMEMORY;
        }

        return S_OK;
    }
}

impl CTravelLog {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).fListHead = core::ptr::null_mut();
            (*this_).fListTail = core::ptr::null_mut();
            (*this_).fCurrentEntry = core::ptr::null_mut();
            (*this_).fMaximumSize = 0;
            (*this_).fCurrentSize = 0;
            (*this_).fEntryCount = 0;
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        let mut anEntry: *mut CTravelEntry;
        let mut next: *mut CTravelEntry;

        anEntry = (*this_).fListHead;
        while anEntry != core::ptr::null_mut() {
            next = (*anEntry).fNextEntry;
            (*anEntry).Release();
            anEntry = next;
        }
    }
    pub unsafe fn Initialize(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        // TODO: change to read this from registry
        // Software\Microsoft\Windows\CurrentVersion\Explorer\TravelLog
        // MaxSize
        (*this_).fMaximumSize = 1024 * 1024;
        return S_OK;
    }
    pub unsafe fn FindRelativeEntry(&mut self, _offset: i32, foundEntry: *mut *mut CTravelEntry) -> HRESULT {
        let this_: *mut Self = self;
        let mut curEntry: *mut CTravelEntry;
        let mut offset: i32 = _offset;

        if foundEntry.is_null() {
            return E_INVALIDARG;
        }

        *foundEntry = core::ptr::null_mut();
        curEntry = (*this_).fCurrentEntry;
        if offset < 0 {
            while offset < 0 && !curEntry.is_null() {
                curEntry = (*curEntry).fPreviousEntry;
                offset += 1;
            }
        } else {
            while offset > 0 && !curEntry.is_null() {
                curEntry = (*curEntry).fNextEntry;
                offset -= 1;
            }
        }
        if curEntry.is_null() {
            return E_INVALIDARG;
        }

        *foundEntry = curEntry;

        return S_OK;
    }
    pub unsafe fn DeleteChain(&mut self, startHere: *mut CTravelEntry) {
        let this_: *mut Self = self;
        let mut startHere = startHere;
        let mut saveNext: *mut CTravelEntry;
        let mut itemSize: i32;

        let startEntryCount: i32 = (*this_).fEntryCount as i32;
        let _ = startEntryCount;

        if !(*startHere).fPreviousEntry.is_null() {
            (*(*startHere).fPreviousEntry).fNextEntry = core::ptr::null_mut();
            (*this_).fListTail = (*startHere).fPreviousEntry;
        } else {
            (*this_).fListHead = core::ptr::null_mut();
            (*this_).fListTail = core::ptr::null_mut();
        }
        while !startHere.is_null() {
            saveNext = (*startHere).fNextEntry;
            itemSize = (*startHere).GetSize();
            (*this_).fCurrentSize -= itemSize;
            (*startHere).Release();
            startHere = saveNext;
            (*this_).fEntryCount = (*this_).fEntryCount.wrapping_sub(1);
        }
    }
    pub unsafe fn AppendEntry(&mut self, afterEntry: *mut CTravelEntry, newEntry: *mut CTravelEntry) {
        let this_: *mut Self = self;
        if afterEntry.is_null() {
            (*this_).fListHead = newEntry;
            (*this_).fListTail = newEntry;
        } else {
            (*newEntry).fNextEntry = (*afterEntry).fNextEntry;
            (*afterEntry).fNextEntry = newEntry;
            (*newEntry).fPreviousEntry = afterEntry;
            if (*newEntry).fNextEntry.is_null() {
                (*this_).fListTail = newEntry;
            } else {
                (*(*newEntry).fNextEntry).fPreviousEntry = newEntry;
            }
        }
        (*this_).fEntryCount += 1;
    }
    pub unsafe fn AddEntry(&mut self, punk: *mut IUnknown, fIsLocalAnchor: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut newEntry: *mut CTravelEntry;
        let mut itemSize: i32;

        if punk.is_null() {
            return E_INVALIDARG;
        }
        newEntry = CTravelEntry__new_0(); // ATLTRY: no C++ exceptions to catch here
        if newEntry.is_null() {
            return E_OUTOFMEMORY;
        }
        (*newEntry).AddRef();
        if !(*this_).fCurrentEntry.is_null() && !(*(*this_).fCurrentEntry).fNextEntry.is_null() {
            (*this_).DeleteChain((*(*this_).fCurrentEntry).fNextEntry);
        }
        (*this_).AppendEntry((*this_).fCurrentEntry, newEntry);
        itemSize = (*newEntry).GetSize();
        (*this_).fCurrentSize += itemSize;
        (*this_).fCurrentEntry = newEntry;
        return S_OK;
    }
    pub unsafe fn UpdateEntry(&mut self, punk: *mut IUnknown, fIsLocalAnchor: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        if punk.is_null() {
            return E_INVALIDARG;
        }
        if (*this_).fCurrentEntry.is_null() {
            return E_UNEXPECTED;
        }
        return (*(*this_).fCurrentEntry).Update(punk, fIsLocalAnchor);
    }
    pub unsafe fn UpdateExternal(&mut self, punk: *mut IUnknown,
        punkHLBrowseContext: *mut IUnknown,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Travel(&mut self, punk: *mut IUnknown, iOffset: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut destinationEntry: *mut CTravelEntry = core::ptr::null_mut();
        let mut hResult: HRESULT;

        hResult = (*this_).FindRelativeEntry(iOffset, core::ptr::addr_of_mut!(destinationEntry));
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).fCurrentEntry = destinationEntry;
        hResult = (*destinationEntry).Invoke(punk);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn GetTravelEntry(&mut self, punk: *mut IUnknown, iOffset: i32, ppte: *mut *mut ITravelEntry) -> HRESULT {
        let this_: *mut Self = self;
        let mut destinationEntry: *mut CTravelEntry = core::ptr::null_mut();
        let mut hResult: HRESULT;

        hResult = (*this_).FindRelativeEntry(iOffset, core::ptr::addr_of_mut!(destinationEntry));
        if ((hResult) < 0) {
            return hResult;
        }
        hResult = (*destinationEntry).QueryInterface(&IID_ITravelEntry, ppte as *mut *mut core::ffi::c_void);
        if (FAILED_UNEXPECTEDLY!(hResult) < false) {
            return hResult;
        }

        return hResult;
    }
    pub unsafe fn FindTravelEntry(&mut self, punk: *mut IUnknown, pidl: LPCITEMIDLIST, ppte: *mut *mut ITravelEntry) -> HRESULT {
        let this_: *mut Self = self;
        if ppte.is_null() {
            return E_POINTER;
        }
        if punk.is_null() || pidl.is_null() {
            return E_INVALIDARG;
        }

        UNIMPLEMENTED!();

        return E_NOTIMPL;
    }
    pub unsafe fn GetToolTipText(&mut self, punk: *mut IUnknown, iOffset: i32, idsTemplate: i32, pwzText: LPWSTR, cchText: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut destinationEntry: *mut CTravelEntry = core::ptr::null_mut();
        let mut tempString: [wchar_t; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut templateString: [wchar_t; 200] = [0; 200];
        let mut hResult: HRESULT;

        if pwzText.is_null() {
            return E_POINTER;
        }
        if punk.is_null() || cchText == 0 {
            return E_INVALIDARG;
        }
        hResult = (*this_).FindRelativeEntry(iOffset, core::ptr::addr_of_mut!(destinationEntry));
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*destinationEntry).GetToolTipText(punk, tempString.as_mut_ptr());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        if iOffset < 0 {
            if LoadStringW(
                _AtlBaseModule.GetResourceInstance(),
                IDS_BACK,
                templateString.as_mut_ptr(),
                (core::mem::size_of::<[wchar_t; 200]>() / core::mem::size_of::<wchar_t>()) as i32,
            ) == 0
            {
                return HRESULT_FROM_WIN32!(GetLastError());
            }
        } else {
            if LoadStringW(
                _AtlBaseModule.GetResourceInstance(),
                IDS_FORWARD,
                templateString.as_mut_ptr(),
                (core::mem::size_of::<[wchar_t; 200]>() / core::mem::size_of::<wchar_t>()) as i32,
            ) == 0
            {
                return HRESULT_FROM_WIN32!(GetLastError());
            }
        }
        _snwprintf(pwzText, cchText as usize, templateString.as_ptr(), tempString.as_ptr());

        return S_OK;
    }
    pub unsafe fn InsertMenuEntries(&mut self, punk: *mut IUnknown, hmenu: HMENU, mut nPos: i32, idFirst: i32, idLast: i32, dwFlags: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut currentItem: *mut CTravelEntry;
        let mut menuItemInfo: MENUITEMINFO = core::mem::zeroed();
        let mut itemTextBuffer: [wchar_t; (MAX_PATH * 2) as _] = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        // TLMENUF_BACK - include back entries
        // TLMENUF_INCLUDECURRENT - include current entry, if TLMENUF_CHECKCURRENT then check the entry
        // TLMENUF_FORE - include next entries
        // if fore+back, list from oldest to newest
        // if back, list from newest to oldest
        // if fore, list from newest to oldest

        // don't forget to patch ampersands before adding to menu
        if punk.is_null() {
            return E_INVALIDARG;
        }
        if idLast <= idFirst {
            return E_INVALIDARG;
        }
        menuItemInfo.cbSize = core::mem::size_of::<MENUITEMINFO>() as u32;
        menuItemInfo.fMask = MIIM_FTYPE | MIIM_ID | MIIM_STATE | MIIM_STRING;
        menuItemInfo.fType = MFT_STRING;
        menuItemInfo.wID = idFirst as u32;
        menuItemInfo.fState = MFS_ENABLED;
        menuItemInfo.dwTypeData = itemTextBuffer.as_mut_ptr();
        if (dwFlags & TLMENUF_BACK) != 0
        {
            if (dwFlags & TLMENUF_FORE) != 0
            {
                currentItem = (*this_).fCurrentEntry;
                if !currentItem.is_null()
                {
                    while !(*currentItem).fPreviousEntry.is_null()
                    {
                        currentItem = (*currentItem).fPreviousEntry;
                    }
                }
                while currentItem != (*this_).fCurrentEntry
                {
                    hResult = (*currentItem).GetToolTipText(punk, itemTextBuffer.as_mut_ptr());
                    if hResult >= 0
                    {
                        FixAmpersands(itemTextBuffer.as_mut_ptr());

                        if InsertMenuItem(hmenu, (nPos) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(menuItemInfo)) != 0
                        {
                            nPos += 1;
                            menuItemInfo.wID += 1;
                        }
                    }
                    currentItem = (*currentItem).fNextEntry;
                }
            }
            else
            {
                currentItem = (*this_).fCurrentEntry;
                if !currentItem.is_null()
                {
                    currentItem = (*currentItem).fPreviousEntry;
                }
                while !currentItem.is_null()
                {
                    hResult = (*currentItem).GetToolTipText(punk, itemTextBuffer.as_mut_ptr());
                    if hResult >= 0
                    {
                        FixAmpersands(itemTextBuffer.as_mut_ptr());

                        if InsertMenuItem(hmenu, (nPos) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(menuItemInfo)) != 0
                        {
                            nPos += 1;
                            menuItemInfo.wID += 1;
                        }
                    }
                    currentItem = (*currentItem).fPreviousEntry;
                }
            }
        }
        if (dwFlags & TLMENUF_INCLUDECURRENT) != 0
        {
            if !(*this_).fCurrentEntry.is_null()
            {
                hResult = (*(*this_).fCurrentEntry).GetToolTipText(punk, itemTextBuffer.as_mut_ptr());
                if hResult >= 0
                {
                    FixAmpersands(itemTextBuffer.as_mut_ptr());
                    if (dwFlags & TLMENUF_CHECKCURRENT) != 0
                    {
                        menuItemInfo.fState |= MFS_CHECKED;
                    }

                    if InsertMenuItem(hmenu, (nPos) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(menuItemInfo)) != 0
                    {
                        nPos += 1;
                        menuItemInfo.wID += 1;
                    }
                    menuItemInfo.fState &= !MFS_CHECKED;
                }
            }
        }
        if (dwFlags & TLMENUF_FORE) != 0
        {
            currentItem = (*this_).fCurrentEntry;
            if !currentItem.is_null()
            {
                currentItem = (*currentItem).fNextEntry;
            }
            while !currentItem.is_null()
            {
                hResult = (*currentItem).GetToolTipText(punk, itemTextBuffer.as_mut_ptr());
                if hResult >= 0
                {
                    FixAmpersands(itemTextBuffer.as_mut_ptr());

                    if InsertMenuItem(hmenu, (nPos) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(menuItemInfo)) != 0
                    {
                        nPos += 1;
                        menuItemInfo.wID += 1;
                    }
                }
                currentItem = (*currentItem).fNextEntry;
            }
        }
        return S_OK;
    }
    pub unsafe fn Clone(&mut self, pptl: *mut *mut ITravelLog) -> HRESULT {
        let this_: *mut Self = self;
        if pptl.is_null() {
            return E_POINTER;
        }
        *pptl = core::ptr::null_mut();
        // duplicate the log
        UNIMPLEMENTED!();
        return E_NOTIMPL;
    }
    pub unsafe fn CountEntries(&mut self, punk: *mut IUnknown) -> DWORD {
        let this_: *mut Self = self;
        if punk == core::ptr::null_mut() {
            return (E_INVALIDARG) as DWORD;
        }
        return (*this_).fEntryCount;
    }
    pub unsafe fn Revert(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
}
