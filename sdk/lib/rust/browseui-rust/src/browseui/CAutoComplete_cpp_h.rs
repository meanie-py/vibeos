use crate::prelude::*;

// C's layout of the thread block (CAutoComplete.h), as clang lays it out: each CStringW is
// ATL's one pointer, so m_innerList follows m_strText directly.
#[cfg(target_pointer_width = "32")]
const _: () = core::assert!(
    core::mem::size_of::<AC_THREAD>() == 44
        && core::mem::offset_of!(AC_THREAD, m_innerList) == 12
        && core::mem::offset_of!(AC_THREAD, m_outerList) == 24
);
#[cfg(target_pointer_width = "64")]
const _: () = core::assert!(
    core::mem::size_of::<AC_THREAD>() == 64
        && core::mem::offset_of!(AC_THREAD, m_innerList) == 24
        && core::mem::offset_of!(AC_THREAD, m_outerList) == 40
);
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_BE5A8F5FF888: [WCHAR; 18] = [0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000];

use core::ffi::c_void;

extern "system" {
    fn SendMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
}

// ---- file-scope preamble (translated) ----
pub type list_t = CSimpleArray<CStringW>;
pub static mut s_hMouseHook: HHOOK = core::ptr::null_mut();
pub static mut s_hWatchWnd: HWND = core::ptr::null_mut();


























































































unsafe fn DropPrefix(str: &CStringW, strBody: &mut CStringW) -> BOOL {
    let mut iPrefix: usize = 0;
    while iPrefix < _countof!(s_prefixes) as usize {
        let psz: LPCWSTR = s_prefixes[iPrefix].psz;
        let cch: INT = s_prefixes[iPrefix].cch;
        if StrCmpNIW(str.GetString(), psz, cch) == 0 {
            *strBody = str.Mid(cch);
            return (TRUE) as BOOL;
        }
        iPrefix += 1;
    }
    *strBody = CStringW::from_ptr(str.GetString());
    return (FALSE) as BOOL;
}

