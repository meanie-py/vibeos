use crate::ucx01000::pipe_h_h::PCWDF_OBJECT_CONTEXT_TYPE_INFO;
use crate::ucx01000::clientxrb_cpp_h::UcxCompleteUrbAtDispatch;
use crate::ucx01000::devicemgmt_cpp_h::UcxEvtDeviceMgmtIoInternalDeviceControl;
use crate::ucx01000::devicemgmt_cpp_h::UcxEvtPendDuringResetIoInternalDeviceControl;
use crate::ucx01000::devicemgmt_cpp_h::UcxEvtTreePurgeIoInternalDeviceControl;
use crate::ucx01000::ucxutil_cpp_h::UcxRandomInRange;
use crate::prelude::*;
use ntkrnl_sys::ddk::{PIO_CSQ, PIRP, PKIRQL};
use core::ffi::c_void;



#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxCreateControllerQueue(
    Controller: *mut UcxController,
    Dispatch: WDF_IO_QUEUE_DISPATCH_TYPE,
    PresentedRequests: ULONG,
    Handler: PFN_WDF_IO_QUEUE_IO_INTERNAL_DEVICE_CONTROL,
    ContextType: PCWDF_OBJECT_CONTEXT_TYPE_INFO,
    Policy: PWDF_IO_QUEUE_FORWARD_PROGRESS_POLICY,
    Queue: *mut WDFQUEUE,
) -> NTSTATUS {
    let mut Config: WDF_IO_QUEUE_CONFIG = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    WDF_IO_QUEUE_CONFIG_INIT(core::ptr::addr_of_mut!(Config), ((Dispatch) as i32) as u32);
    Config.PowerManaged = WdfFalse;
    Config.EvtIoInternalDeviceControl = Handler;
    if Dispatch == WdfIoQueueDispatchParallel {
        Config.Settings.Parallel.as_mut().NumberOfPresentedRequests = PresentedRequests;
    }

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Controller).m_Handle).cast();
    Attributes.ContextTypeInfo = (ContextType).cast();

    Status = WdfIoQueueCreate(
        (*Controller).m_Fdo,
        core::ptr::addr_of_mut!(Config),
        core::ptr::addr_of_mut!(Attributes),
        Queue,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Controller %p queue create failed 0x%lx\n", Controller, Status);
        return Status;
    }

    if !Policy.is_null() {
        Status = WdfIoQueueAssignForwardProgressPolicy(*Queue, Policy);
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Controller %p queue %p forward progress policy failed 0x%lx\n",
                Controller,
                *Queue,
                Status
            );
        }
    }

    return Status;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxCreateControllerQueue(
    Controller: *mut UcxController,
    Dispatch: WDF_IO_QUEUE_DISPATCH_TYPE,
    PresentedRequests: ULONG,
    Handler: PFN_WDF_IO_QUEUE_IO_INTERNAL_DEVICE_CONTROL,
    ContextType: PCWDF_OBJECT_CONTEXT_TYPE_INFO,
    Policy: PWDF_IO_QUEUE_FORWARD_PROGRESS_POLICY,
    Queue: *mut WDFQUEUE,
) -> NTSTATUS {
    let mut Config: WDF_IO_QUEUE_CONFIG = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    WDF_IO_QUEUE_CONFIG_INIT(core::ptr::addr_of_mut!(Config), ((Dispatch) as i32) as u32);
    Config.PowerManaged = WdfFalse;
    Config.EvtIoInternalDeviceControl = Handler;
    if Dispatch == WdfIoQueueDispatchParallel {
        Config.Settings.Parallel.as_mut().NumberOfPresentedRequests = PresentedRequests;
    }

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Controller).m_Handle).cast();
    Attributes.ContextTypeInfo = (ContextType).cast();

    Status = WdfIoQueueCreate(
        (*Controller).m_Fdo,
        core::ptr::addr_of_mut!(Config),
        core::ptr::addr_of_mut!(Attributes),
        Queue,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Controller %p queue create failed 0x%lx\n", Controller, Status);
        return Status;
    }

    if !Policy.is_null() {
        Status = WdfIoQueueAssignForwardProgressPolicy(*Queue, Policy);
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Controller %p queue %p forward progress policy failed 0x%lx\n",
                Controller,
                *Queue,
                Status
            );
        }
    }

    return Status;
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtAddress0IoInternalDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: u32,
) {
    let mut Context: *mut UcxAddress0QueueContext = UcxGetAddress0QueueContext(Queue);
    let mut Acquire: PADDRESS0_OWNERSHIP_ACQUIRE;

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    if IoControlCode != IOCTL_UCXHUB_ADDRESS0_OWNERSHIP_ACQUIRE {
        DPRINT1!("Address 0 queue got unexpected IOCTL 0x%lx\n", IoControlCode);
        WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
        return;
    }

    WdfIoQueueStop(Queue, None, core::ptr::null_mut());

    Acquire = UcxRequestArgs__make_0(Request).Arg1 as PADDRESS0_OWNERSHIP_ACQUIRE;
    (*Context).OwnerHub = (*Acquire).Header.Hub;
    (*Context).OwnerDevice = (*Acquire).Header.UsbDevice;
    DPRINT!("Address 0 owned by hub %p device %p\n", (*Context).OwnerHub, (*Context).OwnerDevice);

    WdfRequestComplete(Request, STATUS_SUCCESS);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApplyStreamCountOverride(Handle: *mut UcxUsbdHandle, StreamCount: PUSHORT) {
    let Override: ULONG = (*Handle).m_VerifierStaticStreamCountOverride;
    let mut Count: ULONG = (*StreamCount) as ULONG;

    if Override == 0 {
        return;
    }

    if (*Handle).m_GrantedStreams != 0 {
        Count = min((*Handle).m_GrantedStreams, ((*StreamCount) as ULONG));
    } else if Override == MAXULONG {
        Count = UcxRandomInRange((*StreamCount) as ULONG);
    } else if Override < ((*StreamCount) as ULONG) {
        Count = Override;
    }

    *StreamCount = (Count as USHORT);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApplyStreamCountOverride(Handle: *mut UcxUsbdHandle, StreamCount: PUSHORT) {
    let Override: ULONG = (*Handle).m_VerifierStaticStreamCountOverride;
    let mut Count: ULONG = (*StreamCount) as ULONG;

    if Override == 0 {
        return;
    }

    if (*Handle).m_GrantedStreams != 0 {
        Count = min((*Handle).m_GrantedStreams, ((*StreamCount) as ULONG));
    } else if Override == MAXULONG {
        Count = UcxRandomInRange((*StreamCount) as ULONG);
    } else if Override < ((*StreamCount) as ULONG) {
        Count = Override;
    }

    *StreamCount = (Count as USHORT);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxDispatchGetDumpData(Controller: *mut UcxController, Request: WDFREQUEST) {
    let GetDumpData: PFN_UCX_HCD_GET_DUMP_DATA = (*Controller).HcdGetDumpData();
    let DeviceInfo: PUCXHUB_DUMP_DEVICE_INFO;
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);
    let Status: NTSTATUS;

    if GetDumpData.is_none() {
        DPRINT1!("Controller %p has no dump data callback\n", Controller);
        WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
        return;
    }

    DeviceInfo = (*Irp).AssociatedIrp.SystemBuffer as PUCXHUB_DUMP_DEVICE_INFO;
    Status = (GetDumpData.unwrap_unchecked())((*Controller).m_Handle, (*DeviceInfo).Device, (DeviceInfo).cast(), (*Irp).UserBuffer);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Controller %p get dump data failed 0x%lx\n", Controller, Status);
    }

    WdfRequestCompleteWithInformation(Request, Status, 0);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxDispatchGetDumpData(Controller: *mut UcxController, Request: WDFREQUEST) {
    let GetDumpData: PFN_UCX_HCD_GET_DUMP_DATA = (*Controller).HcdGetDumpData();
    let DeviceInfo: PUCXHUB_DUMP_DEVICE_INFO;
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);
    let Status: NTSTATUS;

    if GetDumpData.is_none() {
        DPRINT1!("Controller %p has no dump data callback\n", Controller);
        WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
        return;
    }

    DeviceInfo = (*Irp).AssociatedIrp.SystemBuffer as PUCXHUB_DUMP_DEVICE_INFO;
    Status = (GetDumpData.unwrap_unchecked())((*Controller).m_Handle, (*DeviceInfo).Device, (DeviceInfo).cast(), (*Irp).UserBuffer);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Controller %p get dump data failed 0x%lx\n", Controller, Status);
    }

    WdfRequestCompleteWithInformation(Request, Status, 0);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxDispatchFreeDumpData(Controller: *mut UcxController, Request: WDFREQUEST) {
    let FreeDumpData: PFN_UCX_HCD_FREE_DUMP_DATA = (*Controller).HcdFreeDumpData();
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);

    if FreeDumpData.is_none() {
        DPRINT1!("Controller %p has no free dump data callback\n", Controller);
        WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
        return;
    }

    (FreeDumpData.unwrap_unchecked())((*Controller).m_Handle, (*Irp).AssociatedIrp.SystemBuffer);
    WdfRequestComplete(Request, STATUS_SUCCESS);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxDispatchFreeDumpData(Controller: *mut UcxController, Request: WDFREQUEST) {
    let FreeDumpData: PFN_UCX_HCD_FREE_DUMP_DATA = (*Controller).HcdFreeDumpData();
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);

    if FreeDumpData.is_none() {
        DPRINT1!("Controller %p has no free dump data callback\n", Controller);
        WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
        return;
    }

    (FreeDumpData.unwrap_unchecked())((*Controller).m_Handle, (*Irp).AssociatedIrp.SystemBuffer);
    WdfRequestComplete(Request, STATUS_SUCCESS);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxDispatchRootHubQuery(Controller: *mut UcxController, Request: WDFREQUEST, IoControlCode: ULONG) {
    let RootHub: *mut UcxRootHub = (*Controller).m_RootHub;

    if (*Controller).BlockReset() == 0 {
        DPRINT1!("Controller %p unavailable, failing root hub IOCTL 0x%lx\n", Controller, IoControlCode);
        WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
        return;
    }

    match IoControlCode {
        IOCTL_UCXHUB_ROOTHUB_GET_INFO => {
            (*RootHub).DispatchGetInfo(Request, UcxRequestArgs__make_0(Request).Arg1 as PUCXHUB_ROOTHUB_INFO);
        }
        IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO => {
            (((*RootHub).m_Config.EvtRootHubGet20PortInfo).unwrap_unchecked())((*RootHub).m_Handle, Request);
        }
        _ => {
            (((*RootHub).m_Config.EvtRootHubGet30PortInfo).unwrap_unchecked())((*RootHub).m_Handle, Request);
        }
    }

    /* The HCD may still own the request; that does not need the reference */
    (*Controller).UnblockReset();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxDispatchRootHubQuery(Controller: *mut UcxController, Request: WDFREQUEST, IoControlCode: ULONG) {
    let RootHub: *mut UcxRootHub = (*Controller).m_RootHub;

    if (*Controller).BlockReset() == 0 {
        DPRINT1!("Controller %p unavailable, failing root hub IOCTL 0x%lx\n", Controller, IoControlCode);
        WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
        return;
    }

    match IoControlCode {
        IOCTL_UCXHUB_ROOTHUB_GET_INFO => {
            (*RootHub).DispatchGetInfo(Request, UcxRequestArgs__make_0(Request).Arg1 as PUCXHUB_ROOTHUB_INFO);
        }
        IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO => {
            (((*RootHub).m_Config.EvtRootHubGet20PortInfo).unwrap_unchecked())((*RootHub).m_Handle, Request);
        }
        _ => {
            (((*RootHub).m_Config.EvtRootHubGet30PortInfo).unwrap_unchecked())((*RootHub).m_Handle, Request);
        }
    }

    /* The HCD may still own the request; that does not need the reference */
    (*Controller).UnblockReset();
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtDefaultIoInternalDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let mut Controller: *mut UcxController = UcxController::FromFdo(WdfIoQueueGetDevice(Queue));
    let mut Query: PUCXHUB_QUERY_CAPABILITY;
    let mut Device: *mut UcxUsbDevice;
    let mut Args: UcxRequestArgs = UcxRequestArgs__make_0(Request);
    let mut Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    DPRINT!(b"Controller %p request %p IOCTL 0x%lx\n\0".as_ptr() as *const i8, Controller, Request, IoControlCode);

    match IoControlCode {
        IOCTL_UCXHUB_ROOTHUB_GET_INFO | IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO | IOCTL_UCXHUB_ROOTHUB_GET_30PORT_INFO => {
            UcxDispatchRootHubQuery(Controller, Request, IoControlCode);
        }

        IOCTL_INTERNAL_USB_REGISTER_COMPOSITE_DEVICE => {
            Device = UcxUsbDevice::FromHandle(Args.Arg2 as UCXUSBDEVICE);
            (*Device).RegisterComposite(Request);
        }

        IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE => {
            Device = UcxUsbDevice::FromHandle(Args.Arg2 as UCXUSBDEVICE);
            (*Device).UnregisterComposite(Request);
        }

        IOCTL_UCXHUB_SET_FUNCTION_HANDLE_DATA => {
            Device = UcxUsbDevice::FromHandle(Args.Arg2 as UCXUSBDEVICE);
            (*Device).SetFunctionData(Request);
        }

        IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION => {
            Device = UcxUsbDevice::FromHandle(Args.Arg2 as UCXUSBDEVICE);
            (*Device).RequestRemoteWakeNotification(Request);
        }

        IOCTL_UCXHUB_QUERY_USB_CAPABILITY => {
            Query = Args.Arg1 as PUCXHUB_QUERY_CAPABILITY;
            Status = UcxQueryUsbCapability(
                Controller,
                Query,
                (*WdfRequestWdmGetIrp(Request)).AssociatedIrp.SystemBuffer,
            );
            WdfRequestComplete(Request, Status);
        }

        IOCTL_UCXHUB_GET_DUMP_DATA => {
            UcxDispatchGetDumpData(Controller, Request);
        }

        IOCTL_UCXHUB_FREE_DUMP_DATA => {
            UcxDispatchFreeDumpData(Controller, Request);
        }

        IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS => {
            Status = (*Controller).EnableForwardProgress(Args.Arg1 as PUCXHUB_FORWARD_PROGRESS_INFO);
            WdfRequestComplete(Request, Status);
        }

        _ => {
            DPRINT1!(
                b"Controller %p default queue got unexpected IOCTL 0x%lx\n\0".as_ptr() as *const i8,
                Controller,
                IoControlCode,
            );
            NT_ASSERT!(FALSE);
            WdfRequestComplete(Request, STATUS_INVALID_DEVICE_REQUEST);
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtDefaultQueueExamineIrp(
    Queue: WDFQUEUE,
    Irp: PIRP,
) -> WDF_IO_FORWARD_PROGRESS_ACTION {
    UNREFERENCED_PARAMETER!(Queue);

    if (*IoGetCurrentIrpStackLocation(Irp)).Parameters.DeviceIoControl.IoControlCode ==
        IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION
    {
        DPRINT1!("No reserved request for remote wake IRP %p\n", Irp);
        return 1; // WdfIoForwardProgressActionFailRequest
    }

    return 2; // WdfIoForwardProgressActionUseReservedRequest
}
#[no_mangle]
pub unsafe extern "system" fn UcxCsqInsertAbortIrp(Csq: PIO_CSQ, Irp: PIRP) {
    let _ = Csq;
    let _ = Irp;
}
#[no_mangle]
pub unsafe extern "system" fn UcxCsqRemoveAbortIrp(Csq: PIO_CSQ, Irp: PIRP) {
    UNREFERENCED_PARAMETER!(Csq);
    UNREFERENCED_PARAMETER!(Irp);
}

#[no_mangle]
pub unsafe extern "system" fn UcxCsqPeekAbortIrp(Csq: PIO_CSQ, Irp: PIRP, PeekContext: PVOID) -> PIRP {
    UNREFERENCED_PARAMETER!(Csq);
    UNREFERENCED_PARAMETER!(Irp);
    UNREFERENCED_PARAMETER!(PeekContext);

    NT_ASSERT!(FALSE);
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn UcxCsqAcquireAbortLock(Csq: PIO_CSQ, Irql: PKIRQL) {
    let Controller: *mut UcxController = CONTAINING_RECORD!(Csq, UcxController, m_AbortPipeCsq);

    KeAcquireSpinLock(core::ptr::addr_of_mut!((*Controller).m_AbortPipeCsqLock), Irql);
}
#[no_mangle]
pub unsafe extern "system" fn UcxCsqReleaseAbortLock(Csq: PIO_CSQ, Irql: KIRQL) {
    let Controller: *mut UcxController = CONTAINING_RECORD!(Csq, UcxController, m_AbortPipeCsq);

    KeReleaseSpinLock(core::ptr::addr_of_mut!((*Controller).m_AbortPipeCsqLock), Irql);
}

#[no_mangle]
pub unsafe extern "system" fn UcxCsqCompleteCanceledAbortIrp(Csq: PIO_CSQ, Irp: PIRP) {
    let Urb: PURB = (*IoGetCurrentIrpStackLocation(Irp)).Parameters.Others.Argument1 as PURB;

    UNREFERENCED_PARAMETER!(Csq);

    DPRINT!("Abort pipe IRP %p canceled\n", Irp);

    /* The mixed status pair is what USBPORT reported */
    UcxCompleteUrbAtDispatch(Irp, Urb, STATUS_CANCELLED, USBD_STATUS_DEVICE_GONE);
}

impl UcxController {
    pub unsafe fn CreateQueues(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Reserved: WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY = core::mem::zeroed();
        let mut Examine: WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY = core::mem::zeroed();
        let mut Status: NTSTATUS;

        /* One reserved request, always used when allocation fails */
        WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_DEFAULT_INIT(core::ptr::addr_of_mut!(Reserved), 1);
        WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_EXAMINE_INIT(core::ptr::addr_of_mut!(Examine), 1, Some(UcxEvtDefaultQueueExamineIrp));

        Status = UcxCreateControllerQueue(this_,
                                          WdfIoQueueDispatchSequential,
                                          1,
                                          Some(UcxEvtAddress0IoInternalDeviceControl),
                                          (WDF_GET_CONTEXT_TYPE_INFO!(UcxAddress0QueueContext)).cast(),
                                          core::ptr::addr_of_mut!(Reserved),
                                          core::ptr::addr_of_mut!((*this_).m_Address0Queue));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        (*(UcxGetAddress0QueueContext((*this_).m_Address0Queue))).Controller = this_;

        Status = UcxCreateControllerQueue(this_,
                                          WdfIoQueueDispatchParallel,
                                          (*this_).m_Config.NumberOfPresentedDeviceMgmtEvtCallbacks,
                                          Some(UcxEvtDeviceMgmtIoInternalDeviceControl),
                                          core::ptr::null_mut(),
                                          core::ptr::addr_of_mut!(Reserved),
                                          core::ptr::addr_of_mut!((*this_).m_DeviceMgmtQueue));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = UcxCreateControllerQueue(this_,
                                          WdfIoQueueDispatchSequential,
                                          1,
                                          Some(UcxEvtTreePurgeIoInternalDeviceControl),
                                          core::ptr::null_mut(),
                                          core::ptr::addr_of_mut!(Reserved),
                                          core::ptr::addr_of_mut!((*this_).m_TreePurgeQueue));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = UcxCreateControllerQueue(this_,
                                          WdfIoQueueDispatchParallel,
                                          MAXULONG,
                                          Some(UcxEvtPendDuringResetIoInternalDeviceControl),
                                          core::ptr::null_mut(),
                                          core::ptr::null_mut(),
                                          core::ptr::addr_of_mut!((*this_).m_PendDuringResetQueue));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        return UcxCreateControllerQueue(this_,
                                        WdfIoQueueDispatchParallel,
                                        MAXULONG,
                                        Some(UcxEvtDefaultIoInternalDeviceControl),
                                        core::ptr::null_mut(),
                                        core::ptr::addr_of_mut!(Examine),
                                        core::ptr::addr_of_mut!((*this_).m_DefaultQueue));
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxQueryUsbCapability(Controller: *mut UcxController, Query: PUCXHUB_QUERY_CAPABILITY, OutputBuffer: PVOID) -> NTSTATUS {
    // Hand-ported (port hand): both Haiku samples kept C's brace-less `if .. else` around the
    // DPRINTs, which does not parse.
    let Handle: *mut UcxUsbdHandle;
    let IsChainedMdl: BOOLEAN;
    let IsStreams: BOOLEAN;
    let mut Status: NTSTATUS;

    if ((*Query).Size) as u32 != core::mem::size_of::<UCXHUB_QUERY_CAPABILITY>() as ULONG
        || ((*Query).Version) as u32 != UCXHUB_QUERY_CAPABILITY_VERSION as ULONG
        || (*Query).UsbdHandle.is_null()
    {
        DPRINT1!("Capability query %p malformed, size %u version %u\n", Query, (*Query).Size as core::ffi::c_uint, (*Query).Version as core::ffi::c_uint);
        return STATUS_INVALID_PARAMETER;
    }

    Handle = (*Query).UsbdHandle as *mut UcxUsbdHandle;
    (*Query).ResultLength = 0;

    if ((*Query).OutputBufferLength != 0) != !OutputBuffer.is_null() {
        DPRINT1!("Capability query %p length %lu does not match buffer %p\n",
                 Query, (*Query).OutputBufferLength, OutputBuffer);
        return STATUS_INVALID_PARAMETER;
    }

    IsChainedMdl = IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_CHAINED_MDLS)) as BOOLEAN;
    IsStreams = IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_STATIC_STREAMS)) as BOOLEAN;

    if IsChainedMdl != 0 {
        if !OutputBuffer.is_null() {
            DPRINT1!("Chained MDL query %p must not have a buffer\n", Query);
            return STATUS_INVALID_PARAMETER;
        }

        if (*Handle).m_ChainedMdlGranted == 0
            && UcxVerifierWantsFailure((*Handle).m_VerifierFailChainedMdl) != 0
        {
            Status = UcxRandomErrorStatus();
            DPRINT1!("Verifier fails chained MDL query %p with 0x%lx\n", Query, Status);
            return Status;
        }
    } else if IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_SELECTIVE_SUSPEND)) != false {
        if !OutputBuffer.is_null() {
            DPRINT1!("Selective suspend query %p must not have a buffer\n", Query);
            return STATUS_INVALID_PARAMETER;
        }
    } else if IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_HIGH_BANDWIDTH_ISOCH)) != false {
        if (*Query).OutputBufferLength != core::mem::size_of::<ULONG>() as ULONG {
            DPRINT1!("High bandwidth isoch query %p bad length %lu\n", Query, (*Query).OutputBufferLength);
            return STATUS_INVALID_PARAMETER;
        }
    } else if IsStreams != 0 {
        if (*Query).OutputBufferLength != core::mem::size_of::<USHORT>() as ULONG {
            DPRINT1!("Static streams query %p bad length %lu\n", Query, (*Query).OutputBufferLength);
            return STATUS_INVALID_PARAMETER;
        }

        if UcxVerifierWantsFailure((*Handle).m_VerifierFailStaticStreamSupport) != 0 {
            Status = UcxRandomErrorStatus();
            DPRINT1!("Verifier fails static streams query %p with 0x%lx\n", Query, Status);
            return Status;
        }
    } else {
        DPRINT!("Capability query %p has unknown type %08lx\n", Query, (*Query).CapabilityType.Data1);
    }

    /* Unknown capabilities still go to the HCD, which decides */
    let Callback = (*Controller).m_Config.EvtControllerQueryUsbCapability;
    let Some(Callback) = Callback else {
        DPRINT1!("Controller %p has no capability query callback\n", Controller);
        return STATUS_NOT_SUPPORTED;
    };

    Status = Callback((*Controller).m_Handle,
                      core::ptr::addr_of_mut!((*Query).CapabilityType),
                      (*Query).OutputBufferLength,
                      OutputBuffer,
                      core::ptr::addr_of_mut!((*Query).ResultLength));
    if !NT_SUCCESS!(Status) {
        /* An unsupported capability is a normal answer, not a failure */
        if Status == STATUS_NOT_SUPPORTED {
            DPRINT!("Controller %p capability %p not supported\n", Controller, Query);
        } else {
            DPRINT1!("Controller %p capability query %p failed 0x%lx\n", Controller, Query, Status);
        }
        return Status;
    }

    if IsStreams != 0 {
        UcxApplyStreamCountOverride(Handle, OutputBuffer as PUSHORT);
        (*Handle).m_StreamsGranted = TRUE as BOOLEAN;
        (*Handle).m_GrantedStreams = *(OutputBuffer as PUSHORT) as ULONG;
        DPRINT!("Granted %u static streams to handle %p\n", *(OutputBuffer as PUSHORT) as ULONG, Handle);
    } else if IsChainedMdl != 0 {
        (*Handle).m_ChainedMdlGranted = TRUE as BOOLEAN;
    }

    Status
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxQueryUsbCapability(Controller: *mut UcxController, Query: PUCXHUB_QUERY_CAPABILITY, OutputBuffer: PVOID) -> NTSTATUS {
    // Hand-ported (port hand): both Haiku samples kept C's brace-less `if .. else` around the
    // DPRINTs, which does not parse.
    let Handle: *mut UcxUsbdHandle;
    let IsChainedMdl: BOOLEAN;
    let IsStreams: BOOLEAN;
    let mut Status: NTSTATUS;

    if ((*Query).Size) as u32 != core::mem::size_of::<UCXHUB_QUERY_CAPABILITY>() as ULONG
        || ((*Query).Version) as u32 != UCXHUB_QUERY_CAPABILITY_VERSION as ULONG
        || (*Query).UsbdHandle.is_null()
    {
        DPRINT1!("Capability query %p malformed, size %u version %u\n", Query, (*Query).Size as core::ffi::c_uint, (*Query).Version as core::ffi::c_uint);
        return STATUS_INVALID_PARAMETER;
    }

    Handle = (*Query).UsbdHandle as *mut UcxUsbdHandle;
    (*Query).ResultLength = 0;

    if ((*Query).OutputBufferLength != 0) != !OutputBuffer.is_null() {
        DPRINT1!("Capability query %p length %lu does not match buffer %p\n",
                 Query, (*Query).OutputBufferLength, OutputBuffer);
        return STATUS_INVALID_PARAMETER;
    }

    IsChainedMdl = IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_CHAINED_MDLS)) as BOOLEAN;
    IsStreams = IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_STATIC_STREAMS)) as BOOLEAN;

    if IsChainedMdl != 0 {
        if !OutputBuffer.is_null() {
            DPRINT1!("Chained MDL query %p must not have a buffer\n", Query);
            return STATUS_INVALID_PARAMETER;
        }

        if (*Handle).m_ChainedMdlGranted == 0
            && UcxVerifierWantsFailure((*Handle).m_VerifierFailChainedMdl) != 0
        {
            Status = UcxRandomErrorStatus();
            DPRINT1!("Verifier fails chained MDL query %p with 0x%lx\n", Query, Status);
            return Status;
        }
    } else if IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_SELECTIVE_SUSPEND)) != false {
        if !OutputBuffer.is_null() {
            DPRINT1!("Selective suspend query %p must not have a buffer\n", Query);
            return STATUS_INVALID_PARAMETER;
        }
    } else if IsEqualGUID!(&((*Query).CapabilityType), &(GUID_USB_CAPABILITY_HIGH_BANDWIDTH_ISOCH)) != false {
        if (*Query).OutputBufferLength != core::mem::size_of::<ULONG>() as ULONG {
            DPRINT1!("High bandwidth isoch query %p bad length %lu\n", Query, (*Query).OutputBufferLength);
            return STATUS_INVALID_PARAMETER;
        }
    } else if IsStreams != 0 {
        if (*Query).OutputBufferLength != core::mem::size_of::<USHORT>() as ULONG {
            DPRINT1!("Static streams query %p bad length %lu\n", Query, (*Query).OutputBufferLength);
            return STATUS_INVALID_PARAMETER;
        }

        if UcxVerifierWantsFailure((*Handle).m_VerifierFailStaticStreamSupport) != 0 {
            Status = UcxRandomErrorStatus();
            DPRINT1!("Verifier fails static streams query %p with 0x%lx\n", Query, Status);
            return Status;
        }
    } else {
        DPRINT!("Capability query %p has unknown type %08lx\n", Query, (*Query).CapabilityType.Data1);
    }

    /* Unknown capabilities still go to the HCD, which decides */
    let Callback = (*Controller).m_Config.EvtControllerQueryUsbCapability;
    let Some(Callback) = Callback else {
        DPRINT1!("Controller %p has no capability query callback\n", Controller);
        return STATUS_NOT_SUPPORTED;
    };

    Status = Callback((*Controller).m_Handle,
                      core::ptr::addr_of_mut!((*Query).CapabilityType),
                      (*Query).OutputBufferLength,
                      OutputBuffer,
                      core::ptr::addr_of_mut!((*Query).ResultLength));
    if !NT_SUCCESS!(Status) {
        /* An unsupported capability is a normal answer, not a failure */
        if Status == STATUS_NOT_SUPPORTED {
            DPRINT!("Controller %p capability %p not supported\n", Controller, Query);
        } else {
            DPRINT1!("Controller %p capability query %p failed 0x%lx\n", Controller, Query, Status);
        }
        return Status;
    }

    if IsStreams != 0 {
        UcxApplyStreamCountOverride(Handle, OutputBuffer as PUSHORT);
        (*Handle).m_StreamsGranted = TRUE as BOOLEAN;
        (*Handle).m_GrantedStreams = *(OutputBuffer as PUSHORT) as ULONG;
        DPRINT!("Granted %u static streams to handle %p\n", *(OutputBuffer as PUSHORT) as ULONG, Handle);
    } else if IsChainedMdl != 0 {
        (*Handle).m_ChainedMdlGranted = TRUE as BOOLEAN;
    }

    Status
}
