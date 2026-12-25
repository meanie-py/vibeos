use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct IDxDiagProviderImpl {
    _opaque: [u8; 0],
}
pub type PIDxDiagProviderImpl = *mut IDxDiagProviderImpl;

pub type PIDxDiagContainerImpl = *mut IDxDiagContainerImpl;

pub type PIDxDiagContainerImpl_Container = *mut IDxDiagContainerImpl_Container;

pub type PIDxDiagContainerImpl_Property = *mut IDxDiagContainerImpl_Property;

/// IDxDiagContainer implementation structure
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IDxDiagContainerImpl_Impl {
    pub IDxDiagContainer_iface: IDxDiagContainer,
    pub ref_: LONG,
    pub cont: *mut IDxDiagContainerImpl_Container,
    pub pProv: *mut IDxDiagProvider,
}
pub type PIDxDiagContainerImplImpl = *mut IDxDiagContainerImpl_Impl;

pub(crate) unsafe extern "C" fn DXDIAGN_LockModule() {
    InterlockedIncrement(core::ptr::addr_of_mut!(DXDIAGN_refCount));
}

pub(crate) unsafe extern "C" fn DXDIAGN_UnlockModule() {
    InterlockedDecrement(core::ptr::addr_of_mut!(DXDIAGN_refCount));
}
