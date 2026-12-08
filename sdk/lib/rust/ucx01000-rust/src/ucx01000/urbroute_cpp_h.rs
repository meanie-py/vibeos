use crate::ucx01000::clientif_cpp_h::UcxAnyUsbdHandleHasVerifier;
use crate::ucx01000::clientxrb_cpp_h::UcxCompleteUrb;
use crate::ucx01000::clientxrb_h_h::UcxIsXrbIrp;
use crate::ucx01000::urbroute_h_h::UcxSetTransferDirection;
use crate::ucx01000::urbroute_h_h::UcxStampProcessorNumber;
use crate::ucx01000::clientxrb_h_h::UcxXrbMarkInactive;
use crate::prelude::*;
use ntkrnl_sys::ddk::{IoAllocateMdl, IoFreeMdl, IoSetCompletionRoutineEx, MmProbeAndLockPages, MmUnlockPages, PDEVICE_OBJECT, PIO_COMPLETION_ROUTINE, PIRP, PMDL};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// NOTE: The UCX_* function-like macros (UCX_UNSUPPORTED, UCX_INVALID, UCX_DESCRIPTOR,
// UCX_FEATURE, UCX_STATUS, UCX_VENDOR_CLASS) and the constants they use were not in the
// supplied input, so their expansions below are assumed from the standard USB URB layout
// (fields: handler, size, transfer kind, dir, recipient type, target, request). Verify
// them against the real macro definitions before relying on this table.
// Field order is also inferred from the explicit initializers.

