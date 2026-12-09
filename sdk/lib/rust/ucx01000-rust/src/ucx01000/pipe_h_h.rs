use crate::prelude::*;

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// NOTE: The WDF_DECLARE_CONTEXT_TYPE_WITH_NAME expansion and the WDF_OBJECT_CONTEXT_TYPE_INFO
// layout are not included in the input. The struct below and the initializers are inferred
// from the KMDF header conventions and should be checked against the real wdfobject.h.
#[repr(C)]
pub struct WDF_OBJECT_CONTEXT_TYPE_INFO {
    pub Size: ULONG,
    pub ContextName: PCHAR,
    pub ContextSize: usize,
    pub UniqueType: usize,
    // wdfobject.h's trailing PFN_GET_UNIQUE_CONTEXT_TYPE: without it the struct was a word
    // short of what KMDF reads (`Size` says sizeof, and the framework walks the whole thing).
    pub EvtDriverGetUniqueContextType:
        Option<unsafe extern "C" fn() -> PCWDF_OBJECT_CONTEXT_TYPE_INFO>,
}

pub type PWDF_OBJECT_CONTEXT_TYPE_INFO = *mut WDF_OBJECT_CONTEXT_TYPE_INFO;
pub type PCWDF_OBJECT_CONTEXT_TYPE_INFO = *const WDF_OBJECT_CONTEXT_TYPE_INFO;



























impl UcxPipe {
    pub unsafe fn IsValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).Self_ == this_) as BOOLEAN;
    }
    pub unsafe fn FromHandle(Handle: USBD_PIPE_HANDLE) -> *mut UcxPipe {
        return Handle as *mut UcxPipe;
    }
    pub unsafe fn Handle(&mut self) -> USBD_PIPE_HANDLE {
        let this_: *mut Self = self;
        return this_ as USBD_PIPE_HANDLE;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxEndpointCallbacks {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _UCXENDPOINT_INIT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _UCXSSTREAMS_INIT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxEndpoint {
    pub unsafe fn FromPipe(Handle: USBD_PIPE_HANDLE) -> *mut UcxEndpoint {
        return (*UcxPipe::FromHandle(Handle)).Endpoint;
    }
    pub unsafe fn HasMachine(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*this_).m_HasMachine
    }
    pub unsafe fn Post(&mut self, Event: EpEvent) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*this_).m_Machine.__base0.SmPost(Event);
    }
    pub unsafe fn TakePending(&mut self) -> PVOID {
        let this_: *mut Self = self;
        let Pending: PVOID = (*this_).m_Pending;

        (*this_).m_Pending = core::ptr::null_mut();
        return Pending;
    }
    pub unsafe fn SetPending(&mut self, Pending: PVOID) {
        let this_: *mut Self = self;
        NT_ASSERT!((*this_).m_Pending.is_null());
        (*this_).m_Pending = Pending;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxStream {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxStaticStreams {
    pub unsafe fn Stream(&mut self, Index: ULONG) -> *mut UcxStream {
        let this_: *mut Self = self;
        return (((this_.add((1) as usize)) as *mut UcxStream).add(Index as usize));
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
