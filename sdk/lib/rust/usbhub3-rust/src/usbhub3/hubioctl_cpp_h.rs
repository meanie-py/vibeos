use crate::usbhub3::hubregistry_cpp_h::HubSaveUxdState;
use crate::prelude::*;
use ntkrnl_sys::ddk::{IO_STACK_LOCATION, PACCESS_TOKEN, PCUNICODE_STRING, SECURITY_SUBJECT_CONTEXT, SeCaptureSubjectContext, SeLockSubjectContext, SeReleaseSubjectContext, SeTokenIsAdmin, SeUnlockSubjectContext};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static HubTagUserRequest: [u8; 22] = *b"User Mode FDO Request\0";





unsafe extern "system" fn HubIoCallerIsAdmin() -> NTSTATUS {
    let mut Subject: SECURITY_SUBJECT_CONTEXT = core::mem::zeroed();
    let mut Token: PACCESS_TOKEN;
    let mut Admin: BOOLEAN;

    PAGED_CODE!();

    SeCaptureSubjectContext(core::ptr::addr_of_mut!(Subject));
    SeLockSubjectContext(core::ptr::addr_of_mut!(Subject));

    Token = if !(*core::ptr::addr_of!(Subject)).ClientToken.is_null() {
        (*core::ptr::addr_of!(Subject)).ClientToken
    } else {
        (*core::ptr::addr_of!(Subject)).PrimaryToken
    };
    Admin = (!Token.is_null() && SeTokenIsAdmin(Token) != 0) as BOOLEAN;

    SeUnlockSubjectContext(core::ptr::addr_of_mut!(Subject));
    SeReleaseSubjectContext(core::ptr::addr_of_mut!(Subject));

    if Admin != 0 {
        STATUS_SUCCESS
    } else {
        STATUS_UNSUCCESSFUL
    }
}

unsafe extern "system" fn HubIoStripLinkPrefix(Link: PCUNICODE_STRING, Bytes: PULONG) -> PWCHAR {
    let mut Cursor: PWCHAR = (*Link).Buffer;
    let mut End: PWCHAR;

    *Bytes = 0;
    if Cursor.is_null() {
        return core::ptr::null_mut();
    }

    End = Cursor.add((*Link).Length as usize / core::mem::size_of::<u16>());

    if Cursor < End && *Cursor == 0x005Cu16 {
        Cursor = Cursor.add(1);
        while Cursor < End {
            if *Cursor == 0x005Cu16 || *Cursor == UNICODE_NULL {
                break;
            }
            Cursor = Cursor.add(1);
        }

        if Cursor < End && *Cursor == 0x005Cu16 {
            Cursor = Cursor.add(1);
        }
    }

    *Bytes = (End.offset_from(Cursor) as usize * core::mem::size_of::<u16>()) as ULONG;
    return Cursor;
}

