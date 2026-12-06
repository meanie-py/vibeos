use crate::ucx01000::ucxutil_h_h::UcxClearListEntry;
use crate::ucx01000::clientxrb_cpp_h::UcxCompleteHeldUrbIrp;
use crate::ucx01000::clientxrb_cpp_h::UcxCompleteUrbAtDispatch;
use crate::ucx01000::ucxutil_cpp_h::UcxCreateObjectWithTwoContexts;
use crate::ucx01000::ucxutil_h_h::UcxIsListEntryLinked;
use crate::ucx01000::ucxutil_h_h::UcxVerifierBreak;
use crate::prelude::*;
use ntkrnl_sys::ddk::{IoCsqRemoveIrp, PIRP};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static UcxMaxTransferTable: [[u32; 5]; 4] = [
    [0, 4096, 4194304, 0, 4194304],
    [0, 4096, 4194304, 0, 4194304],
    [0, 65536, 4194304, 0, 4194304],
    [0, 65536, 33554432, 0, 4194304],
];













































#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxSpeedRow(Speed: USB_DEVICE_SPEED) -> u32 {
    return if (Speed as u32) > (UsbSuperSpeed as u32) { (UsbSuperSpeed as u32) } else { (Speed as u32) };
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxSpeedRow(Speed: USB_DEVICE_SPEED) -> u32 {
    return if (Speed as u32) > (UsbSuperSpeed as u32) { (UsbSuperSpeed as u32) } else { (Speed as u32) };
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxIsSlowSpeed(Speed: USB_DEVICE_SPEED) -> BOOLEAN {
    return (Speed == UsbLowSpeed || Speed == UsbFullSpeed) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxIsSlowSpeed(Speed: USB_DEVICE_SPEED) -> BOOLEAN {
    return (Speed == UsbLowSpeed || Speed == UsbFullSpeed) as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn UcxComputeMaxTransferSize(
    Speed: USB_DEVICE_SPEED,
    BcdUsb: USHORT,
    Init: *const UcxEndpointInit,
) -> ULONG {
    let Row: ULONG = UcxSpeedRow(Speed);
    let mut MaxPacket: USHORT;
    let mut PacketBytes: ULONG;

    if (*Init).TransferType != UcxTransferType_Isochronous {
        if (*Init).TransferType == UcxTransferType_Control
            && UcxIsSlowSpeed(Speed) != 0
            && UcxDriver.Allow64KLowOrFullSpeedControl != 0
        {
            return UCX_KB!(64);
        }

        return UcxMaxTransferTable[Row as usize][(*Init).TransferType as usize];
    }

    if Row == (UsbSuperSpeed as ULONG) {
        if (*Init).Companion.bmAttributes.Isochronous.SspCompanion() != 0 {
            return 1024 * (*Init).IsochCompanion.dwBytesPerInterval;
        }

        return (1024 * (*Init).Companion.wBytesPerInterval) as ULONG;
    }

    /* Before USB 2.5 the top bits carry the additional transactions per microframe */
    MaxPacket = (*Init).Descriptor.wMaxPacketSize;
    if BcdUsb < 0x0250 {
        PacketBytes = ((MaxPacket as ULONG) & (0x7FF as ULONG))
            * ((((MaxPacket as ULONG) >> 11) & (0x3 as ULONG))
                + (1 as ULONG));
    } else {
        PacketBytes = MaxPacket as ULONG;
    }

    return (if Row == (UsbHighSpeed as ULONG) {
        1024
    } else {
        256
    }) * PacketBytes;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUntrackEndpoint(Endpoint: *mut UcxEndpoint) {
    let Device: *mut UcxUsbDevice = (*Endpoint).m_Device;

    if (*Device).m_StalePipeIoAllowed == 0 {
        return;
    }

    let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_TrackingLock));

    if UcxIsListEntryLinked(core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink)) != 0 {
        RemoveEntryList(core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink));
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUntrackEndpoint(Endpoint: *mut UcxEndpoint) {
    let Device: *mut UcxUsbDevice = (*Endpoint).m_Device;

    if (*Device).m_StalePipeIoAllowed == 0 {
        return;
    }

    let Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_TrackingLock));

    if UcxIsListEntryLinked(core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink)) != 0 {
        RemoveEntryList(core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*Endpoint).m_TrackingLink));
    }
}

