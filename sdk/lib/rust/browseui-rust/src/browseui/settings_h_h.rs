use crate::prelude::*;
use core::ffi::c_void;





impl ShellSettings {
    pub unsafe fn Reset(&mut self) {
        let this_: *mut Self = self;
        unsafe {
            ShellSettings__make_0().Save();
        }
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).fLocked = (TRUE as i32);
        (*this_).fShowGoButton = (TRUE as i32);
        (*this_).fStatusBarVisible = (TRUE as i32);
    }
}

impl CabinetStateSettings {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).fFullPathAddress = (TRUE as i32);
    }
}
