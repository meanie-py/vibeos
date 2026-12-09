use crate::prelude::*;
use core::ffi::c_void;










impl _PSM_PORT_BITS {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl PortMachine {
    pub unsafe fn Port(&mut self) -> *mut HubPort {
        let this_: *mut Self = self;
        (*this_).m_Port
    }
    pub unsafe fn IsSuperSpeed(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*this_).m_Usb3
    }
    pub unsafe fn HoldsHubPower(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*this_).m_HubPowerHeld
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
    }
}
