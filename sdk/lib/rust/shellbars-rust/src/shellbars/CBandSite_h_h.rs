use crate::prelude::*;
use core::ffi::c_void;



// CBandSite.h's `extern inline` helper: module-private, as the C++ COMDAT is.
pub unsafe extern "C" fn _ILIsDesktop(pidl: LPCITEMIDLIST) -> BOOL {
    if pidl.is_null() || (*pidl).mkid.cb == 0 {
        return 1;
    }
    return 0;
}

impl BandObject {
    // The C++ constructor is empty: nothing here is unsafe.
    pub fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CBandSite {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base1.__ctor_0();
        (*this_).__init_vtables();
    }
}