unsafe fn DoesMatch(strTarget: &CStringW, strText: &CStringW) -> BOOL {
    let mut strBody = CStringW::new();
    if DropPrefix(strTarget, &mut strBody) != 0 {
        if StrCmpNIW(strBody.GetString(), strText.GetString(), strText.GetLength()) == 0 {
            return (TRUE) as BOOL;
        }
    } else if StrCmpNIW(strTarget.GetString(), strText.GetString(), strText.GetLength()) == 0 {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "system" fn MouseProc(nCode: INT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    if s_hMouseHook.is_null() {
        return 0; // do default
    }
    // if the user clicked the outside of s_hWatchWnd, then hide the drop-down window
    if nCode == (HC_ACTION as INT) && // an action?
        !s_hWatchWnd.is_null() && IsWindow(s_hWatchWnd) != 0 && // s_hWatchWnd is valid?
        GetCapture() == core::ptr::null_mut() // no capture? (dragging something?)
    {
        let mut rc: RECT = core::mem::zeroed();
        let pMouseHook: *mut MOUSEHOOKSTRUCT = lParam as *mut MOUSEHOOKSTRUCT;
        // switch (wParam) { case ...: { ... break; } }
        if wParam == (WM_LBUTTONDOWN as WPARAM) || wParam == (WM_LBUTTONUP as WPARAM) ||
           wParam == (WM_RBUTTONDOWN as WPARAM) || wParam == (WM_RBUTTONUP as WPARAM) ||
           wParam == (WM_MBUTTONDOWN as WPARAM) || wParam == (WM_MBUTTONUP as WPARAM) ||
           wParam == (WM_NCLBUTTONDOWN as WPARAM) || wParam == (WM_NCLBUTTONUP as WPARAM) ||
           wParam == (WM_NCRBUTTONDOWN as WPARAM) || wParam == (WM_NCRBUTTONUP as WPARAM) ||
           wParam == (WM_NCMBUTTONDOWN as WPARAM) || wParam == (WM_NCMBUTTONUP as WPARAM)
        {
            GetWindowRect(s_hWatchWnd, core::ptr::addr_of_mut!(rc));
            if PtInRect(core::ptr::addr_of_mut!(rc), core::mem::transmute((*pMouseHook).pt)) == 0 { // outside of s_hWatchWnd?
                ShowWindowAsync(s_hWatchWnd, (SW_HIDE as i32)); // hide it
            }
        }
    }
    return CallNextHookEx(s_hMouseHook, nCode, wParam, lParam); // go next hook
}

unsafe fn compare1(str1: *const CStringW, str2: *const CStringW) -> INT {
    let mut s1 = CStringW::new();
    let mut s2 = CStringW::new();
    DropPrefix(&*str1, &mut s1);
    DropPrefix(&*str2, &mut s2);
    return s1.CompareNoCase(s2.GetString());
}

unsafe extern "C" fn pivot(list: *mut list_t, i: INT, j: INT) -> INT {
    let mut k: INT = i + 1;
    while k <= j && compare1(core::ptr::addr_of!((&(*list))[i as usize]), core::ptr::addr_of!((&(*list))[k as usize])) == 0 {
        k += 1;
    }
    if k > j {
        return -1;
    }
    if compare1(core::ptr::addr_of!((&(*list))[i as usize]), core::ptr::addr_of!((&(*list))[k as usize])) >= 0 {
        return i;
    }
    return k;
}

unsafe fn partition(list: &mut list_t, i: INT, j: INT, x: &CStringW) -> INT {
    let mut left: INT = i;
    let mut right: INT = j;
    while left <= right {
        while left <= j && compare1(&list[left as usize], x) < 0 {
            left += 1;
        }
        while right >= i && compare1(&list[right as usize], x) >= 0 {
            right -= 1;
        }
        if left > right {
            break;
        }

        let tmp: CStringW = list[left as usize].clone();
        list[left as usize] = list[right as usize].clone();
        list[right as usize] = tmp;

        left += 1;
        right -= 1;
    }
    return left;
}

unsafe extern "C" fn quicksort(list: *mut list_t, i: INT, j: INT) {
    if i == j {
        return;
    }
    let p: INT = pivot(list, i, j);
    if p == -1 {
        return;
    }
    let x: *const CStringW = core::ptr::addr_of!((&(*list))[p as usize]);
    let k: INT = partition(&mut *list, i, j, &*x);
    quicksort(list, i, k - 1);
    quicksort(list, k, j);
}

unsafe extern "C" fn DoSort(list: *mut list_t) {
    if (*list).GetSize() <= 1 { // sanity check
        return;
    }
    quicksort(list, 0, (*list).GetSize() - 1); // quick sort
}

unsafe extern "C" fn DoUnique(list: *mut list_t) -> INT {
    let mut first: INT = 0;
    let last: INT = (*list).GetSize();
    if first == last {
        return last;
    }
    let mut result: INT = first;
    loop {
        first += 1;
        if first == last {
            break;
        }
        if compare1(&(&(*list))[result as usize], &(&(*list))[first as usize]) != 0 {
            result += 1;
            (&mut (*list))[result as usize] = (&(*list))[first as usize].clone();
        }
    }
    result += 1;
    return result;
}

unsafe extern "C" fn DoUniqueAndTrim(list: *mut list_t) {
    let last: INT = DoUnique(list);
    while (*list).GetSize() > last {
        (*list).RemoveAt(last);
    }
}

unsafe extern "C" fn RangeCompare(x: *const core::ffi::c_void, y: *const core::ffi::c_void) -> i32 {
    let a: *const RANGE = x as *const RANGE;
    let b: *const RANGE = y as *const RANGE;
    if (*a).to < (*b).from {
        return -1;
    }
    if (*b).to < (*a).from {
        return 1;
    }
    return 0;
}
unsafe extern "C" fn IsWordBreak(ch: WCHAR) -> BOOL {
    // the ranges of word break characters
    static S_RANGES: [RANGE; 72] = [
        RANGE { from: 0x0009, to: 0x0009 }, RANGE { from: 0x0020, to: 0x002f }, RANGE { from: 0x003a, to: 0x0040 }, RANGE { from: 0x005b, to: 0x0060 },
        RANGE { from: 0x007b, to: 0x007e }, RANGE { from: 0x00ab, to: 0x00ab }, RANGE { from: 0x00ad, to: 0x00ad }, RANGE { from: 0x00bb, to: 0x00bb },
        RANGE { from: 0x02c7, to: 0x02c7 }, RANGE { from: 0x02c9, to: 0x02c9 }, RANGE { from: 0x055d, to: 0x055d }, RANGE { from: 0x060c, to: 0x060c },
        RANGE { from: 0x2002, to: 0x200b }, RANGE { from: 0x2013, to: 0x2014 }, RANGE { from: 0x2016, to: 0x2016 }, RANGE { from: 0x2018, to: 0x2018 },
        RANGE { from: 0x201c, to: 0x201d }, RANGE { from: 0x2022, to: 0x2022 }, RANGE { from: 0x2025, to: 0x2027 }, RANGE { from: 0x2039, to: 0x203a },
        RANGE { from: 0x2045, to: 0x2046 }, RANGE { from: 0x207d, to: 0x207e }, RANGE { from: 0x208d, to: 0x208e }, RANGE { from: 0x226a, to: 0x226b },
        RANGE { from: 0x2574, to: 0x2574 }, RANGE { from: 0x3001, to: 0x3003 }, RANGE { from: 0x3005, to: 0x3005 }, RANGE { from: 0x3008, to: 0x3011 },
        RANGE { from: 0x3014, to: 0x301b }, RANGE { from: 0x301d, to: 0x301e }, RANGE { from: 0x3041, to: 0x3041 }, RANGE { from: 0x3043, to: 0x3043 },
        RANGE { from: 0x3045, to: 0x3045 }, RANGE { from: 0x3047, to: 0x3047 }, RANGE { from: 0x3049, to: 0x3049 }, RANGE { from: 0x3063, to: 0x3063 },
        RANGE { from: 0x3083, to: 0x3083 }, RANGE { from: 0x3085, to: 0x3085 }, RANGE { from: 0x3087, to: 0x3087 }, RANGE { from: 0x308e, to: 0x308e },
        RANGE { from: 0x309b, to: 0x309e }, RANGE { from: 0x30a1, to: 0x30a1 }, RANGE { from: 0x30a3, to: 0x30a3 }, RANGE { from: 0x30a5, to: 0x30a5 },
        RANGE { from: 0x30a7, to: 0x30a7 }, RANGE { from: 0x30a9, to: 0x30a9 }, RANGE { from: 0x30c3, to: 0x30c3 }, RANGE { from: 0x30e3, to: 0x30e3 },
        RANGE { from: 0x30e5, to: 0x30e5 }, RANGE { from: 0x30e7, to: 0x30e7 }, RANGE { from: 0x30ee, to: 0x30ee }, RANGE { from: 0x30f5, to: 0x30f6 },
        RANGE { from: 0x30fc, to: 0x30fe }, RANGE { from: 0xfd3e, to: 0xfd3f }, RANGE { from: 0xfe30, to: 0xfe31 }, RANGE { from: 0xfe33, to: 0xfe44 },
        RANGE { from: 0xfe4f, to: 0xfe51 }, RANGE { from: 0xfe59, to: 0xfe5e }, RANGE { from: 0xff08, to: 0xff09 }, RANGE { from: 0xff0c, to: 0xff0c },
        RANGE { from: 0xff0e, to: 0xff0e }, RANGE { from: 0xff1c, to: 0xff1c }, RANGE { from: 0xff1e, to: 0xff1e }, RANGE { from: 0xff3b, to: 0xff3b },
        RANGE { from: 0xff3d, to: 0xff3d }, RANGE { from: 0xff40, to: 0xff40 }, RANGE { from: 0xff5b, to: 0xff5e }, RANGE { from: 0xff61, to: 0xff64 },
        RANGE { from: 0xff67, to: 0xff70 }, RANGE { from: 0xff9e, to: 0xff9f }, RANGE { from: 0xffe9, to: 0xffe9 }, RANGE { from: 0xffeb, to: 0xffeb },
    ];
    // binary search
    let mut range: RANGE = RANGE { from: ch, to: ch };
    return (!bsearch(
        core::ptr::addr_of_mut!(range) as *const core::ffi::c_void,
        S_RANGES.as_ptr() as *const core::ffi::c_void,
        (_countof!(S_RANGES)) as _,
        (core::mem::size_of::<RANGE>()) as usize,
        Some(RangeCompare),
    )
    .is_null()) as BOOL;
}

unsafe extern "system" fn EditWordBreakProcW(lpch: *mut u16, index: i32, count: i32, code: i32) -> i32 {
    let mut index = index;
    if code == (WB_ISDELIMITER as i32) {
        return IsWordBreak(*lpch.add(index as usize));
    }
    if code == (WB_LEFT as i32) {
        if index != 0 {
            index -= 1;
        }
        while index != 0 && IsWordBreak(*lpch.add(index as usize)) == 0 {
            index -= 1;
        }
        return index;
    }
    if code == (WB_RIGHT as i32) {
        if count == 0 {
            return 0;
        }
        while index < count && *lpch.add(index as usize) != 0 && IsWordBreak(*lpch.add(index as usize)) == 0 {
            index += 1;
        }
        return index;
    }
    return 0;
}

unsafe extern "system" fn EditSubclassProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, uSubclassID: UINT_PTR, dwData: DWORD_PTR) -> LRESULT {
    let pThis: *mut CAutoComplete = dwData as *mut CAutoComplete;
    return (*pThis).EditWndProc(hwnd, uMsg, wParam, lParam);
}

unsafe extern "C" fn InterlockedExchangeThreadData(Target: *mut PAC_THREAD, Value: PAC_THREAD) -> PAC_THREAD {
    return (InterlockedExchangePointer(Target as *mut PVOID, Value as PVOID)) as PAC_THREAD;
}
unsafe extern "system" fn AutoCompThreadProc(arg: *mut core::ffi::c_void) -> u32 {
    let pThis: *mut CAutoComplete = arg as *mut CAutoComplete;
    (*pThis).AutoCompThreadProc();
    return 0;
}

impl CACListView {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_pDropDown = core::ptr::null_mut();
        (*this_).m_cyItem = CY_ITEM;
        {
        }
    }
    pub unsafe fn Create(&mut self, hwndParent: HWND) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).__base0.__base0.m_hWnd == core::ptr::null_mut());
        let mut dwStyle: DWORD = WS_CHILD | /*WS_VISIBLE |*/ WS_CLIPSIBLINGS | LVS_NOCOLUMNHEADER |
                        LVS_OWNERDATA | LVS_OWNERDRAWFIXED | LVS_SINGLESEL | LVS_REPORT;
        let hWnd: HWND = CreateWindowExW(0, CACListView::GetWndClassName(), CPP_COM_WSTR_BE5A8F5FF888.as_ptr(), dwStyle,
                                      0, 0, 0, 0, hwndParent, core::ptr::null_mut(),
                                      _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());
        (*this_).SubclassWindow(hWnd); // do subclass to handle messages
        // set extended listview style
        let exstyle: DWORD = LVS_EX_ONECLICKACTIVATE | LVS_EX_FULLROWSELECT | LVS_EX_TRACKSELECT;
        (*this_).__base0.SetExtendedListViewStyle(exstyle, exstyle);
        // insert one column (needed to insert items)
        let mut column: LV_COLUMNW = core::mem::zeroed();
        column.mask = LVCF_FMT | LVCF_WIDTH;
        column.fmt = (LVCFMT_LEFT as i32);
        column.cx = CX_LIST - GetSystemMetrics((SM_CXVSCROLL as i32));
        (*this_).__base0.InsertColumn__0(0, core::ptr::addr_of_mut!(column));
        return (*this_).__base0.__base0.m_hWnd;
    }
    pub unsafe fn SetFont(&mut self, hFont: HFONT) {
        let this_: *mut Self = self;
        (*this_).__base0.__base0.SendMessageW__0(WM_SETFONT, hFont as WPARAM, (TRUE) as LPARAM); // set font

        // get listview item height
        (*this_).m_cyItem = CY_ITEM;
        let hDC: HDC = (*this_).__base0.__base0.GetDC();
        if !hDC.is_null() {
            let hFontOld: HGDIOBJ = SelectObject(hDC, hFont as HGDIOBJ);
            let mut tm: TEXTMETRICW = core::mem::zeroed();
            if GetTextMetricsW(hDC, core::ptr::addr_of_mut!(tm)) != 0 {
                (*this_).m_cyItem = (tm.tmHeight * 3) / 2; // 3/2 of text height
            }
            SelectObject(hDC, hFontOld);
            (*this_).__base0.__base0.ReleaseDC(hDC);
        }
    }
    pub unsafe fn GetVisibleCount(&mut self) -> INT {
        let this_: *mut Self = self;
        if (*this_).m_cyItem <= 0 { // avoid "division by zero"
            return 0;
        }
        let mut rc: CRect = CRect__make_0();
        (*this_).__base0.__base0.GetClientRect(core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(rc)).__base0));
        return rc.Height() / (*this_).m_cyItem;
    }
    pub unsafe fn GetItemText(&mut self, iItem: INT) -> CStringW {
        let this_: *mut Self = self;
        // NOTE: LVS_OWNERDATA doesn't support LVM_GETITEMTEXT.
        ATLASSERT!((*this_).m_pDropDown);
        ATLASSERT!((*this_).GetStyle() & LVS_OWNERDATA);
        return (*(*this_).m_pDropDown).GetItemText(iItem);
    }
    pub unsafe fn ItemFromPoint(&mut self, x: INT, y: INT) -> INT {
        let this_: *mut Self = self;
        let mut hittest: LV_HITTESTINFO = core::mem::zeroed();
        hittest.pt.x = x;
        hittest.pt.y = y;
        return (*this_).__base0.HitTest(core::ptr::addr_of_mut!(hittest));
    }
    pub unsafe fn GetCurSel(&mut self) -> INT {
        let this_: *mut Self = self;
        return (*this_).__base0.GetNextItem(-1, ((LVNI_ALL | LVNI_SELECTED) as u16));
    }
    pub unsafe fn SetCurSel(&mut self, iItem: INT) {
        let this_: *mut Self = self;
        if iItem == -1 {
            (*this_).__base0.SetItemState(-1, 0, LVIS_SELECTED); // select none
        } else {
            (*this_).__base0.SetItemState(iItem, LVIS_SELECTED, LVIS_SELECTED);
        }
    }
    pub unsafe fn SelectHere(&mut self, x: INT, y: INT) {
        let this_: *mut Self = self;
        let item = (*this_).ItemFromPoint(x, y);
        (*this_).SetCurSel(item);
    }
    pub unsafe fn OnButtonUp(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = this_;
        let _ = uMsg;
        let _ = wParam;
        let _ = lParam;
        let _ = bHandled;
        return 0; // eat
    }
    pub unsafe fn OnLButtonDown(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        ATLASSERT!(!(*this_).m_pDropDown.is_null());
        let mut iItem: INT = (*this_).ItemFromPoint(GET_X_LPARAM!(lParam), GET_Y_LPARAM!(lParam));
        if iItem != -1 {
            (*(*this_).m_pDropDown).SelectItem(iItem); // select the item
            let mut strText: CStringW = (*this_).GetItemText(iItem); // get text of item
            (*(*this_).m_pDropDown).SetEditText(strText.GetString()); // set text
            (*(*this_).m_pDropDown).SetEditSel(0, strText.GetLength()); // select all
            (*(*this_).m_pDropDown).HideDropDown(); // hide
        }
        return 0;
    }
    pub unsafe fn OnMRButtonDown(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = (this_, uMsg, wParam, lParam, bHandled);
        return 0; // eat
    }
    pub unsafe fn OnMouseWheel(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).m_pDropDown);
        let ret: LRESULT = (*this_).DefWindowProcW(uMsg, wParam, lParam); // do default
        (*(*this_).m_pDropDown).UpdateScrollBar();
        return ret;
    }
    pub unsafe fn OnNCHitTest(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        ATLASSERT!(!(*this_).m_pDropDown.is_null());
        let mut pt: POINT = POINT { x: GET_X_LPARAM!(lParam), y: GET_Y_LPARAM!(lParam) }; // in screen coordinates
        (*this_).__base0.__base0.ScreenToClient((core::ptr::addr_of_mut!(pt)).cast()); // into client coordinates
        let hwndTarget: HWND = (*(*this_).m_pDropDown).__base2.ChildWindowFromPoint(pt);
        if hwndTarget != (*this_).__base0.__base0.m_hWnd {
            return (HTTRANSPARENT) as LRESULT; // pass through (for resizing the drop-down window)
        }
        *bHandled = (FALSE as i32); // do default
        return 0;
    }
}

impl CACScrollBar {
    pub unsafe fn Create(&mut self, hwndParent: HWND) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).__base0.m_hWnd == core::ptr::null_mut());
        let dwStyle: DWORD = WS_CHILD | SBS_BOTTOMALIGN | SBS_VERT;
        (*this_).__base0.m_hWnd = CreateWindowExW(
            0,
            CACScrollBar::GetWndClassName(),
            core::ptr::null_mut(),
            dwStyle,
            0,
            0,
            0,
            0,
            hwndParent,
            core::ptr::null_mut(),
            _AtlBaseModule.GetModuleInstance(),
            core::ptr::null_mut(),
        );
        // we don't subclass because no message handling is needed
        return (*this_).__base0.m_hWnd;
    }
}

