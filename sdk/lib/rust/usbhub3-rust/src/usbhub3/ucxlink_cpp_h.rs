use crate::prelude::*;
use ntkrnl_sys::ddk::IO_STACK_LOCATION;
use core::ffi::c_void;






unsafe extern "system" fn HubSendUcxIoctl(Hub: *mut HubFdo, Target: WDFIOTARGET, IoControlCode: ULONG, Payload: PVOID, Request: WDFREQUEST, Completion: PFN_WDF_REQUEST_COMPLETION_ROUTINE) {
    let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
    let mut Status: NTSTATUS;

    RtlZeroMemory!(core::ptr::addr_of_mut!(Stack) as PVOID, core::mem::size_of::<IO_STACK_LOCATION>());
    Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
    Stack.Parameters.DeviceIoControl.IoControlCode = IoControlCode;
    Stack.Parameters.Others.Argument1 = Payload;
    WdfRequestWdmFormatUsingStackLocation(Request, core::ptr::addr_of_mut!(Stack));

    WdfRequestSetCompletionRoutine(Request, Completion, Hub as PVOID);

    if WdfRequestSend(Request, Target, core::ptr::null_mut()) != 0 {
        return;
    }

    Status = WdfRequestGetStatus(Request);
    DPRINT1!("Hub %p UCX request 0x%lx not sent 0x%lx\n", Hub, IoControlCode, Status);

    WdfObjectDelete((Request).cast());
    (*Hub).Post(HubEvent_IoctlFailed);
}

unsafe extern "system" fn HubCreateUcxRequest(
    Hub: *mut HubFdo,
    Target: WDFIOTARGET,
    Request: *mut WDFREQUEST,
) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Hub).m_Device).cast();

    *Request = core::ptr::null_mut();
    Status = WdfRequestCreate(core::ptr::addr_of_mut!(Attributes), Target, Request);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p UCX request create failed 0x%lx\n", Hub, Status);
    }

    return Status;
}

unsafe extern "system" fn HubIoctlComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;

    UNREFERENCED_PARAMETER!(Target);

    (*Hub).Post(if NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        HubEvent_IoctlDone
    } else {
        HubEvent_IoctlFailed
    });
    WdfObjectDelete((Request).cast());
}

unsafe extern "system" fn HubRoot20PortsComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    if !NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!("Hub %p root hub 2.0 port info failed 0x%lx\n", Context, (*Params).IoStatus.__bindgen_anon_1.Status);
    }

    HubIoctlComplete(Request, Target, Params, Context);
}
unsafe extern "system" fn HubRoot30PortsComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    if !NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!("Hub %p root hub 3.0 port info failed 0x%lx\n", Context, (*Params).IoStatus.__bindgen_anon_1.Status);
    }

    HubIoctlComplete(Request, Target, Params, Context);
}

unsafe extern "system" fn HubControllerHubInfoComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    if !NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status) {
        DPRINT1!("Hub %p hub info update in UCX failed 0x%lx\n", Context, (*Params).IoStatus.__bindgen_anon_1.Status);
    }

    HubIoctlComplete(Request, Target, Params, Context);
}

unsafe extern "system" fn HubRootHubInfoComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Hub: *mut HubFdo = Context as *mut HubFdo;
    let Succeeded: BOOLEAN = (NT_SUCCESS!((*Params).IoStatus.__bindgen_anon_1.Status)) as u8;

    UNREFERENCED_PARAMETER!(Target);

    if Succeeded != 0 {
        (*Hub).m_Interrupt.Pipe = (*Hub).m_RootHubInfo.InterruptPipe;
        (*Hub).m_ParentInfo.U1ExitLatency = (*Hub).m_RootHubInfo.Info.MaxU1ExitLatency;
        (*Hub).m_ParentInfo.U2ExitLatency = (*Hub).m_RootHubInfo.Info.MaxU2ExitLatency;
        DPRINT!(
            "Hub %p root hub has %u 2.0 and %u 3.0 ports\n",
            Hub,
            (*Hub).m_RootHubInfo.Info.NumberOf20Ports,
            (*Hub).m_RootHubInfo.Info.NumberOf30Ports
        );
    } else {
        DPRINT1!(
            "Hub %p root hub info failed 0x%lx\n",
            Hub,
            (*Params).IoStatus.__bindgen_anon_1.Status
        );
    }

    (*Hub).Post(if Succeeded != 0 {
        HubEvent_IoctlDone
    } else {
        HubEvent_IoctlFailed
    });
    WdfObjectDelete((Request).cast());
}