unsafe extern "system" fn HubIoValidate(
    Hub: *mut HubFdo,
    MinInput: usize,
    InputLength: usize,
    Buffer: PVOID,
    MinOutput: usize,
    OutputLength: usize,
) -> NTSTATUS {
    let mut PortNumber: ULONG;

    if (((*Hub).HasFlag(HubFlag_Configured)) == 0) {
        DPRINT1!("Hub %p is not configured, user request refused\n", Hub);
        return STATUS_UNSUCCESSFUL;
    }

    if InputLength < MinInput {
        DPRINT1!("Hub %p user request input %lu bytes, needs %lu\n", Hub, InputLength as ULONG, MinInput as ULONG);
        return STATUS_INVALID_PARAMETER;
    }

    if OutputLength < MinOutput {
        DPRINT1!("Hub %p user request output %lu bytes, needs %lu\n", Hub, OutputLength as ULONG, MinOutput as ULONG);
        return STATUS_BUFFER_TOO_SMALL;
    }

    if MinInput >= core::mem::size_of::<ULONG>() {
        PortNumber = *(Buffer as PULONG);
        if PortNumber == 0 || PortNumber > (*Hub).m_PortCount {
            DPRINT1!("Hub %p user request for invalid port %lu\n", Hub, PortNumber);
            return STATUS_INVALID_PARAMETER;
        }
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubIoPrepare(
    Hub: *mut HubFdo,
    Request: WDFREQUEST,
    MinInput: usize,
    InputLength: usize,
    MinOutput: usize,
    OutputLength: usize,
    Buffer: *mut PVOID,
) -> NTSTATUS {
    let mut Status: NTSTATUS;

    Status = WdfRequestRetrieveOutputBuffer(Request, OutputLength, Buffer, core::ptr::null_mut());
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p request %p has no output buffer 0x%lx\n", Hub, Request, Status);
        *Buffer = core::ptr::null_mut();
        return Status;
    }

    return HubIoValidate(Hub, MinInput, InputLength, *Buffer, MinOutput, OutputLength);
}
unsafe extern "system" fn HubIoLockChild(Hub: *mut HubFdo, PortNumber: USHORT) -> *mut HubPdo {
    let mut Device: WDFDEVICE = core::ptr::null_mut();
    let mut Pdo: *mut HubPdo;

    WdfFdoLockStaticChildListForIteration((*Hub).m_Device);

    loop {
        Device = WdfFdoRetrieveNextStaticChild((*Hub).m_Device, Device, WdfRetrievePresentChildren);
        if Device.is_null() {
            break;
        }
        Pdo = HubGetPdoContext(Device);
        if (*Pdo).m_PortNumber == PortNumber {
            return Pdo;
        }
    }

    core::ptr::null_mut()
}

unsafe extern "system" fn HubIoUnlockChildren(Hub: *mut HubFdo) {
    WdfFdoUnlockStaticChildListFromIteration((*Hub).m_Device);
}
unsafe extern "system" fn HubIoForward(Hub: *mut HubFdo, Request: WDFREQUEST) {
    let mut Options: WDF_REQUEST_SEND_OPTIONS = core::mem::zeroed();

    WdfRequestFormatRequestUsingCurrentType(Request);
    WDF_REQUEST_SEND_OPTIONS_INIT(&mut Options, WDF_REQUEST_SEND_OPTION_SEND_AND_FORGET);

    if WdfRequestSend(Request, WdfDeviceGetIoTarget((*Hub).m_Device), &mut Options) == 0 {
        DPRINT1!("Hub %p forwarding request %p failed 0x%lx\n", Hub, Request, WdfRequestGetStatus(Request));
        WdfRequestComplete(Request, WdfRequestGetStatus(Request));
    }
}

unsafe extern "system" fn HubIoBuild20Descriptor(Hub: *mut HubFdo, Descriptor: PUSB_HUB_DESCRIPTOR) {
    let mut MaskBytes: ULONG;

    core::ptr::write_bytes(Descriptor as *mut u8, 0, core::mem::size_of::<USB_HUB_DESCRIPTOR>());

    if (*Hub).IsRootHub() == 0 { // C logical `!` (bitwise `!` on a BOOLEAN is always nonzero)
        if (*Hub).m_Parent.HubSpeed == UsbHighSpeed || (*Hub).m_Parent.HubSpeed == UsbFullSpeed {
            core::ptr::copy_nonoverlapping(
                core::ptr::addr_of_mut!((*Hub).m_HubDescriptor.Usb20) as *const u8,
                Descriptor as *mut u8,
                core::mem::size_of::<USB_HUB_DESCRIPTOR>(),
            );
            return;
        }

        if (*Hub).m_Parent.HubSpeed != UsbSuperSpeed {
            return;
        }

        (*Descriptor).wHubCharacteristics = (*Hub).m_HubDescriptor.Usb30.wHubCharacteristics & 0x1F;
        (*Descriptor).bPowerOnToPowerGood = (*Hub).m_HubDescriptor.Usb30.bPowerOnToPowerGood;
        (*Descriptor).bHubControlCurrent = (*Hub).m_HubDescriptor.Usb30.bHubControlCurrent;
    } else {
        (*Descriptor).bPowerOnToPowerGood = 2;
    }

    /* QUIRK: the length stays 9 even when the port masks need more room */
    (*Descriptor).bDescriptorLength = 9;
    (*Descriptor).bDescriptorType = (USB_20_HUB_DESCRIPTOR_TYPE as u8);
    (*Descriptor).bNumberOfPorts = (*Hub).m_PortCount as UCHAR;

    /* Every port removable, then the legacy power control mask all ones */
    MaskBytes = (*Hub).m_PortCount / 8 + 1;
    core::ptr::write_bytes(
        core::ptr::addr_of_mut!((*Descriptor).bRemoveAndPowerMask[MaskBytes as usize]) as *mut u8,
        (0xFF) as u8,
        MaskBytes as usize,
    );
}

unsafe extern "system" fn HubIoPortSpeedIsPlus(Port: *mut HubPort, SpeedId: ULONG, Direction: ULONG) -> BOOLEAN {
    let mut Attribute: *const USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED;
    let mut Index: ULONG;

    Index = 0;
    while Index < (*Port).m_Info.SublinkSpeedAttrCount {
        Attribute = core::ptr::addr_of!((*((*Port).m_Info.SublinkSpeedAttr).add(Index as usize)));
        if (*Attribute).SublinkSpeedAttrID() == SpeedId && (*Attribute).SublinkTypeDir() == Direction {
            return ((*Attribute).LinkProtocol() != USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_PROTOCOL_SS) as BOOLEAN;
        }
        Index += 1;
    }

    return FALSE;
}

unsafe extern "system" fn HubIoDeviceSspCapable(Child: *mut HubChild) -> BOOLEAN {
    let mut Index: ULONG;

    if (*Child).m_SublinkSpeedAttr.is_null() {
        return FALSE;
    }

    Index = 0;
    while Index < (*Child).m_SublinkSpeedAttrCount {
        if (*(*Child).m_SublinkSpeedAttr.add(Index as usize)).LinkProtocol() != USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_PROTOCOL_SS {
            return TRUE;
        }
        Index += 1;
    }

    return FALSE;
}

unsafe extern "system" fn HubIoDeviceRunsSsp(Child: *mut HubChild) -> BOOLEAN {
    let mut Port: *mut HubPort = (*Child).m_Port;
    let mut Extended: USB_PORT_EXT_STATUS = core::mem::zeroed();

    if (*Child).m_SublinkSpeedAttr.is_null() || (*Port).HasProperty(PortProperty_EnhancedSuperSpeed) == 0 {
        return FALSE;
    }

    Extended.AsUlong32 = (*Port).m_Current.ExtendedStatus;

    /* QUIRK: the Tx lookup also uses the Rx sublink speed id */
    return (HubIoPortSpeedIsPlus(Port, Extended.RxSublinkSpeedID(), USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_DIR_RX) != 0
        || HubIoPortSpeedIsPlus(Port, Extended.RxSublinkSpeedID(), USB_DEVICE_CAPABILITY_SUPERSPEEDPLUS_SPEED_DIR_TX) != 0)
        as BOOLEAN;
}

unsafe extern "system" fn HubIoCompleteDescriptor(Request: WDFREQUEST, Status: NTSTATUS, Size: ULONG) {
    if NT_SUCCESS!(Status) {
        WdfRequestCompleteWithInformation(Request, Status, (Size + (HUB_IO_DESCRIPTOR_HEADER as ULONG)) as _);
    } else {
        WdfRequestComplete(Request, Status);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubCompleteFdoDescriptorRequest(Child: *mut HubChild, Request: WDFREQUEST, Status: NTSTATUS, Size: ULONG) {
    HubIoCompleteDescriptor(Request, Status, Size);
    WdfObjectDereferenceWithTag((*Child).m_Object, HubTagUserRequest.as_ptr() as PVOID);
}
unsafe extern "system" fn HubIoGetPortStatus(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Info: *mut HubUserPortStatus = core::ptr::null_mut();
    let mut Index: ULONG;
    let mut Port: *mut HubPort;
    let mut Status: NTSTATUS;

    Status = HubIoPrepare(Hub, Request, core::mem::size_of::<ULONG>(), InputLength, core::mem::size_of::<HubUserPortStatus>(), OutputLength, core::ptr::addr_of_mut!(Info) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        WdfRequestComplete(Request, Status);
        return;
    }

    Index = (*Info).ConnectionIndex;
    RtlZeroMemory!(Info as PVOID, OutputLength);
    (*Info).ConnectionIndex = Index;

    Port = (*Hub).FindPort((Index as USHORT) as ULONG);
    if Port.is_null() {
        DPRINT1!("Hub %p port status: no port %lu\n", Hub, Index);
        WdfRequestCompleteWithInformation(Request, STATUS_INVALID_PARAMETER, (core::mem::size_of::<HubUserPortStatus>()) as _);
        return;
    }

    /* The hub machine completes it through ReplyPortStatus or FailPortStatus */
    (*Hub).m_PortStatusTarget = Port;
    (*Hub).m_PortStatusRequest = Request;
    (*Hub).Post(HubEvent_PortStatusRequest);
}
unsafe extern "system" fn HubIoGetNodeInformation(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Info: PUSB_NODE_INFORMATION = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    Status = HubIoValidate(Hub, 0, InputLength, core::ptr::null_mut(), (HUB_IO_NODE_INFO_SIZE as _), OutputLength);
    if NT_SUCCESS!(Status)
    {
        Status = WdfRequestRetrieveOutputBuffer(Request, OutputLength, core::ptr::addr_of_mut!(Info) as *mut PVOID, core::ptr::null_mut());
        if !NT_SUCCESS!(Status)
        {
            DPRINT1!("Hub %p node information has no output buffer 0x%lx\n", Hub, Status);
        }
    }

    if NT_SUCCESS!(Status)
    {
        RtlZeroMemory!(Info as PVOID, OutputLength);
        (*Info).NodeType = UsbHub;
        (*Info).u.HubInformation.HubIsBusPowered = ((*Hub).m_MaxPortPower == HUB_BUS_POWERED_PORT_POWER) as BOOLEAN;
        HubIoBuild20Descriptor(Hub, core::ptr::addr_of_mut!((*Info).u.HubInformation.HubDescriptor));
    }

    /* QUIRK: the size is reported on failure too */
    WdfRequestCompleteWithInformation(Request, Status, (HUB_IO_NODE_INFO_SIZE as _));
}
unsafe extern "system" fn HubIoGetDriverKeyName(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Name: PUSB_NODE_CONNECTION_DRIVERKEY_NAME = core::ptr::null_mut();
    let mut Index: ULONG;
    let mut Returned: ULONG = 0;
    let mut Pdo: *mut HubPdo = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    'fail: {
        Status = HubIoPrepare(Hub, Request, core::mem::size_of::<ULONG>(), InputLength, (HUB_IO_NAME_SIZE as _), OutputLength, core::ptr::addr_of_mut!(Name) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            break 'fail;
        }

        Index = (*Name).ConnectionIndex;

        Pdo = HubIoLockChild(Hub, Index as USHORT);
        if Pdo.is_null() {
            HubIoUnlockChildren(Hub);
            DPRINT1!("Hub %p driver key name: no device on port %lu\n", Hub, Index);
            Status = STATUS_INVALID_PARAMETER;
            break 'fail;
        }

        RtlZeroMemory!(Name as PVOID, OutputLength);
        (*Name).ConnectionIndex = Index;

        Status = WdfDeviceQueryProperty(
            (*Pdo).m_Device,
            DevicePropertyDriverKeyName,
            (OutputLength - (HUB_IO_NAME_HEADER as usize)) as ULONG,
            core::ptr::addr_of_mut!((*Name).DriverKeyName) as PVOID,
            core::ptr::addr_of_mut!(Returned),
        );
        HubIoUnlockChildren(Hub);

        /* A name that does not fit still reports its size */
        if Status == STATUS_BUFFER_TOO_SMALL {
            Status = STATUS_SUCCESS;
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p driver key name of port %lu failed 0x%lx\n", Hub, Index, Status);
            break 'fail;
        }

        (*Name).ActualLength = Returned + HUB_IO_NAME_SIZE;
        if OutputLength >= (*Name).ActualLength as usize {
            WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, ((*Name).ActualLength) as _);
            return;
        }

        /* A name that does not fit is returned empty */
        (*core::ptr::addr_of_mut!((*Name).DriverKeyName).cast::<WCHAR>()) = UNICODE_NULL;
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (HUB_IO_NAME_SIZE as _));
        return;
    }

    /* Some callers read ActualLength without looking at the status */
    if !Name.is_null() && OutputLength >= HUB_IO_NAME_SIZE as usize {
        (*core::ptr::addr_of_mut!((*Name).DriverKeyName).cast::<WCHAR>()) = UNICODE_NULL;
        (*Name).ActualLength = HUB_IO_NAME_SIZE;
    }

    WdfRequestComplete(Request, Status);
}
unsafe extern "system" fn HubIoGetConnectionInformation(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize, Extended: BOOLEAN) {
    let mut Info: PUSB_NODE_CONNECTION_INFORMATION_EX = core::ptr::null_mut();
    let mut Pipe: *mut USB_PIPE_INFO = core::ptr::null_mut();
    let mut Config: *mut HubConfiguration = core::ptr::null_mut();
    let mut Interface: *mut HubInterface = core::ptr::null_mut();
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Speed: USB_DEVICE_SPEED = Default::default();
    let mut PortNumber: USHORT = 0;
    let mut Port: *mut HubPort = core::ptr::null_mut();
    let mut Pdo: *mut HubPdo = core::ptr::null_mut();
    let mut Child: *mut HubChild = core::ptr::null_mut();
    let mut Remaining: usize = 0;
    let mut Information: usize = 0;
    let mut Index: ULONG = 0;
    let mut Irql: KIRQL = 0;
    let mut Status: NTSTATUS = 0;

    Status = HubIoPrepare(Hub, Request, core::mem::size_of::<ULONG>(), InputLength, (HUB_IO_CONNECTION_SIZE as _), OutputLength, core::ptr::addr_of_mut!(Info) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        WdfRequestComplete(Request, Status);
        return;
    }

    PortNumber = (*Info).ConnectionIndex as USHORT;
    RtlZeroMemory!(Info as PVOID, OutputLength);

    Port = (*Hub).FindPort((PortNumber) as ULONG);
    (*Info).ConnectionStatus = if !Port.is_null() { (*Port).m_ConnectionStatus } else { DeviceGeneralFailure };

    Pdo = HubIoLockChild(Hub, PortNumber);
    Child = if !Pdo.is_null() { (*Pdo).m_Child } else { core::ptr::null_mut() };
    if Child.is_null() {
        /* QUIRK: ConnectionIndex stays 0 for an empty port */
        HubIoUnlockChildren(Hub);
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, HUB_IO_CONNECTION_SIZE as ULONG_PTR);
        return;
    }

    (*Info).ConnectionIndex = (PortNumber) as _;
    RtlCopyMemory!(core::ptr::addr_of_mut!((*Info).DeviceDescriptor) as PVOID, core::ptr::addr_of!((*Child).m_DeviceDescriptor) as *const core::ffi::c_void, core::mem::size_of::<USB_DEVICE_DESCRIPTOR>());

    Speed = (*Child).Speed();
    if Extended != 0 {
        /* Callers of this form predate SuperSpeed */
        (*Info).Speed = (if Speed == UsbSuperSpeed { UsbHighSpeed } else { Speed }) as UCHAR;
    } else {
        (*(Info as PUSB_NODE_CONNECTION_INFORMATION)).LowSpeed = ((Speed == UsbLowSpeed) as u8) as _;
    }

    (*Info).DeviceAddress = ((*Child).m_Address) as _;
    (*Info).DeviceIsHub = (*Child).HasProperty(ChildProperty_IsHub) as _;

    Information = (HUB_IO_CONNECTION_SIZE as _);

    KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), &mut Irql);

    Config = (*Child).m_CurrentConfig;
    if (*Child).HasState(ChildState_ConfigurationValid) != 0 && !Config.is_null() {
        (*Info).CurrentConfigurationValue = (*Config).Descriptor.bConfigurationValue;

        /* QUIRK: the full count even when fewer pipes fit */
        (*Info).NumberOfOpenPipes = (*Config).EndpointCount;

        Remaining = OutputLength - (HUB_IO_CONNECTION_SIZE as usize);
        Pipe = core::ptr::addr_of_mut!((*(*Info).PipeList.as_mut_ptr().add(0 as usize)));

        Entry = (*Config).Interfaces.Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
            Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;

            Index = 0;
            while Index < (*Interface).PipeCount && Remaining >= core::mem::size_of::<USB_PIPE_INFO>() {
                RtlCopyMemory!(core::ptr::addr_of_mut!((*Pipe).EndpointDescriptor) as PVOID,
                              (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).Descriptor as *const core::ffi::c_void,
                              core::mem::size_of::<USB_ENDPOINT_DESCRIPTOR>());
                (*Pipe).ScheduleOffset = 0 as _;
                Pipe = Pipe.add(1);
                Remaining -= core::mem::size_of::<USB_PIPE_INFO>();
                Index += 1;
            }

            Entry = (*Entry).Flink;
        }

        Information = OutputLength - Remaining;
    }

    KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);
    HubIoUnlockChildren(Hub);

    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (Information) as _);
}