impl CACSizeBox {
    pub unsafe fn Create(&mut self, hwndParent: HWND) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).__base0.m_hWnd == core::ptr::null_mut());
        let dwStyle: DWORD = WS_CHILD | /*WS_VISIBLE |*/ SBS_SIZEBOX;
        let hWnd: HWND = CreateWindowExW(0, CACSizeBox::GetWndClassName(), core::ptr::null_mut(), dwStyle,
            0, 0, 0, 0, hwndParent, core::ptr::null_mut(),
            _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());
        (*this_).SubclassWindow(hWnd); // do subclass to handle message
        return (*this_).__base0.m_hWnd;
    }
    pub unsafe fn SetStatus(&mut self, bDowner: BOOL, bLongList: BOOL) {
        let this_: *mut Self = self;
        // set flags
        (*this_).m_bDowner = bDowner;
        (*this_).m_bLongList = bLongList;

        if bLongList != 0 {
            (*this_).__base0.SetWindowRgn(core::ptr::null_mut(), (TRUE as i32)); // reset window region
            return;
        }

        let mut rc: RECT = core::mem::zeroed();
        (*this_).__base0.GetWindowRect(core::ptr::addr_of_mut!(rc)); // get size-box size
        OffsetRect(core::ptr::addr_of_mut!(rc), -rc.left, -rc.top); // window regions use special coordinates
        ATLASSERT!(rc.left == 0 && rc.top == 0);

        // create a trianglar region
        let hDC: HDC = CreateCompatibleDC(core::ptr::null_mut());
        BeginPath(hDC);
        if (*this_).m_bDowner != 0 {
            MoveToEx(hDC, rc.right, 0, core::ptr::null_mut());
            LineTo(hDC, rc.right, rc.bottom);
            LineTo(hDC, 0, rc.bottom);
            LineTo(hDC, rc.right, 0);
        } else {
            MoveToEx(hDC, rc.right, rc.bottom, core::ptr::null_mut());
            LineTo(hDC, rc.right, 0);
            LineTo(hDC, 0, 0);
            LineTo(hDC, rc.right, rc.bottom);
        }
        EndPath(hDC);
        let hRgn: HRGN = PathToRegion(hDC);
        DeleteDC(hDC);

        (*this_).__base0.SetWindowRgn(hRgn, (TRUE as i32)); // set the trianglar region
    }
    pub unsafe fn OnEraseBkGnd(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = this_;
        let _ = uMsg;
        let _ = wParam;
        let _ = lParam;
        let _ = bHandled;
        return (TRUE) as LRESULT; // do nothing (for quick drawing)
    }
    pub unsafe fn OnNCHitTest(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = (uMsg, wParam, lParam, &mut *bHandled, this_);
        return (HTTRANSPARENT) as LRESULT; // pass through
    }
    pub unsafe fn OnPaint(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut rc: CRect = CRect__make_0();
        (*this_).__base0.GetClientRect(core::ptr::addr_of_mut!(rc.__base0));

        let mut ps: PAINTSTRUCT = core::mem::zeroed();
        let hDC: HDC = (*this_).__base0.BeginPaint(core::ptr::addr_of_mut!(ps));
        if hDC.is_null() {
            return 0;
        }

        // fill background
        FillRect(hDC, core::ptr::addr_of_mut!(rc.__base0), GetSysColorBrush((COLOR_3DFACE as i32)));

        // draw size-box
        let cxy: INT = rc.Width();
        let mut shift: INT = 0;
        while shift < 2 {
            // choose pen color
            let iColor: INT = if shift == 0 { (COLOR_HIGHLIGHTTEXT as i32) } else { (COLOR_3DSHADOW as i32) };
            let hPen: HPEN = CreatePen((PS_SOLID as i32), 1, GetSysColor(iColor));
            let hPenOld: HGDIOBJ = SelectObject(hDC, (hPen).cast());
            // do loop to draw the slanted lines
            let mut delta: INT = cxy / 4;
            while delta < cxy {
                // draw a grip line
                if (*this_).m_bDowner != 0 {
                    MoveToEx(hDC, rc.__base0.right, rc.__base0.top + delta + shift, core::ptr::null_mut());
                    LineTo(hDC, rc.__base0.left + delta + shift, rc.__base0.bottom);
                } else {
                    MoveToEx(hDC, rc.__base0.left + delta + shift, rc.__base0.top, core::ptr::null_mut());
                    LineTo(hDC, rc.__base0.right, rc.__base0.bottom - delta - shift);
                }
                delta += cxy / 4;
            }
            // delete pen
            SelectObject(hDC, hPenOld);
            DeleteObject((hPen).cast());
            shift += 1;
        }

        (*this_).__base0.EndPaint(core::ptr::addr_of_mut!(ps));
        return 0;
    }
}