unsafe extern "system" fn HubHasMultiTtInterface(Config: PUSB_CONFIGURATION_DESCRIPTOR) -> BOOLEAN {
    let mut Current: PUCHAR = Config as PUCHAR;
    let mut End: PUCHAR = Current.add((*Config).wTotalLength as usize);
    let mut Common: PUSB_COMMON_DESCRIPTOR = core::ptr::null_mut();
    let mut Interface: PUSB_INTERFACE_DESCRIPTOR = core::ptr::null_mut();

    while Current.add(core::mem::size_of::<USB_COMMON_DESCRIPTOR>()) <= End {
        Common = Current as PUSB_COMMON_DESCRIPTOR;
        if (*Common).bLength == 0 {
            break;
        }

        if (*Common).bDescriptorType == (USB_INTERFACE_DESCRIPTOR_TYPE as u8)
            && Current.add(core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>()) <= End
        {
            Interface = Current as PUSB_INTERFACE_DESCRIPTOR;
            if (*Interface).bInterfaceClass == (HUB_INTERFACE_CLASS as u8)
                && (*Interface).bInterfaceProtocol == (HUB_PROTOCOL_MULTI_TT as u8)
            {
                return TRUE;
            }
        }

        Current = Current.add((*Common).bLength as usize);
    }

    return FALSE;
}
#[no_mangle]
pub unsafe extern "system" fn HubRequestReservedIo(Hub: *mut HubFdo) {
    let mut Info: UCXHUB_FORWARD_PROGRESS_INFO = core::mem::zeroed();
    let mut Argument: WDF_MEMORY_DESCRIPTOR = core::mem::zeroed();
    let Status: NTSTATUS;

    PAGED_CODE!();

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Info) as PVOID,
        core::mem::size_of::<UCXHUB_FORWARD_PROGRESS_INFO>(),
    );
    Info.Version = 1;
    Info.Size = core::mem::size_of::<UCXHUB_FORWARD_PROGRESS_INFO>() as ULONG;
    Info.Device = (*Hub).UsbDevice();
    Info.ControlPipeMaxTransferSize = HUB_FORWARD_PROGRESS_CONTROL;
    Info.NumberOfPipes = 1;
    (*Info.Pipes.as_mut_ptr().add(0 as usize)).PipeHandle = (*Hub).m_Interrupt.Pipe;
    (*Info.Pipes.as_mut_ptr().add(0 as usize)).ReservedTransferLimit =
        if (*Hub).IsRootHub() != 0 {
            (*Hub).m_Interrupt.BitmapMaxBytes
        } else {
            ((*Hub).m_InterruptMaxPacket) as _
        };

    WDF_MEMORY_DESCRIPTOR_INIT_BUFFER(
        (core::ptr::addr_of_mut!(Argument) as PVOID).cast(),
        core::ptr::addr_of_mut!(Info) as PVOID,
        (core::mem::size_of::<UCXHUB_FORWARD_PROGRESS_INFO>()) as _,
    );

    Status = WdfIoTargetSendInternalIoctlOthersSynchronously(
        (*Hub).m_RootHubTarget,
        core::ptr::null_mut(),
        IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS,
        core::ptr::addr_of_mut!(Argument),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p forward progress notification failed 0x%lx\n", Hub, Status);
    }
}

