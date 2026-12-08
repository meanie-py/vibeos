use crate::prelude::*;
use core::ffi::c_void;






impl HubDriverState {
    pub unsafe fn HasFlag(&mut self, Flag: HubGlobal) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).GlobalFlags & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn SetFlag(&mut self, Flag: HubGlobal) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).GlobalFlags), Flag as LONG);
    }
    pub unsafe fn ClearFlag(&mut self, Flag: HubGlobal) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).GlobalFlags), !((Flag as LONG)));
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
