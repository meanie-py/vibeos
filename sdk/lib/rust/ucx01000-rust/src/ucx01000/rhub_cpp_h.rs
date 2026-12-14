use crate::ucx01000::ucxutil_cpp_h::UcxCreateObjectWithTwoContexts;
use crate::prelude::*;
use ntkrnl_sys::ddk::{KeInitializeEvent, _EVENT_TYPE_NotificationEvent, PIRP};
use core::ffi::c_void;












#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubHeldTransferCancel(Request: WDFREQUEST) {
    let State: *mut UcxInterruptQueueState = UcxGetInterruptQueueState(WdfRequestGetIoQueue(Request));

    {
        let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*State).PortChangeLock));

        (*State).HeldTransfer = core::ptr::null_mut();
        (*State).LastTransferCanceled = TRUE;
    }

    DPRINT!("Held status change transfer %p canceled\n", Request);
    WdfRequestComplete(Request, STATUS_CANCELLED);
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubInterruptTransfer(Queue: WDFQUEUE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: u32) {
    let mut State: *mut UcxInterruptQueueState = UcxGetInterruptQueueState(Queue);
    let mut RootHub: *mut UcxRootHub = (*State).RootHub;
    let mut Urb: PURB = UcxRequestArgs__make_0(Request).Arg1 as PURB;
    let mut HoldStatus: NTSTATUS = STATUS_SUCCESS;
    let mut Hold: BOOLEAN;

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);
    UNREFERENCED_PARAMETER!(IoControlCode);

    NT_ASSERT!((*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER as u16));

    {
        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*State).PortChangeLock));

        (*State).LastTransferCanceled = FALSE;

        Hold = ((((*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags & UCXHUB_URB_FLAG_PEND_INTERRUPT_TX) != 0)
            && (*State).PortChangeGeneration == (*State).PortChangeGenerationProcessed) as BOOLEAN;

        if Hold == 0 {
            (*State).PortChangeGenerationProcessed = (*State).PortChangeGeneration;
        } else {
            HoldStatus = WdfRequestMarkCancelableEx(Request, Some(UcxEvtRootHubHeldTransferCancel));
            if NT_SUCCESS!(HoldStatus) {
                (*State).HeldTransfer = Request;
            }
        }
    }

    if !NT_SUCCESS!(HoldStatus) {
        DPRINT1!("Root hub %p could not hold status change transfer %p 0x%lx\n", RootHub, Request, HoldStatus);
        WdfRequestComplete(Request, HoldStatus);
        return;
    }

    if Hold != 0 {
        return;
    }

    if (*(*RootHub).m_Controller).BlockReset() == 0 {
        DPRINT1!("Root hub %p failing status change transfer %p, controller resetting\n", RootHub, Request);
        WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
        return;
    }

    (((*RootHub).m_Config.EvtRootHubInterruptTx).unwrap_unchecked())((*RootHub).m_Handle, Request);
    (*(*RootHub).m_Controller).UnblockReset();
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxClassifyRootHubRequest(
    Config: *const UCX_ROOTHUB_CONFIG,
    Setup: *const USB_DEFAULT_PIPE_SETUP_PACKET,
    Callback: *mut PFN_UCX_ROOTHUB_CONTROL_URB,
) -> BOOLEAN {
    let Recipient: UCHAR = (UCX_RECIPIENT!((*Setup).bmRequestType.B)) as u8;
    let Type: UCHAR = (UCX_REQUEST_TYPE!((*Setup).bmRequestType.B)) as u8;
    let In: BOOLEAN = (UCX_DIRECTION_IN!((*Setup).bmRequestType.B)) as u8;
    let ToDevice: BOOLEAN = (Recipient == (UCX_RECIPIENT_DEVICE as UCHAR)) as BOOLEAN;
    let ToPort: BOOLEAN = (Recipient == (UCX_RECIPIENT_OTHER as UCHAR)) as BOOLEAN;

    *Callback = None;

    if Type == (UCX_TYPE_CLASS as UCHAR) && (ToDevice != 0 || ToPort != 0) {
        match ((*Setup).bRequest) as u32 {
            USB_REQUEST_CLEAR_FEATURE => {
                if In != 0 {
                    // break;
                } else {
                    *Callback = if ToDevice != 0 {
                        (*Config).EvtRootHubClearHubFeature
                    } else {
                        (*Config).EvtRootHubClearPortFeature
                    };
                    return TRUE;
                }
            }

            USB_REQUEST_GET_STATUS => {
                if In == 0 {
                    // break;
                } else {
                    *Callback = if ToDevice != 0 {
                        (*Config).EvtRootHubGetHubStatus
                    } else {
                        (*Config).EvtRootHubGetPortStatus
                    };
                    return TRUE;
                }
            }

            USB_REQUEST_SET_FEATURE => {
                if In != 0 {
                    // break;
                } else {
                    *Callback = if ToDevice != 0 {
                        (*Config).EvtRootHubSetHubFeature
                    } else {
                        (*Config).EvtRootHubSetPortFeature
                    };
                    return TRUE;
                }
            }

            _ => {}
        }
    }

    /* Matched as a standard device request, not the hub class form */
    if Type == (UCX_TYPE_STANDARD as UCHAR)
        && ToDevice != 0
        && In != 0
        && (*Setup).bRequest == (USB_REQUEST_GET_PORT_ERR_COUNT as u8)
    {
        *Callback = (*Config).EvtRootHubGetPortErrorCount;
        return TRUE;
    }

    FALSE
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxClassifyRootHubRequest(
    Config: *const UCX_ROOTHUB_CONFIG,
    Setup: *const USB_DEFAULT_PIPE_SETUP_PACKET,
    Callback: *mut PFN_UCX_ROOTHUB_CONTROL_URB,
) -> BOOLEAN {
    let Recipient: UCHAR = (UCX_RECIPIENT!((*Setup).bmRequestType.B)) as u8;
    let Type: UCHAR = (UCX_REQUEST_TYPE!((*Setup).bmRequestType.B)) as u8;
    let In: BOOLEAN = (UCX_DIRECTION_IN!((*Setup).bmRequestType.B)) as u8;
    let ToDevice: BOOLEAN = (Recipient == (UCX_RECIPIENT_DEVICE as UCHAR)) as BOOLEAN;
    let ToPort: BOOLEAN = (Recipient == (UCX_RECIPIENT_OTHER as UCHAR)) as BOOLEAN;

    *Callback = None;

    if Type == (UCX_TYPE_CLASS as UCHAR) && (ToDevice != 0 || ToPort != 0) {
        match ((*Setup).bRequest) as u32 {
            USB_REQUEST_CLEAR_FEATURE => {
                if In != 0 {
                    // break;
                } else {
                    *Callback = if ToDevice != 0 {
                        (*Config).EvtRootHubClearHubFeature
                    } else {
                        (*Config).EvtRootHubClearPortFeature
                    };
                    return TRUE;
                }
            }

            USB_REQUEST_GET_STATUS => {
                if In == 0 {
                    // break;
                } else {
                    *Callback = if ToDevice != 0 {
                        (*Config).EvtRootHubGetHubStatus
                    } else {
                        (*Config).EvtRootHubGetPortStatus
                    };
                    return TRUE;
                }
            }

            USB_REQUEST_SET_FEATURE => {
                if In != 0 {
                    // break;
                } else {
                    *Callback = if ToDevice != 0 {
                        (*Config).EvtRootHubSetHubFeature
                    } else {
                        (*Config).EvtRootHubSetPortFeature
                    };
                    return TRUE;
                }
            }

            _ => {}
        }
    }

    /* Matched as a standard device request, not the hub class form */
    if Type == (UCX_TYPE_STANDARD as UCHAR)
        && ToDevice != 0
        && In != 0
        && (*Setup).bRequest == (USB_REQUEST_GET_PORT_ERR_COUNT as u8)
    {
        *Callback = (*Config).EvtRootHubGetPortErrorCount;
        return TRUE;
    }

    FALSE
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtRootHubControlTransfer(Queue: WDFQUEUE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: u32) {
    let mut RootHub: *mut UcxRootHub = (*UcxGetControlQueueContext(Queue)).RootHub;
    let Urb: PURB = (UcxRequestArgs__make_0(Request)).Arg1 as PURB;
    let mut Setup: PUSB_DEFAULT_PIPE_SETUP_PACKET = core::ptr::null_mut();
    let mut Callback: PFN_UCX_ROOTHUB_CONTROL_URB = core::mem::zeroed();

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);
    UNREFERENCED_PARAMETER!(IoControlCode);

    if (*(*RootHub).m_Controller).BlockReset() == 0
    {
        DPRINT1!("Root hub %p failing control transfer %p, controller resetting\n", RootHub, Request);
        WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
        return;
    }

    /* Same offset in the plain and the _EX control transfer URBs */
    Setup = ((*Urb).__bindgen_anon_1.UrbControlTransfer.SetupPacket).as_mut_ptr() as PUSB_DEFAULT_PIPE_SETUP_PACKET;

    /* A recognized hub request with no callback is not offered to EvtRootHubControlUrb */
    if UcxClassifyRootHubRequest(core::ptr::addr_of_mut!((*RootHub).m_Config), Setup, core::ptr::addr_of_mut!(Callback)) == 0
    {
        Callback = (*RootHub).m_Config.EvtRootHubControlUrb;
    }

    if (Callback).map_or(0, |f| f as usize) as usize != 0
    {
        (Callback.unwrap_unchecked())((*RootHub).m_Handle, Request);
    }

    (*(*RootHub).m_Controller).UnblockReset();

    if (Callback).map_or(0, |f| f as usize) as usize == 0
    {
        DPRINT1!("Root hub %p has no callback for request 0x%x type 0x%x\n",
                RootHub, (*Setup).bRequest as core::ffi::c_uint, (*Setup).bmRequestType.B as core::ffi::c_uint);
        NT_ASSERT!(FALSE);
        WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
    }
}

impl UcxRootHub {
    pub unsafe fn Create(Controller: UCXCONTROLLER, Config: PUCX_ROOTHUB_CONFIG, Attributes: PWDF_OBJECT_ATTRIBUTES, RootHub: *mut UCXROOTHUB) -> NTSTATUS {
        let mut UcxAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut DeviceAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut ControllerContext: *mut UcxController = UcxController::FromHandle(Controller);
        let mut Context: *mut UcxRootHub;
        let mut DeviceContext: PVOID = core::ptr::null_mut();
        let mut Object: WDFOBJECT = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        PAGED_CODE!();

        *RootHub = core::ptr::null_mut();

        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(UcxAttributes), UcxRootHub);
        UcxAttributes.EvtCleanupCallback = Some(UcxRootHub::EvtCleanup);

        if !Attributes.is_null() {
            (*Attributes).ParentObject = Controller as _;
        } else {
            UcxAttributes.ParentObject = Controller as _;
        }

        Status = UcxCreateObjectWithTwoContexts(
            if !Attributes.is_null() { Attributes } else { core::ptr::addr_of_mut!(UcxAttributes) },
            if !Attributes.is_null() { core::ptr::addr_of_mut!(UcxAttributes) } else { core::ptr::null_mut() },
            core::ptr::addr_of_mut!(Object),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Root hub object create failed 0x%lx\n", Status);
            return Status;
        }

        Context = UcxRootHub__new_in_0(UcxGetRootHubContext(Object) as *mut UcxRootHub);
        (*Context).m_Handle = Object as UCXROOTHUB;

        /* The same handle doubles as the root hub's UCXUSBDEVICE */
        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(DeviceAttributes), UcxUsbDevice);
        Status = WdfObjectAllocateContext(Object, core::ptr::addr_of_mut!(DeviceAttributes), core::ptr::addr_of_mut!(DeviceContext));
        if NT_SUCCESS!(Status) {
            (*Context).m_Device = UcxUsbDevice__new_in_0(DeviceContext as *mut UcxUsbDevice);
            Status = (*Context).Initialize(ControllerContext, Config);
        } else {
            DPRINT1!("Root hub device context allocation failed 0x%lx\n", Status);
        }

        if !NT_SUCCESS!(Status) {
            WdfObjectDelete(Object);
            return Status;
        }

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*ControllerContext).m_TopologyLock));

            (*ControllerContext).m_RootHub = Context;
            (*ControllerContext).m_ChildDeviceCount = 1;
        }

        *RootHub = (*Context).m_Handle;
        DPRINT!("Root hub %p created for controller %p\n", Context, ControllerContext);
        return STATUS_SUCCESS;
    }
    pub unsafe fn PortChanged(&mut self) {
        let this_: *mut Self = self;
        let State: *mut UcxInterruptQueueState = (*this_).m_InterruptState;
        let mut Release: WDFREQUEST = core::ptr::null_mut();
        let mut IndicateWake: BOOLEAN = 0;

        DPRINT!("Root hub %p port change\n", this_);

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*State).PortChangeLock));

            (*State).PortChangeGeneration = (*State).PortChangeGeneration.wrapping_add(1);

            /* If the cancel routine already owns the held transfer, it completes it */
            if !(*State).HeldTransfer.is_null() &&
                NT_SUCCESS!(WdfRequestUnmarkCancelable((*State).HeldTransfer)) != false
            {
                Release = (*State).HeldTransfer;
                (*State).HeldTransfer = core::ptr::null_mut();
                (*State).PortChangeGenerationProcessed = (*State).PortChangeGeneration;
            }

            IndicateWake = (*State).IndicateWakeEnabled;
            if IndicateWake != 0 {
                KeClearEvent(core::ptr::addr_of_mut!((*State).NoIndicateWakeInProgress));
            }
        }

        if IndicateWake != 0 {
            /* Raised so a D0 IRP the wake triggers never runs inline on this thread */
            {
                let mut Raise: DispatchLevelGuard = DispatchLevelGuard__make_0();

                WdfDeviceIndicateWakeStatus((*this_).m_Pdo, STATUS_SUCCESS);
            }
            KeSetEvent(core::ptr::addr_of_mut!((*State).NoIndicateWakeInProgress), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
        }

        if Release.is_null() {
            return;
        }

        if (*(*this_).m_Controller).BlockReset() == 0 {
            DPRINT1!("Root hub %p failing held status change transfer %p, controller resetting\n", this_, Release);
            WdfRequestComplete(Release, STATUS_NO_SUCH_DEVICE);
            return;
        }

        (((*this_).m_Config.EvtRootHubInterruptTx).unwrap_unchecked())((*this_).m_Handle, Release);
        (*(*this_).m_Controller).UnblockReset();
    }
    pub unsafe fn FromHandle(Handle: UCXROOTHUB) -> *mut UcxRootHub {
        UcxGetRootHubContext(Handle)
    }
    pub unsafe fn FailIo(&mut self) {
        let this_: *mut Self = self;
        DPRINT!("Root hub %p failing I/O for controller reset\n", this_);
        WdfIoQueuePurge((*this_).m_InterruptQueue, None, core::ptr::null_mut());
        WdfIoQueuePurge((*this_).m_ControlQueue, None, core::ptr::null_mut());
    }
    pub unsafe fn ResumeIo(&mut self) {
        let this_: *mut Self = self;
        {
            #[allow(unused_variables)]
            let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(
                (*(*this_).m_InterruptState).PortChangeLock
            ));

            /* The next status change transfer goes to the HCD even if flagged */
            (*(*this_).m_InterruptState).PortChangeGeneration += 1;
        }

        DPRINT!("Root hub %p resuming I/O\n", this_);
        WdfIoQueueStart((*this_).m_InterruptQueue);
        WdfIoQueueStart((*this_).m_ControlQueue);
    }
    pub unsafe fn FinishPortResetRequest(&mut self, Succeeded: BOOLEAN) {
        let this_: *mut Self = self;
        let Irp: PIRP = (*this_).m_PendingAsyncReset;
        let mut Flags: PUCXHUB_RESET_FLAGS;

        (*this_).m_PendingAsyncReset = core::ptr::null_mut();

        Flags = (*IoGetCurrentIrpStackLocation(Irp)).Parameters.Others.Argument1 as PUCXHUB_RESET_FLAGS;
        (*Flags).AsUlong = 0;

        if InterlockedExchange(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_DeviceContextsLost), 0) != 0 {
            (*Flags).set_HostContextLost((1) as _);
        }

        (*(*this_).m_Controller).m_RootHubResetSeen = 0;

        if Succeeded == 0 {
            DPRINT1!("Root hub %p async reset IRP %p failed\n", this_, Irp);
        }

        (*Irp).IoStatus.__bindgen_anon_1.Status = if Succeeded != 0 { STATUS_SUCCESS } else { STATUS_NO_SUCH_DEVICE };
        (*Irp).IoStatus.Information = 0;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    }
    pub unsafe fn DispatchGetInfo(&mut self, Request: WDFREQUEST, Info: PUCXHUB_ROOTHUB_INFO) {
        let this_: *mut Self = self;
        /* The HCD only knows ROOTHUB_INFO; the completion routine restores the size */
        (*Info).Info.Size = core::mem::size_of::<ROOTHUB_INFO>() as _;
        (*Info).InterruptPipe = (*(*this_).m_InterruptEndpoint).m_Pipe.Handle();

        DPRINT!("Root hub %p GetInfo request %p to HCD\n", this_, Request);
        (((*this_).m_Config.EvtRootHubGetInfo).unwrap_unchecked())((*this_).m_Handle, Request);
    }
    pub unsafe fn ReferenceSymbolicName(&mut self, Name: *mut WDFSTRING) -> NTSTATUS {
        let this_: *mut Self = self;
        let Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_PdoInfoLock));

        if (*this_).m_PdoStarted == 0 || (*this_).m_SymbolicName.is_null() {
            *Name = core::ptr::null_mut();
            return STATUS_UNSUCCESSFUL;
        }

        WdfObjectReferenceWithTag(((*this_).m_SymbolicName).cast(), UCX_POOL_TAG as *mut core::ffi::c_void);
        *Name = (*this_).m_SymbolicName;
        return STATUS_SUCCESS;
    }
    pub unsafe fn Initialize(&mut self, Controller: *mut UcxController, Config: PUCX_ROOTHUB_CONFIG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;

        (*this_).m_Controller = Controller;
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*this_).m_PdoInfoLock));

        /* The HCD's size is trusted only as far as the structure we know */
        RtlZeroMemory!(core::ptr::addr_of_mut!((*this_).m_Config) as *mut core::ffi::c_void, core::mem::size_of::<UCX_ROOTHUB_CONFIG>());
        RtlCopyMemory!(core::ptr::addr_of_mut!((*this_).m_Config) as *mut core::ffi::c_void, Config as *const core::ffi::c_void, min((*Config).Size, core::mem::size_of::<UCX_ROOTHUB_CONFIG>() as ULONG) as usize);

        /* Speed is set first so the endpoints get the SuperSpeed transfer limits */
        (*(*this_).m_Device).InitializeAsRootHub((*this_).m_Handle, Controller);

        Status = (*this_).CreateEndpoint(FALSE);
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = (*this_).CreateEndpoint(TRUE);
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        return (*this_).CreatePdo();
    }
    pub unsafe fn CreateEndpoint(&mut self, Interrupt: BOOLEAN) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Policy: WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY = core::mem::zeroed();
        let mut QueueAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut QueueConfig: WDF_IO_QUEUE_CONFIG = core::mem::zeroed();
        let mut Init: UcxEndpointInit = core::mem::zeroed();
        let mut InitPointer: PUCXENDPOINT_INIT = core::ptr::addr_of_mut!(Init);
        let mut EndpointHandle: UCXENDPOINT = core::mem::zeroed();
        let mut Queue: WDFQUEUE = core::mem::zeroed();
        let mut Status: NTSTATUS;

        if Interrupt != 0 {
            WDF_IO_QUEUE_CONFIG_INIT(core::ptr::addr_of_mut!(QueueConfig), ((WdfIoQueueDispatchSequential) as i32) as u32);
            (*core::ptr::addr_of_mut!(QueueConfig)).EvtIoInternalDeviceControl = Some(UcxEvtRootHubInterruptTransfer);
            WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(QueueAttributes), UcxInterruptQueueState);
        } else {
            WDF_IO_QUEUE_CONFIG_INIT(core::ptr::addr_of_mut!(QueueConfig), ((WdfIoQueueDispatchParallel) as i32) as u32);
            (*core::ptr::addr_of_mut!(QueueConfig)).Settings.Parallel.as_mut().NumberOfPresentedRequests =
                (*this_).m_Config.NumberOfPresentedControlUrbCallbacks;
            (*core::ptr::addr_of_mut!(QueueConfig)).EvtIoInternalDeviceControl = Some(UcxEvtRootHubControlTransfer);
            WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(QueueAttributes), UcxControlQueueContext);
        }
        (*core::ptr::addr_of_mut!(QueueAttributes)).ParentObject = ((*this_).m_Handle).cast();

        Status = WdfIoQueueCreate(
            (*(*this_).m_Controller).m_Fdo,
            core::ptr::addr_of_mut!(QueueConfig),
            core::ptr::addr_of_mut!(QueueAttributes),
            core::ptr::addr_of_mut!(Queue),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub %s queue create failed 0x%lx\n\0".as_ptr() as *const i8,
                (if Interrupt != 0 { b"interrupt\0".as_ptr() as *const i8 } else { b"control\0".as_ptr() as *const i8 }),
                Status,
            );
            return Status;
        }

        WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_DEFAULT_INIT(core::ptr::addr_of_mut!(Policy), 1);
        Status = WdfIoQueueAssignForwardProgressPolicy(Queue, core::ptr::addr_of_mut!(Policy));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub %s queue forward progress setup failed 0x%lx\n\0".as_ptr() as *const i8,
                (if Interrupt != 0 { b"interrupt\0".as_ptr() as *const i8 } else { b"control\0".as_ptr() as *const i8 }),
                Status,
            );
            return Status;
        }

        RtlZeroMemory!(core::ptr::addr_of_mut!(Init) as *mut u8, core::mem::size_of::<UcxEndpointInit>());
        (*core::ptr::addr_of_mut!(Init)).Kind = if Interrupt != 0 { UcxEndpointKind_Generic } else { UcxEndpointKind_Default };
        (*core::ptr::addr_of_mut!(Init)).TransferType = if Interrupt != 0 { UcxTransferType_Interrupt } else { UcxTransferType_Control };
        (*core::ptr::addr_of_mut!(Init)).Device = (*this_).m_Handle as UCXUSBDEVICE;
        (*core::ptr::addr_of_mut!(Init)).CreateMachine = FALSE;

        Status = UcxEndpoint::Create(
            (*this_).m_Handle as UCXUSBDEVICE,
            core::ptr::addr_of_mut!(InitPointer),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(EndpointHandle),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub %s endpoint create failed 0x%lx\n\0".as_ptr() as *const i8,
                (if Interrupt != 0 { b"interrupt\0".as_ptr() as *const i8 } else { b"control\0".as_ptr() as *const i8 }),
                Status,
            );
            return Status;
        }

        (*UcxEndpoint::FromHandle(EndpointHandle)).SetWdfIoQueue(Queue);

        if Interrupt != 0 {
            let mut State: *mut UcxInterruptQueueState = UcxGetInterruptQueueState(Queue);

            KeInitializeSpinLock(core::ptr::addr_of_mut!((*State).PortChangeLock));

            /* Different start values, so the very first transfer always reaches the HCD */
            (*State).PortChangeGeneration = 1;
            (*State).PortChangeGenerationProcessed = 0;
            KeInitializeEvent(
                core::ptr::addr_of_mut!((*State).NoIndicateWakeInProgress),
                _EVENT_TYPE_NotificationEvent,
                TRUE,
            );
            (*State).RootHub = this_;

            (*this_).m_InterruptQueue = Queue;
            (*this_).m_InterruptState = State;
            (*this_).m_InterruptEndpoint = UcxEndpoint::FromHandle(EndpointHandle);
            DPRINT!(
                b"Root hub %p interrupt endpoint %p\n\0".as_ptr() as *const i8,
                this_,
                (*this_).m_InterruptEndpoint,
            );
        } else {
            (*UcxGetControlQueueContext(Queue)).RootHub = this_;

            (*this_).m_ControlQueue = Queue;
            (*this_).m_ControlEndpoint = UcxEndpoint::FromHandle(EndpointHandle);
            DPRINT!(
                b"Root hub %p control endpoint %p\n\0".as_ptr() as *const i8,
                this_,
                (*this_).m_ControlEndpoint,
            );
        }

        return STATUS_SUCCESS;
    }
    pub unsafe extern "system" fn EvtCleanup(Object: WDFOBJECT) {
        let RootHub: *mut UcxRootHub = UcxGetRootHubContext(Object);
        let Controller: *mut UcxController = (*RootHub).m_Controller;

        if Controller.is_null() {
            return;
        }

        let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Controller).m_TopologyLock));

        (*Controller).m_RootHub = core::ptr::null_mut();
        (*Controller).m_ChildDeviceCount = (*Controller).m_ChildDeviceCount.wrapping_sub(1);
    }
}