impl HubMachine {
    pub unsafe fn QueryControllerInfo(&mut self) {
        let this_: *mut Self = self;
        /* A hub with the full size stack interface gets the 8 byte aligned layout */
        ((*(*this_).m_Hub).m_Stack.QueryControllerBus.unwrap_unchecked())((*(*this_).m_Hub).UsbDevice(), core::ptr::addr_of_mut!((*(*this_).m_Hub).m_ControllerInfo) as PUCXHUB_CONTROLLER_INFO);
    }
    pub unsafe fn GetRootHubInfo(&mut self) {
        let this_: *mut Self = self;
        let Target: WDFIOTARGET = WdfDeviceGetIoTarget((*(*this_).m_Hub).m_Device);
        let mut Request: WDFREQUEST = core::ptr::null_mut();

        if !NT_SUCCESS!(HubCreateUcxRequest((*this_).m_Hub, Target, &mut Request)) {
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
            return;
        }

        (*(*this_).m_Hub).m_RootHubInfo.Info.Size =
            core::mem::size_of_val(&(*(*this_).m_Hub).m_RootHubInfo) as _;

        HubSendUcxIoctl(
            (*this_).m_Hub,
            Target,
            IOCTL_UCXHUB_ROOTHUB_GET_INFO,
            core::ptr::addr_of_mut!((*(*this_).m_Hub).m_RootHubInfo) as PVOID,
            Request,
            Some(HubRootHubInfoComplete),
        );
    }
    pub unsafe fn GetRootHub20Ports(&mut self) {
        let this_: *mut Self = self;
        let mut Count: ULONG = ((*(*this_).m_Hub).m_RootHubInfo.Info.NumberOf20Ports) as ULONG;
        let mut Target: WDFIOTARGET = WdfDeviceGetIoTarget((*(*this_).m_Hub).m_Device);
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Payload: PROOTHUB_20PORTS_INFO = core::ptr::null_mut();
        let mut Entries: PROOTHUB_20PORT_INFO = core::ptr::null_mut();
        let mut Block: WDFMEMORY = core::ptr::null_mut();
        let mut PayloadMemory: WDFMEMORY = core::ptr::null_mut();
        let mut Request: WDFREQUEST = core::ptr::null_mut();
        let mut Buffer: PVOID = core::ptr::null_mut();
        let mut Index: ULONG = 0;

        if Count == 0
        {
            (*(*this_).m_Hub).m_Root20Ports = core::ptr::null_mut();
            (*(*this_).m_Hub).Post(HubEvent_IoctlDone);
            return;
        }

        if !NT_SUCCESS!(HubCreateUcxRequest((*this_).m_Hub, Target, core::ptr::addr_of_mut!(Request)))
        {
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
            return;
        }

        'failed: {
            WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
            Attributes.ParentObject = ((*(*this_).m_Hub).m_Device).cast();

            if !NT_SUCCESS!(WdfMemoryCreate(
                core::ptr::addr_of_mut!(Attributes),
                NonPagedPool,
                HUB_TAG_PORT,
                (Count as usize) * (core::mem::size_of::<ROOTHUB_20PORT_INFO>() + core::mem::size_of::<PVOID>()),
                core::ptr::addr_of_mut!(Block),
                core::ptr::addr_of_mut!(Buffer),
            ))
            {
                DPRINT1!("Hub %p no memory for %lu root 2.0 ports\n", (*this_).m_Hub, Count);
                break 'failed;
            }

            (*(*this_).m_Hub).m_Root20Ports = Buffer as *mut PROOTHUB_20PORT_INFO;
            Entries = (*(*this_).m_Hub).m_Root20Ports.add(Count as usize) as PROOTHUB_20PORT_INFO;

            Index = 0;
            while Index < Count
            {
                *(*(*this_).m_Hub).m_Root20Ports.add(Index as usize) = Entries.add(Index as usize);
                (*Entries.add(Index as usize)).MinorRevision = 0;
                (*Entries.add(Index as usize)).HubDepth = 0;
                Index += 1;
            }

            WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
            Attributes.ParentObject = (Request).cast();

            if !NT_SUCCESS!(WdfMemoryCreate(
                core::ptr::addr_of_mut!(Attributes),
                NonPagedPool,
                HUB_TAG_PORT,
                core::mem::size_of::<ROOTHUB_20PORTS_INFO>(),
                core::ptr::addr_of_mut!(PayloadMemory),
                core::ptr::addr_of_mut!(Payload) as *mut PVOID,
            ))
            {
                DPRINT1!("Hub %p no memory for the 2.0 port info request\n", (*this_).m_Hub);
                break 'failed;
            }

            (*Payload).Size = core::mem::size_of::<ROOTHUB_20PORTS_INFO>() as _;
            (*Payload).NumberOfPorts = Count as USHORT;
            (*Payload).PortInfoSize = core::mem::size_of::<ROOTHUB_20PORT_INFO>() as _;
            (*Payload).PortInfoArray = (*(*this_).m_Hub).m_Root20Ports;

            HubSendUcxIoctl((*this_).m_Hub, Target, IOCTL_UCXHUB_ROOTHUB_GET_20PORT_INFO, Payload as PVOID, Request, Some(HubRoot20PortsComplete));
            return;
        }

