use crate::prelude::*;
use core::ffi::c_void;













impl CACListView {
    pub unsafe fn GetWndClassName() -> LPCWSTR {
        WC_LISTVIEW
    }
}

impl CACScrollBar {
    pub unsafe fn GetWndClassName() -> LPCWSTR {
        (WC_SCROLLBARW).as_ptr()
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_pDropDown = core::ptr::null_mut();
        {}
    }
}

impl CACSizeBox {
    pub unsafe fn GetWndClassName() -> LPCWSTR {
        (WC_SCROLLBARW).as_ptr()
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_pDropDown = core::ptr::null_mut();
        (*this_).m_bDowner = (TRUE as i32);
        (*this_).m_bLongList = (FALSE as i32);
        {}
    }
}

impl AC_THREAD {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CAutoComplete {
    pub unsafe fn GetWndClassName() -> LPCWSTR {
        (WC_DROPDOWNW).as_ptr()
    }
}