unsafe extern "system" fn HubIoGetConnectionName(
    Hub: *mut HubFdo,
    Request: WDFREQUEST,
    OutputLength: usize,
    InputLength: usize,
) {
    let mut Name: *mut USB_NODE_CONNECTION_NAME = core::ptr::null_mut();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Path: _UNICODE_STRING = core::mem::zeroed();
    let mut String: WDFSTRING = core::mem::zeroed();
    let mut Text: PWCHAR = core::ptr::null_mut();
    let mut TextBytes: ULONG = 0;
    let mut Index: ULONG = 0;
    let mut Pdo: *mut HubPdo = core::ptr::null_mut();
    let mut Child: *mut HubChild = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    Status = HubIoPrepare(
        Hub,
        Request,
        core::mem::size_of::<ULONG>(),
        InputLength,
        (HUB_IO_NAME_SIZE as _),
        OutputLength,
        core::ptr::addr_of_mut!(Name) as *mut PVOID,
    );
    if !NT_SUCCESS!(Status) {
        WdfRequestComplete(Request, Status);
        return;
    }

    Index = (*Name).ConnectionIndex;

    Pdo = HubIoLockChild(Hub, Index as USHORT);
    Child = if !Pdo.is_null() { (*Pdo).m_Child } else { core::ptr::null_mut() };
    if Child.is_null() || (((*Child).HasProperty(ChildProperty_IsHub)) == 0) {
        /* QUIRK: the rest of the buffer is left as the caller sent it */
        HubIoUnlockChildren(Hub);
        (*Name).ActualLength = HUB_IO_NAME_SIZE;
        (*Name).NodeName[0] = UNICODE_NULL;
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (HUB_IO_NAME_SIZE as _));
        return;
    }

    RtlZeroMemory!(Name as PVOID, OutputLength);
    (*Name).ConnectionIndex = Index;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Pdo).m_Device).cast();

    Status = WdfStringCreate(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Attributes),
        core::ptr::addr_of_mut!(String),
    );
    if NT_SUCCESS!(Status) {
        Status = WdfDeviceRetrieveDeviceInterfaceString(
            (*Pdo).m_Device,
            core::ptr::addr_of!(GUID_DEVINTERFACE_USB_HUB),
            core::ptr::null_mut(),
            String,
        );
        if !NT_SUCCESS!(Status) {
            WdfObjectDelete((String).cast());
        }
    }

    HubIoUnlockChildren(Hub);

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p connection name of port %lu failed 0x%lx\n", Hub, Index, Status);
        WdfRequestComplete(Request, Status);
        return;
    }

    WdfStringGetUnicodeString(String, core::ptr::addr_of_mut!(Path));
    Text = HubIoStripLinkPrefix(
        core::ptr::addr_of_mut!(Path) as PCUNICODE_STRING,
        core::ptr::addr_of_mut!(TextBytes),
    );
    (*Name).ActualLength = TextBytes + HUB_IO_NAME_SIZE;

    if (TextBytes as usize) <= OutputLength - (HUB_IO_NAME_HEADER as usize) {
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Name).NodeName) as PVOID,
            Text as PVOID,
            TextBytes as usize,
        );

        /* ActualLength can exceed the caller's buffer by two bytes */
        WdfRequestCompleteWithInformation(
            Request,
            STATUS_SUCCESS,
            min(((*Name).ActualLength as usize) as _, (OutputLength) as _),
        );
    } else {
        (*Name).NodeName[0] = UNICODE_NULL;
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (HUB_IO_NAME_SIZE as _));
    }

    WdfObjectDelete((String).cast());
}

