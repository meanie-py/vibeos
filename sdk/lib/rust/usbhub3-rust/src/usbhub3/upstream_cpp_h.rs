use crate::prelude::*;
use ntkrnl_sys::ddk::{ExFreePool, IO_STACK_LOCATION};
use core::ffi::c_void;






unsafe extern "system" fn HubSendToParent(
    Hub: *mut HubFdo,
    Request: WDFREQUEST,
    IoControlCode: ULONG,
    Payload: PVOID,
    Completion: PFN_WDF_REQUEST_COMPLETION_ROUTINE,
    Context: WDFCONTEXT,
) -> BOOLEAN {
    let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
    let mut Status: NTSTATUS;

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Stack) as PVOID,
        core::mem::size_of::<IO_STACK_LOCATION>(),
    );
    Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
    Stack.Parameters.DeviceIoControl.IoControlCode = IoControlCode;
    Stack.Parameters.Others.Argument1 = Payload;
    WdfRequestWdmFormatUsingStackLocation(Request, core::ptr::addr_of_mut!(Stack));

    WdfRequestSetCompletionRoutine(Request, Completion, Context);

    if WdfRequestSend(
        Request,
        WdfDeviceGetIoTarget((*Hub).m_Device),
        core::ptr::null_mut(),
    ) != 0
    {
        return TRUE;
    }

    /* A refusal with a success status leaves nothing to report */
    Status = WdfRequestGetStatus(Request);
    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Hub %p parent request 0x%lx not sent 0x%lx\n",
            Hub,
            IoControlCode,
            Status
        );
    }

    return (NT_SUCCESS!(Status)) as u8;
}

unsafe extern "system" fn HubCreateParentRequest(Hub: *mut HubFdo, Request: *mut WDFREQUEST) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = (*Hub).m_Device as WDFOBJECT;

    *Request = core::ptr::null_mut();
    Status = WdfRequestCreate(core::ptr::addr_of_mut!(Attributes), WdfDeviceGetIoTarget((*Hub).m_Device), Request);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p parent request create failed 0x%lx\n", Hub, Status);
    }

    return Status;
}

unsafe extern "system" fn HubFindHubInterface(Hub: *mut HubFdo) -> PUSB_INTERFACE_DESCRIPTOR {
    let HighSpeedOrder: [LONG; 4] = [(HUB_PROTOCOL_MULTI_TT as i32), (HUB_PROTOCOL_SINGLE_TT as i32), 0, HUB_PROTOCOL_ANY];
    let OtherOrder: [LONG; 3] = [(HUB_PROTOCOL_SINGLE_TT as i32), 0, HUB_PROTOCOL_ANY];
    let mut Config: PUSB_CONFIGURATION_DESCRIPTOR = (*Hub).m_ConfigDescriptor;
    let mut Interface: PUSB_INTERFACE_DESCRIPTOR;
    let mut Order: *const LONG;
    let mut Count: ULONG;
    let mut Index: ULONG;

    let HubSpeedValue = (*Hub).m_Parent.HubSpeed;
    if HubSpeedValue == UsbHighSpeed {
        Order = HighSpeedOrder.as_ptr();
        Count = RTL_NUMBER_OF!(HighSpeedOrder);
    } else if HubSpeedValue == UsbFullSpeed || HubSpeedValue == UsbSuperSpeed {
        Order = OtherOrder.as_ptr();
        Count = RTL_NUMBER_OF!(OtherOrder);
    } else {
        return core::ptr::null_mut();
    }

    Index = 0;
    while Index < Count {
        Interface = USBD_ParseConfigurationDescriptorEx((Config as PVOID).cast(), Config as PVOID, -1, -1, (HUB_CLASS_CODE) as LONG, -1, *Order.add(Index as usize));
        if Interface != core::ptr::null_mut() {
            return Interface;
        }
        Index += 1;
    }

    core::ptr::null_mut()
}

unsafe extern "system" fn HubConfigurationComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Urb: PURB = Context as PURB;
    let Hub: *mut HubFdo = HubFdo::FromDevice(WdfIoTargetGetDevice(Target));
    let mut Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;
    let mut Pipe: PUSBD_PIPE_INFORMATION;

    if NT_SUCCESS!(Status) {
        Pipe = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectConfiguration.Interface.Pipes[0]);

        (*Hub).m_Interrupt.Pipe = (*Pipe).PipeHandle;
        (*Hub).m_ConfigurationHandle = (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationHandle;
        (*Hub).m_InterruptMaxPacket = (*Pipe).MaximumPacketSize;

        if (*Hub).m_ParentInfo.DeviceDescriptor.bcdUSB >= 0x0300 &&
            (*Pipe).MaximumPacketSize != (HUB_30_MAX_STATUS_PACKET as u16)
        {
            DPRINT1!("Hub %p SuperSpeed status endpoint packet size %u\n", Hub, (*Pipe).MaximumPacketSize as core::ffi::c_uint);
        }

        if (*Hub).m_ParentInfo.DeviceDescriptor.bcdUSB >= 0x0300 &&
            (*Pipe).MaximumPacketSize > (HUB_30_MAX_STATUS_PACKET as u16)
        {
            Status = STATUS_INVALID_HW_PROFILE;
        }
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p set configuration failed 0x%lx, URB status 0x%lx\n",
                Hub, Status, (*Urb).__bindgen_anon_1.UrbHeader.Status);
    }

    WdfObjectDelete((Request).cast());
    ExFreePool((Urb).cast());

    (*Hub).Post(if NT_SUCCESS!(Status) { HubEvent_ConfigurationSet } else { HubEvent_ConfigurationFailed });
}