impl CAutoComplete {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base2.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_bInSetText = (FALSE as i32);
        (*this_).m_bInSelectItem = (FALSE as i32);
        (*this_).m_bEditHasFocus = (FALSE as i32);
        (*this_).m_bDowner = (TRUE as i32);
        (*this_).m_dwOptions = ACO_AUTOAPPEND | ACO_AUTOSUGGEST;
        (*this_).m_bEnabled = TRUE;
        (*this_).m_hwndCombo = core::ptr::null_mut();
        (*this_).m_hFont = core::ptr::null_mut();
        (*this_).m_bResized = (FALSE as i32);
        (*this_).m_hwndEdit = core::ptr::null_mut();
        (*this_).m_fnOldEditProc = None;
        (*this_).m_fnOldWordBreakProc = None;
        (*this_).m_hThread = core::ptr::null_mut();
        (*this_).m_pThread = core::ptr::null_mut();
        (*this_).m_hwndList.__ctor_0();
        (*this_).m_hwndScrollBar.__ctor_0();
        (*this_).m_hwndSizeBox.__ctor_0();
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hThread.is_null() {
            CloseHandle((*this_).m_hThread);
            (*this_).m_hThread = core::ptr::null_mut();
        }
        if !(*this_).m_hFont.is_null() {
            DeleteObject(((*this_).m_hFont).cast());
            (*this_).m_hFont = core::ptr::null_mut();
        }
        // quit holding them
        (*this_).m_pEnum.Release();
        (*this_).m_pACList.Release();
    }
    pub unsafe fn CreateDropDown(&mut self) -> HWND {
        let this_: *mut Self = self;
        ATLASSERT!((*this_).__base2.m_hWnd == core::ptr::null_mut());
        let dwStyle: DWORD = WS_POPUP | /*WS_VISIBLE |*/ WS_CLIPSIBLINGS | WS_CLIPCHILDREN | WS_BORDER;
        let dwExStyle: DWORD = WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOPARENTNOTIFY;
        (*this_).Create(core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), dwStyle, dwExStyle, 0);

        return (*this_).__base2.m_hWnd;
    }
    pub unsafe fn CanAutoSuggest(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return ((((*this_).m_dwOptions & ACO_AUTOSUGGEST) != 0) && ((*this_).m_bEnabled != 0)) as BOOL;
    }
    pub unsafe fn CanAutoAppend(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return (((*this_).m_dwOptions & ACO_AUTOAPPEND) != 0 && (*this_).m_bEnabled != 0) as BOOL;
    }
    pub unsafe fn UseTab(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return ((((*this_).m_dwOptions & ACO_USETAB) != 0) && (*this_).m_bEnabled != 0) as BOOL;
    }
    pub unsafe fn IsComboBoxDropped(&mut self) -> BOOL {
        let this_: *mut Self = self;
        if ((IsWindow((*this_).m_hwndCombo)) == 0) {
            return (FALSE) as BOOL;
        }
        return SendMessageW((*this_).m_hwndCombo, CB_GETDROPPEDSTATE, 0, 0) as BOOL;
    }
    pub unsafe fn FilterPrefixes(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return ((((*this_).m_dwOptions & ACO_FILTERPREFIXES) != 0) && ((*this_).m_bEnabled != 0)) as BOOL;
    }
    pub unsafe fn GetItemCount(&mut self) -> INT {
        let this_: *mut Self = self;
        return (*this_).m_outerList.GetSize();
    }
    pub unsafe fn GetItemText(&mut self, iItem: INT) -> CStringW {
        let this_: *mut Self = self;
        if iItem < 0 || (*this_).m_outerList.GetSize() <= iItem {
            return CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
        }
        return CStringW::from_ptr((*(*this_).m_outerList.GetAt(iItem)).GetString());
    }
    pub unsafe fn GetEditText(&mut self) -> CStringW {
        let this_: *mut Self = self;
        let mut szText: [WCHAR; (L_MAX_URL_LENGTH) as _] = [0; (L_MAX_URL_LENGTH) as _];
        if GetWindowTextW((*this_).m_hwndEdit, szText.as_mut_ptr(), _countof!(szText) as i32) != 0 {
            return CStringW::from_ptr(szText.as_ptr());
        }
        return CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
    }
    pub unsafe fn SetEditText(&mut self, pszText: LPCWSTR) {
        let this_: *mut Self = self;
        (*this_).m_bInSetText = (TRUE as i32); // don't hide drop-down
        CallWindowProcW((*this_).m_fnOldEditProc, (*this_).m_hwndEdit, WM_SETTEXT, 0, pszText as LPARAM);
        (*this_).m_bInSetText = (FALSE as i32);
    }
    pub unsafe fn GetStemText(&mut self, strText: &CStringW) -> CStringW {
        let this_: *mut Self = self;
        let ich: INT = strText.ReverseFind(0x005Cu16);
        if ich == -1 {
            return CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr()); // no stem
        }
        return strText.Left(ich + 1);
    }
    pub unsafe fn SetEditSel(&mut self, ich0: INT, ich1: INT) {
        let this_: *mut Self = self;
        CallWindowProcW((*this_).m_fnOldEditProc, (*this_).m_hwndEdit, EM_SETSEL as UINT, (ich0) as WPARAM, (ich1) as LPARAM);
    }
    pub unsafe fn ShowDropDown(&mut self) {
        let this_: *mut Self = self;
        if (*this_).__base2.m_hWnd.is_null() || (*this_).CanAutoSuggest() == 0 {
            return;
        }

        let cItems: INT = (*this_).GetItemCount();
        if cItems == 0 || GetFocus() != (*this_).m_hwndEdit || (*this_).IsComboBoxDropped() != 0 {
            // hide the drop-down if necessary
            (*this_).HideDropDown();
            return;
        }

        (*this_).RepositionDropDown();
    }
    pub unsafe fn HideDropDown(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base2.ShowWindow((SW_HIDE as i32));
    }
    pub unsafe fn SelectItem(&mut self, iItem: INT) {
        let this_: *mut Self = self;
        (*this_).m_hwndList.SetCurSel(iItem);
        if iItem != -1 {
            (*this_).m_hwndList.__base0.EnsureVisible(iItem, (FALSE) as BOOL);
        }
    }
    pub unsafe fn DoAutoAppend(&mut self, pThread: PAC_THREAD) {
        let this_: *mut Self = self;
        if (*this_).CanAutoAppend() == 0 {
            return;
        }

        let strText: CStringW = (*this_).GetEditText();
        if strText.IsEmpty() {
            return;
        }

        let cItems: INT = (*this_).m_outerList.GetSize();
        if cItems == 0 {
            return;
        }

        let mut strCommon: CStringW = CStringW::new();
        let mut bFound: BOOL = (FALSE) as BOOL;
        for iItem in 0..cItems {
            let strItem: *mut CStringW = (*this_).m_outerList.GetAt(iItem);

            let mut strBody: CStringW = CStringW::new();
            if DropPrefix(&*strItem, &mut strBody) != 0
                && StrCmpNIW(strBody.GetString(), strText.GetString(), strText.GetLength()) == 0
            {
                if bFound == 0 {
                    bFound = (TRUE) as BOOL;
                    strCommon = CStringW::from_ptr(strBody.GetString());
                    continue;
                }
                for ich in 0..strBody.GetLength() {
                    if strCommon.GetLength() <= ich {
                        break;
                    }
                    if ChrCmpIW(strCommon.GetAt(ich), strBody.GetAt(ich)) != 0 {
                        strCommon = strCommon.Left(ich);
                        break;
                    }
                }
                continue;
            }

            if StrCmpNIW((*strItem).GetString(), strText.GetString(), strText.GetLength()) == 0 {
                if bFound == 0 {
                    bFound = (TRUE) as BOOL;
                    strCommon = CStringW::from_ptr((*strItem).GetString());
                    continue;
                }

                for ich in 0..(*strItem).GetLength() {
                    if strCommon.GetLength() <= ich {
                        break;
                    }
                    if ChrCmpIW(strCommon.GetAt(ich), (*strItem).GetAt(ich)) != 0 {
                        strCommon = strCommon.Left(ich);
                        break;
                    }
                }
            }
        }

        if strCommon.IsEmpty() || strCommon.GetLength() <= strText.GetLength() {
            return; // no suggestion
        }

        // append suggestion
        (*this_).SetEditText(strCommon.GetString());

        // select the appended suggestion
        (*this_).SetEditSel(strText.GetLength(), strCommon.GetLength());
    }
    pub unsafe fn DoThreadWork(&mut self, pThread: PAC_THREAD) {
        let this_: *mut Self = self;
        if (*pThread).m_bExpand != 0 || (*this_).m_innerList.GetSize() == 0 {
            (*this_).ReLoadInnerList(pThread);
        } else {
            // A copy with its own storage, as the C++'s operator=: `pThread` is deleted on its own.
            (*pThread).m_innerList = (*this_).m_innerList.clone();
        }

        if (*this_).m_pThread.is_null() == false || (*this_).m_hThread.is_null() {
            cpp_delete(pThread);
            return;
        }

        (*this_).ExtractInnerList(
            &mut (*pThread).m_outerList,
            &(*pThread).m_innerList,
            &(*pThread).m_strText,
        );

        if (*this_).m_pThread.is_null() == false || (*this_).m_hThread.is_null() {
            cpp_delete(pThread);
            return;
        }

        DoSort(&mut (*pThread).m_outerList);
        DoUniqueAndTrim(&mut (*pThread).m_outerList);

        if (*this_).m_pThread.is_null() == false
            || (*this_).m_hThread.is_null()
            || PostMessageW(
                (*this_).__base2.m_hWnd,
                AUTOCOMP_FINISH,
                0,
                pThread as LPARAM,
            ) == 0
        {
            cpp_delete(pThread);
        }
    }
    pub unsafe fn DoBackWord(&mut self) {
        let this_: *mut Self = self;
        // get current selection
        let mut ich0: INT = core::mem::zeroed();
        let mut ich1: INT = core::mem::zeroed();
        CallWindowProcW((*this_).m_fnOldEditProc, (*this_).m_hwndEdit, EM_GETSEL as UINT,
                          core::ptr::addr_of_mut!(ich0) as WPARAM, core::ptr::addr_of_mut!(ich1) as LPARAM);
        if ich0 <= 0 || ich0 != ich1 {
            // there is selection or left-side end
            return; // don't do anything
        }
        // get text
        let str = (*this_).GetEditText();
        // extend the range
        while ich0 > 0 && ((IsWordBreak(str.GetAt(ich0 - 1))) != 0) {
            ich0 -= 1;
        }
        while ich0 > 0 && ((IsWordBreak(str.GetAt(ich0 - 1))) == 0) {
            ich0 -= 1;
        }
        // select range
        (*this_).SetEditSel(ich0, ich1);
        // replace selection with empty text (this is actually deletion)
        CallWindowProcW((*this_).m_fnOldEditProc, (*this_).m_hwndEdit, EM_REPLACESEL as UINT, TRUE as WPARAM, CPP_COM_WSTR_96A296D224F2.as_ptr() as LPARAM);
    }
    pub unsafe fn UpdateScrollBar(&mut self) {
        let this_: *mut Self = self;
        // copy scroll info from m_hwndList to m_hwndScrollBar
        let mut si: SCROLLINFO = core::mem::zeroed();
        si.cbSize = core::mem::size_of::<SCROLLINFO>() as u32;
        si.fMask = SIF_ALL;
        (*this_).m_hwndList.__base0.__base0.GetScrollInfo((SB_VERT as i32), core::ptr::addr_of_mut!(si));
        (*this_).m_hwndScrollBar.__base0.SetScrollInfo((SB_CTL as i32), core::ptr::addr_of_mut!(si), (FALSE as i32));

        // show/hide scroll bar
        let cVisibles: INT = (*this_).m_hwndList.GetVisibleCount();
        let cItems: INT = (*this_).m_hwndList.__base0.GetItemCount();
        let bShowScroll: BOOL = (cItems > cVisibles) as BOOL;
        (*this_).m_hwndScrollBar.__base0.ShowWindow(if bShowScroll != 0 { (SW_SHOWNOACTIVATE as i32) } else { (SW_HIDE as i32) });
        if bShowScroll != 0 {
            (*this_).m_hwndScrollBar.__base0.InvalidateRect(core::ptr::null_mut(), (FALSE as i32)); // redraw
        }
    }
    pub unsafe fn StartCompletion(&mut self, bAppendOK: BOOL) {
        let this_: *mut Self = self;

        if (*this_).m_pEnum.is_null() || ((*this_).CanAutoSuggest() == 0 && (*this_).CanAutoAppend() == 0) {
            return;
        }

        SendMessageW((*this_).__base2.m_hWnd, AUTOCOMP_START, bAppendOK as WPARAM, 0);
    }
    pub unsafe fn AutoCompThreadProc(&mut self) {
        let this_: *mut Self = self;
        loop {
            let pThread: PAC_THREAD = InterlockedExchangeThreadData(core::ptr::addr_of_mut!((*this_).m_pThread), core::ptr::null_mut());
            if pThread.is_null() {
                break;
            }
            (*this_).DoThreadWork(pThread);
        }
    }
    pub unsafe fn FinishCompletion(&mut self, pThread: PAC_THREAD) {
        let this_: *mut Self = self;
        if !(*this_).m_pThread.is_null() || (*this_).m_hThread.is_null() {
            return;
        }

        if (*this_).CanAutoSuggest() == 0 && (*this_).CanAutoAppend() == 0 {
            return;
        }

        // set inner list
        (*this_).m_innerList = (*pThread).m_innerList.clone();

        // set the items of the virtual listview
        (*this_).m_outerList = (*pThread).m_outerList.clone(); // FIXME: We need more speed!
        (*this_).m_hwndList.__base0.__base0.SendMessageW__0(LVM_SETITEMCOUNT, ((*this_).m_outerList.GetSize()) as WPARAM, 0);

        // save text
        (*this_).m_strText = (*pThread).m_strText.clone();
        (*this_).m_strStemText = (*this_).GetStemText(&*core::ptr::addr_of!((*this_).m_strText));

        if (*this_).CanAutoSuggest() != 0 { // can we auto-suggest?
            (*this_).m_bInSelectItem = (TRUE as i32); // don't respond
            (*this_).SelectItem(-1); // select none
            (*this_).m_bInSelectItem = (FALSE as i32);

            if (*this_).m_outerList.GetSize() > 0 {
                (*this_).RepositionDropDown();
            } else {
                (*this_).HideDropDown();
            }
        }

        if (*this_).CanAutoAppend() != 0 && (*pThread).m_bAppendOK != 0 { // can we auto-append?
            (*this_).DoAutoAppend(pThread);
        }
    }
    pub unsafe fn EditWndProc(&mut self, hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        let mut ret: LRESULT = 0;
        let mut hwndGotFocus: HWND = core::ptr::null_mut();
        match uMsg {
            WM_CHAR => {
                return (*this_).OnEditChar(wParam, lParam);
            }
            WM_CUT | WM_PASTE | WM_CLEAR => {
                ret = DefSubclassProc(hwnd, uMsg, wParam, lParam); // do default
                (*this_).StartCompletion((TRUE) as BOOL);
                return ret;
            }
            WM_GETDLGCODE => {
                ret = DefSubclassProc(hwnd, uMsg, wParam, lParam); // do default
                // some special keys need default processing. we handle them here
                match wParam {
                    __c if __c == VK_RETURN as _ => {
                        if (*this_).__base2.IsWindowVisible() != 0 || GetKeyState(0x11 /* VK_CONTROL */) < 0 {
                            let _ = (*this_).OnEditKeyDown((VK_RETURN) as WPARAM, 0);
                        }
                    }
                    __c if __c == VK_TAB as _ => {
                        if (*this_).__base2.IsWindowVisible() != 0 && (*this_).UseTab() != 0 {
                            ret |= DLGC_WANTALLKEYS as LRESULT; // we want all keys to manipulate the list
                        }
                    }
                    __c if __c == VK_ESCAPE as _ => {
                        if (*this_).__base2.IsWindowVisible() != 0 {
                            ret |= DLGC_WANTALLKEYS as LRESULT; // we want all keys to manipulate the list
                        }
                    }
                    _ => {
                        ret |= DLGC_WANTALLKEYS as LRESULT; // we want all keys to manipulate the list
                    }
                }
                return ret;
            }
            WM_KEYDOWN => {
                if (*this_).OnEditKeyDown(wParam, lParam) != 0 {
                    return (TRUE) as LRESULT; // eat
                }
            }
            WM_SETFOCUS => {
                (*this_).m_bEditHasFocus = (TRUE as i32);
            }
            WM_KILLFOCUS => {
                // hide the list if lost focus
                hwndGotFocus = wParam as HWND;
                if hwndGotFocus != (*this_).m_hwndEdit && hwndGotFocus != (*this_).__base2.m_hWnd {
                    (*this_).HideDropDown();
                }
                (*this_).m_bEditHasFocus = (FALSE as i32);
            }
            WM_IME_NOTIFY => {
                if wParam == (IMN_OPENCANDIDATE as WPARAM) {
                    (*this_).HideDropDown();
                }
            }
            WM_SETTEXT => {
                if (*this_).m_bInSetText == 0 {
                    (*this_).HideDropDown(); // it's mechanical WM_SETTEXT
                }
            }
            WM_DESTROY => {
                if let Some(f) = (*this_).m_fnOldWordBreakProc {
                    SendMessageW(hwnd, EM_SETWORDBREAKPROC, 0, f as usize as LPARAM);
                    (*this_).m_fnOldWordBreakProc = None;
                }
                RemoveWindowSubclass(hwnd, Some(EditSubclassProc), 0);
                if IsWindow((*this_).__base2.m_hWnd) != 0 {
                    (*this_).__base2.PostMessageW(WM_CLOSE, 0, 0);
                }
                // remove reference to m_hwndEdit
                (*this_).Release();
            }
            _ => {}
        }

        return DefSubclassProc(hwnd, uMsg, wParam, lParam); // do default
    }
    pub unsafe fn OnEditChar(&mut self, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        if wParam == 0x000Au16 as WPARAM || wParam == 0x0009u16 as WPARAM {
            return 0; // eat
        }
        let ret: LRESULT = DefSubclassProc((*this_).m_hwndEdit, WM_CHAR, wParam, lParam); // do default
        if (*this_).CanAutoSuggest() != 0 || (*this_).CanAutoAppend() != 0 {
            (*this_).StartCompletion((wParam != VK_BACK as WPARAM) as BOOL);
        }
        return ret;
    }
    pub unsafe fn OnEditKeyDown(&mut self, wParam: WPARAM, lParam: LPARAM) -> BOOL {
        let this_: *mut Self = self;
        let _ = lParam;
        let vk: UINT = wParam as UINT; // virtual key
        'sw: {
            if vk == VK_UP || vk == VK_DOWN
                || vk == VK_PRIOR || vk == VK_NEXT
            {
                // is suggestion available?
                if (((*this_).CanAutoSuggest()) == 0) {
                    return (FALSE) as BOOL; // do default
                }
                if (((*this_).__base2.IsWindowVisible()) != 0) {
                    return (*this_).OnListUpDown(vk);
                }
                break 'sw;
            }
            if vk == VK_ESCAPE {
                // is suggestion available?
                if (((*this_).CanAutoSuggest()) == 0) {
                    return (FALSE) as BOOL; // do default
                }
                if (((*this_).__base2.IsWindowVisible()) != 0) {
                    (*this_).SetEditText((*this_).m_strText.GetString()); // revert the edit text
                    // select the end
                    let cch: INT = (*this_).m_strText.GetLength();
                    (*this_).SetEditSel(cch, cch);
                    (*this_).HideDropDown(); // hide
                    return (TRUE) as BOOL; // eat
                }
                break 'sw;
            }
            if vk == VK_RETURN {
                if GetKeyState(0x11 /* VK_CONTROL */) < 0 {
                    // quick edit
                    let mut strText: CStringW = (*this_).GetEditText();
                    let quick: CStringW = (*this_).GetQuickEdit(strText.GetString());
                    (*this_).SetEditText(quick.GetString());
                } else {
                    // if item is selected, then update the edit text
                    let iItem: INT = (*this_).m_hwndList.GetCurSel();
                    if iItem != -1 {
                        let mut strText: CStringW = (*this_).GetItemText(iItem);
                        (*this_).SetEditText(strText.GetString());
                    }
                }
                // select all
                let cch: INT = CallWindowProcW(
                    (*this_).m_fnOldEditProc,
                    (*this_).m_hwndEdit,
                    WM_GETTEXTLENGTH,
                    0,
                    0,
                ) as INT;
                (*this_).SetEditSel(0, cch);
                // hide
                (*this_).HideDropDown();
                break 'sw;
            }
            if vk == VK_TAB {
                // ACO_USETAB
                if (((*this_).__base2.IsWindowVisible()) != 0) && (((*this_).UseTab()) != 0) {
                    if GetKeyState(0x10 /* VK_SHIFT */) < 0 {
                        return (*this_).OnListUpDown(VK_UP);
                    } else {
                        return (*this_).OnListUpDown(VK_DOWN);
                    }
                }
                break 'sw;
            }
            if vk == VK_DELETE {
                // is suggestion available?
                if (((*this_).CanAutoSuggest()) == 0) {
                    return (FALSE) as BOOL; // do default
                }
                DefSubclassProc(
                    (*this_).m_hwndEdit,
                    WM_KEYDOWN,
                    (VK_DELETE) as WPARAM,
                    0,
                ); // do default
                (*this_).StartCompletion((FALSE) as BOOL);
                return (TRUE) as BOOL; // eat
            }
            if vk == VK_BACK {
                if GetKeyState(0x11 /* VK_CONTROL */) < 0 {
                    (*this_).DoBackWord();
                    return (TRUE) as BOOL; // eat
                }
                break 'sw;
            }
        }
        return FALSE as BOOL; // default
    }
    pub unsafe fn OnListSelChange(&mut self) {
        let this_: *mut Self = self;
        // update EDIT text
        let iItem: INT = (*this_).m_hwndList.GetCurSel();
        let text: CStringW = if iItem != -1 {
            (*this_).GetItemText(iItem)
        } else {
            CStringW::from_ptr((*this_).m_strText.GetString())
        };
        (*this_).SetEditText(text.GetString());
        // ensure the item visible
        (*this_).m_hwndList.__base0.EnsureVisible(iItem, (FALSE) as BOOL);
        // select the end
        let cch: INT = text.GetLength();
        (*this_).SetEditSel(cch, cch);
    }
    pub unsafe fn OnListUpDown(&mut self, vk: UINT) -> BOOL {
        let this_: *mut Self = self;
        if (((*this_).CanAutoSuggest()) == 0) {
            return (FALSE) as BOOL; // default
        }

        if ((*this_).m_dwOptions & ACO_UPDOWNKEYDROPSLIST) != 0 && (((*this_).__base2.IsWindowVisible()) == 0) {
            (*this_).ShowDropDown();
            return (TRUE) as BOOL; // eat
        }

        let mut iItem: INT = (*this_).m_hwndList.GetCurSel(); // current selection
        let cItems: INT = (*this_).m_hwndList.__base0.GetItemCount(); // the number of items
        match () {
            _ if vk == VK_UP => {
                if iItem == -1 {
                    iItem = cItems - 1;
                } else if iItem == 0 {
                    iItem = -1;
                } else {
                    iItem -= 1;
                }
                (*this_).m_hwndList.SetCurSel(iItem);
            }
            _ if vk == VK_DOWN => {
                if iItem == -1 {
                    iItem = 0;
                } else if iItem == cItems - 1 {
                    iItem = -1;
                } else {
                    iItem += 1;
                }
                (*this_).m_hwndList.SetCurSel(iItem);
            }
            _ if vk == VK_PRIOR => {
                if iItem == -1 {
                    iItem = cItems - 1;
                } else if iItem == 0 {
                    iItem = -1;
                } else {
                    iItem -= (*this_).m_hwndList.GetVisibleCount() - 1;
                    if iItem < 0 {
                        iItem = 0;
                    }
                }
                (*this_).m_hwndList.SetCurSel(iItem);
            }
            _ if vk == VK_NEXT => {
                if iItem == -1 {
                    iItem = 0;
                } else if iItem == cItems - 1 {
                    iItem = -1;
                } else {
                    iItem += (*this_).m_hwndList.GetVisibleCount() - 1;
                    if iItem > cItems {
                        iItem = cItems - 1;
                    }
                }
                (*this_).m_hwndList.SetCurSel(iItem);
            }
            _ => {
                ATLASSERT!(FALSE);
            }
        }

        return (TRUE) as BOOL; // eat
    }
    pub unsafe fn Enable(&mut self, fEnable: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_bEnabled = fEnable as DWORD;
        return S_OK;
    }
    pub unsafe fn Init(&mut self, hwndEdit: HWND, punkACL: *mut IUnknown, pwszRegKeyPath: LPCOLESTR, pwszQuickComplete: LPCOLESTR) -> HRESULT {
        let this_: *mut Self = self;
        // sanity check
        if !(*this_).m_hwndEdit.is_null() || punkACL.is_null() {
            return E_FAIL;
        }
        if hwndEdit.is_null() {
            return E_INVALIDARG;
        }
        // do subclass textbox to watch messages
        (*this_).m_fnOldEditProc = core::mem::transmute::<isize, WNDPROC>((GetWindowLongPtrW(hwndEdit, GWLP_WNDPROC)) as _);
        if ((*this_).m_fnOldEditProc).map_or(0, |f| f as usize) as usize == 0 {
            return E_FAIL;
        }
        if SetWindowSubclass(hwndEdit, Some(EditSubclassProc), 0, this_ as DWORD_PTR) == 0 {
            return E_FAIL;
        }
        (*this_).m_hwndEdit = hwndEdit;
        (*this_).m_bEditHasFocus = (GetFocus() == hwndEdit) as BOOL;
        // add reference to m_hwndEdit
        (*this_).AddRef();
        // set word break procedure
        (*this_).m_fnOldWordBreakProc = core::mem::transmute::<isize, EDITWORDBREAKPROCW>(
            (SendMessageW((*this_).m_hwndEdit, EM_SETWORDBREAKPROC, 0,
                EditWordBreakProcW as usize as LPARAM)) as _);
        // save position
        GetWindowRect((*this_).m_hwndEdit, core::ptr::addr_of_mut!((*this_).m_rcEdit));

        // get an IEnumString
        (*punkACL).QueryInterface(&IID_IEnumString, (*this_).m_pEnum.GetAddressOf() as *mut *mut core::ffi::c_void);

        // get an IACList
        (*punkACL).QueryInterface(&IID_IACList, (*this_).m_pACList.GetAddressOf() as *mut *mut core::ffi::c_void);

        (*this_).UpdateDropDownState(); // create/hide the drop-down window if necessary

        // load quick completion info
        (*this_).LoadQuickComplete(pwszRegKeyPath, pwszQuickComplete);

        // any combobox for m_hwndEdit?
        (*this_).m_hwndCombo = core::ptr::null_mut();
        let hwndParent: HWND = GetParent((*this_).m_hwndEdit);
        let mut szClass: [u16; 16] = [0u16; 16];
        if GetClassNameW(hwndParent, szClass.as_mut_ptr(), (_countof!(szClass)) as i32) != 0 {
            if StrCmpIW(szClass.as_mut_ptr(), (WC_COMBOBOXW).as_ptr()) == 0 ||
                StrCmpIW(szClass.as_mut_ptr(), (WC_COMBOBOXEXW).as_ptr()) == 0
            {
                (*this_).m_hwndCombo = hwndParent; // get combobox
            }
        }

        return S_OK;
    }
    pub unsafe fn GetOptions(&mut self, pdwFlag: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if !pdwFlag.is_null() {
            *pdwFlag = (*this_).m_dwOptions;
            return S_OK;
        }
        return E_INVALIDARG;
    }
    pub unsafe fn SetOptions(&mut self, dwFlag: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_dwOptions = dwFlag;

        if ((*this_).m_dwOptions & ACO_SEARCH) != 0 {
            FIXME!(" ACO_SEARCH not supported\n");
        }
        if ((*this_).m_dwOptions & ACO_FILTERPREFIXES) != 0 {
            FIXME!(" ACO_FILTERPREFIXES not supported\n");
        }
        if ((*this_).m_dwOptions & ACO_RTLREADING) != 0 {
            FIXME!(" ACO_RTLREADING not supported\n");
        }

        (*this_).UpdateDropDownState(); // create/hide the drop-down window if necessary
        return S_OK;
    }
    pub unsafe fn GetDropDownStatus(&mut self, pdwFlags: *mut DWORD, ppwszString: *mut LPWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let dropped: BOOL = (*this_).m_hwndList.__base0.__base0.IsWindowVisible();

        if !pdwFlags.is_null() {
            *pdwFlags = if dropped != 0 { ACDD_VISIBLE } else { 0 };
        }

        if !ppwszString.is_null() {
            *ppwszString = core::ptr::null_mut();

            if dropped != 0 {
                // get selected item
                let iItem: INT = (*this_).m_hwndList.GetCurSel();
                if iItem >= 0 {
                    // get the text of item
                    let strText: CStringW = (*this_).m_hwndList.GetItemText(iItem);

                    // store to *ppwszString
                    SHStrDupW(strText.GetString(), ppwszString);
                    if (*ppwszString).is_null() {
                        return E_OUTOFMEMORY;
                    }
                }
            }
        }

        return S_OK;
    }
    pub unsafe fn ResetEnumerator(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).Reset();
        (*this_).m_hwndList.__base0.__base0.SendMessageW__0(LVM_SETITEMCOUNT, 0, 0);
        (*this_).m_outerList.RemoveAll();
        return S_OK;
    }
    pub unsafe fn Next(&mut self, celt: ULONG, rgelt: *mut LPOLESTR, pceltFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if !rgelt.is_null() {
            *rgelt = core::ptr::null_mut();
        }
        if *pceltFetched != 0 {
            *pceltFetched = 0;
        }
        if celt != 1 || rgelt.is_null() || pceltFetched.is_null() || (*this_).m_pEnum.is_null() {
            return E_INVALIDARG;
        }

        let mut pszText: LPWSTR = core::ptr::null_mut();
        let hr: HRESULT = (*(*this_).m_pEnum.Get()).Next(1, core::ptr::addr_of_mut!(pszText), pceltFetched);
        if hr == S_OK {
            *rgelt = pszText;
        } else {
            CoTaskMemFree(pszText as *mut core::ffi::c_void);
        }
        return hr;
    }
    pub unsafe fn Skip(&mut self, celt: ULONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%p, %d)\n", this_, celt);
        E_NOTIMPL
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).m_pEnum.is_null() {
            return (*(*this_).m_pEnum.Get()).Reset();
        }
        return E_FAIL;
    }
    pub unsafe fn Clone(&mut self, ppOut: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        if !ppOut.is_null() {
            *ppOut = core::ptr::null_mut();
        }
        E_NOTIMPL
    }
    pub unsafe fn UpdateDropDownState(&mut self) {
        let this_: *mut Self = self;
        if (*this_).CanAutoSuggest() != 0 {
            // create the drop-down window if not existed
            if (*this_).__base2.m_hWnd.is_null() {
                (*this_).CreateDropDown();
            }
        } else {
            // hide if existed
            if !(*this_).__base2.m_hWnd.is_null() {
                (*this_).__base2.ShowWindow((SW_HIDE as i32));
            }
        }
    }
    pub unsafe fn CalcRects(&mut self, bDowner: BOOL, rcList: &mut RECT, rcScrollBar: &mut RECT, rcSizeBox: &mut RECT) {
        let this_: *mut Self = self;
        // get the client rectangle
        let mut rcClient: RECT = core::mem::zeroed();
        (*this_).__base2.GetClientRect(core::ptr::addr_of_mut!(rcClient));

        // the list
        *rcList = rcClient;
        rcList.right = rcList.left + CX_LIST;

        // the scroll bar
        *rcScrollBar = rcClient;
        rcScrollBar.left = rcClient.right - GetSystemMetrics((SM_CXVSCROLL as i32));
        if bDowner != 0 {
            rcScrollBar.top = 0;
            rcScrollBar.bottom = rcClient.bottom - GetSystemMetrics((SM_CYHSCROLL as i32));
        } else {
            rcScrollBar.top = GetSystemMetrics((SM_CYHSCROLL as i32));
        }

        // the size box
        *rcSizeBox = rcClient;
        rcSizeBox.left = rcClient.right - GetSystemMetrics((SM_CXVSCROLL as i32));
        if bDowner != 0 {
            rcSizeBox.top = rcClient.bottom - GetSystemMetrics((SM_CYHSCROLL as i32));
        } else {
            rcSizeBox.top = 0;
            rcSizeBox.bottom = rcClient.top + GetSystemMetrics((SM_CYHSCROLL as i32));
        }
    }
    pub unsafe fn LoadQuickComplete(&mut self, pwszRegKeyPath: LPCWSTR, pwszQuickComplete: LPCWSTR) {
        let this_: *mut Self = self;
        (*this_).m_strQuickComplete.Empty();

        if !pwszRegKeyPath.is_null() {
            let mut strPath = CStringW::from_ptr(pwszRegKeyPath);
            let mut ichSep: INT = strPath.ReverseFind(0x005Cu16 as WCHAR); // find separator
            if ichSep != -1 { // found the last separator
                // split by the separator
                let mut strKey = strPath.Left(ichSep);
                let mut strName = strPath.Mid(ichSep + 1);

                // load from registry
                let mut szValue: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
                let _ = CPP_COM_WSTR_96A296D224F2;
                let mut cbValue: DWORD = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
                let mut dwType: DWORD = REG_NONE;
                SHRegGetUSValueW(pwszRegKeyPath, strName.GetString(), core::ptr::addr_of_mut!(dwType),
                                 szValue.as_mut_ptr() as *mut core::ffi::c_void, core::ptr::addr_of_mut!(cbValue), (FALSE) as BOOL, core::ptr::null_mut(), 0);
                if szValue[0] != 0 && cbValue != 0 &&
                    (dwType == REG_SZ || dwType == REG_EXPAND_SZ)
                {
                    (*this_).m_strQuickComplete = CStringW::from_ptr(szValue.as_ptr());
                }
            }
        }

        if !pwszQuickComplete.is_null() && (*this_).m_strQuickComplete.IsEmpty() {
            (*this_).m_strQuickComplete = CStringW::from_ptr(pwszQuickComplete);
        }
    }
    pub unsafe fn GetQuickEdit(&mut self, pszText: LPCWSTR) -> CStringW {
        let this_: *mut Self = self;
        if *pszText.offset(0) == 0 || (*this_).m_strQuickComplete.IsEmpty() {
            return CStringW::from_ptr(pszText);
        }

        // m_strQuickComplete will be "www.%s.com" etc.
        let mut ret = CStringW::new();
        atl_format!(ret, (*this_).m_strQuickComplete.GetString(), pszText);
        return ret;
    }
    pub unsafe fn RepositionDropDown(&mut self) {
        let this_: *mut Self = self;
        // If Edit has no focus, don't open auto-complete
        if (*this_).m_bEditHasFocus == 0
        {
            return;
        }

        // get nearest monitor from m_hwndEdit
        let mut hMon: HMONITOR = MonitorFromWindow((*this_).m_hwndEdit, MONITOR_DEFAULTTONEAREST);
        ATLASSERT!(hMon != core::ptr::null_mut());
        if hMon == core::ptr::null_mut()
        {
            return;
        }

        // get nearest monitor info
        let mut mi: MONITORINFO = core::mem::zeroed();
        mi.cbSize = core::mem::size_of::<MONITORINFO>() as DWORD;
        if GetMonitorInfo(hMon, core::ptr::addr_of_mut!(mi)) == 0
        {
            ATLASSERT!(FALSE);
            return;
        }

        // get count and item height
        let mut cItems: INT = (*this_).GetItemCount();
        let mut cyItem: INT = (*this_).m_hwndList.m_cyItem;
        ATLASSERT!(cyItem > 0);

        // get m_hwndEdit position
        let mut rcEdit: RECT = core::mem::zeroed();
        GetWindowRect((*this_).m_hwndEdit, core::ptr::addr_of_mut!(rcEdit));
        let mut x: INT = rcEdit.left;
        let mut y: INT = rcEdit.bottom;

        // get list extent
        let mut rcMon: RECT = core::mem::transmute(mi.rcMonitor);
        let mut cx: INT = rcEdit.right - rcEdit.left;
        let mut cy: INT = cItems * cyItem;
        let mut bLongList: BOOL = (FALSE) as BOOL;
        if cy > CY_LIST
        {
            cy = ((CY_LIST / cyItem) as INT) * cyItem;
            bLongList = (TRUE) as BOOL;
        }

        // convert rectangle for frame
        let mut rc: RECT = RECT { left: 0, top: 0, right: cx, bottom: cy };
        AdjustWindowRectEx(core::ptr::addr_of_mut!(rc), (*this_).__base2.GetStyle(), (FALSE) as BOOL, (*this_).__base2.GetExStyle());
        cy = rc.bottom - rc.top;

        if (*this_).m_bResized == 0
        {
            // is the drop-down window a 'downer' or 'upper'?
            // NOTE: 'downer' is below the EDIT control. 'upper' is above the EDIT control.
            (*this_).m_bDowner = ((rcEdit.bottom + cy < rcMon.bottom) as BOOL);
        }

        // adjust y and cy
        if (*this_).m_bDowner != 0
        {
            if rcMon.bottom < y + cy
            {
                cy = ((rcMon.bottom - y) / cyItem) * cyItem;
                bLongList = (TRUE) as BOOL;
            }
        }
        else
        {
            if rcEdit.top < rcMon.top + cy
            {
                cy = ((rcEdit.top - rcMon.top) / cyItem) * cyItem;
                bLongList = (TRUE) as BOOL;
            }
            y = rcEdit.top - cy;
        }

        // set status
        (*this_).m_hwndSizeBox.SetStatus((*this_).m_bDowner, bLongList);

        if (*this_).m_bResized != 0 // already resized?
        {
            (*this_).__base2.PostMessageW(WM_SIZE, 0, 0); // re-layout
        }
        else
        {
            (*this_).__base2.MoveWindow(x, y, cx, cy, (TRUE as i32)); // move
        }

        // show without activation
        (*this_).__base2.ShowWindow((SW_SHOWNOACTIVATE as i32));
    }
    pub unsafe fn ReLoadInnerList(&mut self, pThread: PAC_THREAD) {
        let this_: *mut Self = self;
        (*pThread).m_innerList.RemoveAll(); // clear contents

        if (*this_).m_pEnum.is_null() || (*pThread).m_strText.IsEmpty() {
            return;
        }

        // reload the items
        let mut pszItem: LPWSTR = core::ptr::null_mut();
        let mut cGot: ULONG = 0;
        let mut hr: HRESULT;
        let innerList: *mut CSimpleArray<CStringW> = core::ptr::addr_of_mut!((*pThread).m_innerList);
        while !(*this_).m_pThread.is_null() == false && !(*this_).m_hThread.is_null() {
            // get next item
            hr = (*(*this_).m_pEnum.Get()).Next(1, &mut pszItem, &mut cGot);
            if hr != S_OK {
                break;
            }

            (*innerList).Add(CStringW::from_ptr(pszItem)); // append item to innerList
            CoTaskMemFree((pszItem).cast()); // free
        }
    }
    pub unsafe fn ExtractInnerList(&mut self, outerList: *mut CSimpleArray<CStringW>, innerList: *const CSimpleArray<CStringW>, strText: *const CStringW) {
        let this_: *mut Self = self;
        let mut iItem: INT = 0;
        while iItem < (*innerList).GetSize() {
            if !(*this_).m_pThread.is_null() || (*this_).m_hThread.is_null() {
                break;
            }

            let strTarget: *const CStringW = (*innerList).GetAt(iItem) as *const CStringW;
            if DoesMatch(&*strTarget, &*strText) != 0 {
                (*outerList).Add((*strTarget).clone());

                if (*outerList).GetSize() >= MAX_ITEM_COUNT {
                    break;
                }
            }
            iItem += 1;
        }
    }
    pub unsafe fn OnCreate(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // set the pointer of CAutoComplete
        (*this_).m_hwndList.m_pDropDown = this_;
        (*this_).m_hwndScrollBar.m_pDropDown = this_;
        (*this_).m_hwndSizeBox.m_pDropDown = this_;

        // create the children
        (*this_).m_hwndList.Create((*this_).__base2.m_hWnd);
        if (((*this_).m_hwndList).op_to_HWND()).is_null() {
            return -1; // failure
        }
        (*this_).m_hwndSizeBox.Create((*this_).__base2.m_hWnd);
        if (((*this_).m_hwndSizeBox).op_to_HWND()).is_null() {
            return -1; // failure
        }
        (*this_).m_hwndScrollBar.Create((*this_).__base2.m_hWnd);
        if (((*this_).m_hwndScrollBar).op_to_HWND()).is_null() {
            return -1; // failure
        }

        // show the controls
        (*this_).m_hwndList.__base0.__base0.ShowWindow((SW_SHOWNOACTIVATE as i32));
        (*this_).m_hwndSizeBox.__base0.ShowWindow((SW_SHOWNOACTIVATE as i32));
        (*this_).m_hwndScrollBar.__base0.ShowWindow((SW_SHOWNOACTIVATE as i32));

        // set the list font
        (*this_).m_hFont = GetStockObject((DEFAULT_GUI_FONT as i32)) as HFONT;
        (*this_).m_hwndList.SetFont((*this_).m_hFont);

        // add reference so we won't be deleted during message processing
        (*this_).AddRef();
        return 0; // success
    }
    pub unsafe fn OnNCDestroy(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // hide
        if (*this_).__base2.IsWindowVisible() != 0 {
            (*this_).HideDropDown();
        }

        // clear CAutoComplete pointers
        (*this_).m_hwndList.m_pDropDown = core::ptr::null_mut();
        (*this_).m_hwndScrollBar.m_pDropDown = core::ptr::null_mut();
        (*this_).m_hwndSizeBox.m_pDropDown = core::ptr::null_mut();

        // destroy controls
        if !(*this_).m_hwndList.op_to_HWND().is_null() {
            (*this_).m_hwndList.__base0.__base0.DestroyWindow();
        }
        if !(*this_).m_hwndScrollBar.op_to_HWND().is_null() {
            (*this_).m_hwndScrollBar.__base0.DestroyWindow();
        }
        if !(*this_).m_hwndSizeBox.op_to_HWND().is_null() {
            (*this_).m_hwndSizeBox.__base0.DestroyWindow();
        }

        // clean up
        (*this_).m_hwndCombo = core::ptr::null_mut();

        // Tell ATL to clean up
        *bHandled = 0;

        return 0;
    }
    pub unsafe fn OnDrawItem(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let pDraw: LPDRAWITEMSTRUCT = lParam as LPDRAWITEMSTRUCT;
        ATLASSERT!(!pDraw.is_null());
        ATLASSERT!(((*this_).m_hwndList.GetStyle() & LVS_OWNERDRAWFIXED) != 0);

        // sanity check
        if (*pDraw).CtlType != ODT_LISTVIEW || (*pDraw).hwndItem != ((*this_).m_hwndList.op_to_HWND()).cast() {
            return (FALSE) as LRESULT;
        }

        // item rectangle
        let mut rcItem: RECT = core::mem::transmute((*pDraw).rcItem);

        // get info
        let iItem: UINT = (*pDraw).itemID; // the index of item
        let strItem: CStringW = (*this_).m_hwndList.GetItemText(iItem as INT); // get text of item

        // draw background and set text color
        let hDC: HDC = ((*pDraw).hDC).cast();
        let bSelected: BOOL = (((*pDraw).itemState & ODS_SELECTED) as BOOL);
        if bSelected != 0 {
            FillRect(hDC, core::ptr::addr_of!(rcItem), GetSysColorBrush((COLOR_HIGHLIGHT as i32)));
            SetTextColor(hDC, GetSysColor((COLOR_HIGHLIGHTTEXT as i32)));
        } else {
            FillRect(hDC, core::ptr::addr_of!(rcItem), GetSysColorBrush((COLOR_WINDOW as i32)));
            SetTextColor(hDC, GetSysColor((COLOR_WINDOWTEXT as i32)));
        }

        // draw text
        rcItem.left += GetSystemMetrics((SM_CXBORDER as i32));
        let hFontOld: HGDIOBJ = SelectObject(hDC, (*this_).m_hFont as HGDIOBJ);
        let uDT_: UINT = DT_LEFT | DT_NOPREFIX | DT_SINGLELINE | DT_VCENTER;
        SetBkMode(hDC, (TRANSPARENT as i32));
        DrawTextW(hDC, strItem.GetString(), -1, core::ptr::addr_of_mut!(rcItem), uDT_);
        SelectObject(hDC, hFontOld);

        return (TRUE) as LRESULT;
    }
    pub unsafe fn OnExitSizeMove(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).m_bResized = (TRUE as i32); // remember resized

        (*this_).__base2.ModifyStyle(WS_THICKFRAME, 0, 0); // remove thick frame to resize
        // frame changed
        let uSWP_: UINT = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE;
        (*this_).__base2.SetWindowPos(core::ptr::null_mut(), 0, 0, 0, 0, uSWP_);

        SetFocus((*this_).m_hwndEdit); // restore focus
        return 0;
    }
    pub unsafe fn OnGetMinMaxInfo(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // restrict minimum size
        let pInfo: LPMINMAXINFO = lParam as LPMINMAXINFO;
        (*pInfo).ptMinTrackSize.x = GetSystemMetrics((SM_CXVSCROLL as i32));
        (*pInfo).ptMinTrackSize.y = GetSystemMetrics((SM_CYHSCROLL as i32));
        return 0;
    }
    pub unsafe fn OnMeasureItem(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let pMeasure: LPMEASUREITEMSTRUCT = lParam as LPMEASUREITEMSTRUCT;
        ATLASSERT!(!pMeasure.is_null());
        if (*pMeasure).CtlType != ODT_LISTVIEW {
            return (FALSE) as LRESULT;
        }
        if (*this_).m_hwndList.op_to_HWND().is_null() {
            return (FALSE) as LRESULT;
        }
        ATLASSERT!(((*this_).m_hwndList.GetStyle() & LVS_OWNERDRAWFIXED) != 0);
        (*pMeasure).itemHeight = ((*this_).m_hwndList.m_cyItem) as u32; // height of item
        return (TRUE) as LRESULT;
    }
    pub unsafe fn OnMouseActivate(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        return (MA_NOACTIVATE) as LRESULT; // don't activate by mouse
    }
    pub unsafe fn OnNCActivate(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = this_;
        let _ = uMsg;
        let _ = wParam;
        let _ = lParam;
        *bHandled = (FALSE as i32); // do default
        return 0;
    }
    pub unsafe fn OnNCLButtonDown(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if wParam == (HTBOTTOMRIGHT as WPARAM) || wParam == (HTTOPRIGHT as WPARAM) {
            // add thick frame to resize.
            (*this_).__base2.ModifyStyle(0, WS_THICKFRAME, 0);
            // frame changed
            let uSWP_: UINT = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE;
            (*this_).__base2.SetWindowPos(core::ptr::null_mut(), 0, 0, 0, 0, uSWP_);
        }
        *bHandled = (FALSE as i32); // do default
        return 0;
    }
    pub unsafe fn OnNotify(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let pnmh: LPNMHDR = lParam as LPNMHDR;
        ATLASSERT!(!pnmh.is_null());

        'sw: {
            match (*pnmh).code {
                __c if __c == NM_DBLCLK as u32 => {
                    // double-clicked
                    (*this_).HideDropDown();
                    break 'sw;
                }
                __c if __c == NM_HOVER as u32 => {
                    // mouse is hovering
                    let mut pt: POINT = core::mem::zeroed();
                    GetCursorPos((core::ptr::addr_of_mut!(pt)).cast()); // get cursor position in screen coordinates
                    (*this_).m_hwndList.__base0.__base0.ScreenToClient((core::ptr::addr_of_mut!(pt)).cast()); // into client coordinates
                    let mut iItem: INT = (*this_).m_hwndList.ItemFromPoint(pt.x, pt.y);
                    if iItem != -1 {
                        (*this_).m_bInSelectItem = (TRUE as i32); // don't respond
                        (*this_).m_hwndList.SetCurSel(iItem); // select
                        (*this_).m_bInSelectItem = (FALSE as i32);
                    }
                    return (TRUE) as LRESULT; // eat
                }
                __c if __c == LVN_GETDISPINFOA as u32 => {
                    // for user's information only
                    if (*pnmh).hwndFrom != ((*this_).m_hwndList.op_to_HWND()).cast() {
                        break 'sw;
                    }

                    let pDispInfo: *mut LV_DISPINFOA = pnmh as *mut LV_DISPINFOA;
                    let pItem: *mut LV_ITEMA = core::ptr::addr_of_mut!((*pDispInfo).item);
                    let iItem: INT = (*pItem).iItem;
                    if iItem == -1 {
                        break 'sw;
                    }

                    let mut strText: CStringW = (*this_).GetItemText(iItem);
                    if (*pItem).mask & LVIF_TEXT != 0 {
                        SHUnicodeToAnsi(strText.GetString(), (*pItem).pszText, (*pItem).cchTextMax);
                    }
                    break 'sw;
                }
                __c if __c == LVN_GETDISPINFOW as u32 => {
                    // for user's information only
                    if (*pnmh).hwndFrom != ((*this_).m_hwndList.op_to_HWND()).cast() {
                        break 'sw;
                    }

                    let pDispInfo: *mut LV_DISPINFOW = pnmh as *mut LV_DISPINFOW;
                    let pItem: *mut LV_ITEMW = core::ptr::addr_of_mut!((*pDispInfo).item);
                    let iItem: INT = (*pItem).iItem;
                    if iItem == -1 {
                        break 'sw;
                    }

                    let mut strText: CStringW = (*this_).GetItemText(iItem);
                    if (*pItem).mask & LVIF_TEXT != 0 {
                        StringCbCopyW((*pItem).pszText, ((*pItem).cchTextMax) as usize, strText.GetString());
                    }
                    break 'sw;
                }
                __c if __c == LVN_HOTTRACK as u32 => {
                    // enabled by LVS_EX_TRACKSELECT
                    let pListView: LPNMLISTVIEW = pnmh as LPNMLISTVIEW;
                    let iItem: INT = (*pListView).iItem;

                    (*this_).m_hwndList.SetCurSel(iItem);
                    (*this_).m_hwndList.__base0.EnsureVisible(iItem, (FALSE) as BOOL);
                    return (TRUE) as LRESULT;
                }
                __c if __c == LVN_ITEMACTIVATE as u32 => {
                    // enabled by LVS_EX_ONECLICKACTIVATE
                    let pItemActivate: LPNMITEMACTIVATE = pnmh as LPNMITEMACTIVATE;
                    let iItem: INT = (*pItemActivate).iItem;

                    if iItem != -1 {
                        // the item is clicked
                        (*this_).SelectItem(iItem);
                        (*this_).HideDropDown();
                    }
                    break 'sw;
                }
                __c if __c == LVN_ITEMCHANGED as u32 => {
                    // item info is changed
                    let pListView: LPNMLISTVIEW = pnmh as LPNMLISTVIEW;
                    if (*pListView).uChanged & LVIF_STATE != 0 {
                        // selection changed
                        // listview selection changed
                        if (*this_).m_bInSelectItem == 0 {
                            (*this_).OnListSelChange();
                        }
                        (*this_).UpdateScrollBar();
                    }
                    break 'sw;
                }
                _ => {}
            }
        }

        return 0;
    }
    pub unsafe fn OnNCHitTest(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut pt: POINT = POINT { x: GET_X_LPARAM!(lParam), y: GET_Y_LPARAM!(lParam) }; // in screen coordinates
        (*this_).__base2.ScreenToClient(core::ptr::addr_of_mut!(pt) as _); // into client coordinates
        if (*this_).__base2.ChildWindowFromPoint(pt) == (*this_).m_hwndSizeBox.op_to_HWND() // hit?
        {
            // allow resizing (with cursor shape)
            return (if (*this_).m_bDowner != 0 { HTBOTTOMRIGHT } else { HTTOPRIGHT }) as LRESULT;
        }
        *bHandled = (FALSE as i32); // do default
        return 0;
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // calculate the positions of the controls
        let mut rcList: CRect = CRect__make_0();
        let mut rcScrollBar: CRect = CRect__make_0();
        let mut rcSizeBox: CRect = CRect__make_0();
        (*this_).CalcRects((*this_).m_bDowner, &mut rcList.__base0, &mut rcScrollBar.__base0, &mut rcSizeBox.__base0);

        // reposition the controls in smartest way
        let mut uSWP_: UINT = SWP_NOACTIVATE | SWP_NOCOPYBITS;
        let mut hDWP: HDWP = BeginDeferWindowPos(3);
        hDWP = DeferWindowPos(hDWP, (*this_).m_hwndScrollBar.op_to_HWND(), HWND_TOP,
                                rcScrollBar.__base0.left, rcScrollBar.__base0.top,
                                rcScrollBar.Width(), rcScrollBar.Height(), uSWP_);
        hDWP = DeferWindowPos(hDWP, (*this_).m_hwndSizeBox.op_to_HWND(), (*this_).m_hwndScrollBar.op_to_HWND(),
                                rcSizeBox.__base0.left, rcSizeBox.__base0.top,
                                rcSizeBox.Width(), rcSizeBox.Height(), uSWP_);
        hDWP = DeferWindowPos(hDWP, (*this_).m_hwndList.op_to_HWND(), (*this_).m_hwndSizeBox.op_to_HWND(),
                                rcList.__base0.left, rcList.__base0.top,
                                rcList.Width(), rcList.Height(), uSWP_);
        EndDeferWindowPos(hDWP);

        (*this_).UpdateScrollBar();
        return 0;
    }
    pub unsafe fn OnShowWindow(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // hook mouse events
        let bShow: BOOL = wParam as BOOL;
        if bShow != 0 {
            if s_hWatchWnd != (*this_).__base2.m_hWnd && IsWindowVisible(s_hWatchWnd) != 0 {
                ShowWindowAsync(s_hWatchWnd, (SW_HIDE as i32));
            }
            s_hWatchWnd = (*this_).__base2.m_hWnd; // watch this

            // unhook mouse if any
            if !s_hMouseHook.is_null() {
                let hHookOld: HHOOK = s_hMouseHook;
                s_hMouseHook = core::ptr::null_mut();
                UnhookWindowsHookEx(hHookOld);
            }

            // hook mouse
            s_hMouseHook = SetWindowsHookEx((WH_MOUSE as i32), Some(MouseProc), core::ptr::null_mut(), GetCurrentThreadId());
            ATLASSERT!(s_hMouseHook != core::ptr::null_mut());

            // set timer
            (*this_).__base2.SetTimer((WATCH_TIMER_ID as _), (WATCH_INTERVAL as u32), None);

            *bHandled = (FALSE as i32); // do default
            return 0;
        } else {
            // kill timer
            (*this_).__base2.KillTimer((WATCH_TIMER_ID as _));

            s_hWatchWnd = core::ptr::null_mut(); // unwatch

            // unhook mouse if any
            if !s_hMouseHook.is_null() {
                let hHookOld: HHOOK = s_hMouseHook;
                s_hMouseHook = core::ptr::null_mut();
                UnhookWindowsHookEx(hHookOld);
            }

            let ret: LRESULT = (*this_).DefWindowProcW(uMsg, wParam, lParam); // do default

            if !(*this_).m_hwndCombo.is_null() {
                InvalidateRect((*this_).m_hwndCombo, core::ptr::null_mut(), (TRUE as i32)); // redraw
            }

            (*this_).m_outerList.RemoveAll(); // no use
            return ret;
        }
    }
    pub unsafe fn OnTimer(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if wParam != (WATCH_TIMER_ID as WPARAM) { // sanity check
            return 0;
        }

        // if the textbox is dead, then kill the timer
        if IsWindow((*this_).m_hwndEdit) == 0 {
            (*this_).__base2.KillTimer((WATCH_TIMER_ID as _));
            return 0;
        }

        // m_hwndEdit is moved?
        let mut rcEdit: RECT = core::mem::zeroed();
        GetWindowRect((*this_).m_hwndEdit, core::ptr::addr_of_mut!(rcEdit));
        if EqualRect(core::ptr::addr_of!(rcEdit), core::ptr::addr_of!((*this_).m_rcEdit)) == 0 {
            // if so, hide
            (*this_).HideDropDown();

            (*this_).m_rcEdit = rcEdit; // update rectangle
            (*this_).m_bResized = (FALSE as i32); // clear flag
        }

        0
    }
    pub unsafe fn OnVScroll(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let code: WORD = LOWORD!(wParam);
        match (code) as u32 {
            SB_THUMBPOSITION | SB_THUMBTRACK => {
                // get the scrolling info
                let nPos: INT = HIWORD!(wParam) as INT;
                let mut si: SCROLLINFO = core::mem::zeroed();
                si.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
                si.fMask = SIF_ALL;
                (*this_).m_hwndList.__base0.__base0.GetScrollInfo((SB_VERT as i32), core::ptr::addr_of_mut!(si));

                // scroll the list-view by CListView::EnsureVisible
                let mut cItems: INT = (*this_).m_hwndList.__base0.GetItemCount();
                // iItem : cItems == (nPos - si.nMin) : (si.nMax - si.nMin).
                let mut iItem: INT = cItems * (nPos - si.nMin) / (si.nMax - si.nMin);
                if nPos > si.nPos {
                    iItem += (*this_).m_hwndList.GetVisibleCount();
                    if iItem >= cItems {
                        iItem = cItems - 1;
                    }
                }
                (*this_).m_hwndList.__base0.EnsureVisible(iItem, (FALSE) as BOOL);

                // update scrolling position of m_hwndScrollBar
                si.fMask = SIF_POS;
                (*this_).m_hwndList.__base0.__base0.GetScrollInfo((SB_VERT as i32), core::ptr::addr_of_mut!(si));
                (*this_).m_hwndScrollBar.__base0.SetScrollInfo((SB_VERT as i32), core::ptr::addr_of_mut!(si), (FALSE as i32));
            }
            _ => {
                // pass it to m_hwndList
                (*this_).m_hwndList.__base0.__base0.SendMessageW__0(WM_VSCROLL, wParam, lParam);
                (*this_).UpdateScrollBar();
            }
        }
        return 0;
    }
    pub unsafe fn OnAutoCompStart(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut bAppendOK: BOOL = wParam as BOOL;

        let mut strText: CStringW = (*this_).GetEditText();
        if (*this_).m_strText.CompareNoCase(strText.GetString()) == 0
        {
            // no change
            return 0;
        }

        // `new AC_THREAD { this, bAppendOK, strText }`: aggregate init, the rest value-initialized.
        let mut pThread: PAC_THREAD = AC_THREAD__new_0();
        (*pThread).m_pThis = this_;
        (*pThread).m_bAppendOK = bAppendOK;
        (*pThread).m_strText = CStringW::from_ptr(strText.GetString());

        // if previous text was empty
        if (*this_).m_strText.IsEmpty()
        {
            (*pThread).m_bReset = (TRUE as i32);
        }
        (*this_).m_strText = CStringW::from_ptr(strText.GetString());

        // do expand the items if the stem is changed
        let mut strStemText: CStringW = (*this_).GetStemText(&(*pThread).m_strText);
        if (*this_).m_strStemText.CompareNoCase(strStemText.GetString()) != 0
        {
            (*pThread).m_bReset = (TRUE as i32);
            (*pThread).m_bExpand = (!strStemText.IsEmpty()) as BOOL;
            (*this_).m_strStemText = CStringW::from_ptr(strStemText.GetString());
        }

        // reset if necessary
        if (*pThread).m_bReset != 0 && !(*this_).m_pEnum.is_null()
        {
            let hr: HRESULT = (*(*this_).m_pEnum.Get()).Reset(); // IEnumString::Reset
        }

        // update ac list if necessary
        if (*pThread).m_bExpand != 0 && !(*this_).m_pACList.is_null()
        {
            let hr: HRESULT = (*(*this_).m_pACList.Get()).Expand(strStemText.GetString()); // IACList::Expand
        }

        let pOld: PAC_THREAD = InterlockedExchangeThreadData(core::ptr::addr_of_mut!((*this_).m_pThread), pThread);
        if !pOld.is_null()
            { cpp_delete(pOld); }

        let mut bDoStart: BOOL = (FALSE) as BOOL;
        if !(*this_).m_hThread.is_null()
        {
            if WaitForSingleObject((*this_).m_hThread, 0) != WAIT_TIMEOUT
            {
                CloseHandle((*this_).m_hThread);
                (*this_).m_hThread = core::ptr::null_mut();
                bDoStart = (TRUE) as BOOL;
            }
        }
        else
        {
            bDoStart = (TRUE) as BOOL;
        }

        if bDoStart != 0
            { (*this_).m_hThread = _beginthreadex(core::ptr::null_mut(), 0, Some(AutoCompThreadProc), this_ as *mut core::ffi::c_void, 0, core::ptr::null_mut()) as usize as HANDLE; }

        return 0;
    }
    pub unsafe fn OnAutoCompFinish(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut pThread: PAC_THREAD = lParam as PAC_THREAD;
        if (*this_).m_pThread.is_null() {
            (*this_).FinishCompletion(pThread);
        }
        CloseHandle((*this_).m_hThread);
        (*this_).m_hThread = core::ptr::null_mut();
        cpp_delete(pThread);
        return 0;
    }
    pub unsafe fn OnFinalMessage__body(&mut self, arg0: HWND) {
        let this_: *mut Self = self;
        // The message loop is finished, now we can safely destruct!
        let _ = arg0;
        (*this_).Release();
    }
}

impl PREFIX_INFO {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl RANGE {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
