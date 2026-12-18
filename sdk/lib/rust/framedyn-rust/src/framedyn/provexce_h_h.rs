use crate::prelude::*;
use core::ffi::c_void;




impl CHeap_Exception {
    pub unsafe fn __ctor_0(&mut self, e: HEAP_ERROR) {
        let this_: *mut Self = self;
        (*this_).m_Error = e;
        {}
    }
    pub unsafe fn GetError(&mut self) -> CHeap_Exception_HEAP_ERROR {
        let this_: *mut Self = self;
        (*this_).m_Error
    }
}
