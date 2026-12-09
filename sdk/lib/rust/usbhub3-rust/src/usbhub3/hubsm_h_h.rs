use crate::prelude::*;
use core::ffi::c_void;




impl HubMachine {
    pub unsafe fn Hub(&mut self) -> *mut HubFdo {
        let this_: *mut Self = self;
        (*this_).m_Hub
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
    }
}
