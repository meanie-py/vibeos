use crate::ucx01000::urbroute_cpp_h::UcxForwardIrpToQueue;
use crate::ucx01000::urbroute_cpp_h::UcxForwardIrpWithRequest;
use crate::ucx01000::clientxrb_h_h::UcxIsXrbIrp;
use crate::ucx01000::urbroute_cpp_h::UcxLockTransferBuffer;
use crate::ucx01000::urbroute_cpp_h::UcxProcessLegacyUrb;
use crate::ucx01000::urbroute_h_h::UcxSetTransferDirection;
use crate::ucx01000::urbroute_h_h::UcxStampProcessorNumber;
use crate::ucx01000::urbroute_cpp_h::UcxUnlockTransferBuffer;
use crate::ucx01000::urbroute_cpp_h::UcxUsbdStatusToNtStatus;
use crate::ucx01000::clientxrb_h_h::UcxXrbMarkInactive;
use crate::prelude::*;
use ntkrnl_sys::ddk::{PDEVICE_OBJECT, PIRP};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn UcxCompleteUrb(Irp: PIRP, Urb: PURB, Status: NTSTATUS, UsbdStatus: USBD_STATUS) -> NTSTATUS {
    if UcxIsXrbIrp(Irp, Urb) != 0 {
        UcxXrbMarkInactive(Urb);
    }

    (*Urb).__bindgen_anon_1.UrbHeader.Status = UsbdStatus;
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn UcxCompleteUrbAtDispatch(
    Irp: PIRP,
    Urb: PURB,
    Status: NTSTATUS,
    UsbdStatus: USBD_STATUS,
) {
    if UcxIsXrbIrp(Irp, Urb) != 0 {
        UcxCompleteUrb(Irp, Urb, Status, UsbdStatus);
        return;
    }

    let mut Raise: DispatchLevelGuard = DispatchLevelGuard__make_0();
    UcxCompleteUrb(Irp, Urb, Status, UsbdStatus);
}
#[no_mangle]
pub unsafe extern "system" fn UcxCompleteHeldUrbIrp(Irp: PIRP) {
    let Urb: PURB = (*IoGetCurrentIrpStackLocation(Irp)).Parameters.Others.Argument1 as PURB;

    if UcxIsXrbIrp(Irp, Urb) != 0 {
        UcxXrbMarkInactive(Urb);
    }

    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxXrbCheckOnSubmit(Irp: PIRP, Urb: PURB) {
    let Xrb: *mut UcxXrbPreamble = UcxXrbFromUrb(Urb);

    if (*Xrb).Signature != UCX_XRB_SIGNATURE {
        DPRINT1!("IRP %p submitted corrupted XRB for URB %p\n", Irp, Urb);
        KeBugCheckEx(UCX_BUGCHECK_USB3,
                     UCX_USB3_XRB_CORRUPTED,
                     Irp as ULONG_PTR,
                     Urb as ULONG_PTR,
                     (*(*Xrb).Handle).m_ClientDeviceObject as ULONG_PTR);
    }

    if (*Xrb).State != UCX_XRB_IDLE {
        DPRINT1!("IRP %p resubmitted URB %p while it is still active\n", Irp, Urb);
        KeBugCheckEx(UCX_BUGCHECK_USB3,
                     UCX_USB3_ACTIVE_URB_REUSED,
                     Irp as ULONG_PTR,
                     Urb as ULONG_PTR,
                     (*(*Xrb).Handle).m_ClientDeviceObject as ULONG_PTR);
    }

    (*Xrb).State = UCX_XRB_IN_FLIGHT;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxXrbCheckOnSubmit(Irp: PIRP, Urb: PURB) {
    let Xrb: *mut UcxXrbPreamble = UcxXrbFromUrb(Urb);

    if (*Xrb).Signature != UCX_XRB_SIGNATURE {
        DPRINT1!("IRP %p submitted corrupted XRB for URB %p\n", Irp, Urb);
        KeBugCheckEx(UCX_BUGCHECK_USB3,
                     (UCX_USB3_XRB_CORRUPTED) as ULONG_PTR,
                     Irp as ULONG_PTR,
                     Urb as ULONG_PTR,
                     (*(*Xrb).Handle).m_ClientDeviceObject as ULONG_PTR);
    }

    if (*Xrb).State != UCX_XRB_IDLE {
        DPRINT1!("IRP %p resubmitted URB %p while it is still active\n", Irp, Urb);
        KeBugCheckEx(UCX_BUGCHECK_USB3,
                     (UCX_USB3_ACTIVE_URB_REUSED) as ULONG_PTR,
                     Irp as ULONG_PTR,
                     Urb as ULONG_PTR,
                     (*(*Xrb).Handle).m_ClientDeviceObject as ULONG_PTR);
    }

    (*Xrb).State = UCX_XRB_IN_FLIGHT;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxXrbSubmitTransfer(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let mut Xrb: *mut UcxXrbPreamble = UcxXrbFromUrb(Urb);
    let mut Pipe: *mut UcxPipe;
    let mut Reuse: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();

    (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_PENDING;

    Pipe = UcxPipe::FromHandle((*Urb).__bindgen_anon_1.UrbBulkOrInterruptTransfer.PipeHandle);
    UcxSetTransferDirection(Urb, Pipe);
    UcxStampProcessorNumber(Urb);
    UcxLockTransferBuffer(Urb);

    if (*Xrb).Request.is_null() {
        return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxXrbTransferCompletion), (Urb).cast(), (*Pipe).Queue);
    }

    /* The preallocated request saves a KMDF allocation per transfer */
    WDF_REQUEST_REUSE_PARAMS_INIT(core::ptr::addr_of_mut!(Reuse), WDF_REQUEST_REUSE_SET_NEW_IRP | UCX_REQUEST_REUSE_MUST_COMPLETE, STATUS_SUCCESS);
    WDF_REQUEST_REUSE_PARAMS_SET_NEW_IRP(core::ptr::addr_of_mut!(Reuse), Irp);
    WdfRequestReuse((*Xrb).Request, core::ptr::addr_of_mut!(Reuse));

    return UcxForwardIrpWithRequest(RootHubPdo, Irp, Some(UcxXrbTransferCompletion), (Urb).cast(), (*Pipe).Queue, (*Xrb).Request);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxXrbSubmitTransfer(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let mut Xrb: *mut UcxXrbPreamble = UcxXrbFromUrb(Urb);
    let mut Pipe: *mut UcxPipe;
    let mut Reuse: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();

    (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_PENDING;

    Pipe = UcxPipe::FromHandle((*Urb).__bindgen_anon_1.UrbBulkOrInterruptTransfer.PipeHandle);
    UcxSetTransferDirection(Urb, Pipe);
    UcxStampProcessorNumber(Urb);
    UcxLockTransferBuffer(Urb);

    if (*Xrb).Request.is_null() {
        return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxXrbTransferCompletion), (Urb).cast(), (*Pipe).Queue);
    }

    /* The preallocated request saves a KMDF allocation per transfer */
    WDF_REQUEST_REUSE_PARAMS_INIT(core::ptr::addr_of_mut!(Reuse), WDF_REQUEST_REUSE_SET_NEW_IRP | UCX_REQUEST_REUSE_MUST_COMPLETE, STATUS_SUCCESS);
    WDF_REQUEST_REUSE_PARAMS_SET_NEW_IRP(core::ptr::addr_of_mut!(Reuse), Irp);
    WdfRequestReuse((*Xrb).Request, core::ptr::addr_of_mut!(Reuse));

    return UcxForwardIrpWithRequest(RootHubPdo, Irp, Some(UcxXrbTransferCompletion), (Urb).cast(), (*Pipe).Queue, (*Xrb).Request);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxXrbSubmitChainedMdlTransfer(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let Handle: *mut UcxUsbdHandle = (*UcxXrbFromUrb(Urb)).Handle;

    if (*Handle).m_ChainedMdlGranted == 0 {
        DPRINT1!("Chained MDL URB %p from handle %p without the capability\n", Urb, Handle);

        if (*Handle).m_VerifierEnabled != 0 {
            KeBugCheckEx(UCX_BUGCHECK_USB3,
                         UCX_USB3_CHAINED_MDL,
                         Irp as ULONG_PTR,
                         Urb as ULONG_PTR,
                         (*Handle).m_ClientDeviceObject as ULONG_PTR);
        }

        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    return UcxXrbSubmitTransfer(RootHubPdo, Irp, Urb);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxXrbSubmitChainedMdlTransfer(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let Handle: *mut UcxUsbdHandle = (*UcxXrbFromUrb(Urb)).Handle;

    if (*Handle).m_ChainedMdlGranted == 0 {
        DPRINT1!("Chained MDL URB %p from handle %p without the capability\n", Urb, Handle);

        if (*Handle).m_VerifierEnabled != 0 {
            KeBugCheckEx(UCX_BUGCHECK_USB3,
                         (UCX_USB3_CHAINED_MDL) as ULONG_PTR,
                         Irp as ULONG_PTR,
                         Urb as ULONG_PTR,
                         (*Handle).m_ClientDeviceObject as ULONG_PTR);
        }

        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    return UcxXrbSubmitTransfer(RootHubPdo, Irp, Urb);
}
#[no_mangle]
pub unsafe extern "system" fn UcxProcessSubmitUrb(RootHubPdo: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Urb: PURB = (*IoGetCurrentIrpStackLocation(Irp)).Parameters.Others.Argument1 as PURB;

    if !(UcxIsXrbIrp(Irp, Urb) != 0) {
        return UcxProcessLegacyUrb(RootHubPdo, Irp, Urb);
    }

    UcxXrbCheckOnSubmit(Irp, Urb);

    /* Older contracts take the legacy path; its completions reset the state */
    if (*UcxXrbFromUrb(Urb)).ContractVersion < USBD_CLIENT_CONTRACT_VERSION_602 {
        return UcxProcessLegacyUrb(RootHubPdo, Irp, Urb);
    }

    match ((*Urb).__bindgen_anon_1.UrbHeader.Function) as u32 {
        URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER | URB_FUNCTION_ISOCH_TRANSFER => {
            return UcxXrbSubmitTransfer(RootHubPdo, Irp, Urb);
        }

        URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER_USING_CHAINED_MDL | URB_FUNCTION_ISOCH_TRANSFER_USING_CHAINED_MDL => {
            return UcxXrbSubmitChainedMdlTransfer(RootHubPdo, Irp, Urb);
        }

        URB_FUNCTION_OPEN_STATIC_STREAMS => {
            return (*UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbOpenStaticStreams.PipeHandle))
                .OpenStaticStreams(Irp, Urb);
        }

        /* The pipe handle sits at the same offset in both stream URBs */
        URB_FUNCTION_CLOSE_STATIC_STREAMS => {
            return (*UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbOpenStaticStreams.PipeHandle))
                .CloseStaticStreams(Irp, Urb);
        }

        /* Only XRBs reach this; a plain URB with this function is invalid */
        URB_FUNCTION_GET_ISOCH_PIPE_TRANSFER_PATH_DELAYS => {
            return (*UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbGetIsochPipeTransferPathDelays.PipeHandle))
                .GetIsochPathDelays(Irp, Urb);
        }

        _ => {
            return UcxProcessLegacyUrb(RootHubPdo, Irp, Urb);
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn UcxForwardStreamsUrb(
    RootHubPdo: WDFDEVICE,
    Irp: PIRP,
    Urb: PURB,
    Controller: *mut UcxController,
) -> NTSTATUS {
    (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_PENDING;

    return UcxForwardIrpToQueue(
        RootHubPdo,
        Irp,
        Some(UcxXrbStreamsCompletion),
        (Urb).cast(),
        (*Controller).m_DeviceMgmtQueue,
    );
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxXrbFixUnprocessed(Irp: PIRP, Urb: PURB, Device: *mut UcxUsbDevice) {
    if (*Device).m_Disconnected != 0 {
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_DEVICE_GONE;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NO_SUCH_DEVICE;
    } else {
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_CANCELED;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxXrbFixUnprocessed(Irp: PIRP, Urb: PURB, Device: *mut UcxUsbDevice) {
    if (*Device).m_Disconnected != 0 {
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_DEVICE_GONE;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NO_SUCH_DEVICE;
    } else {
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_CANCELED;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxXrbTransferCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Urb: PURB = Context as PURB;
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    let mut Index: ULONG;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Urb).__bindgen_anon_1.UrbHeader.Status == USBD_STATUS_PENDING {
        DPRINT!("XRB URB %p function 0x%x canceled before reaching the HCD\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function);
        (*Device).m_TransferFailureCount += 1;
        (*Urb).__bindgen_anon_1.UrbBulkOrInterruptTransfer.TransferBufferLength = 0;
        UcxXrbFixUnprocessed(Irp, Urb, Device);

        /* Only the plain isoch function; the chained MDL one keeps its packets */
        if (*Device).m_Disconnected == 0 && (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_ISOCH_TRANSFER as u16) {
            Index = 0;
            while Index < (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.NumberOfPackets {
                (*core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbIsochronousTransfer.IsoPacket[0]).add(Index as usize)).Status = (0xFFFFFFFFu32 as i32);
                Index += 1;
            }
            (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.ErrorCount = 0;
        }
    } else {
        if ((USBD_SUCCESS!((*Urb).__bindgen_anon_1.UrbHeader.Status)) == 0) {
            DPRINT!("XRB URB %p function 0x%x on device %p failed, USBD status 0x%lx\n",
                   Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function, Device, (*Urb).__bindgen_anon_1.UrbHeader.Status);
            (*Device).m_TransferFailureCount += 1;
            (*Device).ReportNoPingResponseIfPending();
        }

        /* The URB status always wins on this path */
        (*Irp).IoStatus.__bindgen_anon_1.Status = UcxUsbdStatusToNtStatus((*Urb).__bindgen_anon_1.UrbHeader.Status);
    }

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    UcxUnlockTransferBuffer(Urb);
    UcxXrbMarkInactive(Urb);
    return STATUS_CONTINUE_COMPLETION;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxXrbTransferCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Urb: PURB = Context as PURB;
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    let mut Index: ULONG;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Urb).__bindgen_anon_1.UrbHeader.Status == USBD_STATUS_PENDING {
        DPRINT!("XRB URB %p function 0x%x canceled before reaching the HCD\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function);
        (*Device).m_TransferFailureCount += 1;
        (*Urb).__bindgen_anon_1.UrbBulkOrInterruptTransfer.TransferBufferLength = 0;
        UcxXrbFixUnprocessed(Irp, Urb, Device);

        /* Only the plain isoch function; the chained MDL one keeps its packets */
        if (*Device).m_Disconnected == 0 && (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_ISOCH_TRANSFER as u16) {
            Index = 0;
            while Index < (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.NumberOfPackets {
                (*core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbIsochronousTransfer.IsoPacket[0]).add(Index as usize)).Status = (0xFFFFFFFFu32 as i32);
                Index += 1;
            }
            (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.ErrorCount = 0;
        }
    } else {
        if ((USBD_SUCCESS!((*Urb).__bindgen_anon_1.UrbHeader.Status)) == 0) {
            DPRINT!("XRB URB %p function 0x%x on device %p failed, USBD status 0x%lx\n",
                   Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function, Device, (*Urb).__bindgen_anon_1.UrbHeader.Status);
            (*Device).m_TransferFailureCount += 1;
            (*Device).ReportNoPingResponseIfPending();
        }

        /* The URB status always wins on this path */
        (*Irp).IoStatus.__bindgen_anon_1.Status = UcxUsbdStatusToNtStatus((*Urb).__bindgen_anon_1.UrbHeader.Status);
    }

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    UcxUnlockTransferBuffer(Urb);
    UcxXrbMarkInactive(Urb);
    return STATUS_CONTINUE_COMPLETION;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxXrbStreamsCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Urb: PURB = Context as PURB;
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    let Endpoint: *mut UcxEndpoint;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Urb).__bindgen_anon_1.UrbHeader.Status == USBD_STATUS_PENDING {
        DPRINT1!("Streams URB %p function 0x%x never reached the HCD\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint);
        UcxXrbFixUnprocessed(Irp, Urb, Device);
    } else {
        if ((USBD_SUCCESS!((*Urb).__bindgen_anon_1.UrbHeader.Status)) == 0) {
            DPRINT1!("Streams URB %p function 0x%x failed, USBD status 0x%lx\n",
                    Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint, (*Urb).__bindgen_anon_1.UrbHeader.Status);
        }

        (*Irp).IoStatus.__bindgen_anon_1.Status = UcxUsbdStatusToNtStatus((*Urb).__bindgen_anon_1.UrbHeader.Status);
    }

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    Endpoint = UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbOpenStaticStreams.PipeHandle);

    match ((*Urb).__bindgen_anon_1.UrbHeader.Function) as u32 {
        URB_FUNCTION_OPEN_STATIC_STREAMS => {
            return (*Endpoint).OpenStaticStreamsComplete(Irp, Urb);
        }
        URB_FUNCTION_CLOSE_STATIC_STREAMS => {
            return (*Endpoint).CloseStaticStreamsComplete(Irp);
        }
        _ => {
            UcxXrbMarkInactive(Urb);
            return STATUS_CONTINUE_COMPLETION;
        }
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxXrbStreamsCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Urb: PURB = Context as PURB;
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    let Endpoint: *mut UcxEndpoint;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Urb).__bindgen_anon_1.UrbHeader.Status == USBD_STATUS_PENDING {
        DPRINT1!("Streams URB %p function 0x%x never reached the HCD\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint);
        UcxXrbFixUnprocessed(Irp, Urb, Device);
    } else {
        if ((USBD_SUCCESS!((*Urb).__bindgen_anon_1.UrbHeader.Status)) == 0) {
            DPRINT1!("Streams URB %p function 0x%x failed, USBD status 0x%lx\n",
                    Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function as core::ffi::c_uint, (*Urb).__bindgen_anon_1.UrbHeader.Status);
        }

        (*Irp).IoStatus.__bindgen_anon_1.Status = UcxUsbdStatusToNtStatus((*Urb).__bindgen_anon_1.UrbHeader.Status);
    }

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    Endpoint = UcxEndpoint::FromPipe((*Urb).__bindgen_anon_1.UrbOpenStaticStreams.PipeHandle);

    match ((*Urb).__bindgen_anon_1.UrbHeader.Function) as u32 {
        URB_FUNCTION_OPEN_STATIC_STREAMS => {
            return (*Endpoint).OpenStaticStreamsComplete(Irp, Urb);
        }
        URB_FUNCTION_CLOSE_STATIC_STREAMS => {
            return (*Endpoint).CloseStaticStreamsComplete(Irp);
        }
        _ => {
            UcxXrbMarkInactive(Urb);
            return STATUS_CONTINUE_COMPLETION;
        }
    }
}