unsafe extern "system" fn HubPipeResetComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);

    if !NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!(
            "Hub %p status change pipe reset failed 0x%lx, URB status 0x%lx\n",
            Hub,
            (*Params).IoStatus.__bindgen_anon_1.Status,
            (*Hub).m_PipeUrb.Hdr.Status
        );
    }

    (*Hub).m_Control.Reuse();
    (*Hub).Post(if NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        HubEvent_PipeResetDone
    } else {
        HubEvent_PipeResetFailed
    });
}

unsafe extern "system" fn HubResetComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;
    let Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;
    let mut Flags: UCXHUB_RESET_FLAGS = core::mem::zeroed();

    UNREFERENCED_PARAMETER!(Target);

    if NT_SUCCESS!(Status) {
        DPRINT!("Hub %p reset by parent, flags 0x%lx\n", Hub, (*Hub).m_ResetFlags);
    } else {
        DPRINT1!("Hub %p reset by parent failed 0x%lx\n", Hub, Status);
    }

    Flags.AsUlong = (*Hub).m_ResetFlags;
    if NT_SUCCESS!(Status) && Flags.HostContextLost() != 0 {
        (*Hub).MarkDevicesProgrammingLost();
    }

    WdfObjectDelete((Request).cast());

    if NT_SUCCESS!(Status) {
        (*Hub).Post(HubEvent_ResetDone);
    } else if Status == STATUS_NO_SUCH_DEVICE {
        (*Hub).Post(HubEvent_ResetFailedOnRemoval);
    } else {
        (*Hub).Post(HubEvent_ResetFailed);
    }
}

unsafe extern "system" fn HubParentInfoComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;
    let mut Status: NTSTATUS = (*Params).IoStatus.__bindgen_anon_1.Status;
    let mut Open: WDF_IO_TARGET_OPEN_PARAMS = core::mem::zeroed();
    let mut RootTarget: WDFIOTARGET = core::ptr::null_mut();

    UNREFERENCED_PARAMETER!(Target);

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p parent hub info failed 0x%lx\n", Hub, Status);
    } else {
        Status = WdfIoTargetCreate(
            (*Hub).m_Device,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(RootTarget),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p root hub target create failed 0x%lx\n", Hub, Status);
        }
    }

    if NT_SUCCESS!(Status) {
        WDF_IO_TARGET_OPEN_PARAMS_INIT_EXISTING_DEVICE(core::ptr::addr_of_mut!(Open), (*Hub).m_ParentInfo.RootHubPdo);

        Status = WdfIoTargetOpen(RootTarget, core::ptr::addr_of_mut!(Open));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Hub %p root hub target open on %p failed 0x%lx\n",
                Hub,
                (*Hub).m_ParentInfo.RootHubPdo,
                Status
            );
            WdfObjectDelete((RootTarget).cast());
        } else {
            if !(*Hub).m_RootHubTarget.is_null() {
                WdfObjectDelete(((*Hub).m_RootHubTarget).cast());
            }
            (*Hub).m_RootHubTarget = RootTarget;
        }
    }

    if NT_SUCCESS!(Status) && ((*Hub).m_ParentInfo.Flags & HUB_PARENT_DISABLE_LPM) != 0 {
        (*Hub).SetFlag(HubFlag_DisableLpm);
    }

    WdfObjectDelete((Request).cast());
    (*Hub).Post(if NT_SUCCESS!(Status) {
        HubEvent_IoctlDone
    } else {
        HubEvent_IoctlFailed
    });
}

