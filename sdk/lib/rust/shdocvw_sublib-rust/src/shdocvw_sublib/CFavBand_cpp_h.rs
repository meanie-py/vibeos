use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_270E4598E104: [WCHAR; 13] = [0x0062, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0075, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_D30E8899E227: [WCHAR; 12] = [0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];

use core::ffi::c_void;

impl CFavBand {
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
        *pClassID = CLSID_SH_FavBand;
        return S_OK;
    }
    pub unsafe fn OnSelectionChanged(&mut self, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        let mut pidlTarget: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let mut attrs: DWORD = SFGAO_FOLDER | SFGAO_LINK;
        let mut hr: HRESULT = (*this_).__base0.GetNavigateTarget(pidl, pidlTarget.GetAddressOf(), core::ptr::addr_of_mut!(attrs));
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        if (attrs & (SFGAO_FOLDER | SFGAO_LINK)) == (SFGAO_FOLDER | SFGAO_LINK) {
            return (*this_).__base0._UpdateBrowser(pidlTarget.Get(), (FALSE) as BOOL, 0);
        }

        if attrs & SFGAO_FOLDER != 0 {
            let mut hItem: HTREEITEM = TreeView_GetSelection!((*this_).__base0.m_hwndTreeView.op_to_HWND());
            let mut pItemData: *mut CItemData = (*this_).__base0._GetItemData__0(hItem);
            if !pItemData.is_null() && (*pItemData).expanded == 0 {
                (*this_).__base0._InsertSubitems(hItem, (*pItemData).absolutePidl.Get());
                (*pItemData).expanded = (TRUE as i32);
            }
            TreeView_Expand!((*this_).__base0.m_hwndTreeView.op_to_HWND(), hItem, TVE_EXPAND);
            return S_OK;
        }

        let mut info: SHELLEXECUTEINFOW = core::mem::zeroed();
        info.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_FLAG_NO_UI | SEE_MASK_IDLIST;
        info.hwnd = (*this_).__base0.__base0.m_hWnd;
        info.nShow = (SW_SHOWNORMAL as i32);
        info.lpIDList = pidlTarget.Get() as *mut core::ffi::c_void;
        ShellExecuteExW(core::ptr::addr_of_mut!(info));
        return hr;
    }
    pub unsafe fn _GetRootCsidl__body(&mut self) -> INT {
        let this_: *mut Self = self;
        (CSIDL_FAVORITES as i32)
    }
    pub unsafe fn _GetTVStyle__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        TVS_NOHSCROLL | TVS_NONEVENHEIGHT | TVS_FULLROWSELECT | TVS_INFOTIP | TVS_SHOWSELALWAYS | TVS_EDITLABELS | WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN | WS_TABSTOP
    }
    pub unsafe fn _GetTVExStyle__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        WS_EX_CLIENTEDGE
    }
    pub unsafe fn _GetEnumFlags__body(&mut self) -> DWORD {
        let this_: *mut Self = self;
        SHCONTF_FOLDERS | SHCONTF_NONFOLDERS
    }
    pub unsafe fn _GetTitle__body(&mut self, pszTitle: LPWSTR, cchTitle: INT) -> BOOL {
        let this_: *mut Self = self;
        let hShell32: HINSTANCE = LoadLibraryExW(CPP_COM_WSTR_D30E8899E227.as_ptr(), core::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
        if !hShell32.is_null() {
            LoadStringW(hShell32, IDS_FAVORITES, pszTitle, cchTitle);
            FreeLibrary(hShell32);
            return (TRUE) as BOOL;
        }
        return (FALSE) as BOOL;
    }
    pub unsafe fn _CreateTreeView__body(&mut self, hwndParent: HWND) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = (*this_).__base0._CreateTreeView__body(hwndParent);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        TreeView_SetItemHeight!((*this_).__base0.m_hwndTreeView.op_to_HWND(), 24);
        (*this_).__base0._InsertSubitems(TVI_ROOT, (*this_).__base0.m_pidlRoot.m_pData);
        return hr;
    }
    pub unsafe fn _CreateToolbar__body(&mut self, hwndParent: HWND) -> HRESULT {
        let this_: *mut Self = self;
        // CFavBand.cpp:72 `#define IDB_SHELL_EXPLORER_SM 216 // Borrowed from browseui.dll`,
        // scoped to this function by its #undef.
        const IDB_SHELL_EXPLORER_SM: u16 = 216;
        let hinstBrowseUI: HINSTANCE = LoadLibraryExW(CPP_COM_WSTR_270E4598E104.as_ptr(), core::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
        ATLASSERT!(hinstBrowseUI);
        let mut hbmToolbar: HBITMAP = core::ptr::null_mut();
        if !hinstBrowseUI.is_null() {
            hbmToolbar = LoadBitmapW(hinstBrowseUI, MAKEINTRESOURCEW!(IDB_SHELL_EXPLORER_SM));
            FreeLibrary(hinstBrowseUI);
        }
        ATLASSERT!(hbmToolbar);
        if hbmToolbar.is_null() {
            return E_FAIL;
        }

        (*this_).__base0.m_hToolbarImageList = ImageList_Create(16, 16, ILC_COLOR32, 0, 8);
        ATLASSERT!((*this_).__base0.m_hToolbarImageList);
        if (*this_).__base0.m_hToolbarImageList.is_null() {
            return E_FAIL;
        }

        ImageList_Add((*this_).__base0.m_hToolbarImageList, hbmToolbar, core::ptr::null_mut());
        DeleteObject((hbmToolbar).cast());

        let style: DWORD = WS_CHILD | WS_VISIBLE | TBSTYLE_FLAT | TBSTYLE_LIST | CCS_NODIVIDER |
            TBSTYLE_WRAPABLE;
        let hwndTB: HWND = CreateWindowExW(0, (TOOLBARCLASSNAMEW).as_ptr(), core::ptr::null_mut(), style, 0, 0, 0, 0, hwndParent,
            UlongToHandle!(IDW_TOOLBAR) as HMENU, instance, core::ptr::null_mut());
        ATLASSERT!(hwndTB);
        if hwndTB.is_null() {
            return E_FAIL;
        }

        (*this_).__base0.m_hwndToolbar.__base0.Attach(hwndTB);
        (*this_).__base0.m_hwndToolbar.__base0.SendMessageW__0(TB_BUTTONSTRUCTSIZE, core::mem::size_of::<TBBUTTON>() as WPARAM, 0);
        (*this_).__base0.m_hwndToolbar.__base0.SendMessageW__0(TB_SETIMAGELIST, 0, (*this_).__base0.m_hToolbarImageList as LPARAM);
        (*this_).__base0.m_hwndToolbar.__base0.SendMessageW__0(TB_SETEXTENDEDSTYLE, 0, (TBSTYLE_EX_MIXEDBUTTONS) as LPARAM);

        let mut szzAdd: [WCHAR; (MAX_PATH) as _] = core::mem::zeroed();
        let mut szzOrganize: [WCHAR; (MAX_PATH) as _] = core::mem::zeroed();
        ZeroMemory!(szzAdd.as_mut_ptr() as *mut core::ffi::c_void, core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>());
        ZeroMemory!(szzOrganize.as_mut_ptr() as *mut core::ffi::c_void, core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>());
        LoadStringW(instance, IDS_ADD, szzAdd.as_mut_ptr(), (_countof!(szzAdd)) as i32);
        LoadStringW(instance, IDS_ORGANIZE, szzOrganize.as_mut_ptr(), (_countof!(szzOrganize)) as i32);

        let mut tbb: [TBBUTTON; 2] = core::mem::zeroed();
        let _tbb_first_init = 0;
        let mut iButton: INT = 0;
        tbb[iButton as usize].iBitmap = 3;
        tbb[iButton as usize].idCommand = (ID_ADD as i32);
        tbb[iButton as usize].fsState = (TBSTATE_ENABLED as u8);
        tbb[iButton as usize].fsStyle = ((BTNS_BUTTON | BTNS_AUTOSIZE | BTNS_SHOWTEXT) as u8);
        tbb[iButton as usize].iString = ((*this_).__base0.m_hwndToolbar.__base0.SendMessageW__0((TB_ADDSTRING) as UINT, 0, szzAdd.as_mut_ptr() as LPARAM) as INT) as _;
        iButton += 1;
        tbb[iButton as usize].iBitmap = 42;
        tbb[iButton as usize].idCommand = (ID_ORGANIZE as i32);
        tbb[iButton as usize].fsState = (TBSTATE_ENABLED as u8);
        tbb[iButton as usize].fsStyle = ((BTNS_BUTTON | BTNS_AUTOSIZE | BTNS_SHOWTEXT) as u8);
        tbb[iButton as usize].iString = ((*this_).__base0.m_hwndToolbar.__base0.SendMessageW__0((TB_ADDSTRING) as UINT, 0, szzOrganize.as_mut_ptr() as LPARAM) as INT) as _;
        iButton += 1;
        ATLASSERT!(iButton == _countof!(tbb));
        (*this_).__base0.m_hwndToolbar.__base0.SendMessageW__0((TB_ADDBUTTONS) as UINT, iButton as WPARAM, core::ptr::addr_of_mut!(tbb) as LPARAM);

        return S_OK;
    }
    pub unsafe fn _WantsRootItem__body(&mut self) -> BOOL {
        let this_: *mut Self = self;
        (FALSE as i32)
    }
    pub unsafe fn _SortItems__body(&mut self, hParent: HTREEITEM) {
        let this_: *mut Self = self;
        // Sort by name
        SendMessageW((*this_).__base0.m_hwndTreeView.op_to_HWND(), TVM_SORTCHILDREN, (0) as WPARAM, hParent as LPARAM);
    }
}
