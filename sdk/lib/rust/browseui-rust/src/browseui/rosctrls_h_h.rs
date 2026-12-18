use crate::prelude::*;
use core::ffi::c_void;









impl CListView {
    pub unsafe fn SetExtendedListViewStyle(&mut self, dw: DWORD, dwMask: DWORD) -> DWORD {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0(LVM_SETEXTENDEDLISTVIEWSTYLE, dwMask as _, dw as LPARAM) as DWORD;
    }
    pub unsafe fn InsertColumn__0(&mut self, iCol: i32, pcol: *mut LVCOLUMNW) -> i32 {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0((LVM_INSERTCOLUMN) as UINT, (iCol) as WPARAM, pcol as LPARAM) as i32;
    }
    pub unsafe fn GetItemCount(&mut self) -> i32 {
        let this_: *mut Self = self;
        return ((*this_).__base0.SendMessageW__0(LVM_GETITEMCOUNT, 0, 0)) as i32;
    }
    pub unsafe fn EnsureVisible(&mut self, i: i32, fPartialOK: BOOL) -> BOOL {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0(LVM_ENSUREVISIBLE, i as _, MAKELPARAM!(fPartialOK, 0)) as BOOL;
    }
    pub unsafe fn GetNextItem(&mut self, i: i32, flags: WORD) -> i32 {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0(LVM_GETNEXTITEM, (i) as WPARAM, MAKELPARAM!(flags, 0)) as i32;
    }
    pub unsafe fn SetItemState(&mut self, i: i32, state: UINT, mask: UINT) {
        let this_: *mut Self = self;
        let mut item: LV_ITEM = core::mem::zeroed();
        item.stateMask = mask;
        item.state = state;
        (*this_).__base0.SendMessageW__0(LVM_SETITEMSTATE, i as WPARAM, core::ptr::addr_of_mut!(item) as LPARAM);
    }
    pub unsafe fn HitTest(&mut self, phtInfo: *mut LVHITTESTINFO) -> i32 {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0(LVM_HITTEST, 0, phtInfo as LPARAM) as i32;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
    }
}