// Hand-ported (port hand) from clang -E of urbroute.cpp's own UCX_* macros: the
// synthetic unit the translator saw had dropped them, and it guessed the field names.
pub static UcxUrbFunctions: [UcxUrbFunction; 53] = [
    /* 0x00 */ UcxUrbFunction { Handler: NotSupported, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x01 */ UcxUrbFunction { Handler: NotSupported, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x02 */ UcxUrbFunction { Handler: AbortPipe, Length: (core::mem::size_of::<_URB_PIPE_REQUEST>()) as USHORT, Flags: 0x08 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x03 */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_FRAME_LENGTH_CONTROL>()) as USHORT, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x04 */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_FRAME_LENGTH_CONTROL>()) as USHORT, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x05 */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_GET_FRAME_LENGTH>()) as USHORT, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x06 */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_SET_FRAME_LENGTH>()) as USHORT, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x07 */ UcxUrbFunction { Handler: GetCurrentFrame, Length: (core::mem::size_of::<_URB_GET_CURRENT_FRAME_NUMBER>()) as USHORT, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x08 */ UcxUrbFunction { Handler: ControlTransfer, Length: (core::mem::size_of::<_URB_CONTROL_TRANSFER>()) as USHORT, Flags: 0x01 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x09 */ UcxUrbFunction { Handler: BulkOrInterrupt, Length: (core::mem::size_of::<_URB_BULK_OR_INTERRUPT_TRANSFER>()) as USHORT, Flags: 0x01 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x0A */ UcxUrbFunction { Handler: Isoch, Length: 0, Flags: 0x01 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x0B */ UcxUrbFunction { Handler: GetSetDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 0, Request: (USB_REQUEST_GET_DESCRIPTOR) as UCHAR },
    /* 0x0C */ UcxUrbFunction { Handler: GetSetDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: (USB_REQUEST_SET_DESCRIPTOR) as UCHAR },
    /* 0x0D */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: (USB_REQUEST_SET_FEATURE) as UCHAR },
    /* 0x0E */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 1 as UCHAR, Request: (USB_REQUEST_SET_FEATURE) as UCHAR },
    /* 0x0F */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 2 as UCHAR, Request: (USB_REQUEST_SET_FEATURE) as UCHAR },
    /* 0x10 */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: (USB_REQUEST_CLEAR_FEATURE) as UCHAR },
    /* 0x11 */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 1 as UCHAR, Request: (USB_REQUEST_CLEAR_FEATURE) as UCHAR },
    /* 0x12 */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 2 as UCHAR, Request: (USB_REQUEST_CLEAR_FEATURE) as UCHAR },
    /* 0x13 */ UcxUrbFunction { Handler: GetStatus, Length: (core::mem::size_of::<_URB_CONTROL_GET_STATUS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 0, Request: (USB_REQUEST_GET_STATUS) as UCHAR },
    /* 0x14 */ UcxUrbFunction { Handler: GetStatus, Length: (core::mem::size_of::<_URB_CONTROL_GET_STATUS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 1 as UCHAR, Request: (USB_REQUEST_GET_STATUS) as UCHAR },
    /* 0x15 */ UcxUrbFunction { Handler: GetStatus, Length: (core::mem::size_of::<_URB_CONTROL_GET_STATUS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 2 as UCHAR, Request: (USB_REQUEST_GET_STATUS) as UCHAR },
    /* 0x16 */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x17 */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 2 as UCHAR, Recipient: 0, Request: 0 },
    /* 0x18 */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 2 as UCHAR, Recipient: 1 as UCHAR, Request: 0 },
    /* 0x19 */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 2 as UCHAR, Recipient: 2 as UCHAR, Request: 0 },
    /* 0x1A */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 1 as UCHAR, Recipient: 0, Request: 0 },
    /* 0x1B */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 1 as UCHAR, Recipient: 1 as UCHAR, Request: 0 },
    /* 0x1C */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 1 as UCHAR, Recipient: 2 as UCHAR, Request: 0 },
    /* 0x1D */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x1E */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_PIPE_REQUEST>()) as USHORT, Flags: 0x08 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x1F */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 1 as UCHAR, Recipient: 3 as UCHAR, Request: 0 },
    /* 0x20 */ UcxUrbFunction { Handler: VendorClass, Length: (core::mem::size_of::<_URB_CONTROL_VENDOR_OR_CLASS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 2 as UCHAR, Type: 2 as UCHAR, Recipient: 3 as UCHAR, Request: 0 },
    /* 0x21 */ UcxUrbFunction { Handler: GetStatus, Length: (core::mem::size_of::<_URB_CONTROL_GET_STATUS_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 3 as UCHAR, Request: (USB_REQUEST_GET_STATUS) as UCHAR },
    /* 0x22 */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 3 as UCHAR, Request: (USB_REQUEST_CLEAR_FEATURE) as UCHAR },
    /* 0x23 */ UcxUrbFunction { Handler: SetClearFeature, Length: (core::mem::size_of::<_URB_CONTROL_FEATURE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02 | 0x04)) as UCHAR, Direction: 0, Type: 0, Recipient: 3 as UCHAR, Request: (USB_REQUEST_SET_FEATURE) as UCHAR },
    /* 0x24 */ UcxUrbFunction { Handler: GetSetDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 2 as UCHAR, Request: (USB_REQUEST_GET_DESCRIPTOR) as UCHAR },
    /* 0x25 */ UcxUrbFunction { Handler: GetSetDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 0, Type: 0, Recipient: 2 as UCHAR, Request: (USB_REQUEST_SET_DESCRIPTOR) as UCHAR },
    /* 0x26 */ UcxUrbFunction { Handler: GetConfiguration, Length: (core::mem::size_of::<_URB_CONTROL_GET_CONFIGURATION_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 0, Request: (USB_REQUEST_GET_CONFIGURATION) as UCHAR },
    /* 0x27 */ UcxUrbFunction { Handler: GetInterface, Length: (core::mem::size_of::<_URB_CONTROL_GET_INTERFACE_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 1 as UCHAR, Request: (USB_REQUEST_GET_INTERFACE) as UCHAR },
    /* 0x28 */ UcxUrbFunction { Handler: GetSetDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 0, Recipient: 1 as UCHAR, Request: (USB_REQUEST_GET_DESCRIPTOR) as UCHAR },
    /* 0x29 */ UcxUrbFunction { Handler: GetSetDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 0, Type: 0, Recipient: 1 as UCHAR, Request: (USB_REQUEST_SET_DESCRIPTOR) as UCHAR },
    /* 0x2A */ UcxUrbFunction { Handler: MsFeatureDescriptor, Length: (core::mem::size_of::<_URB_CONTROL_DESCRIPTOR_REQUEST>()) as USHORT, Flags: ((0x01 | 0x02)) as UCHAR, Direction: 1 as UCHAR, Type: 2 as UCHAR, Recipient: 0, Request: 0 },
    /* 0x2B */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x2C */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x2D */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x2E */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x2F */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x30 */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_PIPE_REQUEST>()) as USHORT, Flags: 0x08 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x31 */ UcxUrbFunction { Handler: NotSupported, Length: (core::mem::size_of::<_URB_PIPE_REQUEST>()) as USHORT, Flags: 0x08 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x32 */ UcxUrbFunction { Handler: ControlTransfer, Length: (core::mem::size_of::<_URB_CONTROL_TRANSFER_EX>()) as USHORT, Flags: 0x01 as UCHAR, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x33 */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
    /* 0x34 */ UcxUrbFunction { Handler: InvalidFunction, Length: 0, Flags: 0, Direction: 0, Type: 0, Recipient: 0, Request: 0 },
];

#[no_mangle]
pub unsafe extern "system" fn UcxUsbdStatusToNtStatus(UsbdStatus: USBD_STATUS) -> NTSTATUS {
    match UsbdStatus {
        USBD_STATUS_SUCCESS | USBD_STATUS_PORT_OPERATION_PENDING => {
            return STATUS_SUCCESS;
        }

        USBD_STATUS_INSUFFICIENT_RESOURCES => {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        USBD_STATUS_INVALID_URB_FUNCTION | USBD_STATUS_INVALID_PARAMETER | USBD_STATUS_INVALID_PIPE_HANDLE | USBD_STATUS_BAD_START_FRAME => {
            return STATUS_INVALID_PARAMETER;
        }

        USBD_STATUS_NOT_SUPPORTED => {
            return STATUS_NOT_SUPPORTED;
        }

        USBD_STATUS_DEVICE_GONE => {
            return STATUS_NO_SUCH_DEVICE;
        }

        USBD_STATUS_CANCELED => {
            return STATUS_CANCELLED;
        }

        _ => {
            return STATUS_UNSUCCESSFUL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn UcxNtStatusToUsbdStatus(Status: NTSTATUS) -> USBD_STATUS {
    match Status {
        STATUS_SUCCESS => {
            return USBD_STATUS_SUCCESS;
        }

        STATUS_NO_SUCH_DEVICE => {
            return USBD_STATUS_DEVICE_GONE;
        }

        STATUS_INSUFFICIENT_RESOURCES => {
            return USBD_STATUS_INSUFFICIENT_RESOURCES;
        }

        STATUS_NOT_SUPPORTED => {
            return USBD_STATUS_NOT_SUPPORTED;
        }

        STATUS_CANCELLED => {
            return USBD_STATUS_CANCELED;
        }

        _ => {
            return USBD_STATUS_INVALID_PARAMETER;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn UcxLockTransferBuffer(Urb: PURB) {
    let Transfer: *mut _URB_CONTROL_TRANSFER = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer);
    let mut Operation: LOCK_OPERATION;
    let mut Mdl: PMDL;

    (*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags &= !(UCX_URB_FLAG_BUFFER_LOCKED);

    /* At DISPATCH_LEVEL the buffer has to be resident already */
    if KeGetCurrentIrql() >= (DISPATCH_LEVEL as u8)
        || (*Transfer).TransferBufferMDL != core::ptr::null_mut()
        || (*Transfer).TransferBuffer == core::ptr::null_mut()
        || (*Transfer).TransferBufferLength == 0
    {
        return;
    }

    Mdl = IoAllocateMdl(
        (*Transfer).TransferBuffer,
        (*Transfer).TransferBufferLength,
        FALSE,
        FALSE,
        core::ptr::null_mut(),
    );
    if Mdl == core::ptr::null_mut() {
        DPRINT1!(
            "No MDL for the %lu byte buffer of URB %p\n",
            (*Transfer).TransferBufferLength,
            Urb
        );
        return;
    }

    Operation = if ((*Transfer).TransferFlags & USBD_TRANSFER_DIRECTION_IN) != 0 {
        IoWriteAccess
    } else {
        IoReadAccess
    };

    // C: _SEH2_TRY { MmProbeAndLockPages } _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER) { ... }
    let ProbeStatus = ntkrnl_sys::probe::MmTryProbeAndLockPages(Mdl, _MODE_KernelMode as _, Operation);
    if !NT_SUCCESS!(ProbeStatus) {
        DPRINT1!("Locking the buffer of URB %p failed 0x%lx\n", Urb, ProbeStatus);
        IoFreeMdl(Mdl);
        Mdl = core::ptr::null_mut();
    }

    if Mdl == core::ptr::null_mut() {
        return;
    }

    (*Transfer).TransferBufferMDL = Mdl;
    (*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags |= UCX_URB_FLAG_BUFFER_LOCKED;
}
#[no_mangle]
pub unsafe extern "system" fn UcxUnlockTransferBuffer(Urb: PURB) {
    let Transfer: *mut _URB_CONTROL_TRANSFER = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer);

    if ((*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags & UCX_URB_FLAG_BUFFER_LOCKED) == 0 {
        return;
    }

    MmUnlockPages((*Transfer).TransferBufferMDL);
    IoFreeMdl((*Transfer).TransferBufferMDL);
    (*Transfer).TransferBufferMDL = core::ptr::null_mut();
    (*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags &= !UCX_URB_FLAG_BUFFER_LOCKED;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxSetCompletionOnNext(RootHubPdo: WDFDEVICE, Irp: PIRP, Completion: PIO_COMPLETION_ROUTINE, Context: PVOID) {
    let Status: NTSTATUS;

    IoMarkIrpPending(Irp);
    IoCopyCurrentIrpStackLocationToNext(Irp);

    Status = IoSetCompletionRoutineEx(WdfDeviceWdmGetDeviceObject(RootHubPdo),
                                      Irp,
                                      Completion,
                                      Context,
                                      TRUE,
                                      TRUE,
                                      TRUE);
    if !NT_SUCCESS!(Status) {
        DPRINT!("IoSetCompletionRoutineEx failed 0x%lx for IRP %p, using the plain routine\n", Status, Irp);
        IoSetCompletionRoutine(Irp, Completion, Context, TRUE, TRUE, TRUE);
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxSetCompletionOnNext(RootHubPdo: WDFDEVICE, Irp: PIRP, Completion: PIO_COMPLETION_ROUTINE, Context: PVOID) {
    let Status: NTSTATUS;

    IoMarkIrpPending(Irp);
    IoCopyCurrentIrpStackLocationToNext(Irp);

    Status = IoSetCompletionRoutineEx(WdfDeviceWdmGetDeviceObject(RootHubPdo),
                                      Irp,
                                      Completion,
                                      Context,
                                      TRUE,
                                      TRUE,
                                      TRUE);
    if !NT_SUCCESS!(Status) {
        DPRINT!("IoSetCompletionRoutineEx failed 0x%lx for IRP %p, using the plain routine\n", Status, Irp);
        IoSetCompletionRoutine(Irp, Completion, Context, TRUE, TRUE, TRUE);
    }
}
#[no_mangle]
pub unsafe extern "system" fn UcxForwardIrpToQueue(RootHubPdo: WDFDEVICE, Irp: PIRP, Completion: PIO_COMPLETION_ROUTINE, Context: PVOID, Queue: WDFQUEUE) -> NTSTATUS {
    UcxSetCompletionOnNext(RootHubPdo, Irp, Completion, Context);

    WdfDeviceWdmDispatchIrpToIoQueue(RootHubPdo, Irp, Queue, WDF_DISPATCH_IRP_TO_IO_QUEUE_PREPROCESSED_IRP);
    return STATUS_PENDING;
}
#[no_mangle]
pub unsafe extern "system" fn UcxForwardIrpWithRequest(RootHubPdo: WDFDEVICE, Irp: PIRP, Completion: PIO_COMPLETION_ROUTINE, Context: PVOID, Queue: WDFQUEUE, Request: WDFREQUEST) -> NTSTATUS {
    let mut Options: WDF_REQUEST_FORWARD_OPTIONS = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    UcxSetCompletionOnNext(RootHubPdo, Irp, Completion, Context);
    IoSetNextIrpStackLocation(Irp);

    WDF_REQUEST_FORWARD_OPTIONS_INIT(core::ptr::addr_of_mut!(Options));
    Status = WdfRequestForwardToParentDeviceIoQueue(Request, Queue, core::ptr::addr_of_mut!(Options));
    if !NT_SUCCESS!(Status) {
        /* A purging queue means a controller reset or a concurrent pipe reset */
        if Status == STATUS_WDF_BUSY {
            Status = STATUS_NO_SUCH_DEVICE;
        }

        DPRINT1!("Forwarding request %p (IRP %p) to queue %p failed 0x%lx\n", Request, Irp, Queue, Status);
        WdfRequestComplete(Request, Status);
    }

    return STATUS_PENDING;
}

#[no_mangle]
pub unsafe extern "system" fn UcxValidatePipeHandle(
    Device: *mut UcxUsbDevice,
    Handle: USBD_PIPE_HANDLE,
) -> BOOLEAN {
    let mut Pipe: *mut UcxPipe = UcxPipe::FromHandle(Handle);
    let mut Valid: BOOLEAN = FALSE;
    let mut Entry: PLIST_ENTRY;

    if !Pipe.is_null() && (*Pipe).BelongsToStream == 0 {
        if (*Device).m_StalePipeIoAllowed != 0 {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_TrackingLock));

            Entry = (*Device).m_TrackingList.Flink;
            while Entry != core::ptr::addr_of_mut!((*Device).m_TrackingList) {
                if core::ptr::addr_of_mut!((*CONTAINING_RECORD!(Entry, UcxEndpoint, m_TrackingLink)).m_Pipe) == Pipe {
                    Valid = TRUE;
                    break;
                }
                Entry = (*Entry).Flink;
            }
        } else {
            Valid = (*Pipe).IsValid();
        }
    }

    if Valid == 0 && UcxAnyUsbdHandleHasVerifier(Device) != 0 {
        DPRINT1!("Client used invalid pipe handle %p on device %p\n", Handle, Device);
        if KdRefreshDebuggerNotPresent() == 0 {
            DbgBreakPoint();
        }
    }

    return Valid;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxChainedMdlMisaligned(mut Mdl: PMDL, Length: ULONG) -> BOOLEAN {
    let mut Remaining: ULONG;

    if (*Mdl).Next.is_null() || Length <= MmGetMdlByteCount!(Mdl) {
        return FALSE;
    }

    if (MmGetMdlByteOffset!(Mdl) + MmGetMdlByteCount!(Mdl)) % PAGE_SIZE != 0 {
        return TRUE;
    }

    Remaining = Length - MmGetMdlByteCount!(Mdl);

    Mdl = (*Mdl).Next;
    while !Mdl.is_null() {
        if MmGetMdlByteOffset!(Mdl) != 0 {
            return TRUE;
        }

        if Remaining <= MmGetMdlByteCount!(Mdl) {
            return FALSE;
        }

        if MmGetMdlByteCount!(Mdl) % PAGE_SIZE != 0 {
            return TRUE;
        }

        Remaining -= MmGetMdlByteCount!(Mdl);

        Mdl = (*Mdl).Next;
    }

    return TRUE;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxChainedMdlMisaligned(mut Mdl: PMDL, Length: ULONG) -> BOOLEAN {
    let mut Remaining: ULONG;

    if (*Mdl).Next.is_null() || Length <= MmGetMdlByteCount!(Mdl) {
        return FALSE;
    }

    if (MmGetMdlByteOffset!(Mdl) + MmGetMdlByteCount!(Mdl)) % PAGE_SIZE != 0 {
        return TRUE;
    }

    Remaining = Length - MmGetMdlByteCount!(Mdl);

    Mdl = (*Mdl).Next;
    while !Mdl.is_null() {
        if MmGetMdlByteOffset!(Mdl) != 0 {
            return TRUE;
        }

        if Remaining <= MmGetMdlByteCount!(Mdl) {
            return FALSE;
        }

        if MmGetMdlByteCount!(Mdl) % PAGE_SIZE != 0 {
            return TRUE;
        }

        Remaining -= MmGetMdlByteCount!(Mdl);

        Mdl = (*Mdl).Next;
    }

    return TRUE;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxSetupPacket(Urb: PURB) -> PUCHAR {
    core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer.SetupPacket) as PUCHAR
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxSetupPacket(Urb: PURB) -> PUCHAR {
    core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer.SetupPacket) as PUCHAR
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxRequestType(Direction: u8, Type: u8, Recipient: u8) -> u8 {
    return (((Direction as u32) << 7) | ((Type as u32) << 5) | (Recipient as u32)) as u8;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxRequestType(Direction: u8, Type: u8, Recipient: u8) -> u8 {
    return (((Direction as u32) << 7) | ((Type as u32) << 5) | (Recipient as u32)) as u8;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxSetWord(Where: PUCHAR, Value: USHORT) {
    *Where.add(0 as usize) = (Value & 0xFF) as UCHAR;
    *Where.add(1 as usize) = (Value >> 8) as UCHAR;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxSetWord(Where: PUCHAR, Value: USHORT) {
    *Where.add(0 as usize) = (Value & 0xFF) as UCHAR;
    *Where.add(1 as usize) = (Value >> 8) as UCHAR;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxGetWord(Where: *const u8) -> u16 {
    return ((*Where.add(0 as usize) as u32)
        | ((*Where.add(1 as usize) as u32) << 8)) as u16;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxGetWord(Where: *const u8) -> u16 {
    return ((*Where.add(0 as usize) as u32)
        | ((*Where.add(1 as usize) as u32) << 8)) as u16;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxForwardDefaultPipeRequest(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB, Queue: WDFQUEUE) -> NTSTATUS {
    if ((*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags & USBD_DEFAULT_PIPE_TRANSFER) != 0 {
        (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_CONTROL_TRANSFER as u16);
    }

    UcxLockTransferBuffer(Urb);
    return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxLegacyTransferCompletion), Urb as PVOID, Queue);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxForwardDefaultPipeRequest(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB, Queue: WDFQUEUE) -> NTSTATUS {
    if ((*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags & USBD_DEFAULT_PIPE_TRANSFER) != 0 {
        (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_CONTROL_TRANSFER as u16);
    }

    UcxLockTransferBuffer(Urb);
    return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxLegacyTransferCompletion), Urb as PVOID, Queue);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxHandleStandardRequest(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB, Queue: WDFQUEUE, Function: *const UcxUrbFunction) -> NTSTATUS {
    let Setup: PUCHAR = UcxSetupPacket(Urb);
    let Flags: PULONG = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags);
    let Length: USHORT;

    *Flags |= USBD_SHORT_TRANSFER_OK;

    match (*Function).Handler {
        GetSetDescriptor => {
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
        }

        SetClearFeature => {
            (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength = 0;
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
        }

        GetStatus | GetInterface => {
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
            UcxSetWord(Setup.add((2) as usize), 0);
        }

        GetConfiguration => {
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
            UcxSetWord(Setup.add((2) as usize), 0);
            UcxSetWord(Setup.add((4) as usize), 0);
        }

        /* The client's direction bit and reserved request type bits are kept */
        VendorClass => {
            *Setup.add((0) as usize) = (UcxRequestType(
                if (*Flags & USBD_TRANSFER_DIRECTION_IN) != 0 { 1 } else { 0 },
                (*Function).Type,
                (*Function).Recipient
            ) | (*Setup.add((0) as usize) & 0x1C)) as UCHAR;
        }

        /* The recipient comes from the client, the request code from the hub */
        MsFeatureDescriptor => {
            *Setup.add((0) as usize) = (UcxRequestType((UCX_DIR_IN as u8), (UCX_RT_VENDOR as u8), 0) | (*Setup.add((0) as usize) & 0x1F)) as UCHAR;
        }

        _ => {
            NT_ASSERT!(FALSE);
        }
    }

    if (*Function).Handler != VendorClass {
        if (*Function).Direction == (UCX_DIR_IN as u8) {
            *Flags |= USBD_TRANSFER_DIRECTION_IN;
        } else {
            *Flags &= !(USBD_TRANSFER_DIRECTION_IN);
        }
    }

    Length = (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength as USHORT;
    UcxSetWord(Setup.add((6) as usize), Length);

    /* The setup bytes stay written even when this fails */
    if (*Function).Handler == GetStatus && (UcxGetWord(Setup.add((6) as usize)) as usize) != core::mem::size_of::<USHORT>() {
        DPRINT1!("GET_STATUS URB %p has wLength %u, expected 2\n", Urb, UcxGetWord(Setup.add((6) as usize)) as core::ffi::c_uint);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    return UcxForwardDefaultPipeRequest(RootHubPdo, Irp, Urb, Queue);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxHandleStandardRequest(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB, Queue: WDFQUEUE, Function: *const UcxUrbFunction) -> NTSTATUS {
    let Setup: PUCHAR = UcxSetupPacket(Urb);
    let Flags: PULONG = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags);
    let Length: USHORT;

    *Flags |= USBD_SHORT_TRANSFER_OK;

    match (*Function).Handler {
        GetSetDescriptor => {
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
        }

        SetClearFeature => {
            (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength = 0;
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
        }

        GetStatus | GetInterface => {
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
            UcxSetWord(Setup.add((2) as usize), 0);
        }

        GetConfiguration => {
            *Setup.add((0) as usize) = UcxRequestType((*Function).Direction, (*Function).Type, (*Function).Recipient);
            *Setup.add((1) as usize) = (*Function).Request;
            UcxSetWord(Setup.add((2) as usize), 0);
            UcxSetWord(Setup.add((4) as usize), 0);
        }

        /* The client's direction bit and reserved request type bits are kept */
        VendorClass => {
            *Setup.add((0) as usize) = (UcxRequestType(
                if (*Flags & USBD_TRANSFER_DIRECTION_IN) != 0 { 1 } else { 0 },
                (*Function).Type,
                (*Function).Recipient
            ) | (*Setup.add((0) as usize) & 0x1C)) as UCHAR;
        }

        /* The recipient comes from the client, the request code from the hub */
        MsFeatureDescriptor => {
            *Setup.add((0) as usize) = (UcxRequestType((UCX_DIR_IN as u8), (UCX_RT_VENDOR as u8), 0) | (*Setup.add((0) as usize) & 0x1F)) as UCHAR;
        }

        _ => {
            NT_ASSERT!(FALSE);
        }
    }

    if (*Function).Handler != VendorClass {
        if (*Function).Direction == (UCX_DIR_IN as u8) {
            *Flags |= USBD_TRANSFER_DIRECTION_IN;
        } else {
            *Flags &= !(USBD_TRANSFER_DIRECTION_IN);
        }
    }

    Length = (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength as USHORT;
    UcxSetWord(Setup.add((6) as usize), Length);

    /* The setup bytes stay written even when this fails */
    if (*Function).Handler == GetStatus && (UcxGetWord(Setup.add((6) as usize)) as usize) != core::mem::size_of::<USHORT>() {
        DPRINT1!("GET_STATUS URB %p has wLength %u, expected 2\n", Urb, UcxGetWord(Setup.add((6) as usize)) as core::ffi::c_uint);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    return UcxForwardDefaultPipeRequest(RootHubPdo, Irp, Urb, Queue);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxHandleIsoch(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB, Queue: WDFQUEUE, Pipe: *mut UcxPipe) -> NTSTATUS {
    let Isoch_local: *mut _URB_ISOCH_TRANSFER = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbIsochronousTransfer);
    let Packets: ULONG = (*Isoch_local).NumberOfPackets;

    if (*Isoch_local).TransferBufferLength == 0 && (*Isoch_local).TransferBufferMDL == core::ptr::null_mut() && (*Isoch_local).TransferBuffer == core::ptr::null_mut()
    {
        DPRINT1!("Isoch URB %p has no buffer\n", Urb);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    if (*Pipe).IsochPeriodMicroframes > 8
    {
        DPRINT1!("Isoch URB %p on pipe %p has period %lu microframes\n", Urb, Pipe, (*Pipe).IsochPeriodMicroframes);
        (*Isoch_local).StartFrame = 0;
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    /* Only the frame alignment failure resets StartFrame */
    if Packets != 0 && (Packets.wrapping_mul((*Pipe).IsochPeriodMicroframes)) % 8 != 0
    {
        DPRINT1!("Isoch URB %p: %lu packets do not fill whole frames\n", Urb, Packets);
        (*Isoch_local).StartFrame = 0;
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    if Packets == 0 || Packets > (*Pipe).IsochPacketLimit
    {
        DPRINT1!("Isoch URB %p has bad packet count %lu, max %lu\n", Urb, Packets, (*Pipe).IsochPacketLimit);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    UcxSetTransferDirection(Urb, Pipe);
    UcxLockTransferBuffer(Urb);
    return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxLegacyTransferCompletion), (Urb).cast(), Queue);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxHandleIsoch(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB, Queue: WDFQUEUE, Pipe: *mut UcxPipe) -> NTSTATUS {
    let Isoch_local: *mut _URB_ISOCH_TRANSFER = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbIsochronousTransfer);
    let Packets: ULONG = (*Isoch_local).NumberOfPackets;

    if (*Isoch_local).TransferBufferLength == 0 && (*Isoch_local).TransferBufferMDL == core::ptr::null_mut() && (*Isoch_local).TransferBuffer == core::ptr::null_mut()
    {
        DPRINT1!("Isoch URB %p has no buffer\n", Urb);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    if (*Pipe).IsochPeriodMicroframes > 8
    {
        DPRINT1!("Isoch URB %p on pipe %p has period %lu microframes\n", Urb, Pipe, (*Pipe).IsochPeriodMicroframes);
        (*Isoch_local).StartFrame = 0;
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    /* Only the frame alignment failure resets StartFrame */
    if Packets != 0 && (Packets.wrapping_mul((*Pipe).IsochPeriodMicroframes)) % 8 != 0
    {
        DPRINT1!("Isoch URB %p: %lu packets do not fill whole frames\n", Urb, Packets);
        (*Isoch_local).StartFrame = 0;
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    if Packets == 0 || Packets > (*Pipe).IsochPacketLimit
    {
        DPRINT1!("Isoch URB %p has bad packet count %lu, max %lu\n", Urb, Packets, (*Pipe).IsochPacketLimit);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    UcxSetTransferDirection(Urb, Pipe);
    UcxLockTransferBuffer(Urb);
    return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxLegacyTransferCompletion), (Urb).cast(), Queue);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxHandleGetCurrentFrame(Irp: PIRP, Urb: PURB, Device: *mut UcxUsbDevice) -> NTSTATUS {
    let mut Frame: ULONG = 0;
    let mut Status: NTSTATUS;

    Status = (*(*Device).m_Controller).GetCurrentFrameNumber(core::ptr::addr_of_mut!(Frame));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Getting the current frame for URB %p failed 0x%lx\n", Urb, Status);
        Frame = 0;
    }

    (*Urb).__bindgen_anon_1.UrbGetCurrentFrameNumber.FrameNumber = Frame;
    return UcxCompleteUrb(Irp, Urb, Status, UcxNtStatusToUsbdStatus(Status));
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxHandleGetCurrentFrame(Irp: PIRP, Urb: PURB, Device: *mut UcxUsbDevice) -> NTSTATUS {
    let mut Frame: ULONG = 0;
    let mut Status: NTSTATUS;

    Status = (*(*Device).m_Controller).GetCurrentFrameNumber(core::ptr::addr_of_mut!(Frame));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Getting the current frame for URB %p failed 0x%lx\n", Urb, Status);
        Frame = 0;
    }

    (*Urb).__bindgen_anon_1.UrbGetCurrentFrameNumber.FrameNumber = Frame;
    return UcxCompleteUrb(Irp, Urb, Status, UcxNtStatusToUsbdStatus(Status));
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxCheckTransferAgainstPipe(Urb: PURB, Pipe: *const UcxPipe) -> USBD_STATUS {
    let Length: ULONG = (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength;
    let AllowLarge: bool = ((*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags & UCXHUB_URB_FLAG_ALLOW_LARGE_TRANSFER) != 0;
    let mut Error: USBD_STATUS = USBD_STATUS_SUCCESS;

    let Function = (*Urb).__bindgen_anon_1.UrbHeader.Function;
    if Function == (URB_FUNCTION_CONTROL_TRANSFER as u16) || Function == (URB_FUNCTION_CONTROL_TRANSFER_EX as u16) {
        if (*Pipe).TransferType != UcxTransferType_Control {
            Error = USBD_STATUS_INVALID_PIPE_HANDLE;
        }
        if (Length > (*Pipe).MaximumTransferSize && !AllowLarge) || Length > UCX_MAX_CONTROL_TRANSFER {
            Error = USBD_STATUS_INVALID_PARAMETER;
        }
    } else if Function == (URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER as u16) {
        if (*Pipe).TransferType != UcxTransferType_Bulk && (*Pipe).TransferType != UcxTransferType_Interrupt {
            Error = USBD_STATUS_INVALID_PIPE_HANDLE;
        }
        if Length > (*Pipe).MaximumTransferSize {
            Error = USBD_STATUS_INVALID_PARAMETER;
        }
    } else if Function == (URB_FUNCTION_ISOCH_TRANSFER as u16) {
        if (*Pipe).TransferType != UcxTransferType_Isochronous {
            Error = USBD_STATUS_INVALID_PIPE_HANDLE;
        }
    }

    return Error;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxCheckTransferAgainstPipe(Urb: PURB, Pipe: *const UcxPipe) -> USBD_STATUS {
    let Length: ULONG = (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength;
    let AllowLarge: bool = ((*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags & UCXHUB_URB_FLAG_ALLOW_LARGE_TRANSFER) != 0;
    let mut Error: USBD_STATUS = USBD_STATUS_SUCCESS;

    let Function = (*Urb).__bindgen_anon_1.UrbHeader.Function;
    if Function == (URB_FUNCTION_CONTROL_TRANSFER as u16) || Function == (URB_FUNCTION_CONTROL_TRANSFER_EX as u16) {
        if (*Pipe).TransferType != UcxTransferType_Control {
            Error = USBD_STATUS_INVALID_PIPE_HANDLE;
        }
        if (Length > (*Pipe).MaximumTransferSize && !AllowLarge) || Length > UCX_MAX_CONTROL_TRANSFER {
            Error = USBD_STATUS_INVALID_PARAMETER;
        }
    } else if Function == (URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER as u16) {
        if (*Pipe).TransferType != UcxTransferType_Bulk && (*Pipe).TransferType != UcxTransferType_Interrupt {
            Error = USBD_STATUS_INVALID_PIPE_HANDLE;
        }
        if Length > (*Pipe).MaximumTransferSize {
            Error = USBD_STATUS_INVALID_PARAMETER;
        }
    } else if Function == (URB_FUNCTION_ISOCH_TRANSFER as u16) {
        if (*Pipe).TransferType != UcxTransferType_Isochronous {
            Error = USBD_STATUS_INVALID_PIPE_HANDLE;
        }
    }

    return Error;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxPrepareTransfer(Urb: PURB, Device: *mut UcxUsbDevice, Function: *const UcxUrbFunction, TargetPipe: *mut *mut UcxPipe) -> USBD_STATUS {
    let Transfer: *mut _URB_CONTROL_TRANSFER = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer);
    let Code: USHORT = (*Urb).__bindgen_anon_1.UrbHeader.Function;
    let Pipe: *mut UcxPipe;
    let Error: USBD_STATUS;

    *TargetPipe = core::ptr::null_mut();

    UcxStampProcessorNumber(Urb);

    if (*Function).Flags & (UCX_URB_DEFAULT_PIPE as u8) != 0 {
        (*Transfer).PipeHandle = (*(*Device).m_DefaultPipe).Handle();
        (*Transfer).TransferFlags |= USBD_DEFAULT_PIPE_TRANSFER;
    }

    if ((*Transfer).TransferFlags & USBD_DEFAULT_PIPE_TRANSFER != 0) &&
        (Code == (URB_FUNCTION_CONTROL_TRANSFER as USHORT) || Code == (URB_FUNCTION_CONTROL_TRANSFER_EX as USHORT))
    {
        (*Transfer).PipeHandle = (*(*Device).m_DefaultPipe).Handle();
    }

    /* UrbLink must be unused; the _EX form keeps its Timeout in the same slot */
    if (*Transfer).UrbLink != core::ptr::null_mut() && Code != (URB_FUNCTION_CONTROL_TRANSFER_EX as USHORT) {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    if (*Function).Flags & (UCX_URB_NO_DATA as u8) != 0 {
        (*Transfer).TransferBuffer = core::ptr::null_mut();
        (*Transfer).TransferBufferMDL = core::ptr::null_mut();
        (*Transfer).TransferBufferLength = 0;
    }

    if UcxValidatePipeHandle(Device, (*Transfer).PipeHandle) == 0 {
        return USBD_STATUS_INVALID_PIPE_HANDLE;
    }

    Pipe = UcxPipe::FromHandle((*Transfer).PipeHandle);

    if (*Pipe).Kind == UcxEndpointKind_ZeroBandwidth {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    Error = UcxCheckTransferAgainstPipe(Urb, Pipe);
    if Error != USBD_STATUS_SUCCESS {
        return Error;
    }

    /* A buffer with zero length is accepted, a length with no buffer is not */
    if (*Transfer).TransferBufferLength != 0
        && (*Transfer).TransferBuffer == core::ptr::null_mut()
        && (*Transfer).TransferBufferMDL == core::ptr::null_mut()
    {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    if (*Transfer).TransferBufferLength == 0
        && (*Transfer).TransferBufferMDL != core::ptr::null_mut()
    {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    if (*Pipe).TransferType == UcxTransferType_Control &&
        (((*Transfer).TransferBufferLength > (*Pipe).MaximumTransferSize &&
          !((*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags & UCXHUB_URB_FLAG_ALLOW_LARGE_TRANSFER != 0)) ||
         (*Transfer).TransferBufferLength > UCX_MAX_CONTROL_TRANSFER)
    {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    /* Only fatal under verifier; the HCD copes otherwise */
    if (*Transfer).TransferBufferMDL != core::ptr::null_mut() &&
        UcxChainedMdlMisaligned((*Transfer).TransferBufferMDL, (*Transfer).TransferBufferLength) != 0 &&
        (*(*Device).m_Controller).m_DriverVerifierEnabled != 0
    {
        DPRINT1!("URB %p has an unaligned chained MDL %p\n", Urb, (*Transfer).TransferBufferMDL);
        KeBugCheckEx(0x144, 0x807, (*Transfer).TransferBufferMDL as ULONG_PTR, Urb as ULONG_PTR, 0);
    }

    *TargetPipe = Pipe;
    return USBD_STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxPrepareTransfer(Urb: PURB, Device: *mut UcxUsbDevice, Function: *const UcxUrbFunction, TargetPipe: *mut *mut UcxPipe) -> USBD_STATUS {
    let Transfer: *mut _URB_CONTROL_TRANSFER = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlTransfer);
    let Code: USHORT = (*Urb).__bindgen_anon_1.UrbHeader.Function;
    let Pipe: *mut UcxPipe;
    let Error: USBD_STATUS;

    *TargetPipe = core::ptr::null_mut();

    UcxStampProcessorNumber(Urb);

    if (*Function).Flags & (UCX_URB_DEFAULT_PIPE as u8) != 0 {
        (*Transfer).PipeHandle = (*(*Device).m_DefaultPipe).Handle();
        (*Transfer).TransferFlags |= USBD_DEFAULT_PIPE_TRANSFER;
    }

    if ((*Transfer).TransferFlags & USBD_DEFAULT_PIPE_TRANSFER != 0) &&
        (Code == (URB_FUNCTION_CONTROL_TRANSFER as USHORT) || Code == (URB_FUNCTION_CONTROL_TRANSFER_EX as USHORT))
    {
        (*Transfer).PipeHandle = (*(*Device).m_DefaultPipe).Handle();
    }

    /* UrbLink must be unused; the _EX form keeps its Timeout in the same slot */
    if (*Transfer).UrbLink != core::ptr::null_mut() && Code != (URB_FUNCTION_CONTROL_TRANSFER_EX as USHORT) {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    if (*Function).Flags & (UCX_URB_NO_DATA as u8) != 0 {
        (*Transfer).TransferBuffer = core::ptr::null_mut();
        (*Transfer).TransferBufferMDL = core::ptr::null_mut();
        (*Transfer).TransferBufferLength = 0;
    }

    if UcxValidatePipeHandle(Device, (*Transfer).PipeHandle) == 0 {
        return USBD_STATUS_INVALID_PIPE_HANDLE;
    }

    Pipe = UcxPipe::FromHandle((*Transfer).PipeHandle);

    if (*Pipe).Kind == UcxEndpointKind_ZeroBandwidth {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    Error = UcxCheckTransferAgainstPipe(Urb, Pipe);
    if Error != USBD_STATUS_SUCCESS {
        return Error;
    }

    /* A buffer with zero length is accepted, a length with no buffer is not */
    if (*Transfer).TransferBufferLength != 0
        && (*Transfer).TransferBuffer == core::ptr::null_mut()
        && (*Transfer).TransferBufferMDL == core::ptr::null_mut()
    {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    if (*Transfer).TransferBufferLength == 0
        && (*Transfer).TransferBufferMDL != core::ptr::null_mut()
    {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    if (*Pipe).TransferType == UcxTransferType_Control &&
        (((*Transfer).TransferBufferLength > (*Pipe).MaximumTransferSize &&
          !((*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags & UCXHUB_URB_FLAG_ALLOW_LARGE_TRANSFER != 0)) ||
         (*Transfer).TransferBufferLength > UCX_MAX_CONTROL_TRANSFER)
    {
        return USBD_STATUS_INVALID_PARAMETER;
    }

    /* Only fatal under verifier; the HCD copes otherwise */
    if (*Transfer).TransferBufferMDL != core::ptr::null_mut() &&
        UcxChainedMdlMisaligned((*Transfer).TransferBufferMDL, (*Transfer).TransferBufferLength) != 0 &&
        (*(*Device).m_Controller).m_DriverVerifierEnabled != 0
    {
        DPRINT1!("URB %p has an unaligned chained MDL %p\n", Urb, (*Transfer).TransferBufferMDL);
        KeBugCheckEx(0x144, 0x807, (*Transfer).TransferBufferMDL as ULONG_PTR, Urb as ULONG_PTR, 0);
    }

    *TargetPipe = Pipe;
    return USBD_STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn UcxProcessLegacyUrb(RootHubPdo: WDFDEVICE, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let Function: *const UcxUrbFunction;
    let Device: *mut UcxUsbDevice;
    let mut Pipe: *mut UcxPipe = core::ptr::null_mut();
    let mut Error: USBD_STATUS = 0;
    let mut Code: USHORT;

    /* Short headers are not rejected */
    (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_SUCCESS;
    Code = (*Urb).__bindgen_anon_1.UrbHeader.Function;
    (*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags &= UCX_URB_FLAGS_KEEP_HUB_BITS;

    if (Code as usize) >= ARRAYSIZE!(UcxUrbFunctions) as usize {
        DPRINT1!("URB %p has unknown function 0x%x\n", Urb, Code as core::ffi::c_uint);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_URB_FUNCTION);
    }

    Function = core::ptr::addr_of!(UcxUrbFunctions[Code as usize]);

    if (*Function).Length != 0 && (*Function).Length != (*Urb).__bindgen_anon_1.UrbHeader.Length {
        DPRINT1!("URB %p function 0x%x has length %u, expected %u\n", Urb, Code as core::ffi::c_uint, (*Urb).__bindgen_anon_1.UrbHeader.Length as core::ffi::c_uint, (*Function).Length as core::ffi::c_uint);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    /* The hub fills in its UCXUSBDEVICE */
    if (*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle == core::ptr::null_mut() {
        DPRINT1!("URB %p function 0x%x has no device handle\n", Urb, Code as core::ffi::c_uint);
        return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PARAMETER);
    }

    Device = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);

    if (*Device).m_Disconnected != 0 {
        DPRINT!("URB %p function 0x%x for disconnected device %p\n", Urb, Code, Device);
        return UcxCompleteUrb(Irp, Urb, STATUS_NO_SUCH_DEVICE, USBD_STATUS_DEVICE_GONE);
    }

    if (*Function).Flags & (UCX_URB_TRANSFER as u8) != 0 {
        Error = UcxPrepareTransfer(Urb, Device, Function, &mut Pipe);
        if Error != USBD_STATUS_SUCCESS {
            DPRINT1!("Transfer URB %p function 0x%x on device %p rejected, USBD status 0x%lx\n", Urb, Code as core::ffi::c_uint, Device, Error);
            return UcxCompleteUrb(Irp, Urb, UcxUsbdStatusToNtStatus(Error), Error);
        }
    } else if (*Function).Flags & (UCX_URB_PIPE_REQUEST as u8) != 0 {
        if UcxValidatePipeHandle(Device, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle) == 0 {
            DPRINT1!("Pipe URB %p function 0x%x has invalid pipe %p\n", Urb, Code as core::ffi::c_uint, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle);
            return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_PIPE_HANDLE);
        }

        Pipe = UcxPipe::FromHandle((*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle);

        /* Zero bandwidth pipes are not in the schedule; pipe requests on them just succeed */
        if (*Pipe).Kind == UcxEndpointKind_ZeroBandwidth {
            return UcxCompleteUrb(Irp, Urb, STATUS_SUCCESS, USBD_STATUS_SUCCESS);
        }
    }

    /* Tells the completion routine whether the HCD ever saw it */
    (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_PENDING;

    match (*Function).Handler {
        NotSupported => {
            DPRINT1!("URB %p function 0x%x is not supported\n", Urb, Code as core::ffi::c_uint);
            NT_ASSERT!(FALSE);
            return UcxCompleteUrb(Irp, Urb, STATUS_NOT_SUPPORTED, USBD_STATUS_NOT_SUPPORTED);
        }

        InvalidFunction => {
            DPRINT1!("URB %p has invalid function 0x%x\n", Urb, Code as core::ffi::c_uint);
            return UcxCompleteUrb(Irp, Urb, STATUS_INVALID_PARAMETER, USBD_STATUS_INVALID_URB_FUNCTION);
        }

        AbortPipe => {
            return (*(*Pipe).Endpoint).AbortPipe(Irp, Urb);
        }

        GetCurrentFrame => {
            return UcxHandleGetCurrentFrame(Irp, Urb, Device);
        }

        ControlTransfer => {
            UcxLockTransferBuffer(Urb);
            return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxLegacyTransferCompletion), (Urb).cast(), (*Pipe).Queue);
        }

        BulkOrInterrupt => {
            UcxSetTransferDirection(Urb, Pipe);
            UcxLockTransferBuffer(Urb);
            return UcxForwardIrpToQueue(RootHubPdo, Irp, Some(UcxLegacyTransferCompletion), (Urb).cast(), (*Pipe).Queue);
        }

        Isoch => {
            return UcxHandleIsoch(RootHubPdo, Irp, Urb, (*Pipe).Queue, Pipe);
        }

        _ => {
            return UcxHandleStandardRequest(RootHubPdo, Irp, Urb, (*Pipe).Queue, Function);
        }
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxLegacyTransferCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Urb: PURB = Context as PURB;
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    let mut UsbdStatus: USBD_STATUS = (*Urb).__bindgen_anon_1.UrbHeader.Status;
    let mut Status: NTSTATUS = (*Irp).IoStatus.__bindgen_anon_1.Status;
    let mut Index: ULONG;

    UNREFERENCED_PARAMETER!(DeviceObject);

    /* The byte count lives in the URB only */
    (*Irp).IoStatus.Information = 0;

    if UsbdStatus == USBD_STATUS_PENDING {
        /* The HCD never saw it: purged, canceled while queued or refused */
        DPRINT!("URB %p function 0x%x canceled before reaching the HCD\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function);
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_CANCELED;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;
        (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength = 0;

        if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_ISOCH_TRANSFER as u16) {
            Index = 0;
            while Index < (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.NumberOfPackets {
                (*core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbIsochronousTransfer.IsoPacket[0]).add(Index as usize)).Status = (0xFFFFFFFFu32 as i32);
                Index += 1;
            }
            (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.ErrorCount = 0;
        }

        (*Device).m_TransferFailureCount += 1;
    } else if USBD_SUCCESS!(UsbdStatus) == 0 {
        DPRINT!("URB %p function 0x%x on device %p failed, USBD status 0x%lx\n",
               Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function, Device, UsbdStatus);
        (*Device).m_TransferFailureCount += 1;
        (*Device).ReportNoPingResponseIfPending();
        (*Irp).IoStatus.__bindgen_anon_1.Status = UcxUsbdStatusToNtStatus(UsbdStatus);
    } else if !NT_SUCCESS!(Status) {
        DPRINT1!("URB %p succeeded but its IRP %p failed 0x%lx\n", Urb, Irp, Status);
        NT_ASSERT!(FALSE);
        (*Urb).__bindgen_anon_1.UrbHeader.Status = UcxNtStatusToUsbdStatus(Status);
    }

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    UcxUnlockTransferBuffer(Urb);

    if UcxIsXrbIrp(Irp, Urb) != 0 {
        UcxXrbMarkInactive(Urb);
    }

    return STATUS_CONTINUE_COMPLETION;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxLegacyTransferCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Urb: PURB = Context as PURB;
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle((*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle as UCXUSBDEVICE);
    let mut UsbdStatus: USBD_STATUS = (*Urb).__bindgen_anon_1.UrbHeader.Status;
    let mut Status: NTSTATUS = (*Irp).IoStatus.__bindgen_anon_1.Status;
    let mut Index: ULONG;

    UNREFERENCED_PARAMETER!(DeviceObject);

    /* The byte count lives in the URB only */
    (*Irp).IoStatus.Information = 0;

    if UsbdStatus == USBD_STATUS_PENDING {
        /* The HCD never saw it: purged, canceled while queued or refused */
        DPRINT!("URB %p function 0x%x canceled before reaching the HCD\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function);
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_CANCELED;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;
        (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferBufferLength = 0;

        if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_ISOCH_TRANSFER as u16) {
            Index = 0;
            while Index < (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.NumberOfPackets {
                (*core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbIsochronousTransfer.IsoPacket[0]).add(Index as usize)).Status = (0xFFFFFFFFu32 as i32);
                Index += 1;
            }
            (*Urb).__bindgen_anon_1.UrbIsochronousTransfer.ErrorCount = 0;
        }

        (*Device).m_TransferFailureCount += 1;
    } else if USBD_SUCCESS!(UsbdStatus) == 0 {
        DPRINT!("URB %p function 0x%x on device %p failed, USBD status 0x%lx\n",
               Urb, (*Urb).__bindgen_anon_1.UrbHeader.Function, Device, UsbdStatus);
        (*Device).m_TransferFailureCount += 1;
        (*Device).ReportNoPingResponseIfPending();
        (*Irp).IoStatus.__bindgen_anon_1.Status = UcxUsbdStatusToNtStatus(UsbdStatus);
    } else if !NT_SUCCESS!(Status) {
        DPRINT1!("URB %p succeeded but its IRP %p failed 0x%lx\n", Urb, Irp, Status);
        NT_ASSERT!(FALSE);
        (*Urb).__bindgen_anon_1.UrbHeader.Status = UcxNtStatusToUsbdStatus(Status);
    }

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    UcxUnlockTransferBuffer(Urb);

    if UcxIsXrbIrp(Irp, Urb) != 0 {
        UcxXrbMarkInactive(Urb);
    }

    return STATUS_CONTINUE_COMPLETION;
}

impl UcxUrbFunction {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
