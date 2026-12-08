use crate::ucx01000::pipe_h_h::WDF_OBJECT_CONTEXT_TYPE_INFO;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// _WDF_UcxInterruptQueueState_TYPE_INFO: WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(UcxInterruptQueueState, UcxGetInterruptQueueState)
// The C initializer's field values are not visible in this preamble, so the record is zero-filled here.


















impl UcxInterruptQueueState {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxControlQueueContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxRootHubPdoContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxRootHub {
    pub unsafe fn Device(&mut self) -> *mut UcxUsbDevice {
        let this_: *mut Self = self;
        (*this_).m_Device
    }
    pub unsafe fn EnableForwardProgress(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        STATUS_SUCCESS
    }
    pub unsafe fn Pdo(&mut self) -> WDFDEVICE {
        let this_: *mut Self = self;
        (*this_).m_Pdo
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
