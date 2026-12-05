use crate::prelude::*;
use core::ffi::c_void;



impl CRootNode {
    pub unsafe fn GetDeviceInst(&mut self) -> DEVINST {
        let this_: *mut Self = self;
        (*this_).m_DevInst
    }
}