unsafe extern "system" fn HubIoGetDescriptor(
    Hub: *mut HubFdo,
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputLength: usize,
    InputLength: usize,
) {
    let mut Descriptor: PUSB_DESCRIPTOR_REQUEST = core::ptr::null_mut();
    let mut Urb: *mut _URB_CONTROL_TRANSFER_EX = core::ptr::null_mut();
    let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
    let mut Serial: PCWSTR = core::ptr::null();
    let mut SerialBytes: ULONG = 0;
    let mut DataLength: ULONG = 0;
    let mut Size: ULONG = 0;
    let mut Type: UCHAR = 0;
    let mut Index: UCHAR = 0;
    let mut Pdo: *mut HubPdo = core::ptr::null_mut();
    let mut Child: *mut HubChild = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    Status = HubIoPrepare(
        Hub,
        Request,
        core::mem::size_of::<ULONG>(),
        InputLength,
        (HUB_IO_DESCRIPTOR_HEADER + 1) as usize,
        OutputLength,
        core::ptr::addr_of_mut!(Descriptor) as *mut PVOID,
    );
    if !NT_SUCCESS!(Status) {
        HubIoCompleteDescriptor(Request, Status, 0);
        return;
    }

    DataLength = (OutputLength - (HUB_IO_DESCRIPTOR_HEADER as usize)) as ULONG;
    RtlZeroMemory!(
        (*Descriptor).Data.as_mut_ptr() as PVOID,
        DataLength as usize,
    );

    Pdo = HubIoLockChild(Hub, (*Descriptor).ConnectionIndex as USHORT);
    Child = if !Pdo.is_null() { (*Pdo).m_Child } else { core::ptr::null_mut() };
    if Child.is_null() || (*Child).HasState(ChildState_WorkingDevice) == 0 {
        HubIoUnlockChildren(Hub);
        DPRINT1!(
            "Hub %p descriptor request: no known device on port %lu\n",
            Hub,
            (*Descriptor).ConnectionIndex
        );
        HubIoCompleteDescriptor(Request, STATUS_NO_SUCH_DEVICE, 0);
        return;
    }

    /* Only a standard GET_DESCRIPTOR goes through, whatever the caller asked */
    (*Descriptor).SetupPacket.bmRequest =
        ((BMREQUEST_DEVICE_TO_HOST << 7)
            | (BMREQUEST_STANDARD << 5)
            | BMREQUEST_TO_DEVICE) as u8;
    (*Descriptor).SetupPacket.bRequest = (USB_REQUEST_GET_DESCRIPTOR as u8);

    Type = HIBYTE!((*Descriptor).SetupPacket.wValue);
    Index = LOBYTE!((*Descriptor).SetupPacket.wValue);

    DPRINT!(
        "Hub %p descriptor request port %lu type %u index %u\n",
        Hub,
        (*Descriptor).ConnectionIndex,
        Type,
        Index
    );

    'cached: {
        'sw: {
            match (Type) as u32 {
                USB_DEVICE_DESCRIPTOR_TYPE => {
                    Size = min(
                        core::mem::size_of_val(&(*Child).m_DeviceDescriptor) as ULONG,
                        DataLength,
                    );
                    RtlCopyMemory!(
                        (*Descriptor).Data.as_mut_ptr() as PVOID,
                        core::ptr::addr_of_mut!((*Child).m_DeviceDescriptor) as PVOID,
                        Size as usize,
                    );
                    break 'cached;
                }

                USB_CONFIGURATION_DESCRIPTOR_TYPE => {
                    if (*Child).m_ConfigDescriptor.is_null() || Index != 0 {
                        break 'sw;
                    }

                    Size = min(
                        (*(*Child).m_ConfigDescriptor).wTotalLength as ULONG,
                        DataLength,
                    );
                    RtlCopyMemory!(
                        (*Descriptor).Data.as_mut_ptr() as PVOID,
                        (*Child).m_ConfigDescriptor as PVOID,
                        Size as usize,
                    );
                    break 'cached;
                }

                USB_BOS_DESCRIPTOR_TYPE => {
                    if (*Child).m_Bos.is_null() {
                        break 'sw;
                    }

                    Size = min((*(*Child).m_Bos).wTotalLength as ULONG, DataLength);
                    RtlCopyMemory!(
                        (*Descriptor).Data.as_mut_ptr() as PVOID,
                        (*Child).m_Bos as PVOID,
                        Size as usize,
                    );
                    break 'cached;
                }

                USB_STRING_DESCRIPTOR_TYPE => {
                    if Index == 0
                        || Index != (*Child).m_DeviceDescriptor.iSerialNumber
                        || (*Descriptor).SetupPacket.wIndex != (HUB_LANGID_US_ENGLISH as u16)
                    {
                        break 'sw;
                    }

                    if HubIdGetSerialNumberText(
                        Child,
                        core::ptr::addr_of_mut!(Serial),
                        core::ptr::addr_of_mut!(SerialBytes),
                    ) == 0
                    {
                        HubIoUnlockChildren(Hub);
                        DPRINT1!(
                            "Hub %p device %p has no stored serial number\n",
                            Hub,
                            Child
                        );
                        HubIoCompleteDescriptor(Request, STATUS_UNSUCCESSFUL, 0);
                        return;
                    }

                    /* QUIRK: answered from the cache, without the MSFT decoration */
                    Size = min(
                        SerialBytes + (core::mem::size_of::<WCHAR>() as ULONG),
                        DataLength,
                    );
                    if Size > ((*Descriptor).SetupPacket.wLength as ULONG) {
                        break 'sw;
                    }

                    (*Descriptor).Data[0] = Size as UCHAR;
                    if Size >= (core::mem::size_of::<WCHAR>() as ULONG) {
                        (*(*Descriptor).Data.as_mut_ptr().add(1)) = (USB_STRING_DESCRIPTOR_TYPE as u8);
                        RtlCopyMemory!(
                            core::ptr::addr_of_mut!((*(*Descriptor).Data.as_mut_ptr().add(2))) as PVOID,
                            Serial as PVOID,
                            (Size - (core::mem::size_of::<WCHAR>() as ULONG)) as usize,
                        );
                    }
                    break 'cached;
                }

                _ => {
                    break 'sw;
                }
            }
        }

        /* Never ask the device for more than the caller's buffer holds */
        if ((*Descriptor).SetupPacket.wLength as ULONG) > DataLength {
            (*Descriptor).SetupPacket.wLength = DataLength as USHORT;
        }

        Urb = core::ptr::addr_of_mut!((*HubGetQueueContext(Queue)).Urb);
        RtlZeroMemory!(Urb as PVOID, core::mem::size_of::<_URB_CONTROL_TRANSFER_EX>());
        RtlCopyMemory!(
            (*Urb).SetupPacket.as_mut_ptr() as PVOID,
            core::ptr::addr_of_mut!((*Descriptor).SetupPacket) as PVOID,
            core::mem::size_of_val(&(*Urb).SetupPacket),
        );
        (*Urb).Hdr.Length = core::mem::size_of::<_URB_CONTROL_TRANSFER_EX>() as USHORT;
        (*Urb).Hdr.Function = (URB_FUNCTION_CONTROL_TRANSFER_EX as u16);
        (*Urb).Hdr.UsbdDeviceHandle = ((*Child).m_UsbDevice).cast();
        (*Urb).TransferFlags = USBD_TRANSFER_DIRECTION_IN | USBD_SHORT_TRANSFER_OK | USBD_DEFAULT_PIPE_TRANSFER;
        (*Urb).TransferBufferLength = DataLength;
        (*Urb).TransferBuffer = (*Descriptor).Data.as_mut_ptr() as PVOID;
        (*Urb).Timeout = HUB_SETUP_REQUEST_TIMEOUT_MS;

        /* Dropped by HubCompleteFdoDescriptorRequest */
        WdfObjectReferenceWithTag((*Child).m_Object, HubTagUserRequest.as_ptr() as PVOID);
        HubIoUnlockChildren(Hub);

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Stack) as PVOID,
            core::mem::size_of::<IO_STACK_LOCATION>(),
        );
        Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
        Stack.Parameters.DeviceIoControl.IoControlCode = IOCTL_INTERNAL_USB_SUBMIT_URB;
        Stack.Parameters.Others.Argument1 = Urb as PVOID;
        WdfRequestWdmFormatUsingStackLocation(Request, core::ptr::addr_of_mut!(Stack));

        (*Child).m_FdoRequest = Request;
        (*Child).Post(DsmEvent_HubGetDescriptor);
        return;
    }

    /* Cached: */
    HubIoUnlockChildren(Hub);
    HubIoCompleteDescriptor(Request, STATUS_SUCCESS, Size);
}
unsafe extern "system" fn HubIoGetHubCapabilities(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize, Extended: BOOLEAN) {
    let mut Caps: PUSB_HUB_CAP_FLAGS = core::ptr::null_mut();
    let mut HighSpeedCapable: BOOLEAN;
    let mut Status: NTSTATUS;

    Status = HubIoPrepare(Hub, Request, 0, InputLength, core::mem::size_of::<USB_HUB_CAP_FLAGS>(), OutputLength, core::ptr::addr_of_mut!(Caps) as *mut PVOID);
    if NT_SUCCESS!(Status)
    {
        RtlZeroMemory!(Caps as PVOID, OutputLength);
        HighSpeedCapable = (((*Hub).m_ParentInfo.Flags & HUB_PARENT_HIGH_SPEED_CAPABLE) != 0) as BOOLEAN;

        if Extended == 0
        {
            (*(Caps as PUSB_HUB_CAPABILITIES)).set_HubIs2xCapable((HighSpeedCapable) as ULONG);
        }
        else
        {
            (*Caps).set_HubIsBusPowered((((*Hub).m_MaxPortPower == HUB_BUS_POWERED_PORT_POWER) as BOOLEAN) as ULONG);
            (*Caps).set_HubIsHighSpeedCapable((HighSpeedCapable) as ULONG);
            (*Caps).set_HubIsHighSpeed(((((*Hub).IsRootHub() != 0) || (*Hub).m_Parent.HubSpeed == UsbHighSpeed) as BOOLEAN) as ULONG);
            (*Caps).set_HubIsMultiTtCapable(((*Hub).HasFlag(HubFlag_MultiTtHub)) as ULONG);
            (*Caps).set_HubIsMultiTt(((*Hub).HasFlag(HubFlag_MultiTtHub)) as ULONG);
            (*Caps).set_HubIsRoot(((*Hub).IsRootHub()) as ULONG);
            (*Caps).set_HubIsArmedWakeOnConnect(((*Hub).HasFlag(HubFlag_WakeOnConnect)) as ULONG);
        }
    }

    /* QUIRK: the size is reported on failure too */
    WdfRequestCompleteWithInformation(Request, Status, (core::mem::size_of::<USB_HUB_CAP_FLAGS>()) as _);
}
unsafe extern "system" fn HubIoGetConnectionAttributes(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Attributes: PUSB_NODE_CONNECTION_ATTRIBUTES = core::ptr::null_mut();
    let mut PortNumber: USHORT;
    let mut Port: *mut HubPort;
    let mut Status: NTSTATUS;

    Status = HubIoPrepare(Hub, Request, core::mem::size_of::<ULONG>(), InputLength, (HUB_IO_ATTRIBUTES_SIZE as _), OutputLength, core::ptr::addr_of_mut!(Attributes) as *mut PVOID);
    if NT_SUCCESS!(Status) {
        PortNumber = (*Attributes).ConnectionIndex as USHORT;
        RtlZeroMemory!(Attributes as PVOID, OutputLength);

        Port = (*Hub).FindPort((PortNumber) as ULONG);
        (*Attributes).ConnectionIndex = (PortNumber) as _;
        (*Attributes).PortAttributes = 0;
        (*Attributes).ConnectionStatus = if !Port.is_null() { (*Port).m_ConnectionStatus } else { DeviceGeneralFailure };
    }

    WdfRequestCompleteWithInformation(Request, Status, (HUB_IO_ATTRIBUTES_SIZE as _));
}
unsafe extern "system" fn HubIoGetHubInformationEx(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Info: PUSB_HUB_INFORMATION_EX = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    Status = HubIoPrepare(Hub, Request, 0, InputLength, (HUB_IO_HUB_INFO_EX_SIZE as _), OutputLength, core::ptr::addr_of_mut!(Info) as *mut PVOID);
    if NT_SUCCESS!(Status) != false {
        RtlZeroMemory!(Info as PVOID, OutputLength);
        (*Info).HighestPortNumber = (*Hub).m_PortCount as USHORT;

        if (*Hub).IsRootHub() != 0 {
            (*Info).HubType = UsbRootHub;
        } else if (*Hub).m_Parent.HubSpeed == UsbSuperSpeed {
            (*Info).HubType = Usb30Hub;
            RtlCopyMemory!(core::ptr::addr_of_mut!((*Info).u.Usb30HubDescriptor) as PVOID, core::ptr::addr_of_mut!((*Hub).m_HubDescriptor.Usb30) as PVOID, core::mem::size_of::<USB_30_HUB_DESCRIPTOR>() as usize);
        } else {
            (*Info).HubType = Usb20Hub;
            RtlCopyMemory!(core::ptr::addr_of_mut!((*Info).u.UsbHubDescriptor) as PVOID, core::ptr::addr_of_mut!((*Hub).m_HubDescriptor.Usb20) as PVOID, core::mem::size_of::<USB_HUB_DESCRIPTOR>() as usize);
        }
    }

    WdfRequestCompleteWithInformation(Request, Status, (HUB_IO_HUB_INFO_EX_SIZE as _));
}
unsafe extern "system" fn HubIoGetConnectorProperties(
    Hub: *mut HubFdo,
    Request: WDFREQUEST,
    OutputLength: usize,
    InputLength: usize,
) {
    let mut Props: *mut USB_PORT_CONNECTOR_PROPERTIES = core::ptr::null_mut();
    let mut PortNumber: USHORT = 0;
    let mut CompanionIndex: USHORT = 0;
    let mut Port: *mut HubPort = core::ptr::null_mut();
    let mut Companion: *mut HubPort = core::ptr::null_mut();
    let mut Text: PWCHAR = core::ptr::null_mut();
    let mut TextBytes: ULONG = 0;
    let mut Information: usize = (HUB_IO_CONNECTOR_SIZE as _);
    let mut Connector: UCHAR = 0;
    let mut Status: NTSTATUS = 0;

    /* The minimum input covers the companion index, so the port number is checked too */
    Status = HubIoPrepare(
        Hub,
        Request,
        (HUB_IO_CONNECTOR_SIZE as _),
        InputLength,
        (HUB_IO_CONNECTOR_SIZE as _),
        OutputLength,
        core::ptr::addr_of_mut!(Props) as *mut PVOID,
    );
    if !NT_SUCCESS!(Status) {
        WdfRequestComplete(Request, Status);
        return;
    }

    PortNumber = (*Props).ConnectionIndex as USHORT;
    CompanionIndex = (*Props).CompanionIndex;

    RtlZeroMemory!(Props as PVOID, OutputLength);
    (*Props).ConnectionIndex = (PortNumber) as _;
    (*Props).CompanionIndex = CompanionIndex;
    (*Props).ActualLength = HUB_IO_CONNECTOR_SIZE;

    Port = (*Hub).FindPort((PortNumber) as ULONG);
    if Port.is_null() {
        DPRINT1!("Hub %p connector properties: no port %u\n", Hub, PortNumber as core::ffi::c_uint);
        WdfRequestCompleteWithInformation(Request, STATUS_INVALID_PARAMETER, (HUB_IO_CONNECTOR_SIZE as _));
        return;
    }

    Connector = (*Port).m_AcpiUpc.ConnectorType;
    (*Props).UsbPortProperties.set_PortIsUserConnectable(((*Port).HasProperty(PortProperty_Removable)) as ULONG);
    (*Props).UsbPortProperties.set_PortIsDebugCapable(((*Port).HasProperty(PortProperty_DebugCapable)) as ULONG);
    (*Props).UsbPortProperties.set_PortHasMultipleCompanions(((*Port).HasProperty(PortProperty_TypeCWithoutSwitch)) as ULONG);
    (*Props).UsbPortProperties.set_PortConnectorIsTypeC(((Connector == (HUB_UPC_TYPE_C_USB2 as UCHAR)
        || Connector == (HUB_UPC_TYPE_C_SWITCH as UCHAR)
        || Connector == (HUB_UPC_TYPE_C_NO_SWITCH as UCHAR)) as BOOLEAN) as _);

    if CompanionIndex > 1 {
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (HUB_IO_CONNECTOR_SIZE as _));
        return;
    }

    HubConnectorLock();

    Companion = HubConnectorFindCompanion(Port, (CompanionIndex) as ULONG);
    if !Companion.is_null() {
        (*Props).CompanionPortNumber = (*Companion).Number();

        Text = HubIoStripLinkPrefix(
            core::ptr::addr_of_mut!((*(*Companion).m_Hub).m_SymbolicLinkName),
            core::ptr::addr_of_mut!(TextBytes),
        );
        if !Text.is_null() {
            (*Props).ActualLength = TextBytes + HUB_IO_CONNECTOR_SIZE;
            if OutputLength.wrapping_sub((HUB_IO_CONNECTOR_SIZE as _)) >= TextBytes as usize {
                RtlCopyMemory!(
                    core::ptr::addr_of_mut!((*Props).CompanionHubSymbolicLinkName) as PVOID,
                    Text as PVOID,
                    TextBytes as usize,
                );

                /* QUIRK: the whole output length, not ActualLength */
                Information = OutputLength;
            }
        }
    }

    HubConnectorUnlock();

    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (Information) as _);
}

