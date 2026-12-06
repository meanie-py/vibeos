use crate::prelude::*;
use core::ffi::c_void;




impl EndpointMachine {
    pub unsafe fn Endpoint(&mut self) -> *mut UcxEndpoint {
        let this_: *mut Self = self;
        (*this_).m_Endpoint
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
    }
}
