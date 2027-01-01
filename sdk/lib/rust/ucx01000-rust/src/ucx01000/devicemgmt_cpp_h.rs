use crate::ucx01000::ucxutil_h_h::UcxClearListEntry;
use crate::prelude::*;
use ntkrnl_sys::ddk::{LIST_ENTRY, PIRP, PLARGE_INTEGER};
use core::ffi::c_void;


























#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxDeviceFromManagementRequest(Request: WDFREQUEST, IoControlCode: ULONG) -> *mut UcxUsbDevice {
    let Arg1: PVOID = UcxRequestArgs__make_0(Request).Arg1;

    if IoControlCode == IOCTL_INTERNAL_USB_SUBMIT_URB {
        return UcxUsbDevice::FromHandle((*(Arg1 as PURB)).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    }

    return UcxUsbDevice::FromHandle((*(Arg1 as PUSBDEVICE_MGMT_HEADER)).UsbDevice);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxDeviceFromManagementRequest(Request: WDFREQUEST, IoControlCode: ULONG) -> *mut UcxUsbDevice {
    let Arg1: PVOID = UcxRequestArgs__make_0(Request).Arg1;

    if IoControlCode == IOCTL_INTERNAL_USB_SUBMIT_URB {
        return UcxUsbDevice::FromHandle((*(Arg1 as PURB)).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    }

    return UcxUsbDevice::FromHandle((*(Arg1 as PUSBDEVICE_MGMT_HEADER)).UsbDevice);
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtDeviceMgmtIoInternalDeviceControl(Queue: WDFQUEUE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: ULONG) {
    let Device: *mut UcxUsbDevice = UcxDeviceFromManagementRequest(Request, IoControlCode);
    let Controller: *mut UcxController = (*Device).m_Controller;

    UNREFERENCED_PARAMETER!(Queue);
    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    if (*Controller).BlockReset() == 0 {
        DPRINT!("UsbDevice %p IOCTL 0x%lx during controller reset\n", (*Device).m_Handle, IoControlCode);
        (*Device).FailManagement(Request, IoControlCode);
        return;
    }

    /* Only an enable may bring back a device the last controller reset deprogrammed */
    if (*Device).m_DeprogrammedByControllerReset != 0 {
        if IoControlCode != IOCTL_UCXHUB_DEVICE_ENABLE {
            DPRINT!("UsbDevice %p IOCTL 0x%lx after a controller reset deprogrammed it\n",
                   (*Device).m_Handle, IoControlCode);
            (*Device).FailManagement(Request, IoControlCode);
            (*Controller).UnblockReset();
            return;
        }
        DPRINT!("UsbDevice %p enabled again after a controller reset\n", (*Device).m_Handle);
        (*Device).m_DeprogrammedByControllerReset = FALSE;
    }

    (*Device).DispatchManagement(Request, IoControlCode);

    /* The operation usually continues; it does not need the reference */
    (*Controller).UnblockReset();
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtPendDuringResetIoInternalDeviceControl(Queue: WDFQUEUE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: ULONG) {
    let Arg1: PVOID = UcxRequestArgs__make_0(Request).Arg1;
    let Status: NTSTATUS;
    let Device: *mut UcxUsbDevice;
    let Urb: PURB;

    UNREFERENCED_PARAMETER!(Queue);
    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    match IoControlCode {
        IOCTL_UCXHUB_DEVICE_RESET | IOCTL_UCXHUB_DEVICE_DISABLE => {
            Status = STATUS_SUCCESS;
        }

        IOCTL_UCXHUB_ENDPOINTS_CONFIGURE => {
            Status = if (*(Arg1 as PENDPOINTS_CONFIGURE)).EndpointsToEnableCount != 0 {
                STATUS_NO_SUCH_DEVICE
            } else {
                STATUS_SUCCESS
            };
        }

        IOCTL_INTERNAL_USB_SUBMIT_URB => {
            Urb = Arg1 as PURB;
            if (*Urb).__bindgen_anon_1.UrbHeader.Function != (URB_FUNCTION_CLOSE_STATIC_STREAMS as u16) {
                DPRINT1!("Parked request %p has unexpected URB function 0x%x\n", Request, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint);
                NT_ASSERT!(FALSE);
                Status = STATUS_NO_SUCH_DEVICE;
            } else {
                Device = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
                if (*Device).m_FailNextStreamClose != 0 {
                    (*Device).m_FailNextStreamClose = FALSE;
                    Status = STATUS_NO_SUCH_DEVICE;
                } else {
                    Status = STATUS_SUCCESS;
                }
            }
        }

        _ => {
            DPRINT1!("Parked request %p has unexpected IOCTL 0x%lx\n", Request, IoControlCode);
            NT_ASSERT!(FALSE);
            Status = STATUS_INVALID_DEVICE_REQUEST;
        }
    }

    DPRINT!("Parked request %p IOCTL 0x%lx released 0x%lx\n", Request, IoControlCode, Status);
    WdfRequestComplete(Request, Status);
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtTreePurgeIoInternalDeviceControl(Queue: WDFQUEUE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: ULONG) {
    let Controller: *mut UcxController = UcxController::FromFdo(WdfIoQueueGetDevice(Queue));
    let Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    if IoControlCode != IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO {
        DPRINT1!("Tree purge queue got unexpected IOCTL 0x%lx\n", IoControlCode);
        WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
        return;
    }

    WdfIoQueueStop(Queue, None, core::ptr::null_mut());

    /* This IOCTL must not fail */
    Status = WdfRequestForwardToIoQueue(Request, (*Controller).m_DeviceMgmtQueue);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Tree purge request %p forward failed 0x%lx, completed anyway\n", Request, Status);
        WdfRequestComplete(Request, STATUS_SUCCESS);
        WdfIoQueueStart(Queue);
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxTreePurgeVisitor(Device: *mut UcxUsbDevice, Context: PVOID) {
    let Endpoints: PLIST_ENTRY = Context as PLIST_ENTRY;
    let mut Entry: PLIST_ENTRY;
    let mut Endpoint: *mut UcxEndpoint;

    (*Device).m_ChildrenMayLeavePurge = FALSE;
    (*Device).m_EndpointsMayLeavePurge = FALSE;

    Entry = (*Device).m_EndpointList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_EndpointList) {
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

        WdfObjectReference((*Endpoint).m_Handle as PVOID);
        InsertTailList(Endpoints, core::ptr::addr_of_mut!((*Endpoint).m_TreePurgeLink));

        Entry = (*Entry).Flink;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxTreePurgeVisitor(Device: *mut UcxUsbDevice, Context: PVOID) {
    let Endpoints: PLIST_ENTRY = Context as PLIST_ENTRY;
    let mut Entry: PLIST_ENTRY;
    let mut Endpoint: *mut UcxEndpoint;

    (*Device).m_ChildrenMayLeavePurge = FALSE;
    (*Device).m_EndpointsMayLeavePurge = FALSE;

    Entry = (*Device).m_EndpointList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_EndpointList) {
        Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

        WdfObjectReference((*Endpoint).m_Handle as PVOID);
        InsertTailList(Endpoints, core::ptr::addr_of_mut!((*Endpoint).m_TreePurgeLink));

        Entry = (*Entry).Flink;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxParkDuringReset(Device: *mut UcxUsbDevice, Request: WDFREQUEST) {
    let mut Status: NTSTATUS;

    Status = WdfRequestForwardToIoQueue(Request, (*(*Device).m_Controller).m_PendDuringResetQueue);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("UsbDevice %p could not park request %p 0x%lx\n", (*Device).m_Handle, Request, Status);
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxParkDuringReset(Device: *mut UcxUsbDevice, Request: WDFREQUEST) {
    let mut Status: NTSTATUS;

    Status = WdfRequestForwardToIoQueue(Request, (*(*Device).m_Controller).m_PendDuringResetQueue);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("UsbDevice %p could not park request %p 0x%lx\n", (*Device).m_Handle, Request, Status);
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxResumeIrpCompletion(Irp: PIRP, Status: NTSTATUS) {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxResumeIrpCompletion(Irp: PIRP, Status: NTSTATUS) {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
}

impl UcxUsbDevice {
    pub unsafe fn DispatchManagement(&mut self, Request: WDFREQUEST, IoControlCode: ULONG) {
        let this_: *mut Self = self;
        let Controller: UCXCONTROLLER = (*(*this_).m_Controller).m_Handle;
        let Hcd: *const UCX_USBDEVICE_EVENT_CALLBACKS = core::ptr::addr_of!((*this_).m_Callbacks.Public);
        let Arg1: PVOID = UcxRequestArgs__make_0(Request).Arg1;
        let mut Urb: PURB;

        KeQuerySystemTime(core::ptr::addr_of_mut!((*this_).m_Timestamp) as PLARGE_INTEGER);

        DPRINT!("UsbDevice %p IOCTL 0x%lx request %p\n", (*this_).m_Handle, IoControlCode, Request);

        match IoControlCode {
            IOCTL_UCXHUB_DEVICE_PURGE_IO => {
                (*this_).HandleHubPurgeIo(Request, (*(Arg1 as PUSBDEVICE_PURGEIO)).OnSuspend);
            }

            IOCTL_UCXHUB_DEVICE_ABORT_IO => {
                (*this_).HandleHubAbortIo(Request);
            }

            IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO => {
                (*this_).HandleHubTreePurge(Request);
            }

            IOCTL_UCXHUB_DEVICE_START_IO => {
                (*this_).HandleHubStartIo(Request);
            }

            IOCTL_INTERNAL_USB_SUBMIT_URB => {
                Urb = Arg1 as PURB;
                if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_OPEN_STATIC_STREAMS as u16) {
                    (*UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbOpenStaticStreams.PipeHandle))
                        .HandleClientStreamsEnable(Request);
                } else if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_CLOSE_STATIC_STREAMS as u16) {
                    (*UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle))
                        .HandleClientStreamsDisable(Request);
                } else {
                    DPRINT1!("UsbDevice %p unexpected URB function 0x%x\n", (*this_).m_Handle, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint);
                    WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
                }
            }

            IOCTL_UCXHUB_DEVICE_RESET => {
                (*this_).HandleHubReset(Request, FALSE);
            }

            IOCTL_UCXHUB_DEVICE_ADDRESS => {
                (((*Hcd).EvtUsbDeviceAddress).unwrap_unchecked())(Controller, Request);
            }

            IOCTL_UCXHUB_DEVICE_UPDATE => {
                (*this_).UpdateFromHub(Request);
            }

            IOCTL_UCXHUB_DEVICE_HUB_INFO => {
                (((*Hcd).EvtUsbDeviceHubInfo).unwrap_unchecked())(Controller, Request);
            }

            // Goes to the device's default endpoint, not the one in the payload
            IOCTL_UCXHUB_DEFAULT_ENDPOINT_UPDATE => {
                (((*(*this_).m_DefaultEndpoint).m_Callbacks.DefaultEndpointUpdate).unwrap_unchecked())(Controller, Request);
            }

            IOCTL_UCXHUB_ENDPOINT_RESET => {
                (*UcxEndpoint::FromHandle((*(Arg1 as PENDPOINT_RESET)).Endpoint))
                    .HandleHubReset(Request);
            }

            IOCTL_UCXHUB_DEVICE_ENABLE => {
                (((*Hcd).EvtUsbDeviceEnable).unwrap_unchecked())(Controller, Request);
            }

            IOCTL_UCXHUB_DEVICE_DISABLE => {
                (*this_).HandleHubDisable(Request, FALSE);
            }

            IOCTL_UCXHUB_ENDPOINTS_CONFIGURE => {
                (*this_).HandleHubEndpointsConfigure(Request, FALSE);
            }

            _ => {
                DPRINT1!("UsbDevice %p unexpected IOCTL 0x%lx\n", (*this_).m_Handle, IoControlCode);
                WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
            }
        }
    }
    pub unsafe fn FailManagement(&mut self, Request: WDFREQUEST, IoControlCode: ULONG) {
        let this_: *mut Self = self;
        let Arg1: PVOID = UcxRequestArgs__make_0(Request).Arg1;
        let mut Urb: PURB;

        match IoControlCode {
            /* The suspend hint is dropped on this path */
            IOCTL_UCXHUB_DEVICE_PURGE_IO => {
                (*this_).HandleHubPurgeIo(Request, FALSE);
            }

            IOCTL_UCXHUB_DEVICE_ABORT_IO => {
                (*this_).HandleHubAbortIo(Request);
            }

            IOCTL_UCXHUB_DEVICE_TREE_PURGE_IO => {
                (*this_).HandleHubTreePurge(Request);
            }

            IOCTL_INTERNAL_USB_SUBMIT_URB => {
                Urb = Arg1 as PURB;
                if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_OPEN_STATIC_STREAMS as u16) {
                    let Endpoint: *mut UcxEndpoint = UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbOpenStaticStreams.PipeHandle);

                    NT_ASSERT!((*Endpoint).m_OpenFailedOnReset == 0);
                    (*Endpoint).m_OpenFailedOnReset = TRUE;
                    DPRINT1!("Endpoint %p static streams open failed by controller reset\n", (*Endpoint).m_Handle);
                    WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
                } else if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_CLOSE_STATIC_STREAMS as u16) {
                    (*UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle)).HandleClientStreamsDisable(Request);
                } else {
                    DPRINT1!("UsbDevice %p unexpected URB function 0x%x during reset\n", (*this_).m_Handle, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint);
                    WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
                }
            }

            IOCTL_UCXHUB_DEVICE_RESET => {
                NT_ASSERT!((*this_).m_ResetFailedByControllerReset == 0);
                (*this_).m_ResetFailedByControllerReset = TRUE;
                (*this_).HandleHubReset(Request, TRUE);
            }

            IOCTL_UCXHUB_DEVICE_DISABLE => {
                (*this_).HandleHubDisable(Request, TRUE);
            }

            IOCTL_UCXHUB_ENDPOINTS_CONFIGURE => {
                (*this_).HandleHubEndpointsConfigure(Request, TRUE);
            }

            IOCTL_UCXHUB_ENDPOINT_RESET => {
                NT_ASSERT!((*this_).m_EndpointResetFailedByControllerReset == 0);
                (*this_).m_EndpointResetFailedByControllerReset = TRUE;
                DPRINT1!("UsbDevice %p endpoint reset failed by controller reset\n", (*this_).m_Handle);
                WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
            }

            _ => {
                DPRINT1!("UsbDevice %p IOCTL 0x%lx failed by controller reset\n", (*this_).m_Handle, IoControlCode);
                WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
            }
        }
    }
    pub unsafe fn OnHcdEnableDone(&mut self, Irp: PIRP, Enable: PUSBDEVICE_ENABLE) -> NTSTATUS {
        let this_: *mut Self = self;
        /* Completed again right here; the hub's routine runs nested */
        if !NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
            DPRINT1!("UsbDevice %p HCD enable failed 0x%lx\n", (*this_).m_Handle, (*Irp).IoStatus.__bindgen_anon_1.Status);
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return STATUS_MORE_PROCESSING_REQUIRED;
        }

        (*this_).StartOperation(Irp as PVOID, Some(UcxUsbDevice::CompleteEnableIrp as unsafe fn(&mut UcxUsbDevice)), 1);
        (*this_).m_Enabled = TRUE;
        (*UcxEndpoint::FromHandle((*Enable).DefaultEndpoint)).Post(EpEvent_ConfigureDone);

        return STATUS_MORE_PROCESSING_REQUIRED;
    }
    pub unsafe fn OnHcdResetDone(&mut self, Irp: PIRP, Reset: PUSBDEVICE_RESET) -> NTSTATUS {
        let this_: *mut Self = self;
        NT_ASSERT!(NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status));

        (*this_).StartOperation(Irp as PVOID, Some(UcxUsbDevice::FinishEndpointResetRequest), 1);
        let _ = (*UcxEndpoint::FromHandle((*Reset).DefaultEndpoint)).Post(EpEvent_DeviceResetDone);

        return STATUS_MORE_PROCESSING_REQUIRED;
    }
    pub unsafe fn OnHcdEndpointsConfigureDone(&mut self, Irp: PIRP, Configure: PENDPOINTS_CONFIGURE) -> NTSTATUS {
        let this_: *mut Self = self;
        let Count: ULONG = (*Configure).EndpointsToEnableCount;
        let ToEnable: *mut UCXENDPOINT = (*Configure).EndpointsToEnable;
        let mut Index: ULONG;

        if !NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
            DPRINT1!("UsbDevice %p HCD endpoints configure failed 0x%lx\n", (*this_).m_Handle, (*Irp).IoStatus.__bindgen_anon_1.Status);
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return STATUS_MORE_PROCESSING_REQUIRED;
        }

        if Count == 0 {
            UcxResumeIrpCompletion(Irp, STATUS_SUCCESS);
            return STATUS_MORE_PROCESSING_REQUIRED;
        }

        (*this_).StartOperation(Irp as PVOID, Some(UcxUsbDevice::CompleteEndpointsConfigureIrp), Count as LONG);

        Index = 0;
        while Index < Count {
            (*UcxEndpoint::FromHandle(*ToEnable.add(Index as usize))).Post(EpEvent_ConfigureDone);
            Index += 1;
        }

        return STATUS_MORE_PROCESSING_REQUIRED;
    }
    pub unsafe fn CompleteHubOperation(&mut self) {
        let this_: *mut Self = self;
        let Done: Option<unsafe fn(&mut UcxUsbDevice)>;

        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_PendingOperationCount)) != 0 {
            return;
        }

        Done = (*this_).m_PendingOperationDone;
        (*this_).m_PendingOperationDone = None;
        (Done.unwrap_unchecked())(&mut *this_);
    }
    pub unsafe fn StartOperation(&mut self, Pending: PVOID, Done: Option<unsafe fn(&mut UcxUsbDevice)>, Count: LONG) {
        let this_: *mut Self = self;
        NT_ASSERT!((*this_).m_PendingOperation.is_null() && (*this_).m_PendingOperationDone.is_none());

        (*this_).m_PendingOperation = Pending;
        (*this_).m_PendingOperationDone = Done;
        (*this_).m_PendingOperationCount = Count;
    }
    pub unsafe fn FanOutToEndpoints(&mut self, Event: EpEvent) {
        let this_: *mut Self = self;
        let mut Endpoints: LIST_ENTRY = core::mem::zeroed();
        let mut Entry: PLIST_ENTRY;
        let mut Endpoint: *mut UcxEndpoint;
        let mut Count: LONG = 0;

        InitializeListHead(core::ptr::addr_of_mut!(Endpoints));

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(
                (*(*this_).m_Controller).m_TopologyLock
            ));

            Entry = (*this_).m_EndpointList.Flink;
            while Entry != core::ptr::addr_of_mut!((*this_).m_EndpointList) {
                Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_DeviceLink);

                WdfObjectReference(((*Endpoint).m_Handle).cast());
                InsertTailList(
                    core::ptr::addr_of_mut!(Endpoints),
                    core::ptr::addr_of_mut!((*Endpoint).m_OperationLink),
                );
                Count += 1;

                Entry = (*Entry).Flink;
            }
        }

        (*this_).m_PendingOperationCount = Count;

        while !(IsListEmpty(core::ptr::addr_of_mut!(Endpoints)) != 0) {
            Entry = RemoveHeadList(core::ptr::addr_of_mut!(Endpoints));
            UcxClearListEntry(Entry);
            Endpoint = CONTAINING_RECORD!(Entry, UcxEndpoint, m_OperationLink);

            (*Endpoint).Post(Event);
            WdfObjectDereference(((*Endpoint).m_Handle).cast());
        }
    }
    pub unsafe fn HandleHubPurgeIo(&mut self, Request: WDFREQUEST, OnSuspend: BOOLEAN) {
        let this_: *mut Self = self;
        if OnSuspend != 0 && (*this_).m_Callbacks.Public.EvtUsbDeviceSuspend.is_some() {
            ((*this_).m_Callbacks.Public.EvtUsbDeviceSuspend.unwrap_unchecked())((*(*this_).m_Controller).m_Handle, (*this_).m_Handle);
        }

        (*this_).StartOperation(Request as PVOID, Some(UcxUsbDevice::CompleteHubRequest), 0);
        (*this_).FanOutToEndpoints(EpEvent_HubPurge);
    }
    pub unsafe fn HandleHubStartIo(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        if let Some(resume) = (*this_).m_Callbacks.Public.EvtUsbDeviceResume {
            resume((*(*this_).m_Controller).m_Handle, (*this_).m_Handle);
        }

        (*this_).StartOperation(Request as PVOID, Some(UcxUsbDevice::CompleteHubRequest), 0);
        (*this_).FanOutToEndpoints(EpEvent_HubStartRequest);
    }
    pub unsafe fn HandleHubAbortIo(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        (*this_).StartOperation(Request as PVOID, Some(UcxUsbDevice::CompleteHubRequest), 0);
        (*this_).FanOutToEndpoints(EpEvent_HubAbort);
    }
    pub unsafe fn HandleHubTreePurge(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        let mut Controller: *mut UcxController = (*this_).m_Controller;
        let mut Endpoints: LIST_ENTRY = core::mem::zeroed();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut Endpoint: *mut UcxEndpoint = core::ptr::null_mut();
        let mut Count: LONG = 0;

        InitializeListHead(core::ptr::addr_of_mut!(Endpoints));

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Controller).m_TopologyLock));

            (*this_).WalkSubtree(Some(UcxTreePurgeVisitor), core::ptr::addr_of_mut!(Endpoints) as PVOID, TRUE);
        }

        Entry = Endpoints.Flink;
        while Entry != core::ptr::addr_of_mut!(Endpoints) {
            Count += 1;
            Entry = (*Entry).Flink;
        }

        NT_ASSERT!((*Controller).m_PendingTreePurge == core::ptr::null_mut() && (*Controller).m_PendingTreePurgeEndpoints == 0);
        (*Controller).m_PendingTreePurge = Request;
        (*Controller).m_PendingTreePurgeEndpoints = Count;

        while IsListEmpty(core::ptr::addr_of_mut!(Endpoints)) == 0
        {
            Entry = RemoveHeadList(core::ptr::addr_of_mut!(Endpoints));
            UcxClearListEntry(Entry);
            Endpoint = (Entry as *mut u8).sub(core::mem::offset_of!(UcxEndpoint, m_TreePurgeLink)) as *mut UcxEndpoint;

            (*Endpoint).Post(EpEvent_HubTreePurge);
            WdfObjectDereference(((*Endpoint).m_Handle).cast());
        }
    }
    pub unsafe fn HandleHubReset(&mut self, Request: WDFREQUEST, AfterReset: BOOLEAN) {
        let this_: *mut Self = self;
        let Reset: PUSBDEVICE_RESET = UcxRequestArgs__make_0(Request).Arg1 as PUSBDEVICE_RESET;
        let Count: ULONG = (*Reset).EndpointsToDisableCount;
        let ToDisable: *mut UCXENDPOINT = (*Reset).EndpointsToDisable;
        let DefaultEndpoint: UCXENDPOINT = (*Reset).DefaultEndpoint;
        let mut Index: ULONG;

        {
            let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(((*(*this_).m_Controller)).m_TopologyLock));

            /* A tree purged device may leave tree purge once its parent has */
            if (*this_).m_EndpointsMayLeavePurge == 0 && (*(*this_).m_ParentHub).m_ChildrenMayLeavePurge != 0 {
                (*this_).m_EndpointsMayLeavePurge = TRUE;
            }
        }

        (*this_).StartOperation(
            Request as PVOID,
            if AfterReset != 0 {
                Some(UcxUsbDevice::PendReset)
            } else {
                Some(UcxUsbDevice::SendResetToController)
            },
            (Count + 1) as LONG,
        );

        /* The payload may be gone once the last post finishes the operation */
        Index = 0;
        while Index < Count {
            (*UcxEndpoint::FromHandle(*ToDisable.offset(Index as isize))).Post(EpEvent_HubDeviceReset);
            Index += 1;
        }

        (*UcxEndpoint::FromHandle(DefaultEndpoint)).Post(EpEvent_HubDeviceReset);
    }
    pub unsafe fn HandleHubDisable(&mut self, Request: WDFREQUEST, AfterReset: BOOLEAN) {
        let this_: *mut Self = self;
        let Disable: PUSBDEVICE_DISABLE = UcxRequestArgs__make_0(Request).Arg1 as PUSBDEVICE_DISABLE;
        let DefaultEndpoint: UCXENDPOINT = (*Disable).DefaultEndpoint;

        (*this_).m_Enabled = FALSE;
        (*this_).StartOperation(
            Request as PVOID,
            if AfterReset != 0 {
                Some(UcxUsbDevice::PendDisable as unsafe fn(&mut UcxUsbDevice))
            } else {
                Some(UcxUsbDevice::SendDisableToController as unsafe fn(&mut UcxUsbDevice))
            },
            1,
        );

        (*UcxEndpoint::FromHandle(DefaultEndpoint)).Post(EpEvent_HubDisable);
    }
    pub unsafe fn HandleHubEndpointsConfigure(&mut self, Request: WDFREQUEST, AfterReset: BOOLEAN) {
        let this_: *mut Self = self;
        let Configure: PENDPOINTS_CONFIGURE = UcxRequestArgs__make_0(Request).Arg1 as PENDPOINTS_CONFIGURE;
        let Count: ULONG = (*Configure).EndpointsToDisableCount;
        let ToDisable: *mut UCXENDPOINT = (*Configure).EndpointsToDisable;
        let mut Index: ULONG;

        if Count == 0 {
            /* Unlike the parked path, nothing to disable after a reset is a failure here */
            if AfterReset != 0 {
                DPRINT1!("UsbDevice %p endpoints configure failed by controller reset\n", (*this_).m_Handle);
                WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
            } else {
                (((*this_).m_Callbacks.Public.EvtUsbDeviceEndpointsConfigure).unwrap_unchecked())((*(*this_).m_Controller).m_Handle, Request);
            }
            return;
        }

        let Done: Option<unsafe fn(&mut UcxUsbDevice)> = if AfterReset != 0 {
            Some(UcxUsbDevice::PendEndpointsConfigure)
        } else {
            Some(UcxUsbDevice::SendEndpointsConfigureToController)
        };
        (*this_).StartOperation(Request as PVOID, Done, Count as LONG);

        Index = 0;
        while Index < Count {
            (*UcxEndpoint::FromHandle(*ToDisable.add(Index as usize))).Post(EpEvent_HubDisable);
            Index += 1;
        }
    }
    pub unsafe fn UpdateFromHub(&mut self, Request: WDFREQUEST) {
        let this_: *mut Self = self;
        let Update: PUSBDEVICE_UPDATE = UcxRequestArgs__make_0(Request).Arg1 as PUSBDEVICE_UPDATE;

        if (*Update).Flags.UpdateIsHub() != 0 && (*Update).IsHub != 0 {
            (*this_).m_Type |= UCX_DEVICE_TYPE_HUB;
        }

        if (*Update).Flags.UpdateAllowIoOnInvalidPipeHandles() != 0 {
            (*this_).TrackStaleHandles();
        }

        if (*Update).Flags.UpdateDeviceDescriptor() != 0 {
            (*this_).m_BcdUsb = (*(*Update).DeviceDescriptor).bcdUSB;
        }

        (((*this_).m_Callbacks.Public.EvtUsbDeviceUpdate).unwrap_unchecked())((*(*this_).m_Controller).m_Handle, Request);
    }
    pub unsafe fn SendResetToController(&mut self) {
        let this_: *mut Self = self;
        (((*this_).m_Callbacks.Public.EvtUsbDeviceReset).unwrap_unchecked())(
            (*(*this_).m_Controller).m_Handle,
            (*this_).TakeOperation() as WDFREQUEST,
        );
    }
    pub unsafe fn PendReset(&mut self) {
        let this_: *mut Self = self;
        UcxParkDuringReset(this_, (*this_).TakeOperation() as WDFREQUEST);
    }
    pub unsafe fn SendDisableToController(&mut self) {
        let this_: *mut Self = self;
        (((*this_).m_Callbacks.Public.EvtUsbDeviceDisable).unwrap_unchecked())(
            (*(*this_).m_Controller).m_Handle,
            (*this_).TakeOperation() as WDFREQUEST,
        );
    }
    pub unsafe fn PendDisable(&mut self) {
        let this_: *mut Self = self;
        UcxParkDuringReset(this_, (*this_).TakeOperation() as WDFREQUEST);
    }
    pub unsafe fn SendEndpointsConfigureToController(&mut self) {
        let this_: *mut Self = self;
        (((*this_).m_Callbacks.Public.EvtUsbDeviceEndpointsConfigure).unwrap_unchecked())((*(*this_).m_Controller).m_Handle, (*this_).TakeOperation() as WDFREQUEST);
    }
    pub unsafe fn PendEndpointsConfigure(&mut self) {
        let this_: *mut Self = self;
        UcxParkDuringReset(this_, (*this_).TakeOperation() as WDFREQUEST)
    }
    pub unsafe fn CompleteHubRequest(&mut self) {
        let this_: *mut Self = self;
        WdfRequestComplete((*this_).TakeOperation() as WDFREQUEST, STATUS_SUCCESS);
    }
    pub unsafe fn CompleteEnableIrp(&mut self) {
        let this_: *mut Self = self;
        let Irp: PIRP = (*this_).TakeOperation() as PIRP;

        if (*this_).m_DeprogrammedByControllerReset != 0 {
            DPRINT1!("UsbDevice %p enable failed by controller reset\n", (*this_).m_Handle);
        }

        UcxResumeIrpCompletion(Irp, if (*this_).m_DeprogrammedByControllerReset != 0 { STATUS_NO_SUCH_DEVICE } else { STATUS_SUCCESS });
    }
    pub unsafe fn CompleteEndpointsConfigureIrp(&mut self) {
        let this_: *mut Self = self;
        UcxResumeIrpCompletion((*this_).TakeOperation() as PIRP, STATUS_SUCCESS);
    }
    pub unsafe fn FinishEndpointResetRequest(&mut self) {
        let this_: *mut Self = self;
        let mut Irp: PIRP;

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_TopologyLock));

            if (*this_).m_EndpointsMayLeavePurge != 0 && (*this_).m_ChildrenMayLeavePurge == 0 {
                (*this_).m_ChildrenMayLeavePurge = TRUE;
            }
        }

        Irp = (*this_).TakeOperation() as PIRP;
        UcxResumeIrpCompletion(Irp, STATUS_SUCCESS);
    }
}
