use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

impl HubPortStatus {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubPortInfo {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubConnectorId {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubAcpiUpc {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubAcpiPld {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubPort {
    pub unsafe fn Post(&mut self, Event: PortEvent) {
        let this_: *mut Self = self;
        (*this_).m_Machine.__base0.SmPost(Event);
    }
    pub unsafe fn HasMuxFlag(&mut self, Flag: PortMuxFlag) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_MuxFlags & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn SetMuxFlag(&mut self, Flag: PortMuxFlag) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).m_MuxFlags), Flag as LONG);
    }
    pub unsafe fn ClearMuxFlag(&mut self, Flag: PortMuxFlag) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_MuxFlags), !(Flag as LONG));
    }
    pub unsafe fn HasFlag(&mut self, Flag: PortFlag) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Flags & (Flag as LONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn SetFlag(&mut self, Flag: PortFlag) {
        let this_: *mut Self = self;
        InterlockedOr(core::ptr::addr_of_mut!((*this_).m_Flags), Flag as LONG);
    }
    pub unsafe fn ClearFlag(&mut self, Flag: PortFlag) {
        let this_: *mut Self = self;
        InterlockedAnd(core::ptr::addr_of_mut!((*this_).m_Flags), !(Flag as LONG));
    }
    pub unsafe fn HasProperty(&mut self, Property: PortProperty) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Info.Properties & (Property as ULONG)) != 0) as BOOLEAN;
    }
    pub unsafe fn Number(&mut self) -> USHORT {
        let this_: *mut Self = self;
        return (*this_).m_Info.PortNumber;
    }
    pub unsafe fn IsUsb30(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).m_Info.Protocol == 0x300) as BOOLEAN;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