unsafe extern "system" fn HubIoGetConnectionInformationV2(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Info: PUSB_NODE_CONNECTION_INFORMATION_EX_V2 = core::ptr::null_mut();
    let mut Wanted: USB_PROTOCOLS;
    let mut PortNumber: USHORT;
    let mut Port: *mut HubPort;
    let mut Pdo: *mut HubPdo;
    let mut Child: *mut HubChild;
    let mut Status: NTSTATUS;

    Status = HubIoPrepare(Hub, Request, (HUB_IO_CONNECTION_V2_SIZE as _), InputLength, (HUB_IO_CONNECTION_V2_SIZE as _), OutputLength, core::ptr::addr_of_mut!(Info) as *mut PVOID);
    if NT_SUCCESS!(Status) && (*Info).Length < HUB_IO_CONNECTION_V2_SIZE
    {
        DPRINT1!("Hub %p connection information V2 length %lu too small\n", Hub, (*Info).Length);
        Status = STATUS_INVALID_PARAMETER;
    }

    if !NT_SUCCESS!(Status)
    {
        WdfRequestComplete(Request, Status);
        return;
    }

    PortNumber = (*Info).ConnectionIndex as USHORT;
    Wanted = (*Info).SupportedUsbProtocols;

    RtlZeroMemory!(Info as PVOID, OutputLength);
    (*Info).ConnectionIndex = PortNumber as _;

    if ((Wanted.Usb300()) == 0)
    {
        DPRINT1!("Hub %p connection information V2 caller does not claim USB 3\n", Hub);
        WdfRequestComplete(Request, STATUS_INVALID_PARAMETER);
        return;
    }

    (*Info).Length = HUB_IO_CONNECTION_V2_SIZE;

    Port = (*Hub).FindPort(PortNumber as ULONG);
    if Port.is_null()
    {
        DPRINT1!("Hub %p connection information V2: no port %u\n", Hub, PortNumber as core::ffi::c_uint);
        WdfRequestCompleteWithInformation(Request, STATUS_INVALID_PARAMETER, (HUB_IO_CONNECTION_V2_SIZE as _));
        return;
    }

    if (((*Port).IsUsb30()) != 0)
    {
        (*Info).SupportedUsbProtocols.set_Usb300(1);
    }
    else
    {
        (*Info).SupportedUsbProtocols.set_Usb110(1);
        if (*Hub).IsRootHub() != 0 || (*Hub).m_Parent.HubSpeed == UsbHighSpeed
        {
            (*Info).SupportedUsbProtocols.set_Usb200(1);
        }
    }

    Pdo = HubIoLockChild(Hub, PortNumber);
    Child = if !Pdo.is_null() { (*Pdo).m_Child } else { core::ptr::null_mut() };
    if !Child.is_null()
    {
        (*Info).Flags.set_DeviceIsSuperSpeedCapableOrHigher((((*Child).m_SqmFlags & (ChildSqm_SuperSpeedCapable as LONG)) != 0) as ULONG);
        (*Info).Flags.set_DeviceIsSuperSpeedPlusCapableOrHigher((HubIoDeviceSspCapable(Child) as ULONG));

        if (((*Port).IsUsb30()) != 0)
        {
            (*Info).Flags.set_DeviceIsOperatingAtSuperSpeedOrHigher((1 as ULONG));
            (*Info).Flags.set_DeviceIsOperatingAtSuperSpeedPlusOrHigher((HubIoDeviceRunsSsp(Child) as ULONG));
        }
    }

    HubIoUnlockChildren(Hub);

    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (HUB_IO_CONNECTION_V2_SIZE as _));
}
unsafe extern "system" fn HubIoCyclePort(Hub: *mut HubFdo, Request: WDFREQUEST, OutputLength: usize, InputLength: usize) {
    let mut Params: *mut USB_CYCLE_PORT_PARAMS = core::ptr::null_mut();
    let mut UxdUpdate: BOOLEAN = FALSE;
    let mut Pdo: *mut HubPdo = core::ptr::null_mut();
    let mut Child: *mut HubChild = core::ptr::null_mut();
    let mut IdleStatus: NTSTATUS = 0;
    let mut Status: NTSTATUS = 0;

    'exit: {
        Status = HubIoPrepare(Hub, Request, core::mem::size_of::<ULONG>(), InputLength, (HUB_IO_CYCLE_SIZE as _), OutputLength, core::ptr::addr_of_mut!(Params) as *mut PVOID);
        if !NT_SUCCESS!(Status) {
            break 'exit;
        }

        (*Params).StatusReturned = (USBD_STATUS_SUCCESS as u32);

        Pdo = HubIoLockChild(Hub, (*Params).ConnectionIndex as USHORT);
        Child = if !Pdo.is_null() { (*Pdo).m_Child } else { core::ptr::null_mut() };
        if Child.is_null() {
            HubIoUnlockChildren(Hub);
            DPRINT1!("Hub %p cycle: no device on port %lu\n", Hub, (*Params).ConnectionIndex);
            (*Params).StatusReturned = (USBD_STATUS_DEVICE_GONE) as u32;
            Status = STATUS_NO_SUCH_DEVICE;
            break 'exit;
        }

        HubSaveUxdState(Hub, Child, core::ptr::addr_of_mut!(UxdUpdate));

        WdfObjectReferenceWithTag((*Child).m_Object, HubTagUserRequest.as_ptr() as PVOID);
        HubIoUnlockChildren(Hub);

        /* QUIRK: a non admin caller with a UXD update cycles the port but still fails */
        Status = HubIoCallerIsAdmin();
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p cycle of port %lu: caller is not an administrator\n", Hub, (*Params).ConnectionIndex);
        }

        if NT_SUCCESS!(Status) || UxdUpdate != 0 {
            IdleStatus = WdfDeviceStopIdle((*Hub).m_Device, TRUE);
            if !NT_SUCCESS!(IdleStatus) {
                DPRINT1!("Hub %p cycle of port %lu: stop idle failed 0x%lx\n", Hub, (*Params).ConnectionIndex, IdleStatus);
                Status = IdleStatus;
            } else {
                DPRINT!("Hub %p cycling port %lu\n", Hub, (*Params).ConnectionIndex);

                /* One queued cycle is enough */
                if InterlockedCompareExchange(core::ptr::addr_of_mut!((*Pdo).m_CycleQueued), 1, 0) == 0 {
                    (*(*Child).m_Port).Post(PortEvent_CycleRequest);
                }

                WdfDeviceResumeIdle((*Hub).m_Device);
            }
        }

        WdfObjectDereferenceWithTag((*Child).m_Object, HubTagUserRequest.as_ptr() as PVOID);
    }

    WdfRequestCompleteWithInformation(Request, Status, (HUB_IO_CYCLE_SIZE as _));
}
unsafe extern "system" fn HubIoResetHub(Hub: *mut HubFdo, Request: WDFREQUEST) {
    let mut Status: NTSTATUS;

    Status = HubIoCallerIsAdmin();
    if NT_SUCCESS!(Status) && (*Hub).RequestHubReset() == 0 {
        Status = STATUS_UNSUCCESSFUL;
    }

    if NT_SUCCESS!(Status) {
        DPRINT!("Hub %p reset request queued\n", Hub);
    } else {
        DPRINT1!("Hub %p reset request not done 0x%lx\n", Hub, Status);
    }

    /* QUIRK: success whatever happened */
    WdfRequestComplete(Request, STATUS_SUCCESS);
}
#[no_mangle]
pub unsafe extern "system" fn HubEvtIoDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let mut Hub: *mut HubFdo = HubFdo::FromDevice(WdfIoQueueGetDevice(Queue));

    PAGED_CODE!();

    match IoControlCode {
        IOCTL_USB_GET_PORT_STATUS => {
            HubIoGetPortStatus(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_NODE_INFORMATION => {
            HubIoGetNodeInformation(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_NODE_CONNECTION_INFORMATION => {
            HubIoGetConnectionInformation(Hub, Request, OutputBufferLength, InputBufferLength, FALSE);
        }

        IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX => {
            HubIoGetConnectionInformation(Hub, Request, OutputBufferLength, InputBufferLength, TRUE);
        }

        IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION => {
            HubIoGetDescriptor(Hub, Queue, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_NODE_CONNECTION_NAME => {
            HubIoGetConnectionName(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_NODE_CONNECTION_DRIVERKEY_NAME => {
            HubIoGetDriverKeyName(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_HUB_CAPABILITIES => {
            HubIoGetHubCapabilities(Hub, Request, OutputBufferLength, InputBufferLength, FALSE);
        }

        IOCTL_USB_GET_HUB_CAPABILITIES_EX => {
            HubIoGetHubCapabilities(Hub, Request, OutputBufferLength, InputBufferLength, TRUE);
        }

        IOCTL_USB_GET_NODE_CONNECTION_ATTRIBUTES => {
            HubIoGetConnectionAttributes(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_HUB_CYCLE_PORT => {
            HubIoCyclePort(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_RESET_HUB => {
            HubIoResetHub(Hub, Request);
        }

        IOCTL_USB_GET_HUB_INFORMATION_EX => {
            HubIoGetHubInformationEx(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_PORT_CONNECTOR_PROPERTIES => {
            HubIoGetConnectorProperties(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX_V2 => {
            HubIoGetConnectionInformationV2(Hub, Request, OutputBufferLength, InputBufferLength);
        }

        _ => {
            HubIoForward(Hub, Request);
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubEvtIoInternalDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let mut Hub: *mut HubFdo = HubFdo::FromDevice(WdfIoQueueGetDevice(Queue));
    let mut Params: WDF_REQUEST_PARAMETERS = core::mem::zeroed();
    let mut Pdo: *mut HubPdo;
    let mut Port: *mut HubPort;

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    if IoControlCode != IOCTL_INTERNAL_USB_GET_PORT_STATUS {
        /* QUIRK: not passed down */
        DPRINT1!("Hub %p unexpected internal IOCTL 0x%lx\n", Hub, IoControlCode);
        WdfRequestComplete(Request, STATUS_UNSUCCESSFUL);
        return;
    }

    WDF_REQUEST_PARAMETERS_INIT(&mut Params);
    WdfRequestGetParameters(Request, &mut Params);

    Pdo = Params.Parameters.Others.as_ref().Arg2 as *mut HubPdo;
    Port = if !(*Pdo).m_Child.is_null() {
        (*(*Pdo).m_Child).m_Port
    } else {
        core::ptr::null_mut()
    };
    if Port.is_null() {
        DPRINT1!("Hub %p port status for PDO %p without a device\n", Hub, Pdo);
        *(Params.Parameters.Others.as_ref().Arg1 as PULONG) = 0;
        WdfRequestComplete(Request, STATUS_NO_SUCH_DEVICE);
        return;
    }

    (*Hub).m_PortStatusTarget = Port;
    (*Hub).m_PortStatusRequest = Request;
    (*Hub).Post(HubEvent_PortStatusRequest);
}

#[no_mangle]
pub unsafe extern "system" fn HubReportPnpProblem(Device: WDFDEVICE, MessageId: ULONG) {
    ASSERT!(KeGetCurrentIrql() <= (APC_LEVEL as u8));

    /* The problem is only logged; DEVPKEY_Device_DriverProblemDesc is not set */
    if MessageId != 0 {
        DPRINT1!("Hub device %p problem 0x%lx\n", Device, MessageId);
    }
}

impl DeviceMachine {
    pub unsafe fn FailHubDescriptorRequest(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Request: WDFREQUEST = (*Child).m_FdoRequest;

        (*Child).m_FdoRequest = core::ptr::null_mut();
        DPRINT1!("Device %p descriptor request %p failed by the device machine\n", Child, Request);
        HubCompleteFdoDescriptorRequest(Child, Request, STATUS_UNSUCCESSFUL, 0);
    }
}

impl HubUserPortStatus {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