        // Failed:
        WdfObjectDelete((Request).cast());
        if !Block.is_null()
        {
            WdfObjectDelete((Block).cast());
            (*(*this_).m_Hub).m_Root20Ports = core::ptr::null_mut();
        }
        (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
    }
    pub unsafe fn GetRootHub30Ports(&mut self) {
        let this_: *mut Self = self;
        let Count: ULONG = ((*(*this_).m_Hub).m_RootHubInfo.Info.NumberOf30Ports) as ULONG;
        let Target: WDFIOTARGET = WdfDeviceGetIoTarget((*(*this_).m_Hub).m_Device);
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Payload: PROOTHUB_30PORTS_INFO = core::ptr::null_mut();
        let mut Entries: PROOTHUB_30PORT_INFO_EX = core::ptr::null_mut();
        let mut Speeds: PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED = core::ptr::null_mut();
        let mut Block: WDFMEMORY = core::ptr::null_mut();
        let mut PayloadMemory: WDFMEMORY = core::ptr::null_mut();
        let mut Request: WDFREQUEST = core::ptr::null_mut();
        let mut Buffer: PVOID = core::ptr::null_mut();
        let mut Index: ULONG;

        if Count == 0
        {
            (*(*this_).m_Hub).m_Root30Ports = core::ptr::null_mut();
            (*(*this_).m_Hub).Post(HubEvent_IoctlDone);
            return;
        }

        if !NT_SUCCESS!(HubCreateUcxRequest((*this_).m_Hub, Target, core::ptr::addr_of_mut!(Request)))
        {
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
            return;
        }

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = ((*(*this_).m_Hub).m_Device).cast();

        'failed: {
            // ucxlink.cpp:329: per port, a pointer slot + the info + its speed table.
            let BlockSize: usize = Count as usize
                * (core::mem::size_of::<PVOID>()
                    + core::mem::size_of::<ROOTHUB_30PORT_INFO_EX>()
                    + HUB_ROOT_PORT_MAX_SPEEDS as usize
                        * core::mem::size_of::<USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED>());
            if !NT_SUCCESS!(WdfMemoryCreate(core::ptr::addr_of_mut!(Attributes),
                                            NonPagedPool,
                                            HUB_TAG_PORT,
                                            BlockSize,
                                            core::ptr::addr_of_mut!(Block),
                                            core::ptr::addr_of_mut!(Buffer)))
            {
                DPRINT1!("Hub %p no memory for %lu root 3.0 ports\n", (*this_).m_Hub, Count);
                break 'failed;
            }

            (*(*this_).m_Hub).m_Root30Ports = Buffer as *mut PROOTHUB_30PORT_INFO_EX;
            Entries = (*(*this_).m_Hub).m_Root30Ports.add(Count as usize) as PROOTHUB_30PORT_INFO_EX;
            Speeds = Entries.add(Count as usize) as PUSB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED;

            Index = 0;
            while Index < Count
            {
                *((*(*this_).m_Hub).m_Root30Ports.add(Index as usize)) = Entries.add(Index as usize);
                (*Entries.add(Index as usize)).Info.MinorRevision = 0;
                (*Entries.add(Index as usize)).Info.HubDepth = 0;
                (*Entries.add(Index as usize)).Speeds = Speeds.add((Index * HUB_ROOT_PORT_MAX_SPEEDS) as usize);
                (*Entries.add(Index as usize)).SpeedsCount = 0;
                (*Entries.add(Index as usize)).MaxSpeedsCount = (HUB_ROOT_PORT_MAX_SPEEDS as u16);
                Index += 1;
            }

            WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
            Attributes.ParentObject = (Request).cast();

            if !NT_SUCCESS!(WdfMemoryCreate(core::ptr::addr_of_mut!(Attributes),
                                            NonPagedPool,
                                            HUB_TAG_PORT,
                                            core::mem::size_of::<PROOTHUB_30PORTS_INFO>(),
                                            core::ptr::addr_of_mut!(PayloadMemory),
                                            core::ptr::addr_of_mut!(Payload) as *mut PVOID))
            {
                DPRINT1!("Hub %p no memory for the 3.0 port info request\n", (*this_).m_Hub);
                break 'failed;
            }

            (*Payload).Size = core::mem::size_of::<PROOTHUB_30PORTS_INFO>() as _;
            (*Payload).NumberOfPorts = Count as USHORT;
            (*Payload).PortInfoSize = core::mem::size_of::<ROOTHUB_30PORT_INFO_EX>() as _;
            (*Payload).PortInfoArray = (*(*this_).m_Hub).m_Root30Ports as *mut PROOTHUB_30PORT_INFO;

            HubSendUcxIoctl((*this_).m_Hub, Target, IOCTL_UCXHUB_ROOTHUB_GET_30PORT_INFO, Payload as PVOID, Request, Some(HubRoot30PortsComplete));
            return;
        }

