use crate::prelude::*;
use crate::ucx01000::pipe_h_h::WDF_OBJECT_CONTEXT_TYPE_INFO;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----




















impl _UCXHUB_WORKITEM {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxAddress0QueueContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxFdoContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxController {
    pub unsafe fn IsResetInProgress(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*this_).m_ResetInProgress
    }
    pub unsafe fn HasFailed(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).m_Failed != 0) as BOOLEAN;
    }
    pub unsafe fn PostResetEvent(&mut self, Event: CrEvent) {
        let this_: *mut Self = self;
        (*this_).m_ResetMachine.__base0.SmPost(Event);
    }
    pub unsafe fn HasWorkerThread(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((*this_).m_WorkerThread != core::ptr::null_mut()) as BOOLEAN;
    }
    pub unsafe fn HcdGetBandwidthInformation(&mut self) -> PFN_UCX_HCD_GET_BANDWIDTH_INFORMATION {
        let this_: *mut Self = self;
        return core::mem::transmute::<_, PFN_UCX_HCD_GET_BANDWIDTH_INFORMATION>((*this_).m_Config.Reserved1);
    }
    pub unsafe fn HcdEnableForwardProgress(&mut self) -> PFN_UCX_HCD_ENABLE_FORWARD_PROGRESS {
        let this_: *mut Self = self;
        return core::mem::transmute::<*mut core::ffi::c_void, PFN_UCX_HCD_ENABLE_FORWARD_PROGRESS>((*this_).m_Config.Reserved2);
    }
    pub unsafe fn HcdGetDumpData(&mut self) -> PFN_UCX_HCD_GET_DUMP_DATA {
        let this_: *mut Self = self;
        return core::mem::transmute::<*mut core::ffi::c_void, PFN_UCX_HCD_GET_DUMP_DATA>((*this_).m_Config.Reserved3);
    }
    pub unsafe fn HcdFreeDumpData(&mut self) -> PFN_UCX_HCD_FREE_DUMP_DATA {
        let this_: *mut Self = self;
        return core::mem::transmute((*this_).m_Config.Reserved4);
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
