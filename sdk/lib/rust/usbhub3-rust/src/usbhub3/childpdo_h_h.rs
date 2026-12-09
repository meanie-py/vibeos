use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

pub type PHubPdo = *mut HubPdo;







impl HubPdo {
    pub unsafe fn HasFlag(&mut self, Flag: PdoFlag) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Flags & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn SetFlag(&mut self, Flag: PdoFlag) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).m_Flags), Flag as LONG);
    }
    pub unsafe fn ClearFlag(&mut self, Flag: PdoFlag) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_Flags), !(Flag as LONG));
    }
    pub unsafe fn TestAndClearFlag(&mut self, Flag: PdoFlag) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_Flags), !(Flag as LONG)) & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
