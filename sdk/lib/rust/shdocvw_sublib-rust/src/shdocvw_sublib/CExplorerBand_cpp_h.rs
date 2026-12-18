use crate::prelude::*;
use atl_rust::connpt::{AtlAdvise, AtlUnadvise};
use core::ffi::c_void;

// TVM_SORTCHILDRENCB (TV_FIRST + 19)




























impl CExplorerBand {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_ExplorerBand;
        return S_OK;
    }
    pub unsafe fn OnSelectionChanged(&mut self, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).Invoke__0(pidl);
    }
    pub unsafe fn Invoke__0(&mut self, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        /* Prevents navigation if selection is initiated inside the band */
        if (*this_).__base0.m_mtxBlockNavigate != 0 {
            return S_OK;
        }

        (*this_).__base0._UpdateBrowser(pidl, (FALSE) as BOOL, 0);
        (*this_).__base0.m_hwndTreeView.__base0.SetFocus();
        return S_OK;
    }
    pub unsafe fn GetTypeInfoCount(&mut self, pctinfo: *mut UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetTypeInfo(&mut self, iTInfo: UINT,
        lcid: LCID,
        ppTInfo: *mut *mut ITypeInfo,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetIDsOfNames(&mut self, riid: &IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
        let this_: *mut Self = self;
        UNIMPLEMENTED!();
        return E_NOTIMPL;
    }
    pub unsafe fn Invoke__1(&mut self, dispIdMember: DISPID, riid: &IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        match (dispIdMember) as u32 {
            DISPID_DOWNLOADCOMPLETE | DISPID_NAVIGATECOMPLETE2 => {
                (*this_)._NavigateToCurrentFolder();
                return S_OK;
            }
            _ => {}
        }
        return E_INVALIDARG;
    }
    pub unsafe fn _GetRootCsidl__body(&mut self) -> INT {
        let this_: *mut Self = self;
        (CSIDL_DESKTOP as i32)
    }
    pub unsafe fn _GetTVStyle__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | TVS_HASLINES | TVS_HASBUTTONS | TVS_SHOWSELALWAYS | TVS_EDITLABELS
    }
    pub unsafe fn _GetTVExStyle__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn _GetEnumFlags__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        SHCONTF_FOLDERS
    }
    pub unsafe fn _CreateTreeView__body(&mut self, hwndParent: HWND) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = (*this_).__base0._CreateTreeView__body(hwndParent);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        // Insert the root node
        (*this_).__base0.m_hRoot = (*this_).__base0._InsertItem__0(
            core::ptr::null_mut(),
            (*this_).__base0.m_pDesktop.Get(),
            (*this_).__base0.m_pidlRoot.Get(),
            (*this_).__base0.m_pidlRoot.Get(),
            FALSE as BOOL
        );
        if (*this_).__base0.m_hRoot.is_null() {
            return E_FAIL;
        }
        TreeView_Expand!((*this_).__base0.m_hwndTreeView.op_to_HWND(),
            (*this_).__base0.m_hRoot,
            TVE_EXPAND
        );

        // Navigate to current folder position
        (*this_)._NavigateToCurrentFolder();

        // Register browser connection endpoint
        let mut browserService: CComPtr<IWebBrowser2> = CComPtr::new();
        // CExplorerBand.cpp:127: SID_SWebBrowserApp, IID_PPV_ARG(IWebBrowser2, &browserService).
        hr = IUnknown_QueryService(
            (*this_).__base0.m_pSite.Get(),
            &IID_IWebBrowserApp,
            &IID_IWebBrowser2,
            browserService.GetAddressOf() as *mut *mut core::ffi::c_void
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        // Communicate via IDispatch
        hr = AtlAdvise(
            browserService.Get() as *mut IUnknown,
            &mut (*this_).__base3 as *mut IDispatch,
            &DIID_DWebBrowserEvents,
            &mut (*this_).__base0.m_adviseCookie
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        return hr;
    }
    pub unsafe fn _DestroyTreeView__body(&mut self) {
        let this_: *mut Self = self;
        let mut browserService: CComPtr<IWebBrowser2> = CComPtr::new();
        let hr: HRESULT = IUnknown_QueryService(
            (*this_).__base0.m_pSite.Get(),
            &IID_IWebBrowserApp,
            &IID_IWebBrowser2,
            browserService.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        AtlUnadvise(
            browserService.Get() as *mut core::ffi::c_void,
            &DIID_DWebBrowserEvents,
            (*this_).__base0.m_adviseCookie,
        );

        (*this_).__base0._DestroyTreeView__body();
    }
    pub unsafe fn _WantsRootItem__body(&mut self) -> BOOL {
        let this_: *mut Self = self;
        (TRUE as i32)
    }
    pub unsafe fn _GetTitle__body(&mut self, pszTitle: LPWSTR, cchTitle: INT) -> BOOL {
        let this_: *mut Self = self;
        return LoadStringW(instance, IDS_FOLDERSLABEL, pszTitle, cchTitle);
    }
    pub unsafe fn _SortItems__body(&mut self, hParent: HTREEITEM) {
        let this_: *mut Self = self;
        let mut sortCallback: TVSORTCB = core::mem::zeroed();
        (*(&mut sortCallback as *mut TVSORTCB)).hParent = hParent;
        (*(&mut sortCallback as *mut TVSORTCB)).lpfnCompare = Some(CExplorerBand::_CompareTreeItems);
        (*(&mut sortCallback as *mut TVSORTCB)).lParam = (*this_).__base0.m_pDesktop.Get() as LPARAM; // m_pDesktop is not a pointer
        SendMessageW(
            (*this_).__base0.m_hwndTreeView.op_to_HWND(),
            TVM_SORTCHILDRENCB,
            (0) as WPARAM,
            &mut sortCallback as *mut TVSORTCB as LPARAM,
        );
    }
    pub unsafe fn _NavigateToCurrentFolder(&mut self) -> BOOL {
        let this_: *mut Self = self;
        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let hr: HRESULT = (*this_).__base0._GetCurrentLocation(pidl.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return (FALSE) as BOOL;
        }

        // Find PIDL into our explorer
        (*this_).__base0.m_mtxBlockNavigate += 1;
        let mut hItem: HTREEITEM = core::mem::zeroed();
        let result: BOOL = (*this_)._NavigateToPIDL(
            pidl.Get() as LPCITEMIDLIST,
            &mut hItem as *mut HTREEITEM,
            (TRUE) as BOOL,
            (FALSE) as BOOL,
            (TRUE) as BOOL,
        );
        (*this_).__base0.m_mtxBlockNavigate -= 1;

        return result;
    }
    pub unsafe fn _NavigateToPIDL(&mut self, dest: LPCITEMIDLIST, phItem: *mut HTREEITEM, bExpand: BOOL, bInsert: BOOL, bSelect: BOOL) -> BOOL {
        let this_: *mut Self = self;
        if phItem.is_null() {
            return (FALSE) as BOOL;
        }

        *phItem = core::ptr::null_mut();

        let mut hItem: HTREEITEM = TreeView_GetFirstVisible!((*this_).__base0.m_hwndTreeView.op_to_HWND());
        let mut hParent: HTREEITEM = core::ptr::null_mut();
        let mut tmp: HTREEITEM = core::ptr::null_mut();
        loop {
            let pItemData: *mut CItemData = (*this_).__base0._GetItemData__0(hItem);
            if pItemData.is_null() {
                return (FALSE) as BOOL;
            }

            // If we found our node, give it back
            if (*(*this_).__base0.m_pDesktop.Get()).CompareIDs(0, (*pItemData).absolutePidl.Get() as LPCITEMIDLIST, dest) == 0 {
                if bSelect != 0 {
                    TreeView_SelectItem!((*this_).__base0.m_hwndTreeView.op_to_HWND(), hItem);
                }
                *phItem = hItem;
                return (TRUE) as BOOL;
            }

            // Check if we are a parent of the requested item
            let mut tvItem: TVITEMW = core::mem::zeroed();
            let relativeChild: LPITEMIDLIST = ILFindChild((*pItemData).absolutePidl.Get(), dest);
            if !relativeChild.is_null() {
                // Notify treeview we have children
                tvItem.mask = TVIF_CHILDREN;
                tvItem.hItem = hItem;
                tvItem.cChildren = 1;
                TreeView_SetItem!((*this_).__base0.m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(tvItem));

                // If we can expand and the node isn't expanded yet, do it
                if bExpand != 0 {
                    if (*pItemData).expanded == 0 {
                        (*this_).__base0._InsertSubitems(hItem, (*pItemData).absolutePidl.Get() as LPCITEMIDLIST);
                        (*pItemData).expanded = (TRUE as i32);
                    }
                    TreeView_Expand!((*this_).__base0.m_hwndTreeView.op_to_HWND(), hItem, TVE_EXPAND);
                }

                // Try to get a child
                tmp = TreeView_GetChild!((*this_).__base0.m_hwndTreeView.op_to_HWND(), hItem);
                if !tmp.is_null() {
                    // We have a child, let's continue with it
                    hParent = hItem;
                    hItem = tmp;
                    continue;
                }

                if bInsert != 0 && (*pItemData).expanded != 0 {
                    // Happens when we have to create a subchild inside a child
                    hItem = (*this_).__base0._InsertItem__1(hItem, dest, relativeChild, TRUE as BOOL);
                }

                // We end up here, without any children, so we found nothing
                // Tell the parent node it has children
                ZeroMemory!(core::ptr::addr_of_mut!(tvItem) as *mut core::ffi::c_void, core::mem::size_of::<TVITEMW>());
                return (FALSE) as BOOL;
            }

            // Find sibling
            tmp = TreeView_GetNextSibling!((*this_).__base0.m_hwndTreeView.op_to_HWND(), hItem);
            if !tmp.is_null() {
                hItem = tmp;
                continue;
            }

            if bInsert != 0 {
                hItem = (*this_).__base0._InsertItem__1(hParent, dest, ILFindLastID(dest), TRUE as BOOL);
                *phItem = hItem;
                return (TRUE) as BOOL;
            }

            return (FALSE) as BOOL;
        }

        UNREACHABLE!();
    }
    pub unsafe extern "system" fn _CompareTreeItems(p1: LPARAM, p2: LPARAM, p3: LPARAM) -> i32 {
        let info1: *mut CItemData = p1 as *mut CItemData;
        let info2: *mut CItemData = p2 as *mut CItemData;
        let pDesktop: *mut IShellFolder = p3 as *mut IShellFolder;
        let hr: HRESULT = (*pDesktop).CompareIDs(0, (*info1).absolutePidl.Get(), (*info2).absolutePidl.Get());
        if ((hr) < 0) {
            return 0;
        }
        return (HRESULT_CODE!(hr) as i16) as i32;
    }
}
