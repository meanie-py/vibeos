use crate::prelude::*;
use crate::ucx01000::pipe_h_h::WDF_OBJECT_CONTEXT_TYPE_INFO;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// Expansion of WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(UcxUsbDevice, UcxGetUsbDeviceContext)


















impl UcxUsbDeviceCallbacks {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _UCXUSBDEVICE_INIT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxRemoteWakeSlot {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxFunctionRecord {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl UcxUsbDevice {
    pub unsafe fn Timestamp(&mut self) -> ULONG64 {
        let this_: *mut Self = self;
        (*this_).m_Timestamp
    }
    pub unsafe fn IsRootHub(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Type & UCX_DEVICE_TYPE_ROOT_HUB) != 0) as BOOLEAN;
    }
    pub unsafe fn IsHub(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*this_).m_Type & UCX_DEVICE_TYPE_HUB) != 0) as BOOLEAN;
    }
    pub unsafe fn Speed(&mut self) -> USB_DEVICE_SPEED {
        let this_: *mut Self = self;
        return (*this_).m_Info.DeviceSpeed;
    }
    pub unsafe fn AllowsEndpointStart(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (!(*this_).m_Disconnected != 0 && !(*this_).m_DeprogrammedByControllerReset != 0 &&
               (*this_).m_Enabled != 0 && (*this_).m_EndpointsMayLeavePurge != 0) as BOOLEAN;
    }
    pub unsafe fn TakeOperation(&mut self) -> PVOID {
        let this_: *mut Self = self;
            let Pending: PVOID = (*this_).m_PendingOperation;

            (*this_).m_PendingOperation = core::ptr::null_mut();
            return Pending;
        }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
