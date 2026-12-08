use crate::usbhub3::hubregistry_cpp_h::HubNoteHubOverCurrent;
use crate::prelude::*;
use ntkrnl_sys::ddk::{IO_STACK_LOCATION};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static HubTagClearTt: [u8; 13] = *b"hub TT clear";




























unsafe extern "system" fn HubTtClearValue(Child: *mut HubChild, Endpoint: UCXENDPOINT, EndpointAddress: ULONG, Value: PUSHORT) -> NTSTATUS {
    let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
    let mut Entry: PLIST_ENTRY;
    let mut Interface: *mut HubInterface;
    let mut Pipe: *mut HubPipe;
    let mut Index: ULONG;
    let mut Type: USHORT;

    *Value = 0;

    if (*Child).Speed() != UsbLowSpeed && (*Child).Speed() != UsbFullSpeed {
        return STATUS_UNSUCCESSFUL;
    }

    if Endpoint == (*Child).m_DefaultEndpoint {
        *Value = (((EndpointAddress & 0x0F) | ((((*Child).m_Address as ULONG) & 0x7F) << 4)) as USHORT);
        return STATUS_SUCCESS;
    }

    if Config.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) as PLIST_ENTRY {
        Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);

        Index = 0;
        while Index < (*Interface).PipeCount {
            'body: {
                Pipe = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)));
                if (*Pipe).Endpoint != Endpoint {
                    break 'body;
                }

                let bm = (*(*Pipe).Descriptor).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8);
                if bm == (USB_ENDPOINT_TYPE_BULK as u8) {
                    Type = 2;
                } else if bm == (USB_ENDPOINT_TYPE_CONTROL as u8) {
                    Type = 0;
                } else {
                    return STATUS_UNSUCCESSFUL;
                }

                *Value = (((EndpointAddress & 0x0F) | ((((*Child).m_Address as ULONG) & 0x7F) << 4) | ((Type as ULONG) << 11)) as USHORT);
                if (EndpointAddress & USB_ENDPOINT_DIRECTION_MASK) != 0 {
                    *Value |= 0x8000;
                }
                return STATUS_SUCCESS;
            }
            Index += 1;
        }

        Entry = (*Entry).Flink;
    }

    return STATUS_UNSUCCESSFUL;
}

unsafe extern "system" fn HubTtClearComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let mut Clear: *mut HubTtClear = Context as *mut HubTtClear;
    let mut Hub: *mut HubFdo = (*Clear).Hub;

    UNREFERENCED_PARAMETER!(Target);

    if !NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!(
            "Hub %p TT clear for endpoint %p failed 0x%lx, URB status 0x%lx\n",
            Hub,
            (*Clear).Endpoint,
            (*Params).IoStatus.__bindgen_anon_1.Status,
            (*Clear).Control.Urb.Hdr.Status
        );
    }

    (((*Hub).m_Stack.ClearTtBufferComplete).unwrap_unchecked())((*Hub).m_Stack.Hub, (*Clear).Endpoint);

    WdfObjectDelete((Request).cast());
    ExFreePoolWithTag(Clear as PVOID, HUB_TAG_HUB);
}
#[no_mangle]
pub unsafe extern "system" fn HubClearTtBuffer(HubContext: UCXHUB_HUB_CONTEXT, DeviceContext: UCXHUB_DEVICE_CONTEXT, Endpoint: UCXENDPOINT, EndpointNumber: ULONG, TtPortNumber: ULONG) {
    let mut Hub: *mut HubFdo = HubFdo::FromContext(HubContext);
    let mut Child: *mut HubChild = DeviceContext as *mut HubChild;
    let mut Clear: *mut HubTtClear = core::ptr::null_mut();
    let mut Request: WDFREQUEST = core::ptr::null_mut();
    let mut ResetTt: BOOLEAN = (*Hub).HasFlag(HubFlag_ResetTtOnCancel);
    let mut Value: USHORT = 0;
    let mut Status: NTSTATUS = 0;

    'Done: {
        if (((*Hub).HasFlag(HubFlag_TtHub)) == 0) || Child.is_null() || (((*Hub).HasFlag(HubFlag_NoClearTtOnCancel)) != 0) {
            break 'Done;
        }

        /* Computed even for RESET_TT, which does not use it */
        WdfObjectReferenceWithTag((*Child).m_Object, HubTagClearTt.as_ptr() as PVOID);
        Status = HubTtClearValue(Child, Endpoint, EndpointNumber, core::ptr::addr_of_mut!(Value));
        WdfObjectDereferenceWithTag((*Child).m_Object, HubTagClearTt.as_ptr() as PVOID);
        if !NT_SUCCESS!(Status) {
            break 'Done;
        }

        Clear = ExAllocatePoolZero(NonPagedPool, (core::mem::size_of::<HubTtClear>()) as _, HUB_TAG_HUB) as *mut HubTtClear;
        if Clear.is_null() {
            DPRINT1!("Hub %p no memory for a TT clear\n", Hub);
            break 'Done;
        }

        (*Clear).Hub = Hub;
        (*Clear).Endpoint = Endpoint;

        if !NT_SUCCESS!((*Clear).Control.Create(((*Hub).m_Device).cast(), WdfDeviceGetIoTarget((*Hub).m_Device))) {
            break 'Done;
        }
        Request = (*Clear).Control.Request;

        (*Clear).Control.SetSetup(
            0x23,
            if ((ResetTt) != 0) { (HUB_REQUEST_RESET_TT as u8) } else { (HUB_REQUEST_CLEAR_TT_BUFFER as u8) },
            if ((ResetTt) != 0) { 0 } else { Value },
            if (((*Hub).HasFlag(HubFlag_MultiTtHub)) != 0) { TtPortNumber as USHORT } else { 1 },
            0,
        );

        Status = (*Clear).Control.Send(
            (*Hub).m_RootHubTarget,
            (*Hub).UsbDevice(),
            Some(HubTtClearComplete),
            (Clear).cast(),
            core::ptr::null_mut(),
            0,
            FALSE,
            (*Hub).NeedsForwardProgress(),
        );
        if NT_SUCCESS!(Status) {
            return;
        }
    }

    // Done:
    if !Request.is_null() {
        WdfObjectDelete((Request).cast());
    }
    if !Clear.is_null() {
        ExFreePoolWithTag(Clear as PVOID, HUB_TAG_HUB);
    }

    ((*Hub).m_Stack.ClearTtBufferComplete.unwrap_unchecked())((*Hub).m_Stack.Hub, Endpoint);
}