impl EndpointMachine {
    pub unsafe fn ReferenceEndpoint(&mut self) {
        let this_: *mut Self = self;
        WdfObjectReference(((*(*this_).m_Endpoint).m_Handle).cast());
    }
    pub unsafe fn DereferenceEndpoint(&mut self) {
        let this_: *mut Self = self;
        WdfObjectDereference(((*(*this_).m_Endpoint).m_Handle).cast());
    }
    pub unsafe fn StartEndpoint(&mut self) {
        let this_: *mut Self = self;
        ((*(*this_).m_Endpoint).m_Callbacks.Start.unwrap_unchecked())(
            (*(*(*this_).m_Endpoint).m_Controller).m_Handle,
            (*(*this_).m_Endpoint).m_Handle,
        );
    }
    pub unsafe fn PurgeEndpoint(&mut self) {
        let this_: *mut Self = self;
        ((*(*this_).m_Endpoint).m_Callbacks.Purge.unwrap_unchecked())((*(*(*this_).m_Endpoint).m_Controller).m_Handle, (*(*this_).m_Endpoint).m_Handle);
    }
    pub unsafe fn AbortEndpoint(&mut self) {
        let this_: *mut Self = self;
        ((*(*this_).m_Endpoint).m_Callbacks.Abort.unwrap_unchecked())((*(*(*this_).m_Endpoint).m_Controller).m_Handle, (*(*this_).m_Endpoint).m_Handle);
    }
    pub unsafe fn ForwardResetRequest(&mut self) {
        let this_: *mut Self = self;
        let Request: WDFREQUEST = (*(*this_).m_Endpoint).TakePending() as WDFREQUEST;

        (((*(*this_).m_Endpoint).m_Callbacks.Reset).unwrap_unchecked())((*(*(*this_).m_Endpoint).m_Controller).m_Handle, (*(*this_).m_Endpoint).m_Handle, Request);
    }
    pub unsafe fn FailResetRequest(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Endpoint %p reset failed, device is gone or reset\n", (*(*this_).m_Endpoint).m_Handle);
        WdfRequestComplete((*(*this_).m_Endpoint).TakePending() as WDFREQUEST, STATUS_NO_SUCH_DEVICE);
    }
    pub unsafe fn FinishEndpointResetRequest(&mut self) {
        let this_: *mut Self = self;
        IoCompleteRequest((*(*this_).m_Endpoint).TakePending() as PIRP, (IO_NO_INCREMENT as i8));
    }
    pub unsafe fn ForwardStreamsEnableRequest(&mut self) {
        let this_: *mut Self = self;
        let Request: WDFREQUEST = (*(*this_).m_Endpoint).TakePending() as WDFREQUEST;

        (((*(*this_).m_Endpoint).m_Callbacks.StaticStreamsEnable).unwrap_unchecked())(
            (*(*this_).m_Endpoint).m_Handle,
            (*(*(*this_).m_Endpoint).m_Streams).m_Handle,
            Request,
        );
    }
    pub unsafe fn RejectStreamsEnableRequest(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Endpoint %p static streams enable rejected in this state\n", (*(*this_).m_Endpoint).m_Handle);
        WdfRequestComplete((*(*this_).m_Endpoint).TakePending() as WDFREQUEST, STATUS_INVALID_DEVICE_STATE);
    }
    pub unsafe fn FinishStreamsOpenRequest(&mut self, ForceFailure: BOOLEAN) {
        let this_: *mut Self = self;
        let Irp: PIRP = (*(*this_).m_Endpoint).TakePending() as PIRP;

        if ForceFailure != 0 {
            DPRINT1!("Endpoint %p static streams open failed by endpoint state\n", (*(*this_).m_Endpoint).m_Handle);
            InterlockedDecrement(core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_StreamsOpenCount));
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INVALID_DEVICE_STATE;
            (*Irp).IoStatus.Information = 0;
        } else if !NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
            InterlockedDecrement(core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_StreamsOpenCount));
        }

        UcxCompleteHeldUrbIrp(Irp);
    }
    pub unsafe fn ForwardStreamsDisableRequest(&mut self) {
        let this_: *mut Self = self;
        let Request: WDFREQUEST = (*(*this_).m_Endpoint).TakePending() as WDFREQUEST;

        (((*(*this_).m_Endpoint).m_Callbacks.StaticStreamsDisable).unwrap_unchecked())((*(*this_).m_Endpoint).m_Handle, (*(*(*this_).m_Endpoint).m_Streams).m_Handle, Request);
    }
    pub unsafe fn ParkStreamsDisableRequest(&mut self) {
        let this_: *mut Self = self;
        let Request: WDFREQUEST = (*(*this_).m_Endpoint).TakePending() as WDFREQUEST;
        let Status: NTSTATUS;

        Status = WdfRequestForwardToIoQueue(Request, (*(*(*this_).m_Endpoint).m_Controller).m_PendDuringResetQueue);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Endpoint %p could not park streams close %p 0x%lx\n", (*(*this_).m_Endpoint).m_Handle, Request, Status);
        }
    }
    pub unsafe fn FinishStreamsCloseRequest(&mut self) {
        let this_: *mut Self = self;
        let Irp: PIRP = (*(*this_).m_Endpoint).TakePending() as PIRP;
        let mut Streams: *mut UcxStaticStreams;

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!(
                (*(*(*this_).m_Endpoint).m_Controller).m_TopologyLock
            ));

            Streams = (*(*this_).m_Endpoint).m_Streams;
            (*(*this_).m_Endpoint).m_Streams = core::ptr::null_mut();
        }

        if Streams != core::ptr::null_mut() {
            WdfObjectDelete(((*Streams).m_Handle).cast());
        }

        InterlockedDecrement(core::ptr::addr_of_mut!(
            (*(*this_).m_Endpoint).m_StreamsOpenCount
        ));
        UcxCompleteHeldUrbIrp(Irp);
    }
    pub unsafe fn CompleteAbortUrb(&mut self) {
        let this_: *mut Self = self;
        let Irp: PIRP = IoCsqRemoveIrp(
            core::ptr::addr_of_mut!((*(*(*this_).m_Endpoint).m_Controller).m_AbortPipeCsq),
            core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_AbortCsqContext),
        );
        let Urb: PURB;

        if Irp.is_null() {
            return;
        }

        Urb = (*IoGetCurrentIrpStackLocation(Irp)).Parameters.Others.Argument1 as PURB;
        UcxCompleteUrbAtDispatch(Irp, Urb, STATUS_SUCCESS, USBD_STATUS_SUCCESS);
    }
    pub unsafe fn CompleteHubOperation(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Endpoint).m_Device).CompleteHubOperation();
    }
    pub unsafe fn CompleteTreePurge(&mut self) {
        let this_: *mut Self = self;
        let mut Controller: *mut UcxController = (*(*this_).m_Endpoint).m_Controller;

        if InterlockedDecrement(core::ptr::addr_of_mut!((*Controller).m_PendingTreePurgeEndpoints)) != 0 {
            return;
        }

        WdfRequestComplete((*Controller).m_PendingTreePurge, STATUS_SUCCESS);
        (*Controller).m_PendingTreePurge = core::ptr::null_mut();
        WdfIoQueueStart((*Controller).m_TreePurgeQueue);
    }
    pub unsafe fn AckControllerReset(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Endpoint).m_Controller).PrepareForResetOperationDone();
    }
    pub unsafe fn DeleteEndpoint(&mut self) {
        let this_: *mut Self = self;
        let Controller: *mut UcxController = (*(*this_).m_Endpoint).m_Controller;
        let Handle: UCXENDPOINT = (*(*this_).m_Endpoint).m_Handle;

        DPRINT!("Endpoint %p deleted\n", Handle);

        UcxUntrackEndpoint((*this_).m_Endpoint);

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Controller).m_TopologyLock));

            (*Controller).m_ChildEndpointCount -= 1;
            RemoveEntryList(core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_DeviceLink));
            UcxClearListEntry(core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_DeviceLink));
        }

        WdfObjectDelete((Handle).cast());
        WdfObjectDereference((Handle).cast());
    }
    pub unsafe fn ParkAsStale(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Device: *mut UcxUsbDevice = (*(*this_).m_Endpoint).m_Device;
        let mut Controller: *mut UcxController = (*(*this_).m_Endpoint).m_Controller;
        let mut Replaced: *mut UcxEndpoint = core::ptr::null_mut();
        let mut Candidate: *mut UcxEndpoint;
        let mut Entry: PLIST_ENTRY;
        let mut Parked: BOOLEAN;

        UcxUntrackEndpoint((*this_).m_Endpoint);

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Controller).m_TopologyLock));

            Entry = (*Device).m_StaleEndpointList.Flink;
            while Entry != core::ptr::addr_of_mut!((*Device).m_StaleEndpointList) {
                Candidate = (Entry as *mut u8).sub(core::mem::offset_of!(UcxEndpoint, m_DeviceLink)) as *mut UcxEndpoint;

                if (*Candidate).m_Descriptor.bEndpointAddress == (*(*this_).m_Endpoint).m_Descriptor.bEndpointAddress {
                    RemoveEntryList(Entry);
                    UcxClearListEntry(Entry);
                    Replaced = Candidate;
                    break;
                }
                Entry = (*Entry).Flink;
            }

            (*Controller).m_ChildEndpointCount = (*Controller).m_ChildEndpointCount.wrapping_sub(1);
            RemoveEntryList(core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_DeviceLink));
            UcxClearListEntry(core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_DeviceLink));
            (*(*this_).m_Endpoint).m_Pipe.Self_ = core::ptr::null_mut();

            Parked = ((*Device).m_PendingDelete == 0) as BOOLEAN;
            if Parked != 0 {
                InsertTailList(core::ptr::addr_of_mut!((*Device).m_StaleEndpointList), core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_DeviceLink));
            }
        }

        if Replaced != core::ptr::null_mut() {
            (*Replaced).Post(EpEvent_StaleReplaced);
        }

        DPRINT!("Endpoint %p parked as stale %u, replaced %p\n", (*(*this_).m_Endpoint).m_Handle, Parked, Replaced);

        return Parked;
    }
    pub unsafe fn DeleteStaleEndpoint(&mut self) {
        let this_: *mut Self = self;
        let Handle: UCXENDPOINT = (*(*this_).m_Endpoint).m_Handle;

        DPRINT!("Stale endpoint %p deleted\n", Handle);

        WdfObjectDelete((Handle).cast());
        WdfObjectDereference((Handle).cast());
    }
    pub unsafe fn DeviceAllowsStart(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Endpoint).m_Device).AllowsEndpointStart();
    }
    pub unsafe fn DeviceDeprogrammed(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Endpoint).m_Device).m_DeprogrammedByControllerReset;
    }
    pub unsafe fn DeviceDisconnected(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Endpoint).m_Device).m_Disconnected;
    }
    pub unsafe fn ClientHoldsHandle(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*this_).m_Endpoint).m_ClientHoldsHandle;
    }
}

