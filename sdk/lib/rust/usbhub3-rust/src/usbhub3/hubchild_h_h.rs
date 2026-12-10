use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct _WDF_OBJECT_CONTEXT_TYPE_INFO_SYNC_HELPER;

// Layout assumed from the WDF macro expansion: Size, NextType, ContextName, ContextSize.





























impl HubUxdSettings {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubAltSettingFilter {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubAltSettingFilter__Entries {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubPipe {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubInterface {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubConfiguration {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubUcxPayload {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubBillboardInfo {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubChild {
    pub unsafe fn Post(&mut self, Event: DsmEvent) {
        let this_: *mut Self = self;
        (*this_).m_Machine.__base0.SmPost(Event);
    }
    pub unsafe fn HasState(&mut self, Flag: ChildState) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_StateFlags & (Flag as LONG)) != 0) as u8;
    }
    pub unsafe fn SetState(&mut self, Flag: ChildState) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).m_StateFlags), Flag as LONG);
    }
    pub unsafe fn ClearState(&mut self, Flag: ChildState) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_StateFlags), !(Flag as LONG));
    }
    pub unsafe fn HasHack(&mut self, Flag: ChildHack) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Hacks & (Flag as ULONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn HasProperty(&mut self, Flag: ChildProperty) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Properties & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn SetProperty(&mut self, Flag: ChildProperty) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).m_Properties), Flag as LONG);
    }
    pub unsafe fn ClearProperty(&mut self, Flag: ChildProperty) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_Properties), !(Flag as LONG));
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubChild__m_Sel {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