        // Failed:
        WdfObjectDelete((Request).cast());
        if !Block.is_null()
        {
            WdfObjectDelete((Block).cast());
            (*(*this_).m_Hub).m_Root30Ports = core::ptr::null_mut();
        }
        (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
    }
    pub unsafe fn UpdateControllerHubInfo(&mut self) {
        let this_: *mut Self = self;
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Payload: PUSBDEVICE_HUB_INFO = core::ptr::null_mut();
        let mut PayloadMemory: WDFMEMORY = core::ptr::null_mut();
        let mut Request: WDFREQUEST = core::ptr::null_mut();
        let Ports: ULONG = (*(*this_).m_Hub).m_PortCount;

        if !NT_SUCCESS!(HubCreateUcxRequest((*this_).m_Hub, (*(*this_).m_Hub).m_RootHubTarget, core::ptr::addr_of_mut!(Request))) {
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
            return;
        }

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = (Request).cast();

        if !NT_SUCCESS!(WdfMemoryCreate(
            core::ptr::addr_of_mut!(Attributes),
            NonPagedPool,
            HUB_TAG_HUB,
            core::mem::size_of::<USBDEVICE_HUB_INFO>(),
            core::ptr::addr_of_mut!(PayloadMemory),
            core::ptr::addr_of_mut!(Payload) as *mut PVOID,
        )) {
            DPRINT1!("Hub %p no memory for the UCX hub info request\n", (*this_).m_Hub);
            WdfObjectDelete((Request).cast());
            (*(*this_).m_Hub).Post(HubEvent_IoctlFailed);
            return;
        }

        RtlZeroMemory!(Payload as PVOID, core::mem::size_of::<USBDEVICE_HUB_INFO>());
        (*Payload).Header.Size = core::mem::size_of::<USBDEVICE_HUB_INFO>() as ULONG;
        (*Payload).Header.Hub = (*(*this_).m_Hub).UsbDevice();
        (*Payload).Header.UsbDevice = (*(*this_).m_Hub).UsbDevice();
        (*Payload).NumberOfPorts = Ports;

        if (*(*this_).m_Hub).m_Parent.HubSpeed == UsbHighSpeed {
            (*(*this_).m_Hub).SetFlag(HubFlag_TtHub);
            (*Payload).NumberOfTTs = 1;

            if !(*(*this_).m_Hub).m_ConfigDescriptor.is_null()
                && ((HubHasMultiTtInterface((*(*this_).m_Hub).m_ConfigDescriptor)) != 0)
            {
                (*(*this_).m_Hub).SetFlag(HubFlag_MultiTtHub);
                (*Payload).NumberOfTTs = Ports;
            }

            (*Payload).TTThinkTime = (((*(*this_).m_Hub).m_HubDescriptor.Usb20.wHubCharacteristics >> 5) & 0x3) as _;
        }

        DPRINT!(
            "Hub %p telling UCX of %lu ports, %lu TTs\n",
            (*this_).m_Hub,
            Ports,
            (*Payload).NumberOfTTs as ULONG
        );
        HubSendUcxIoctl(
            (*this_).m_Hub,
            (*(*this_).m_Hub).m_RootHubTarget,
            IOCTL_UCXHUB_DEVICE_HUB_INFO,
            (Payload).cast(),
            Request,
            Some(HubControllerHubInfoComplete),
        );
    }
}