unsafe extern "system" fn HubControlComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;
    let Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    (*Hub).m_Control.Reuse();

    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Hub %p control request 0x%x failed 0x%lx, URB status 0x%lx\n",
            Hub,
            (*Hub).m_Control.Urb.SetupPacket[1] as core::ffi::c_uint,
            Status,
            (*Hub).m_Control.Urb.Hdr.Status
        );
        (*Hub).m_FailureMessageId = HUB_MSG_CONTROL_TRANSFER_FAILED;
        (*Hub).Post(HubEvent_TransferFailed);
        return;
    }

    (*Hub).Post(HubEvent_TransferDone);
}

unsafe extern "system" fn HubSendControl(Hub: *mut HubFdo, Buffer: PVOID, Length: ULONG, ShortOk: BOOLEAN) {
    let Status: NTSTATUS = (*Hub).m_Control.Send(
        (*Hub).m_RootHubTarget,
        (*Hub).UsbDevice(),
        Some(HubControlComplete),
        (Hub).cast(),
        Buffer,
        Length,
        ShortOk,
        (*Hub).NeedsForwardProgress(),
    );
    if !NT_SUCCESS!(Status) {
        (*Hub).Post(HubEvent_TransferFailed);
    }
}
unsafe extern "system" fn HubInterruptComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;
    let Interrupt: *mut HubInterruptRequest = core::ptr::addr_of_mut!((*Hub).m_Interrupt);
    let Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    /* Built by hand; the bitmap helper that initializes it is pageable */
    (*Interrupt).BitmapBytes = (*Interrupt).Urb.TransferBufferLength as USHORT;
    (*Interrupt).Bitmap.SizeOfBitMap = (*Interrupt).BitmapBytes as ULONG * 8;
    (*Interrupt).Bitmap.Buffer = (*Interrupt).BitmapBuffer as PULONG;

    if !NT_SUCCESS!(Status) {
        /* The hub cancels its own read when it powers down */
        if Status == STATUS_CANCELLED {
            DPRINT!("Hub %p status change read canceled\n", Hub);
        } else {
            DPRINT1!("Hub %p status change read failed 0x%lx, URB status 0x%lx\n",
                    Hub, Status, (*Interrupt).Urb.Hdr.Status);
            (*Hub).m_FailureMessageId = HUB_MSG_INTERRUPT_FAILED;
        }

        (*Hub).Post(HubEvent_InterruptFailed);
        return;
    }

    (*Hub).Post(HubEvent_InterruptDone);
}

unsafe extern "system" fn HubTakePortStatusRequest(Hub: *mut HubFdo, Params: PWDF_REQUEST_PARAMETERS) -> WDFREQUEST {
    let Request: WDFREQUEST = (*Hub).m_PortStatusRequest;

    (*Hub).m_PortStatusRequest = core::ptr::null_mut();

    WDF_REQUEST_PARAMETERS_INIT(Params);
    WdfRequestGetParameters(Request, Params);
    return Request;
}