impl UcxEndpoint {
    pub unsafe fn Create(UsbDevice: UCXUSBDEVICE, EndpointInit: *mut PUCXENDPOINT_INIT, Attributes: PWDF_OBJECT_ATTRIBUTES, Endpoint: *mut UCXENDPOINT) -> NTSTATUS {
        let mut Init: *mut UcxEndpointInit = *EndpointInit;
        let mut Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(UsbDevice);
        let mut Primary: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Context: *mut UcxEndpoint = core::ptr::null_mut();
        let mut Object: WDFOBJECT = core::ptr::null_mut();
        let mut Status: NTSTATUS = STATUS_SUCCESS;

        *Endpoint = core::ptr::null_mut();

        /* Parented to the init block's device, referenced through the parameter */
        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Primary), UcxEndpoint);
        Primary.ParentObject = ((*Init).Device).cast();
        Primary.EvtDestroyCallback = Some(UcxEndpoint::EvtDestroy);

        Status = UcxCreateObjectWithTwoContexts(core::ptr::addr_of_mut!(Primary), Attributes, core::ptr::addr_of_mut!(Object));
        if !NT_SUCCESS!(Status)
        {
            DPRINT1!(b"Endpoint object create failed for UsbDevice %p 0x%lx\n\0".as_ptr() as *const i8, UsbDevice, Status);
            return Status;
        }

        WdfObjectReference((UsbDevice).cast());

        Context = UcxEndpoint__new_in_0(UcxGetEndpointContext(Object) as *mut UcxEndpoint);
        (*Context).m_Handle = Object as UCXENDPOINT;
        (*Context).Initialize(Device, Init);

        if (*Init).CreateMachine != 0
        {
            (*Context).m_Machine.Initialize(Context);
            (*Context).m_HasMachine = TRUE;

            /* Creation reference, dropped by the machine once it deletes the object */
            WdfObjectReference(Object);
        }

        /* Recorded before the disconnect check, so a failure leaves them behind */
        if (*Init).Kind == UcxEndpointKind_Default
        {
            NT_ASSERT!((*Device).m_DefaultEndpoint == core::ptr::null_mut());
            (*Device).m_DefaultEndpoint = Context;
            (*Device).m_DefaultPipe = core::ptr::addr_of_mut!((*Context).m_Pipe);
        }

        {
            let mut Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*(*Context).m_Controller).m_TopologyLock));

            if (*Device).m_Disconnected != 0
            {
                Status = STATUS_DEVICE_NOT_CONNECTED;
            }
            else
            {
                InsertHeadList(core::ptr::addr_of_mut!((*Device).m_EndpointList), core::ptr::addr_of_mut!((*Context).m_DeviceLink));
                (*(*Context).m_Controller).m_ChildEndpointCount += 1;
            }
        }

        if !NT_SUCCESS!(Status)
        {
            DPRINT1!(b"Endpoint %p not created, UsbDevice %p is disconnected\n\0".as_ptr() as *const i8, Object, UsbDevice);

            if (*Context).m_HasMachine != 0
            {
                WdfObjectDereference(Object);
            }

            WdfObjectDelete(Object);
            return Status;
        }

        /* Tracking may have been turned on after the insert above and taken it already */
        if (*Device).m_StalePipeIoAllowed != 0
        {
            let mut Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_TrackingLock));

            if UcxIsListEntryLinked(core::ptr::addr_of_mut!((*Context).m_TrackingLink)) == 0
            {
                InsertTailList(core::ptr::addr_of_mut!((*Device).m_TrackingList), core::ptr::addr_of_mut!((*Context).m_TrackingLink));
            }
        }

        DPRINT!(b"Endpoint %p address 0x%x created on UsbDevice %p\n\0".as_ptr() as *const i8,
               (*Context).m_Handle, (*Context).m_Descriptor.bEndpointAddress, UsbDevice);

        *Endpoint = (*Context).m_Handle;
        (*Init).Created = (*Context).m_Handle;
        *EndpointInit = core::ptr::null_mut();

        return STATUS_SUCCESS;
    }
    pub unsafe fn InitSetEventCallbacks(Init: PUCXENDPOINT_INIT, Callbacks: PUCX_ENDPOINT_EVENT_CALLBACKS) {
        let Target: *mut UcxEndpointCallbacks = core::ptr::addr_of_mut!((*Init).Callbacks);

        NT_ASSERT!((*Init).Kind != UcxEndpointKind_Default);

        (*Target).Purge = (*Callbacks).EvtEndpointPurge;
        (*Target).Start = (*Callbacks).EvtEndpointStart;
        (*Target).Abort = (*Callbacks).EvtEndpointAbort;
        (*Target).Reset = (*Callbacks).EvtEndpointReset;
        (*Target).OkToCancelTransfers = (*Callbacks).EvtEndpointOkToCancelTransfers;
        (*Target).StaticStreamsAdd = (*Callbacks).EvtEndpointStaticStreamsAdd;
        (*Target).StaticStreamsEnable = (*Callbacks).EvtEndpointStaticStreamsEnable;
        (*Target).StaticStreamsDisable = (*Callbacks).EvtEndpointStaticStreamsDisable;
        (*Target).EnableForwardProgress = core::mem::transmute::<*mut core::ffi::c_void, PFN_UCX_HCD_ENDPOINT_ENABLE_FORWARD_PROGRESS>((*Callbacks).Reserved1);

        /* Appended by newer controller drivers, taken only from the full structure */
        if (*Callbacks).Size == core::mem::size_of::<UCX_ENDPOINT_EVENT_CALLBACKS>() as _ {
            (*Target).GetIsochTransferPathDelays = (*Callbacks).EvtEndpointGetIsochTransferPathDelays;
            (*Target).SetCharacteristic = (*Callbacks).EvtEndpointSetCharacteristic;
        }
    }
    pub unsafe fn InitSetDefaultEventCallbacks(Init: PUCXENDPOINT_INIT, Callbacks: PUCX_DEFAULT_ENDPOINT_EVENT_CALLBACKS) {
        let Target: *mut UcxEndpointCallbacks = core::ptr::addr_of_mut!((*Init).Callbacks);

        NT_ASSERT!((*Callbacks).Size == (core::mem::size_of::<UCX_DEFAULT_ENDPOINT_EVENT_CALLBACKS>()) as _);
        NT_ASSERT!((*Init).Kind == UcxEndpointKind_Default);

        (*Target).DefaultEndpointUpdate = (*Callbacks).EvtDefaultEndpointUpdate;
        (*Target).Purge = (*Callbacks).EvtEndpointPurge;
        (*Target).Start = (*Callbacks).EvtEndpointStart;
        (*Target).Abort = (*Callbacks).EvtEndpointAbort;
        (*Target).OkToCancelTransfers = (*Callbacks).EvtEndpointOkToCancelTransfers;
        (*Target).EnableForwardProgress = core::mem::transmute::<_, PFN_UCX_HCD_ENDPOINT_ENABLE_FORWARD_PROGRESS>((*Callbacks).Reserved1);
    }
    pub unsafe fn SetWdfIoQueue(&mut self, Queue: WDFQUEUE) {
        let this_: *mut Self = self;
        if !(*this_).m_Pipe.Queue.is_null() {
            DPRINT1!("Endpoint %p already has queue %p\n", (*this_).m_Handle, (*this_).m_Pipe.Queue);
            return;
        }

        WdfObjectReference((Queue).cast());
        (*this_).m_Pipe.Queue = Queue;
    }
    pub unsafe fn NeedToCancelTransfers(&mut self) {
        let this_: *mut Self = self;
        let Path: *const USB_DEVICE_PORT_PATH = core::ptr::addr_of!((*(*this_).m_Device).m_Info.PortPath);
        let TtHub: *mut UcxUsbDevice;

        if (*this_).m_ClearTtOnCancel == 0 {
            (((*this_).m_Callbacks.OkToCancelTransfers).unwrap_unchecked())((*this_).m_Handle);
            return;
        }

        /* A second call during a clear never gets its OK */
        if InterlockedCompareExchange(core::ptr::addr_of_mut!((*this_).m_CancelSync), 2, 0) != 0 {
            DPRINT1!("Endpoint %p HCD asked to cancel transfers again during a TT clear\n", (*this_).m_Handle);
            NT_ASSERT!(FALSE);
            return;
        }

        WdfObjectReference(((*this_).m_Handle).cast());

        TtHub = UcxUsbDevice::FromHandle((*(*this_).m_Device).m_Info.TtHub);
        (((*TtHub).m_HubClearTtBuffer).unwrap_unchecked())((*TtHub).m_HubContext,
                                  (*(*this_).m_Device).m_HubDeviceContext,
                                  (*this_).m_Handle,
                                  ((*this_).m_Descriptor.bEndpointAddress) as _,
                                  (*Path).PortPath[(*Path).TTHubDepth as usize]);

        (*this_).ReleaseCancelSync();
    }
    pub unsafe fn GetStaticStreamsReferenced(&mut self, Tag: PVOID) -> UCXSSTREAMS {
        let this_: *mut Self = self;
        let mut Streams: UCXSSTREAMS = core::ptr::null_mut();

        if (*this_).m_Streams.is_null() {
            return core::ptr::null_mut();
        }

        let Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_TopologyLock));

        if !(*this_).m_Streams.is_null() {
            Streams = (*(*this_).m_Streams).m_Handle;
            WdfObjectReferenceWithTag((Streams).cast(), Tag);
        }

        return Streams;
    }
    pub unsafe fn CreateDefaultFromHub(UsbDevice: UCXUSBDEVICE, MaxPacketSize: ULONG, Endpoint: *mut UCXENDPOINT) -> NTSTATUS {
        let mut Init: UcxEndpointInit = UcxEndpointInit__zeroed();

        RtlZeroMemory!(core::ptr::addr_of_mut!(Init) as PVOID, core::mem::size_of::<UcxEndpointInit>() as SIZE_T);
        Init.Kind = UcxEndpointKind_Default;
        Init.TransferType = UcxTransferType_Control;

        return UcxEndpoint::CreateThroughHcd(UcxUsbDevice::FromHandle(UsbDevice), core::ptr::addr_of_mut!(Init), MaxPacketSize, core::ptr::null_mut(), 0, core::ptr::null_mut(), Endpoint);
    }
    pub unsafe fn CreateFromHub(UsbDevice: UCXUSBDEVICE, Descriptor: PUSB_ENDPOINT_DESCRIPTOR, DescriptorBufferLength: ULONG, Companion: PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR, Endpoint: *mut UCXENDPOINT) -> NTSTATUS {
        static TypeFromAttributes: [UcxTransferType; 4] = [
            UcxTransferType_Control,
            UcxTransferType_Isochronous,
            UcxTransferType_Bulk,
            UcxTransferType_Interrupt
        ];
        let mut Init: UcxEndpointInit = core::mem::zeroed();

        RtlZeroMemory!(core::ptr::addr_of_mut!(Init) as PVOID, core::mem::size_of::<UcxEndpointInit>());
        Init.TransferType = TypeFromAttributes[((*Descriptor).bmAttributes as usize) & (USB_ENDPOINT_TYPE_MASK as usize)];
        Init.Kind = if (*Descriptor).wMaxPacketSize == 0 { UcxEndpointKind_ZeroBandwidth } else { UcxEndpointKind_Generic };
        RtlCopyMemory!(core::ptr::addr_of_mut!(Init.Descriptor) as PVOID, Descriptor as PVOID, core::mem::size_of_val(&Init.Descriptor));

        if !Companion.is_null() {
            RtlCopyMemory!(core::ptr::addr_of_mut!(Init.Companion) as PVOID, Companion as PVOID, core::mem::size_of_val(&Init.Companion));
            Init.HasCompanion = TRUE;

            /* The SuperSpeedPlus companion follows right after; the buffer length is not checked */
            if Init.TransferType == UcxTransferType_Isochronous &&
                (*Companion).bmAttributes.Isochronous.SspCompanion() != 0
            {
                RtlCopyMemory!(core::ptr::addr_of_mut!(Init.IsochCompanion) as PVOID,
                              ((Companion as PUCHAR).add((*Companion).bLength as usize)) as PVOID,
                              core::mem::size_of_val(&Init.IsochCompanion));
                Init.HasIsochCompanion = TRUE;
            }
        }

        return UcxEndpoint::CreateThroughHcd(UcxUsbDevice::FromHandle(UsbDevice),
                                core::ptr::addr_of_mut!(Init),
                                0,
                                Descriptor,
                                DescriptorBufferLength,
                                Companion,
                                Endpoint);
    }
    pub unsafe fn DeleteFromHub(&mut self) {
        let this_: *mut Self = self;
        (*this_).Post(EpEvent_Delete);
    }
    pub unsafe fn ReleaseCancelSync(&mut self) {
        let this_: *mut Self = self;
        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_CancelSync)) != 0 {
            return;
        }

        (((*this_).m_Callbacks.OkToCancelTransfers).unwrap_unchecked())((*this_).m_Handle);
        WdfObjectDereference(((*this_).m_Handle).cast());
    }
    pub unsafe fn FromHandle(Handle: UCXENDPOINT) -> *mut UcxEndpoint {
        UcxGetEndpointContext(Handle)
    }
    pub unsafe fn Initialize(&mut self, Device: *mut UcxUsbDevice, Init: *const UcxEndpointInit) {
        let this_: *mut Self = self;
        let Speed: USB_DEVICE_SPEED = (*Device).Speed();

        (*this_).m_Controller = (*Device).m_Controller;
        (*this_).m_Device = Device;
        (*this_).m_Callbacks = (*Init).Callbacks;
        (*this_).m_Descriptor = (*Init).Descriptor;

        (*this_).m_Pipe.Endpoint = this_;
        (*this_).m_Pipe.Kind = (*Init).Kind;
        (*this_).m_Pipe.TransferType = (*Init).TransferType;
        (*this_).m_Pipe.Self_ = core::ptr::addr_of_mut!((*this_).m_Pipe);
        (*this_).m_Pipe.MaximumTransferSize = UcxComputeMaxTransferSize(Speed, (*Device).m_BcdUsb, Init);

        if (*Init).TransferType != UcxTransferType_Control {
            (*this_).m_Pipe.DirectionIn = if USB_ENDPOINT_DIRECTION_IN!((*this_).m_Descriptor.bEndpointAddress) != 0 {
                TRUE
            } else {
                FALSE
            };
        }

        if (*Init).TransferType == UcxTransferType_Isochronous {
            if UcxIsSlowSpeed(Speed) != 0 {
                (*this_).m_Pipe.IsochPacketLimit = 255;
                (*this_).m_Pipe.IsochPeriodMicroframes = 8;
            } else {
                /* bInterval 0 wraps to the top bit, as the x86 shift does */
                (*this_).m_Pipe.IsochPacketLimit = 1024;
                let Shift: u32 = (((*this_).m_Descriptor.bInterval as i32 - 1) & 31) as u32;
                (*this_).m_Pipe.IsochPeriodMicroframes = 1 << Shift;
            }
        }

        /* Only async transfers of slow devices behind a real TT need the TT cleared */
        let ClearTt: bool = (*(*this_).m_Controller).m_ClearTtBufferOnAsyncCancel != 0
            && (*Init).TransferType != UcxTransferType_Interrupt
            && (*Init).TransferType != UcxTransferType_Isochronous
            && UcxIsSlowSpeed(Speed) != 0
            && (*Device).m_Info.TtHub != core::ptr::null_mut();
        (*this_).m_ClearTtOnCancel = ClearTt as BOOLEAN;

        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_DeviceLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_TrackingLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_DisconnectLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_ControllerResetLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_TreePurgeLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_OperationLink));
    }
    pub unsafe fn CreateThroughHcd(Device: *mut UcxUsbDevice, Init: *mut UcxEndpointInit, MaxPacketSize: ULONG, Descriptor: PUSB_ENDPOINT_DESCRIPTOR, DescriptorBufferLength: ULONG, Companion: PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR, Endpoint: *mut UCXENDPOINT) -> NTSTATUS {
        let Hcd: *const UCX_USBDEVICE_EVENT_CALLBACKS = core::ptr::addr_of!((*Device).m_Callbacks.Public);
        let Controller: UCXCONTROLLER = (*(*Device).m_Controller).m_Handle;
        let mut Status: NTSTATUS;

        PAGED_CODE!();

        (*Init).Device = (*Device).m_Handle;
        (*Init).CreateMachine = TRUE;

        if (*Init).Kind == UcxEndpointKind_Default
        {
            Status = (((*Hcd).EvtUsbDeviceDefaultEndpointAdd).unwrap_unchecked())(Controller, (*Device).m_Handle, MaxPacketSize, Init);
        }
        else
        {
            Status = (((*Hcd).EvtUsbDeviceEndpointAdd).unwrap_unchecked())(Controller,
                                                      (*Device).m_Handle,
                                                      Descriptor,
                                                      DescriptorBufferLength,
                                                      Companion,
                                                      Init);
        }

        if !NT_SUCCESS!(Status)
        {
            DPRINT1!("UsbDevice %p HCD endpoint add failed 0x%lx\n", (*Device).m_Handle, Status);
        }

        /* Success without an endpoint or a queue leaves nothing to send transfers to */
        if NT_SUCCESS!(Status) &&
            ((*Init).Created.is_null() || (*UcxEndpoint::FromHandle((*Init).Created)).m_Pipe.Queue.is_null())
        {
            DPRINT1!("UsbDevice %p HCD endpoint add set no endpoint %p or no queue\n", (*Device).m_Handle, (*Init).Created);
            UcxVerifierBreak((*(*Device).m_Controller).m_DriverVerifierEnabled);
            Status = STATUS_INTERNAL_ERROR;
        }

        if NT_SUCCESS!(Status)
        {
            *Endpoint = (*Init).Created;
            return Status;
        }

        *Endpoint = core::ptr::null_mut();
        if !(*Init).Created.is_null()
        {
            (*UcxEndpoint::FromHandle((*Init).Created)).DeleteFromHub();
        }

        return Status;
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        let Context: *mut UcxEndpoint = UcxGetEndpointContext(Object);

        (*Context).m_HasMachine = FALSE;

        if !(*Context).m_Pipe.Queue.is_null() {
            WdfObjectDereference(((*Context).m_Pipe.Queue).cast());
            (*Context).m_Pipe.Queue = core::ptr::null_mut();
        }

        (*Context).m_Pipe.Self_ = core::ptr::null_mut();

        if !(*Context).m_Device.is_null() {
            WdfObjectDereference(((*(*Context).m_Device).m_Handle).cast());
        }
    }
}