impl HubMachine {
    pub unsafe fn ResetHub(&mut self) {
        let this_: *mut Self = self;
        let mut Request: WDFREQUEST = core::mem::zeroed();

        if !NT_SUCCESS!(HubCreateParentRequest((*this_).m_Hub, core::ptr::addr_of_mut!(Request))) {
            (*(*this_).m_Hub).Post(HubEvent_ResetFailed);
            return;
        }

        (*(*this_).m_Hub).m_ResetFlags = 0;
        DPRINT!("Hub %p asking parent for a reset\n", (*this_).m_Hub);

        if HubSendToParent(
            (*this_).m_Hub,
            Request,
            IOCTL_UCXHUB_RESET_PORT_ASYNC,
            core::ptr::addr_of_mut!((*(*this_).m_Hub).m_ResetFlags) as PVOID,
            Some(HubResetComplete),
            (*this_).m_Hub as WDFCONTEXT,
        ) == 0
        {
            WdfObjectDelete((Request).cast());
            (*(*this_).m_Hub).Post(HubEvent_ResetFailed);
        }
    }
    pub unsafe fn ResetStatusChangePipe(&mut self) {
        let this_: *mut Self = self;
        let Urb: *mut _URB_PIPE_REQUEST = core::ptr::addr_of_mut!(((*(*this_).m_Hub)).m_PipeUrb);

        RtlZeroMemory!(Urb as *mut _, core::mem::size_of::<_URB_PIPE_REQUEST>());
        (*Urb).Hdr.Length = core::mem::size_of::<_URB_PIPE_REQUEST>() as _;
        (*Urb).Hdr.Function = URB_FUNCTION_SYNC_RESET_PIPE_AND_CLEAR_STALL as _;
        (*Urb).Hdr.UsbdDeviceHandle = ((*(*this_).m_Hub).UsbDevice()).cast();
        (*Urb).PipeHandle = (*(*this_).m_Hub).m_Interrupt.Pipe;

        if HubSendToParent((*this_).m_Hub, (*(*this_).m_Hub).m_Control.Request, IOCTL_INTERNAL_USB_SUBMIT_URB as _, Urb as *mut _, Some(HubPipeResetComplete), ((*this_).m_Hub).cast()) == 0
        {
            (*(*this_).m_Hub).m_Control.Reuse();
            (*(*this_).m_Hub).Post(HubEvent_PipeResetFailed as _);
        }
    }
    pub unsafe fn SelectHubConfiguration(&mut self) {
        let this_: *mut Self = self;
        let mut List: [USBD_INTERFACE_LIST_ENTRY; 2] = core::mem::zeroed();
        let mut Interface: PUSB_INTERFACE_DESCRIPTOR;
        let mut Request: WDFREQUEST = core::ptr::null_mut();
        let mut Urb: PURB = core::ptr::null_mut();

        'Failed: {
            Interface = HubFindHubInterface((*this_).m_Hub);
            if Interface.is_null()
                || (*Interface).bInterfaceClass != (HUB_CLASS_CODE as u8)
                || (*Interface).bNumEndpoints == 0
            {
                DPRINT1!("Hub %p has no usable hub interface\n", (*this_).m_Hub);
                break 'Failed;
            }

            RtlZeroMemory!(
                core::ptr::addr_of_mut!(List) as PVOID,
                core::mem::size_of::<[USBD_INTERFACE_LIST_ENTRY; 2]>(),
            );
            List[0].InterfaceDescriptor = Interface;

            Urb = USBD_CreateConfigurationRequestEx(
                (*(*this_).m_Hub).m_ConfigDescriptor,
                core::ptr::addr_of_mut!(List) as *mut USBD_INTERFACE_LIST_ENTRY,
            );
            if Urb.is_null() {
                DPRINT1!("Hub %p select configuration URB not built\n", (*this_).m_Hub);
                break 'Failed;
            }

            DPRINT!(
                "Hub %p selecting interface %u protocol %u\n",
                (*this_).m_Hub,
                (*Interface).bInterfaceNumber,
                (*Interface).bInterfaceProtocol
            );

            if !NT_SUCCESS!(HubCreateParentRequest((*this_).m_Hub, core::ptr::addr_of_mut!(Request))) {
                break 'Failed;
            }

            if HubSendToParent(
                (*this_).m_Hub,
                Request,
                IOCTL_INTERNAL_USB_SUBMIT_URB,
                Urb as PVOID,
                Some(HubConfigurationComplete),
                Urb as WDFCONTEXT,
            ) != 0
            {
                return;
            }
        }

        // Failed:
        if !Request.is_null() {
            WdfObjectDelete((Request).cast());
        }
        if !Urb.is_null() {
            ExFreePool(Urb as PVOID);
        }

        (*(*this_).m_Hub).Post(HubEvent_ConfigurationFailed);
    }
    pub unsafe fn GetParentInfo(&mut self) {
        let this_: *mut Self = self;
        let mut Request: WDFREQUEST = core::mem::zeroed();

        if !NT_SUCCESS!(HubCreateParentRequest(
            (*this_).m_Hub,
            core::ptr::addr_of_mut!(Request),
        )) {
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
            return;
        }

        if HubSendToParent(
            (*this_).m_Hub,
            Request,
            IOCTL_UCXHUB_GET_HUB_INFO,
            core::ptr::addr_of_mut!((*(*this_).m_Hub).m_ParentInfo) as PVOID,
            Some(HubParentInfoComplete),
            (*this_).m_Hub as WDFCONTEXT,
        ) == 0
        {
            WdfObjectDelete((Request).cast());
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
        }
    }
    pub unsafe fn WasResetByParent(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Context = (*(*this_).m_Hub).m_Parent.Header.Context;

        if (((*(*this_).m_Hub).m_Parent.ParentResetDuringResume).unwrap_unchecked())(Context) == 0 {
            return FALSE;
        }

        if (((*(*this_).m_Hub).m_Parent.ParentLostStateDuringResume).unwrap_unchecked())(Context) != 0 {
            DPRINT!("Hub %p lost controller programming on resume\n", (*this_).m_Hub);
            (*(*this_).m_Hub).MarkDevicesProgrammingLost();
        }

        return TRUE;
    }
}