impl HubMachine {
    pub unsafe fn CancelStatusChangeRead(&mut self) {
        let this_: *mut Self = self;
        if !(WdfRequestCancelSentRequest((*(*(*this_).m_Hub).m_Interrupt.Request)) != 0) {
            DPRINT1!("Hub %p status change read not canceled\n", (*this_).m_Hub);
        }
    }
    pub unsafe fn StartStatusChangeRead(&mut self) {
        let this_: *mut Self = self;
        let Interrupt: *mut HubInterruptRequest = core::ptr::addr_of_mut!((*(*this_).m_Hub).m_Interrupt);
        let mut Reuse: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
        let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
        let Status: NTSTATUS;

        WDF_REQUEST_REUSE_PARAMS_INIT(core::ptr::addr_of_mut!(Reuse), WDF_REQUEST_REUSE_NO_FLAGS, STATUS_SUCCESS);
        WdfRequestReuse((*Interrupt).Request, core::ptr::addr_of_mut!(Reuse));

        RtlZeroMemory!(
            core::ptr::addr_of_mut!((*Interrupt).Urb) as *mut core::ffi::c_void,
            core::mem::size_of::<_URB_BULK_OR_INTERRUPT_TRANSFER>(),
        );
        (*Interrupt).Urb.Hdr.Length = core::mem::size_of::<_URB_BULK_OR_INTERRUPT_TRANSFER>() as _;
        (*Interrupt).Urb.Hdr.Function = (URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER as u16);
        (*Interrupt).Urb.Hdr.UsbdDeviceHandle = ((*(*this_).m_Hub).UsbDevice()).cast();
        (*Interrupt).Urb.TransferFlags = USBD_SHORT_TRANSFER_OK;
        if (*(*this_).m_Hub).NeedsForwardProgress() != 0 {
            (*Interrupt).Urb.TransferFlags |= USB3_URB_RESERVED_RESOURCES;
        }

        (*Interrupt).Urb.TransferBuffer = ((*Interrupt).BitmapBuffer).cast();
        (*Interrupt).Urb.TransferBufferLength = if (*(*this_).m_Hub).IsRootHub() != 0 {
            (*Interrupt).BitmapMaxBytes
        } else {
            ((*(*this_).m_Hub).m_InterruptMaxPacket) as _
        };
        (*Interrupt).Urb.PipeHandle = (*Interrupt).Pipe;

        if (*Interrupt).LastInterruptWasEmpty != 0 {
            (*Interrupt).Urb.Hdr.UsbdFlags |= UCXHUB_URB_FLAG_PEND_INTERRUPT_TX;
            (*Interrupt).LastInterruptWasEmpty = FALSE;
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Stack) as *mut core::ffi::c_void,
            core::mem::size_of::<IO_STACK_LOCATION>(),
        );
        Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
        Stack.Parameters.DeviceIoControl.IoControlCode = IOCTL_INTERNAL_USB_SUBMIT_URB;
        Stack.Parameters.Others.Argument1 = core::ptr::addr_of_mut!((*Interrupt).Urb) as *mut core::ffi::c_void;
        WdfRequestWdmFormatUsingStackLocation((*Interrupt).Request, core::ptr::addr_of_mut!(Stack));

        WdfRequestSetCompletionRoutine((*Interrupt).Request, Some(HubInterruptComplete), ((*this_).m_Hub).cast());

        if WdfRequestSend(
            (*Interrupt).Request,
            WdfDeviceGetIoTarget((*(*this_).m_Hub).m_Device),
            core::ptr::null_mut(),
        ) != 0
        {
            return;
        }

        /* A refused send with a success status posts nothing */
        Status = WdfRequestGetStatus((*Interrupt).Request);
        WdfRequestReuse((*Interrupt).Request, core::ptr::addr_of_mut!(Reuse));

