use crate::prelude::*;
use core::ffi::c_void;




impl DeviceMachine {
    pub unsafe fn Device(&mut self) -> *mut HubChild {
        let this_: *mut Self = self;
        (*this_).m_Device
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
    }
}
