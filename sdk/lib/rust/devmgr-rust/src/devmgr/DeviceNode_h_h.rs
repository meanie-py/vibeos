use crate::prelude::*;
use core::ffi::c_void;






impl CDeviceNode {
    pub unsafe fn GetDeviceInst(&mut self) -> DEVINST {
        let this_: *mut Self = self;
        (*this_).m_DevInst
    }
    pub unsafe fn GetOverlayImage(&mut self) -> i32 {
        let this_: *mut Self = self;
        (*this_).m_OverlayImage
    }
    pub unsafe fn CanUpdate__body(&mut self) -> bool {
        let this_: *mut Self = self;
        return true;
    }
}