        if NT_SUCCESS!(Status) == false {
            DPRINT1!("Hub %p status change read not sent 0x%lx\n", (*this_).m_Hub, Status);
            (*(*this_).m_Hub).Post(HubEvent_InterruptFailed);
        }
    }
    pub unsafe fn GetHubStatus(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_PreviousHubStatus = (*(*this_).m_Hub).m_HubStatus;

        (*(*this_).m_Hub).m_Control.SetSetup(0xA0, (HUB_REQUEST_GET_STATUS) as UCHAR, 0, 0, (core::mem::size_of_val(&(*(*this_).m_Hub).m_HubStatus) as ULONG) as USHORT);
        DPRINT!("Hub %p reading hub status\n", (*this_).m_Hub);
        HubSendControl((*this_).m_Hub, core::ptr::addr_of_mut!((*(*this_).m_Hub).m_HubStatus) as PVOID, core::mem::size_of_val(&(*(*this_).m_Hub).m_HubStatus) as ULONG, FALSE);
    }
    pub unsafe fn GetPortStatus(&mut self) {
        let this_: *mut Self = self;
        let Port: *mut HubPort = (*(*this_).m_Hub).m_PortStatusTarget;
        let Extended: BOOLEAN = (*Port).HasProperty(PortProperty_EnhancedSuperSpeed);
        let Length: USHORT = if Extended != 0 {
            core::mem::size_of_val(&(*Port).m_Current) as USHORT
        } else {
            core::mem::size_of_val(&(*Port).m_Current.StatusChange) as USHORT
        };

        (*(*this_).m_Hub).m_Control.SetSetup(
            0xA3,
            (HUB_REQUEST_GET_STATUS) as UCHAR,
            if Extended != 0 { 2 } else { 0 },
            (*Port).Number(),
            Length,
        );
        HubSendControl(
            (*this_).m_Hub,
            (core::ptr::addr_of_mut!((*Port).m_Current)).cast(),
            (Length) as ULONG,
            FALSE,
        );
    }
    pub unsafe fn ReplyPortStatus(&mut self) {
        let this_: *mut Self = self;
        let Port: *mut HubPort = (*(*this_).m_Hub).m_PortStatusTarget;
        let Status: USHORT = (*Port).m_Current.StatusChange.PortStatus.AsUshort16;
        let Change: USHORT = (*Port).m_Current.StatusChange.PortChange.AsUshort16;
        let mut Params: WDF_REQUEST_PARAMETERS = core::mem::zeroed();
        let Request: WDFREQUEST = HubTakePortStatusRequest((*this_).m_Hub, core::ptr::addr_of_mut!(Params));
        let mut Memory: WDFMEMORY = core::ptr::null_mut();
        let mut Result: NTSTATUS = 0;
        let mut Bits: *mut ULONG = core::ptr::null_mut();
        let mut Pdo: *mut HubPdo = core::ptr::null_mut();

        match Params.Parameters.DeviceIoControl.as_ref().IoControlCode {
            IOCTL_USB_GET_PORT_STATUS => {
                Result = WdfRequestRetrieveOutputMemory(Request, core::ptr::addr_of_mut!(Memory));
                if !NT_SUCCESS!(Result) {
                    DPRINT1!("Hub %p port %u status output buffer missing 0x%lx\n", (*this_).m_Hub, (*Port).Number() as core::ffi::c_uint, Result);
                    WdfRequestComplete(Request, Result);
                    return;
                }

                *((WdfMemoryGetBuffer(Memory, core::ptr::null_mut()) as *mut u8).add(HUB_USER_PORT_STATUS_OFFSET as usize) as *mut USHORT) = Status;
                WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (HUB_USER_PORT_STATUS_SIZE as _));
                return;
            }

            IOCTL_INTERNAL_USB_GET_PORT_STATUS => {
                Bits = Params.Parameters.Others.as_ref().Arg1 as *mut ULONG;
                Pdo = Params.Parameters.Others.as_ref().Arg2 as *mut HubPdo;
                Result = STATUS_SUCCESS;

                if Status & (PS_CONNECTED as USHORT) != 0 {
                    *Bits |= USBD_PORT_CONNECTED;
                } else {
                    Result = STATUS_NO_SUCH_DEVICE;
                }

                if Status & (PS_ENABLED as USHORT) != 0 {
                    if (*Pdo).m_Flags & (PdoFlag_ReportPortDisabled as LONG) != 0 {
                        InterlockedAnd(core::ptr::addr_of_mut!((*Pdo).m_Flags), !(PdoFlag_ReportPortDisabled as LONG));
                    } else {
                        *Bits |= USBD_PORT_ENABLED;
                    }
                }

                if Change & (PC_CONNECT as USHORT) != 0 {
                    Result = STATUS_NO_SUCH_DEVICE;
                }

                if !NT_SUCCESS!(Result) {
                    DPRINT1!("Hub %p port %u status 0x%x change 0x%x reported as no device\n",
                            (*this_).m_Hub, (*Port).Number() as core::ffi::c_uint, Status as core::ffi::c_uint, Change as core::ffi::c_uint);
                }

                WdfRequestComplete(Request, Result);
                return;
            }

            _ => {
                DPRINT1!("Hub %p port status request with IOCTL 0x%lx\n",
                        (*this_).m_Hub, Params.Parameters.DeviceIoControl.as_ref().IoControlCode);
                WdfRequestComplete(Request, STATUS_ADAPTER_HARDWARE_ERROR);
                return;
            }
        }
    }
    pub unsafe fn FailPortStatus(&mut self, HardwareError: BOOLEAN) {
        let this_: *mut Self = self;
        let mut Params: WDF_REQUEST_PARAMETERS = core::mem::zeroed();
        let Request: WDFREQUEST = HubTakePortStatusRequest((*this_).m_Hub, core::ptr::addr_of_mut!(Params));

        if Params.Parameters.DeviceIoControl.as_ref().IoControlCode == IOCTL_INTERNAL_USB_GET_PORT_STATUS {
            *(Params.Parameters.Others.as_ref().Arg1 as *mut ULONG) = 0;
        }

        DPRINT1!("Hub %p port %u status request failed, hardware error %u\n",
                (*this_).m_Hub, (*(*(*this_).m_Hub).m_PortStatusTarget).Number() as core::ffi::c_uint, HardwareError as core::ffi::c_uint);

        WdfRequestComplete(Request, if HardwareError != 0 { STATUS_ADAPTER_HARDWARE_ERROR } else { STATUS_NO_SUCH_DEVICE });
    }
    pub unsafe fn AckHubChange(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_Control.SetSetup(0x20, (HUB_REQUEST_CLEAR_FEATURE) as UCHAR, (*(*this_).m_Hub).m_SelectedFeature, 0, 0);
        DPRINT!("Hub %p acking hub change %u\n", (*this_).m_Hub, (*(*this_).m_Hub).m_SelectedFeature);
        HubSendControl((*this_).m_Hub, core::ptr::null_mut(), 0, FALSE);
    }
    pub unsafe fn GetHubDescriptor(&mut self) {
        let this_: *mut Self = self;
        match (*(*this_).m_Hub).m_Parent.HubSpeed {
            UsbFullSpeed | UsbHighSpeed => {
                (*(*this_).m_Hub).m_Control.SetSetup(
                    0xA0,
                    (HUB_REQUEST_GET_DESCRIPTOR) as UCHAR,
                    (USB_20_HUB_DESCRIPTOR_TYPE << 8) as USHORT,
                    0,
                    core::mem::size_of_val(&(*(*this_).m_Hub).m_HubDescriptor.Usb20) as _,
                );
                HubSendControl(
                    (*this_).m_Hub,
                    (core::ptr::addr_of_mut!((*(*this_).m_Hub).m_HubDescriptor)).cast(),
                    core::mem::size_of_val(&(*(*this_).m_Hub).m_HubDescriptor.Usb20) as _,
                    TRUE,
                );
            }

            UsbSuperSpeed => {
                (*(*this_).m_Hub).m_Control.SetSetup(
                    0xA0,
                    (HUB_REQUEST_GET_DESCRIPTOR) as UCHAR,
                    (USB_30_HUB_DESCRIPTOR_TYPE << 8) as USHORT,
                    0,
                    core::mem::size_of_val(&(*(*this_).m_Hub).m_HubDescriptor.Usb30) as _,
                );
                HubSendControl(
                    (*this_).m_Hub,
                    (core::ptr::addr_of_mut!((*(*this_).m_Hub).m_HubDescriptor)).cast(),
                    core::mem::size_of_val(&(*(*this_).m_Hub).m_HubDescriptor.Usb30) as _,
                    TRUE,
                );
            }

            _ => {
                DPRINT1!(
                    "Hub %p of speed %lu has no hub descriptor\n",
                    (*this_).m_Hub,
                    (*(*this_).m_Hub).m_Parent.HubSpeed as ULONG
                );
                (*(*this_).m_Hub).Post(HubEvent_TransferFailed);
            }
        }
    }
    pub unsafe fn GetStandardStatus(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_Control.SetSetup(0x80, (USB_REQUEST_GET_STATUS) as UCHAR, 0, 0, core::mem::size_of_val(&(*(*this_).m_Hub).m_DeviceStatus) as _);
        DPRINT!("Hub %p reading device status\n", (*this_).m_Hub);
        HubSendControl((*this_).m_Hub, core::ptr::addr_of_mut!((*(*this_).m_Hub).m_DeviceStatus) as *mut _, core::mem::size_of_val(&(*(*this_).m_Hub).m_DeviceStatus) as _, FALSE);
    }
    pub unsafe fn GetConfigDescriptor(&mut self, FullLength: BOOLEAN) {
        let this_: *mut Self = self;
        let mut Previous: PUSB_CONFIGURATION_DESCRIPTOR = (*(*this_).m_Hub).m_ConfigDescriptor;
        let mut Buffer: PUSB_CONFIGURATION_DESCRIPTOR;
        let mut Length: ULONG;
        let mut Status: NTSTATUS;

        if FullLength == 0 {
            if !Previous.is_null() {
                ExFreePoolWithTag(Previous as PVOID, HUB_TAG_HUB);
            }
            Previous = core::ptr::null_mut();
            Length = MAXUCHAR;
        } else {
            Length = (*Previous).wTotalLength as ULONG;
        }

        (*(*this_).m_Hub).m_ConfigDescriptor = core::ptr::null_mut();

        Buffer = ExAllocatePoolZero(NonPagedPool, Length as SIZE_T, HUB_TAG_HUB) as PUSB_CONFIGURATION_DESCRIPTOR;
        if Buffer.is_null() {
            DPRINT1!("Hub %p no memory for a %lu byte configuration descriptor\n", (*this_).m_Hub, Length);
            Status = STATUS_INSUFFICIENT_RESOURCES;
        } else {
            DPRINT!("Hub %p reading %lu bytes of configuration descriptor\n", (*this_).m_Hub, Length);
            (*(*this_).m_Hub).m_ConfigDescriptor = Buffer;

            (*(*this_).m_Hub).m_Control.SetSetup(0x80, (USB_REQUEST_GET_DESCRIPTOR) as UCHAR, (USB_CONFIGURATION_DESCRIPTOR_TYPE << 8) as USHORT, 0, Length as USHORT);
            Status = (*(*this_).m_Hub).m_Control.Send((*(*this_).m_Hub).m_RootHubTarget,
                                           (*(*this_).m_Hub).UsbDevice(),
                                           Some(HubControlComplete),
                                           ((*this_).m_Hub).cast(),
                                           (Buffer).cast(),
                                           Length,
                                           TRUE,
                                           (*(*this_).m_Hub).NeedsForwardProgress());
        }

        if !Previous.is_null() {
            ExFreePoolWithTag(Previous as PVOID, HUB_TAG_HUB);
        }

        if NT_SUCCESS!(Status) {
            return;
        }

        if !(*(*this_).m_Hub).m_ConfigDescriptor.is_null() {
            ExFreePoolWithTag((*(*this_).m_Hub).m_ConfigDescriptor as PVOID, HUB_TAG_HUB);
            (*(*this_).m_Hub).m_ConfigDescriptor = core::ptr::null_mut();
        }

        (*(*this_).m_Hub).Post(HubEvent_TransferFailed);
    }
    pub unsafe fn SetHubDepth(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_Control.SetSetup(
            0x20,
            (HUB_REQUEST_SET_HUB_DEPTH) as UCHAR,
            ((*(*this_).m_Hub).m_Parent.HubDepth - 1) as USHORT,
            0,
            0,
        );
        DPRINT!(
            "Hub %p setting hub depth %lu\n",
            (*this_).m_Hub,
            ((*(*this_).m_Hub).m_Parent.HubDepth as ULONG) - 1
        );
        HubSendControl(
            (*this_).m_Hub,
            core::ptr::null_mut(),
            0,
            FALSE,
        );
    }
    pub unsafe fn OverCurrentCleared(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*this_).m_Hub).m_HubStatus.HubStatus.AsUshort16 & (HS_OVER_CURRENT as u16)) == 0) as BOOLEAN;
    }
    pub unsafe fn IsErrorFatal(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        TRUE
    }
    pub unsafe fn CheckHubChangeBit(&mut self) -> HubCheck {
        let this_: *mut Self = self;
        let Interrupt: *mut HubInterruptRequest = core::ptr::addr_of_mut!((*(*this_).m_Hub).m_Interrupt);
        let Result: HubCheck = if ((((*Interrupt).BitmapBuffer.add(0 as usize).read() as ULONG) & 1) != 0) { HubCheck_Yes } else { HubCheck_No };
        let mut Bit: ULONG;

        Bit = 1;
        while Bit < (((*Interrupt).BitmapBytes as ULONG) * 8) {
            'body: {
                if ((((*Interrupt).BitmapBuffer.add((Bit / 8) as usize).read() as ULONG) & (1 << (Bit % 8))) == 0) {
                    break 'body;
                }

                if (*(*this_).m_Hub).FindPort(Bit) == core::ptr::null_mut() {
                    DPRINT1!("Hub %p reports a change on missing port %lu\n", (*this_).m_Hub, Bit);
                    return HubCheck_Error;
                }
            }
            Bit += 1;
        }

        return Result;
    }
    pub unsafe fn SelectHubChange(&mut self) -> HubCheck {
        let this_: *mut Self = self;
        let Status: USHORT = (*(*this_).m_Hub).m_HubStatus.HubStatus.AsUshort16;
        let Change: USHORT = (*(*this_).m_Hub).m_HubStatus.HubChange.AsUshort16;

        if (Change & (HS_OVER_CURRENT as USHORT)) != 0 {
            DPRINT1!("Hub %p over current change, hub status 0x%x\n", (*this_).m_Hub, Status as core::ffi::c_uint);
            HubNoteHubOverCurrent((*this_).m_Hub);
            (*(*this_).m_Hub).m_SelectedChange = if (Status & (HS_OVER_CURRENT as USHORT)) != 0 {
                HubChange_OverCurrent
            } else {
                HubChange_OverCurrentCleared
            };
            (*(*this_).m_Hub).m_SelectedFeature = (HUB_C_OVER_CURRENT as u16);
            return HubCheck_Yes;
        }

        if (Change & (HS_LOCAL_POWER_LOST as USHORT)) != 0 {
            DPRINT!("Hub %p local power change, hub status 0x%x\n", (*this_).m_Hub, Status);
            (*(*this_).m_Hub).m_SelectedChange = if (Status & (HS_LOCAL_POWER_LOST as USHORT)) != 0 {
                HubChange_PowerLost
            } else {
                HubChange_PowerGood
            };
            (*(*this_).m_Hub).m_SelectedFeature = (HUB_C_LOCAL_POWER as u16);
            return HubCheck_Yes;
        }

        if Change != 0 {
            DPRINT1!("Hub %p reports unknown hub change 0x%x\n", (*this_).m_Hub, Change as core::ffi::c_uint);
        }

        return if Change != 0 {
            HubCheck_Error
        } else {
            HubCheck_No
        };
    }
    pub unsafe fn PendingHubChange(&mut self) -> HubChange {
        let this_: *mut Self = self;
        return (*(*this_).m_Hub).m_SelectedChange;
    }
    pub unsafe fn LostHubChange(&mut self) -> HubChange {
        let this_: *mut Self = self;
        return HubChange_None;
    }
    pub unsafe fn ConfigDescriptorTruncated(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_ConfigTotalLength = (*(*(*this_).m_Hub).m_ConfigDescriptor).wTotalLength;
        return ((*(*this_).m_Hub).m_ConfigTotalLength > (MAXUCHAR as u16)) as BOOLEAN;
    }
    pub unsafe fn ParseHubDescriptor(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Characteristics: USHORT;
        let mut OverCurrentMode: ULONG;

        match (*(*this_).m_Hub).m_Parent.HubSpeed {
            UsbFullSpeed | UsbHighSpeed => {
                if HubCheckUsb2HubDescriptor(
                    (*this_).m_Hub,
                    core::ptr::addr_of_mut!((*(*this_).m_Hub).m_HubDescriptor.Usb20),
                    (core::mem::size_of_val(&(*(*this_).m_Hub).m_HubDescriptor.Usb20)) as ULONG,
                ) == 0
                {
                    return FALSE;
                }

                (*(*this_).m_Hub).m_PortCount = ((*(*this_).m_Hub).m_HubDescriptor.Usb20.bNumberOfPorts) as _;
                Characteristics = (*(*this_).m_Hub).m_HubDescriptor.Usb20.wHubCharacteristics;

                if Characteristics & 0x0001 != 0 {
                    (*(*this_).m_Hub).SetFlag(HubFlag_PerPortPower);
                }
                if Characteristics & 0x0008 != 0 {
                    (*(*this_).m_Hub).SetFlag(HubFlag_PerPortOverCurrent);
                }
                return TRUE;
            }

            UsbSuperSpeed => {
                if HubCheckUsb3HubDescriptor(
                    (*this_).m_Hub,
                    core::ptr::addr_of_mut!((*(*this_).m_Hub).m_HubDescriptor.Usb30),
                    (core::mem::size_of_val(&(*(*this_).m_Hub).m_HubDescriptor.Usb30)) as ULONG,
                ) == 0
                {
                    return FALSE;
                }

                (*(*this_).m_Hub).m_PortCount = ((*(*this_).m_Hub).m_HubDescriptor.Usb30.bNumberOfPorts) as _;
                Characteristics = (*(*this_).m_Hub).m_HubDescriptor.Usb30.wHubCharacteristics;
                OverCurrentMode = ((Characteristics >> 3) & 0x3) as ULONG;

                if Characteristics & 0x0001 != 0 {
                    (*(*this_).m_Hub).SetFlag(HubFlag_PerPortPower);
                }
                if OverCurrentMode == 1 {
                    (*(*this_).m_Hub).SetFlag(HubFlag_PerPortOverCurrent);
                } else if OverCurrentMode >= 2 {
                    (*(*this_).m_Hub).SetFlag(HubFlag_NoOverCurrentProtection);
                }
                return TRUE;
            }

            _ => {
                DPRINT1!(
                    "Hub %p of speed %lu has no hub descriptor to parse\n",
                    (*this_).m_Hub,
                    (*(*this_).m_Hub).m_Parent.HubSpeed as ULONG
                );
                return FALSE;
            }
        }
    }
    pub unsafe fn ParsePowerStatus(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        (*(*this_).m_Hub).m_MaxPortPower = if (*(*this_).m_Hub).m_DeviceStatus.SelfPowered() != 0 { 500 } else { 100 };
        return TRUE;
    }
    pub unsafe fn CacheConfigDescriptor(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Held: PUSB_CONFIGURATION_DESCRIPTOR = (*(*this_).m_Hub).m_ConfigDescriptor;
        let mut Copy: PUSB_CONFIGURATION_DESCRIPTOR = core::ptr::null_mut();
        let TotalLength: USHORT = (*Held).wTotalLength;
        let mut Valid: BOOLEAN = FALSE;

        'Exit: {
            if ((*(*this_).m_Hub).m_Control.Urb.TransferBufferLength as usize)
                < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
                || (TotalLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
            {
                DPRINT1!(
                    "Hub %p configuration descriptor too short, %lu bytes, wTotalLength %u\n",
                    (*this_).m_Hub,
                    (*(*this_).m_Hub).m_Control.Urb.TransferBufferLength,
                    TotalLength as core::ffi::c_uint
                );
                break 'Exit;
            }

            /* The buffer was sized from the first read, so a larger second wTotalLength is rejected */
            if (TotalLength as usize) > ((*(*this_).m_Hub).m_ConfigTotalLength as usize) {
                HubLogConfigTotalLengthMismatch((*this_).m_Hub);
                break 'Exit;
            }

            if (TotalLength as usize) < (MAXUCHAR as usize) {
                Copy = ExAllocatePoolWithTag(
                    NonPagedPool,
                    (TotalLength) as SIZE_T,
                    HUB_TAG_HUB,
                ) as PUSB_CONFIGURATION_DESCRIPTOR;
                if Copy.is_null() {
                    DPRINT1!(
                        "Hub %p no memory to cache the configuration descriptor\n",
                        (*this_).m_Hub
                    );
                    break 'Exit;
                }

                RtlCopyMemory!(Copy, Held, TotalLength as usize);
                (*(*this_).m_Hub).m_ConfigDescriptor = Copy;
            }

            if HubValidateHubConfiguration(
                (*this_).m_Hub,
                (*(*this_).m_Hub).m_ConfigDescriptor,
                (TotalLength) as ULONG,
            ) == 0
            {
                break 'Exit;
            }

            if (TotalLength as usize) != ((*(*this_).m_Hub).m_ConfigTotalLength as usize) {
                HubLogConfigTotalLengthMismatch((*this_).m_Hub);
                break 'Exit;
            }

            Valid = TRUE;
        }

        // Exit:
        if !Copy.is_null() {
            ExFreePoolWithTag(Held as _, HUB_TAG_HUB);
        }

        if Valid == 0 && !(*(*this_).m_Hub).m_ConfigDescriptor.is_null() {
            ExFreePoolWithTag(
                (*(*this_).m_Hub).m_ConfigDescriptor as _,
                HUB_TAG_HUB,
            );
            (*(*this_).m_Hub).m_ConfigDescriptor = core::ptr::null_mut();
        }

        Valid
    }
}

