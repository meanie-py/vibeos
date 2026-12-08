use crate::prelude::*;
use core::ffi::c_void;




impl ControllerResetMachine {
    pub unsafe fn Controller(&mut self) -> *mut UcxController {
        let this_: *mut Self = self;
        (*this_).m_Controller
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
    }
}
