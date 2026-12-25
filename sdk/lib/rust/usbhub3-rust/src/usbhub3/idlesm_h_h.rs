use crate::prelude::*;
use ntkrnl_sys::ddk::PIRP;
use core::ffi::c_void;






impl IdleMachine {
    pub unsafe fn Pdo(&mut self) -> *mut HubPdo {
        let this_: *mut Self = self;
        (*this_).m_Pdo
    }
    pub unsafe fn HeldIrp(&mut self) -> PIRP {
        let this_: *mut Self = self;
        (*this_).m_HeldIrp
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
    }
}