impl HubControlRequest {
    pub unsafe fn Create(&mut self, Parent: WDFOBJECT, SizingTarget: WDFIOTARGET) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Status: NTSTATUS;

        WDF_OBJECT_ATTRIBUTES_INIT(&mut Attributes);
        Attributes.ParentObject = Parent;

        Status = WdfRequestCreate(&mut Attributes, SizingTarget, core::ptr::addr_of_mut!((*this_).Request));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Control request create for %p failed 0x%lx\n", Parent, Status);
            return Status;
        }

        (*this_).Irp = WdfRequestWdmGetIrp((*this_).Request);
        (*this_).UsbdFlags = 0;
        return STATUS_SUCCESS;
    }
    pub unsafe fn Send(&mut self, Target: WDFIOTARGET, Device: UCXUSBDEVICE, Completion: PFN_WDF_REQUEST_COMPLETION_ROUTINE, Context: WDFCONTEXT, Buffer: PVOID, Length: ULONG, ShortTransferOk: BOOLEAN, ForwardProgress: BOOLEAN) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
        let mut Status: NTSTATUS;

        (*this_).Urb.Hdr.Length = core::mem::size_of::<_URB_CONTROL_TRANSFER_EX>() as _;
        (*this_).Urb.Hdr.Function = (URB_FUNCTION_CONTROL_TRANSFER_EX as u16);
        (*this_).Urb.Hdr.UsbdDeviceHandle = (Device).cast();
        (*this_).Urb.Hdr.UsbdFlags = (*this_).UsbdFlags;

        (*this_).Urb.TransferFlags = USBD_DEFAULT_PIPE_TRANSFER;
        if ShortTransferOk != 0 {
            (*this_).Urb.TransferFlags |= USBD_SHORT_TRANSFER_OK;
        }
        if ((*this_).Urb.SetupPacket[0 as usize] & 0x80) != 0 {
            (*this_).Urb.TransferFlags |= USBD_TRANSFER_DIRECTION_IN;
        }
        if ForwardProgress != 0 {
            (*this_).Urb.TransferFlags |= USB3_URB_RESERVED_RESOURCES;
        }

        (*this_).Urb.TransferBufferLength = Length;
        (*this_).Urb.TransferBuffer = Buffer;
        (*this_).Urb.TransferBufferMDL = core::ptr::null_mut();
        (*this_).Urb.Timeout = HUB_SETUP_REQUEST_TIMEOUT_MS;

        RtlZeroMemory!(core::ptr::addr_of_mut!(Stack) as PVOID, core::mem::size_of::<IO_STACK_LOCATION>());
        Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
        Stack.Parameters.DeviceIoControl.IoControlCode = IOCTL_INTERNAL_USB_SUBMIT_URB;
        Stack.Parameters.Others.Argument1 = core::ptr::addr_of_mut!((*this_).Urb) as _;
        WdfRequestWdmFormatUsingStackLocation((*this_).Request, core::ptr::addr_of_mut!(Stack));

        WdfRequestSetCompletionRoutine((*this_).Request, Completion, Context);

        if WdfRequestSend((*this_).Request, Target, core::ptr::null_mut()) != 0 {
            return STATUS_SUCCESS;
        }

        Status = WdfRequestGetStatus((*this_).Request);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Control request 0x%x to device %p not sent 0x%lx\n", (*this_).Urb.SetupPacket[1 as usize] as core::ffi::c_uint, Device, Status);
            (*this_).Reuse();
        }

        return Status;
    }
    pub unsafe fn Reuse(&mut self) {
        let this_: *mut Self = self;
        let mut Params: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
        let Status: NTSTATUS;

        WDF_REQUEST_REUSE_PARAMS_INIT(core::ptr::addr_of_mut!(Params), WDF_REQUEST_REUSE_NO_FLAGS, STATUS_SUCCESS);

        Status = WdfRequestReuse((*this_).Request, core::ptr::addr_of_mut!(Params));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Reusing request %p failed 0x%lx\n", (*this_).Request, Status);
        }
    }
}

impl HubTtClear {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