impl UcxStaticStreams {
    pub unsafe fn Create(Endpoint: UCXENDPOINT, Init: *mut PUCXSSTREAMS_INIT, Attributes: PWDF_OBJECT_ATTRIBUTES, StaticStreams: *mut UCXSSTREAMS) -> NTSTATUS {
        let StreamsInit: *mut UcxStaticStreamsInit = *Init;
        let mut Primary: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Context: *mut UcxStaticStreams;
        let mut Object: WDFOBJECT = core::ptr::null_mut();
        let mut Status: NTSTATUS;

        *StaticStreams = core::ptr::null_mut();

        /* The stream entries follow the context in the same allocation */
        WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Primary), UcxStaticStreams);
        Primary.ContextSizeOverride = core::mem::size_of::<UcxStaticStreams>() + ((*StreamsInit).StreamCount as usize) * core::mem::size_of::<UcxStream>();
        Primary.ParentObject = (*StreamsInit).Endpoint as WDFOBJECT;
        Primary.EvtDestroyCallback = Some(UcxStaticStreams::EvtDestroy);

        Status = UcxCreateObjectWithTwoContexts(core::ptr::addr_of_mut!(Primary), Attributes, core::ptr::addr_of_mut!(Object));
        if !NT_SUCCESS!(Status)
        {
            DPRINT1!("Streams object create failed for endpoint %p 0x%lx\n", Endpoint, Status);
            return Status;
        }

        Context = UcxStaticStreams__new_in_0(UcxGetStaticStreamsContext(Object) as *mut UcxStaticStreams);
        (*Context).m_Handle = Object as UCXSSTREAMS;
        (*Context).m_StreamCount = (*StreamsInit).StreamCount;
        (*Context).m_Endpoint = UcxEndpoint::FromHandle(Endpoint);
        (*Context).m_Init = StreamsInit;

        (*StreamsInit).Created = (*Context).m_Handle;
        *StaticStreams = (*Context).m_Handle;
        *Init = core::ptr::null_mut();

        STATUS_SUCCESS
    }
    pub unsafe fn SetStreamInfo(&mut self, StreamInfo: PSTREAM_INFO) {
        let this_: *mut Self = self;
        let Verifying: BOOLEAN = (*(*(*this_).m_Endpoint).m_Controller).m_DriverVerifierEnabled;
        let mut Init: *mut UcxStaticStreamsInit = (*this_).m_Init;
        let EndpointPipe: *mut UcxPipe = core::ptr::addr_of_mut!((*(*this_).m_Endpoint).m_Pipe);
        let mut Entry: *mut UcxStream;
        let mut Index: ULONG;

        if Init.is_null() {
            DPRINT1!("Streams %p stream info set outside the add callback\n", (*this_).m_Handle);
            UcxVerifierBreak(Verifying);
            return;
        }

        if (*StreamInfo).Size != core::mem::size_of::<STREAM_INFO>() as ULONG {
            DPRINT1!("Streams %p stream info has bad size %lu\n", (*this_).m_Handle, (*StreamInfo).Size);
            (*Init).Failed = TRUE;
            UcxVerifierBreak(Verifying);
            return;
        }

        /* Counted even when this call then fails */
        Index = (*Init).SetInfoCalls;
        (*Init).SetInfoCalls = (*Init).SetInfoCalls.wrapping_add(1);

        if Index >= (*this_).m_StreamCount
            || (*StreamInfo).StreamId != Index.wrapping_add(1)
            || (*StreamInfo).WdfQueue.is_null()
        {
            DPRINT1!(
                "Streams %p bad stream info at call %lu, stream ID %lu, queue %p\n",
                (*this_).m_Handle,
                Index,
                (*StreamInfo).StreamId,
                (*StreamInfo).WdfQueue
            );
            (*Init).Failed = TRUE;
            UcxVerifierBreak(Verifying);
            return;
        }

        WdfObjectReference(((*StreamInfo).WdfQueue).cast());

        Entry = (*this_).Stream(Index);
        (*Entry).Filled = TRUE;
        (*Entry).Index = Index;
        (*Entry).Streams = this_;
        (*Entry).StreamId = (*StreamInfo).StreamId;
        (*Entry).Pipe.Queue = (*StreamInfo).WdfQueue;
        (*Entry).Pipe.Endpoint = (*this_).m_Endpoint;
        (*Entry).Pipe.TransferType = UcxTransferType_Bulk;
        (*Entry).Pipe.Kind = UcxEndpointKind_Generic;
        (*Entry).Pipe.BelongsToStream = TRUE;
        (*Entry).Pipe.DirectionIn = (*EndpointPipe).DirectionIn;
        (*Entry).Pipe.MaximumTransferSize = (*EndpointPipe).MaximumTransferSize;
        (*Entry).Pipe.Self_ = core::ptr::addr_of_mut!((*Entry).Pipe);
    }
    pub unsafe fn FromHandle(Handle: UCXSSTREAMS,
    ) -> *mut UcxStaticStreams {
        UcxGetStaticStreamsContext(Handle)
    }
    pub unsafe extern "system" fn EvtDestroy(Object: WDFOBJECT) {
        let mut Context: *mut UcxStaticStreams = UcxGetStaticStreamsContext(Object);
        let mut Entry: *mut UcxStream;
        let mut Index: ULONG;

        Index = 0;
        while Index < (*Context).m_StreamCount {
            Entry = (*Context).Stream(Index);
            (*Entry).Pipe.Self_ = core::ptr::null_mut();

            if !(*Entry).Pipe.Queue.is_null() {
                WdfObjectDereference(((*Entry).Pipe.Queue).cast());
                (*Entry).Pipe.Queue = core::ptr::null_mut();
            }
            Index += 1;
        }
    }
}
