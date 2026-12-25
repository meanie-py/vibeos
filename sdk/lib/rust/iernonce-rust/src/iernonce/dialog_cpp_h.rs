use crate::prelude::*;
use core::ffi::c_void;





#[no_mangle]
pub unsafe extern "C" fn CreateBoldFont(hOrigFont: HFONT) -> HFONT {
    let mut fontAttributes: LOGFONTW = core::mem::zeroed();
    GetObjectW(hOrigFont as _, core::mem::size_of::<LOGFONTW>() as i32, core::ptr::addr_of_mut!(fontAttributes) as *mut _);
    fontAttributes.lfWeight = (FW_BOLD as i32);

    return CreateFontIndirectW(core::ptr::addr_of_mut!(fontAttributes));
}
#[no_mangle]
pub unsafe extern "system" fn RunOnceExExecThread(Param: LPVOID) -> u32 {
    let mut pProgressDlg: *mut ProgressDlg = Param as *mut ProgressDlg;

    (*(*pProgressDlg).m_RunOnceExInst).Exec((*pProgressDlg).__base0.m_hWnd);
    return 0;
}

impl ProgressDlg {
    pub unsafe fn __ctor_0(&mut self, RunOnceExInst: &mut RunOnceExInstance) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_hListBox = core::ptr::null_mut();
        (*this_).m_hBoldFont = core::ptr::null_mut();
        (*this_).m_PointedItem = 0;
        (*this_).m_RunOnceExInst = RunOnceExInst as *mut RunOnceExInstance;
    }
    pub unsafe fn RunDialogBox(&mut self) -> BOOL {
        let this_: *mut Self = self;
        // Show the dialog and run the items only when the list is not empty.
        if (*(*this_).m_RunOnceExInst).m_SectionList.GetSize() != 0 {
            return ((*this_).DoModal(GetActiveWindow(), 0) == 1) as BOOL;
        }
        return (TRUE) as BOOL;
    }
    pub unsafe fn CalcTextRect(&mut self, lpText: LPCWSTR, pRect: *mut RECT) {
        let this_: *mut Self = self;
        let hdc: HDC = GetDC((*this_).m_hListBox);
        GetClientRect((*this_).m_hListBox, pRect);

        (*pRect).bottom = (*pRect).top;
        (*pRect).left += ITEM_LEFTPADDING;

        let OldFont: HFONT = SelectFont!(hdc, (*this_).__base0.GetFont());
        DrawTextW(hdc, lpText, -1, pRect, DT_CALCRECT | DT_WORDBREAK);
        SelectFont!(hdc, OldFont);
        ReleaseDC((*this_).m_hListBox, hdc);

        (*pRect).bottom -= (*pRect).top;
        (*pRect).bottom += ITEM_VPADDING * 2;
        (*pRect).top = 0;
        (*pRect).right -= (*pRect).left;
        (*pRect).left = 0;
    }
    pub unsafe fn ResizeListBoxAndDialog(&mut self, NewHeight: i32) {
        let this_: *mut Self = self;
        let mut ListBoxRect: RECT = core::mem::zeroed();
        let mut DlgRect: RECT = core::mem::zeroed();
        GetWindowRect((*this_).m_hListBox, core::ptr::addr_of_mut!(ListBoxRect));
        (*this_).__base0.GetWindowRect(core::ptr::addr_of_mut!(DlgRect));

        let HeightDiff: i32 = NewHeight - (ListBoxRect.bottom - ListBoxRect.top);

        SetWindowPos(
            (*this_).m_hListBox,
            core::ptr::null_mut(),
            0,
            0,
            ListBoxRect.right - ListBoxRect.left,
            NewHeight,
            SWP_NOMOVE | SWP_NOZORDER | SWP_SHOWWINDOW,
        );

        (*this_).__base0.SetWindowPos(
            HWND_TOP,
            0,
            0,
            DlgRect.right - DlgRect.left,
            DlgRect.bottom - DlgRect.top + HeightDiff,
            SWP_NOMOVE | SWP_NOZORDER | SWP_SHOWWINDOW,
        );
    }
    pub unsafe fn ProcessWindowMessage(&mut self, hwnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM, lResult: &mut LRESULT, dwMsgMapID: DWORD) -> BOOL {
        let this_: *mut Self = self;
        *lResult = 0;
        match message {
            WM_INITDIALOG => {
                if !(*(*this_).m_RunOnceExInst).m_Title.IsEmpty() {
                    (*this_).__base0.SetWindowTextW((*(*this_).m_RunOnceExInst).m_Title.GetString());
                }

                (*this_).m_hListBox = (*this_).__base0.GetDlgItem((IDC_LB_ITEMS as i32));

                (*this_).m_hBoldFont = CreateBoldFont((*this_).__base0.GetFont());

                (*this_).m_hArrowBmp = LoadBitmapW(core::ptr::null_mut(), MAKEINTRESOURCE!(OBM_MNARROW));
                GetObjectW(((*this_).m_hArrowBmp).cast(), core::mem::size_of::<BITMAP>() as _, core::ptr::addr_of_mut!((*this_).m_ArrowBmp) as _);

                // Add all sections with non-empty title into listbox
                let mut TotalHeight: i32 = 0;
                let mut i: i32 = 0;
                while i < (*(*this_).m_RunOnceExInst).m_SectionList.GetSize() {
                    let Section: &mut RunOnceExSection = &mut *(*(*this_).m_RunOnceExInst).m_SectionList.GetAt(i);

                    if !Section.m_SectionTitle.IsEmpty() {
                        let Index: INT = ListBox_AddString!((*this_).m_hListBox, Section.m_SectionTitle.GetString());
                        TotalHeight += ListBox_GetItemHeight!((*this_).m_hListBox, Index);
                        ListBox_SetItemData!((*this_).m_hListBox, Index, i);
                    }
                    i += 1;
                }

                // Remove the sunken-edged border from the listbox.
                SetWindowLongPtr((*this_).m_hListBox, GWL_EXSTYLE, GetWindowLongPtr((*this_).m_hListBox, GWL_EXSTYLE) & !(WS_EX_CLIENTEDGE as LONG_PTR));

                (*this_).ResizeListBoxAndDialog(TotalHeight);

                // Launch a thread to execute tasks.
                let hThread: HANDLE = _beginthreadex(core::ptr::null_mut(), 0, Some(RunOnceExExecThread), this_ as _, 0, core::ptr::null_mut()) as HANDLE;
                if hThread == INVALID_HANDLE_VALUE {
                    (*this_).EndDialog(0);
                    return (TRUE) as BOOL;
                }
                CloseHandle(hThread);

                *lResult = TRUE as LRESULT; // set keyboard focus to the dialog box control.
            }

            WM_MEASUREITEM => {
                let pMeasureItem: PMEASUREITEMSTRUCT = lParam as PMEASUREITEMSTRUCT;
                let mut TextRect: RECT = core::mem::zeroed();

                let mut ItemText = CStringW::new();
                ListBox_GetText!((*this_).m_hListBox, (*pMeasureItem).itemID,
                                ItemText.GetBuffer(ListBox_GetTextLen!((*this_).m_hListBox,
                                (*pMeasureItem).itemID) + 1));

                (*this_).CalcTextRect(ItemText.GetString(), core::ptr::addr_of_mut!(TextRect));

                ItemText.ReleaseBuffer();

                (*pMeasureItem).itemHeight = (TextRect.bottom - TextRect.top) as _;
                (*pMeasureItem).itemWidth = (TextRect.right - TextRect.left) as _;
            }

            WM_DRAWITEM => {
                let pDrawItem: LPDRAWITEMSTRUCT = lParam as LPDRAWITEMSTRUCT;
                let mut ItemText = CStringW::new();

                ListBox_GetText!((*this_).m_hListBox, (*pDrawItem).itemID,
                                ItemText.GetBuffer(ListBox_GetTextLen!((*this_).m_hListBox,
                                (*pDrawItem).itemID) + 1));

                SetBkMode((*pDrawItem).hDC, (TRANSPARENT as i32));

                let mut hOldFont: HFONT = core::ptr::null_mut();
                if (*this_).m_PointedItem == (*pDrawItem).itemData as INT {
                    let hCompDC: HDC = CreateCompatibleDC((*pDrawItem).hDC);

                    SelectBitmap!(hCompDC, (*this_).m_hArrowBmp);

                    let IconLeftPadding: i32 = (ITEM_LEFTPADDING - (*this_).m_ArrowBmp.bmWidth) / 2;
                    let IconTopPadding: i32 = ((*pDrawItem).rcItem.bottom - (*pDrawItem).rcItem.top - (*this_).m_ArrowBmp.bmHeight) / 2;

                    BitBlt((*pDrawItem).hDC, IconLeftPadding, (*pDrawItem).rcItem.top + IconTopPadding,
                           (*this_).m_ArrowBmp.bmWidth, (*this_).m_ArrowBmp.bmHeight, hCompDC, 0, 0, SRCAND);

                    DeleteDC(hCompDC);

                    hOldFont = SelectFont!((*pDrawItem).hDC, (*this_).m_hBoldFont);
                }

                (*pDrawItem).rcItem.left += ITEM_LEFTPADDING;
                (*pDrawItem).rcItem.top += ITEM_VPADDING;
                DrawTextW((*pDrawItem).hDC, ItemText.GetString(), -1,
                          core::ptr::addr_of_mut!((*pDrawItem).rcItem), DT_WORDBREAK);

                if !hOldFont.is_null() {
                    SelectFont!((*pDrawItem).hDC, hOldFont);
                }
                ItemText.ReleaseBuffer();
            }

            WM_SETINDEX => {
                if (wParam as i32) == (*(*this_).m_RunOnceExInst).m_SectionList.GetSize() {
                    // All sections are handled, lParam is bSuccess.
                    (*this_).EndDialog(lParam);
                }
                (*this_).m_PointedItem = wParam as INT;
                (*this_).__base0.InvalidateRect(core::ptr::null_mut(), (TRUE as i32));
            }

            WM_CTLCOLORLISTBOX => {
                *lResult = GetStockBrush!(NULL_BRUSH) as LRESULT;
            }

            WM_DESTROY => {
                DeleteObject(((*this_).m_hArrowBmp).cast());
                DeleteFont!((*this_).m_hBoldFont);
            }

            _ => {}
        }
        (TRUE as i32)
    }
}
