use crate::prelude::*;
use core::ffi::c_void;





impl CToolbar {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
    }
}

impl CTreeView {
    pub unsafe fn EditLabel(&mut self, i: HTREEITEM) -> HWND {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0((TVM_EDITLABEL) as UINT, 0, i as LPARAM) as HWND;
    }
    pub unsafe fn GetNextItem(&mut self, i: HTREEITEM, flags: WORD) -> HTREEITEM {
        let this_: *mut Self = self;
        return ((*this_).__base0.SendMessageW__0(TVM_GETNEXTITEM, (flags) as WPARAM, i as LPARAM)) as HTREEITEM;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
    }
}
