use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----


























impl HubMux {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubParentInfo {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubRouterIdentity {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubFdo {
    pub unsafe fn FromContext(Context: UCXHUB_HUB_CONTEXT) -> *mut HubFdo {
        return Context as *mut HubFdo;
    }
    pub unsafe fn HasFlag(&mut self, Flag: HubFlag) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Flags & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn SetFlag(&mut self, Flag: HubFlag) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).m_Flags), Flag as LONG);
    }
    pub unsafe fn ClearFlag(&mut self, Flag: HubFlag) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_Flags), !(Flag as LONG));
    }
    pub unsafe fn IsRootHub(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).m_Parent.HubDepth == 0) as BOOLEAN;
    }
    pub unsafe fn UsbDevice(&mut self) -> UCXUSBDEVICE {
        let this_: *mut Self = self;
        return (*this_).m_Parent.Hub;
    }
    pub unsafe fn Device(&mut self) -> WDFDEVICE {
        let this_: *mut Self = self;
        (*this_).m_Device
    }
    pub unsafe fn Post(&mut self, Event: HubEvent) {
        let this_: *mut Self = self;
        (*this_).m_Machine.__base0.SmPost(Event);
    }
    pub unsafe fn NeedsForwardProgress(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*this_).m_NeedsForwardProgress
    }
    pub unsafe fn IsHubResetInProgress(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).m_Mux.HubResetInProgress != 0) as BOOLEAN;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubFdo__m_HubDescriptor {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubQueueContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
