use crate::usbhub3::devhcd_cpp_h::HubQueryControllerName;
use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVICE_REGISTRY_PROPERTY, GUID};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut HubWmiSurpriseLock: KSPIN_LOCK = 0;
unsafe extern "system" fn HubWmiHubName(Hub: *mut HubFdo, Length: PULONG) -> PCWSTR {
    let mut Text: PCWSTR = (*Hub).m_SymbolicLinkName.Buffer;
    let mut Count: ULONG = (*Hub).m_SymbolicLinkName.Length as ULONG / (core::mem::size_of::<WCHAR>() as ULONG);
    let mut Start: ULONG = 0;

    *Length = 0;
    if Text.is_null() {
        return core::ptr::null();
    }

    if Count != 0 && *Text.add(0 as usize) == 0x005C_u16 {
        Start = 1;
        while Start < Count {
            if *Text.add(Start as usize) == 0x005C_u16 || *Text.add(Start as usize) == UNICODE_NULL {
                break;
            }
            Start += 1;
        }

        if Start < Count && *Text.add(Start as usize) == 0x005C_u16 {
            Start += 1;
        }
    }

    *Length = (Count - Start) * (core::mem::size_of::<WCHAR>() as ULONG);
    return Text.add(Start as usize);
}
unsafe extern "system" fn HubWmiFirePortEvent(Hub: *mut HubFdo, PortNumber: ULONG, Type: USB_NOTIFICATION_TYPE) {
    let mut Instance: WDFWMIINSTANCE = (*Hub).m_WmiInstance;
    let mut Event: USB_CONNECTION_NOTIFICATION = core::mem::zeroed();
    let mut NameLength: ULONG = core::mem::zeroed();
    let mut Status: NTSTATUS = core::mem::zeroed();

    /* A failed registration leaves no instance */
    if Instance.is_null() {
        return;
    }

    if WdfWmiProviderIsEnabled(WdfWmiInstanceGetProvider(Instance), WdfWmiEventControl) == 0 {
        DPRINT!("Hub %p: nobody listens for WMI event %d on port %lu\n", Hub, Type, PortNumber);
        return;
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Event) as PVOID,
        core::mem::size_of::<USB_CONNECTION_NOTIFICATION>(),
    );
    HubWmiHubName(Hub, core::ptr::addr_of_mut!(NameLength));

    Event.NotificationType = Type;
    Event.ConnectionNumber = PortNumber;

    /* What a USB_HUB_NAME query reports: the length field, the name and a NUL */
    Event.HubNameLength = (NameLength as usize
        + core::mem::size_of::<ULONG>()
        + core::mem::size_of::<WCHAR>()) as _;

    Status = WdfWmiInstanceFireEvent(
        Instance,
        core::mem::size_of::<USB_CONNECTION_NOTIFICATION>() as ULONG,
        core::ptr::addr_of_mut!(Event) as PVOID,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p: WMI event %d on port %lu failed 0x%lx\n", Hub, Type, PortNumber, Status);
    }
}

unsafe extern "system" fn HubWmiCreateInstance(
    Device: WDFDEVICE,
    Guid: *const GUID,
    ProviderFlags: ULONG,
    Query: PFN_WDF_WMI_INSTANCE_QUERY_INSTANCE,
    Method: PFN_WDF_WMI_INSTANCE_EXECUTE_METHOD,
    Attributes: PWDF_OBJECT_ATTRIBUTES,
    Instance: *mut WDFWMIINSTANCE,
) -> NTSTATUS {
    let mut Provider: WDF_WMI_PROVIDER_CONFIG = core::mem::zeroed();
    let mut Config: WDF_WMI_INSTANCE_CONFIG = core::mem::zeroed();

    WDF_WMI_PROVIDER_CONFIG_INIT(core::ptr::addr_of_mut!(Provider), Guid);
    (*core::ptr::addr_of_mut!(Provider)).Flags = ProviderFlags;

    WDF_WMI_INSTANCE_CONFIG_INIT_PROVIDER_CONFIG(core::ptr::addr_of_mut!(Config), core::ptr::addr_of_mut!(Provider));
    (*core::ptr::addr_of_mut!(Config)).Register = TRUE;
    (*core::ptr::addr_of_mut!(Config)).EvtWmiInstanceQueryInstance = Query;
    (*core::ptr::addr_of_mut!(Config)).EvtWmiInstanceExecuteMethod = Method;

    return WdfWmiInstanceCreate(Device, core::ptr::addr_of_mut!(Config), Attributes, Instance);
}

#[no_mangle]
pub unsafe extern "system" fn HubMakeUsb2StyleDescriptor(Hub: *mut HubFdo, Descriptor: PUSB_HUB_DESCRIPTOR) {
    let mut MaskBytes: ULONG;

    core::ptr::write_bytes(Descriptor, 0, 1); // count is in ELEMENTS of *p: the translation passed sizeof, overrunning by sizeof(T)^2 - sizeof(T)

    if (*Hub).IsRootHub() != 0 {
        (*Descriptor).bPowerOnToPowerGood = 2;
    } else if (*Hub).m_Parent.HubSpeed == UsbHighSpeed || (*Hub).m_Parent.HubSpeed == UsbFullSpeed {
        core::ptr::copy_nonoverlapping(
            core::ptr::addr_of!((*Hub).m_HubDescriptor.Usb20) as *const USB_HUB_DESCRIPTOR,
            Descriptor,
            1, // one USB_HUB_DESCRIPTOR (the count is in elements)
        );
        return;
    } else if (*Hub).m_Parent.HubSpeed == UsbSuperSpeed {
        (*Descriptor).wHubCharacteristics = (*Hub).m_HubDescriptor.Usb30.wHubCharacteristics & 0x1F;
        (*Descriptor).bPowerOnToPowerGood = (*Hub).m_HubDescriptor.Usb30.bPowerOnToPowerGood;
        (*Descriptor).bHubControlCurrent = (*Hub).m_HubDescriptor.Usb30.bHubControlCurrent;
    } else {
        /* A low speed hub cannot exist */
        return;
    }

    /* Always 9, even when more than 7 ports need a longer mask */
    (*Descriptor).bDescriptorLength = 9;
    (*Descriptor).bDescriptorType = (USB_20_HUB_DESCRIPTOR_TYPE as u8);
    (*Descriptor).bNumberOfPorts = (*Hub).m_PortCount as UCHAR;

    /* All ports removable, followed by an all ones power control mask */
    MaskBytes = ((*Descriptor).bNumberOfPorts as ULONG) / 8 + 1;
    core::ptr::write_bytes(
        core::ptr::addr_of_mut!((*Descriptor).bRemoveAndPowerMask[MaskBytes as usize]),
        0xFF as u8,
        MaskBytes as usize,
    );
}

unsafe extern "system" fn HubWmiPortEntry(
    Hub: *mut HubFdo,
    Port: *mut HubPort,
    PortNumber: USHORT,
    DeviceAddress: PUSHORT,
) -> USB_CONNECTION_STATUS {
    let mut Child: WDFDEVICE = core::ptr::null_mut();
    let mut Pdo: *mut HubPdo;

    *DeviceAddress = 0 as USHORT;

    WdfFdoLockStaticChildListForIteration((*Hub).m_Device);

    loop {
        Child = WdfFdoRetrieveNextStaticChild((*Hub).m_Device, Child, WdfRetrievePresentChildren);
        if Child.is_null() {
            break;
        }
        Pdo = HubPdo::FromDevice(Child);
        if (*Pdo).m_PortNumber != PortNumber {
            continue;
        }

        if !(*Pdo).m_Child.is_null() {
            *DeviceAddress = ((*(*Pdo).m_Child).m_Address) as _;
        }
        break;
    }

    WdfFdoUnlockStaticChildListFromIteration((*Hub).m_Device);

    return (*Port).m_ConnectionStatus;
}

unsafe extern "system" fn HubWmiQueryHubNode(WmiInstance: WDFWMIINSTANCE, OutBufferSize: ULONG, OutBuffer: PVOID, BufferUsed: PULONG) -> NTSTATUS {
    let mut Hub: *mut HubFdo = HubFdo::FromDevice(WdfWmiInstanceGetDevice(WmiInstance));
    let mut Info: PUSB_DEVICE_NODE_INFO = OutBuffer as PUSB_DEVICE_NODE_INFO;
    let mut Entry: PUSB_HUB_PORT_INFORMATION;
    let mut Descriptor: USB_HUB_DESCRIPTOR = core::mem::zeroed();
    let mut PortCount: USHORT = (*Hub).m_PortCount as USHORT;
    let mut Index: USHORT;
    let mut Address: USHORT = 0;
    let mut Port: *mut HubPort;
    let mut Needed: ULONG;

    /* Sized as one full device block plus the extra ports, larger than the data */
    Needed = core::mem::size_of::<USB_DEVICE_NODE_INFO>() as ULONG + ((PortCount as ULONG) - 1) * core::mem::size_of::<USB_HUB_PORT_INFORMATION>() as ULONG;
    *BufferUsed = Needed;
    if OutBufferSize < Needed
    {
        DPRINT!("Hub %p WMI node query needs %lu bytes, got %lu\n", Hub, Needed, OutBufferSize);
        return STATUS_BUFFER_TOO_SMALL;
    }

    RtlZeroMemory!(OutBuffer, OutBufferSize as usize);

    (*Info).Sig = USB_NODE_INFO_SIG;
    (*Info).LengthInBytes = Needed;
    (*Info).NodeType = _USB_WMI_DEVICE_NODE_TYPE_HubDevice;
    (*Info).BusAddress = (*Hub).m_Parent.HubTopologyAddress;

    HubMakeUsb2StyleDescriptor(Hub, core::ptr::addr_of_mut!(Descriptor));
    (*Info).__bindgen_anon_1.HubDeviceInfo.HubDescriptor = Descriptor;
    (*Info).__bindgen_anon_1.HubDeviceInfo.HubNumber = (*Hub).m_HubNumber;
    (*Info).__bindgen_anon_1.HubDeviceInfo.HubIsSelfPowered = ((*Hub).m_MaxPortPower != 100) as BOOLEAN;
    (*Info).__bindgen_anon_1.HubDeviceInfo.HubIsRootHub = (*Hub).IsRootHub();
    (*Info).__bindgen_anon_1.HubDeviceInfo.NumberOfHubPorts = (PortCount) as _;

    /* Entries are numbered from 0 while ports start at 1: entry 0 stays empty and the last port is left out */
    Entry = HUB_WMI_FIELD!(Info, __bindgen_anon_1.HubDeviceInfo.PortInfo) as PUSB_HUB_PORT_INFORMATION;
    Index = 0;
    while Index < PortCount
    {
        'body: {
            (*Entry).PortNumber = Index;
            (*Entry).ConnectionIndex = (Index) as _;

            Port = (*Hub).FindPort(Index as ULONG);
            if Port.is_null() {
                break 'body;
            }

            (*Entry).ConnectionStatus = HubWmiPortEntry(Hub, Port, Index, core::ptr::addr_of_mut!(Address));
            (*Entry).DeviceAddress = Address;
        }
        Index += 1;
        Entry = Entry.add(1);
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubWmiCopyProperty(
    Device: WDFDEVICE,
    Property: DEVICE_REGISTRY_PROPERTY,
    Destination: PUCHAR,
    Size: ULONG,
) {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Memory: WDFMEMORY = core::ptr::null_mut();
    let mut Length: size_t = 0;
    let mut Data: PVOID = core::ptr::null_mut();

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    (*core::ptr::addr_of_mut!(Attributes)).ParentObject = (Device).cast();

    if !NT_SUCCESS!(WdfDeviceAllocAndQueryProperty(
        Device,
        Property,
        NonPagedPool,
        core::ptr::addr_of_mut!(Attributes),
        core::ptr::addr_of_mut!(Memory),
    )) {
        return;
    }

    Data = WdfMemoryGetBuffer(Memory, core::ptr::addr_of_mut!(Length));
    RtlCopyMemory!(Destination as PVOID, Data, min(Length, Size as size_t));
    WdfObjectDelete((Memory).cast());
}
unsafe extern "system" fn HubWmiCopyPipes(Config: *mut HubConfiguration, Pipes: PUSB_PIPE_INFO) {
    let mut Interface: *mut HubInterface;
    let mut Index: ULONG;

    if IsListEmpty(core::ptr::addr_of_mut!((*Config).Interfaces)) != 0 {
        return;
    }

    Interface = CONTAINING_RECORD!((*Config).Interfaces.Flink, HubInterface, Link);
    if (*Interface).PipeCount != (*Config).EndpointCount {
        return;
    }

    Index = 0;
    while Index < (*Interface).PipeCount {
        let hp: *mut HubPipe = core::ptr::addr_of_mut!((*Interface).Pipes)
            .cast::<HubPipe>()
            .add(Index as usize);
        (*Pipes.add(Index as usize)).EndpointDescriptor = *(*hp).Descriptor;
        Index += 1;
    }
}

unsafe extern "system" fn HubWmiQueryDeviceNode(WmiInstance: WDFWMIINSTANCE, OutBufferSize: ULONG, OutBuffer: PVOID, BufferUsed: PULONG) -> NTSTATUS {
    let Device: WDFDEVICE = WdfWmiInstanceGetDevice(WmiInstance);
    let Pdo: *mut HubPdo = HubPdo::FromDevice(Device);
    let Info: PUSB_DEVICE_NODE_INFO = OutBuffer as PUSB_DEVICE_NODE_INFO;
    let mut Child: *mut HubChild;
    let mut Hub: *mut HubFdo;
    let mut Depth: UCHAR;
    let mut Length: ULONG;

    *BufferUsed = core::mem::size_of::<USB_DEVICE_NODE_INFO>() as ULONG;
    if OutBufferSize < core::mem::size_of::<USB_DEVICE_NODE_INFO>() as ULONG {
        return STATUS_BUFFER_TOO_SMALL;
    }

    Child = (*Pdo).m_Child;
    if Child.is_null() {
        DPRINT1!("PDO %p WMI node query without a device\n", Pdo);
        *BufferUsed = 0;
        return STATUS_DEVICE_NOT_CONNECTED;
    }

    Hub = (*Child).m_Hub;
    core::ptr::write_bytes(OutBuffer as *mut u8, 0, OutBufferSize as usize);

    {
        let mut Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!((*Child).m_ConfigLock));
        let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;

        if (*Child).HasState(ChildState_ConfigurationValid) != 0 && !Config.is_null() {
            /* With no endpoints this is less than the unconfigured size */
            Length = core::mem::offset_of!(USB_DEVICE_NODE_INFO, __bindgen_anon_1.UsbDeviceInfo.PipeList) as ULONG
                + (*Config).EndpointCount * core::mem::size_of::<USB_PIPE_INFO>() as ULONG;
            *BufferUsed = Length;
            if Length > OutBufferSize {
                return STATUS_BUFFER_TOO_SMALL;
            }

            (*Info).__bindgen_anon_1.UsbDeviceInfo.CurrentConfigurationValue = (*Config).Descriptor.bConfigurationValue;
            (*Info).__bindgen_anon_1.UsbDeviceInfo.NumberOfOpenPipes = (*Config).EndpointCount;
            HubWmiCopyPipes(Config, core::ptr::addr_of_mut!((*Info).__bindgen_anon_1.UsbDeviceInfo.PipeList) as PUSB_PIPE_INFO);
        }
        let _ = &mut Guard;
    }

    (*Info).Sig = USB_NODE_INFO_SIG;
    (*Info).LengthInBytes = *BufferUsed;
    (*Info).NodeType = _USB_WMI_DEVICE_NODE_TYPE_UsbDevice;

    (*Info).__bindgen_anon_1.UsbDeviceInfo.DeviceDescriptor = (*Child).m_DeviceDescriptor;
    (*Info).__bindgen_anon_1.UsbDeviceInfo.Speed = (*Child).Speed();
    (*Info).__bindgen_anon_1.UsbDeviceInfo.PortNumber = (*Pdo).m_PortNumber;
    (*Info).__bindgen_anon_1.UsbDeviceInfo.ConnectionIndex = ((*Pdo).m_PortNumber) as _;
    (*Info).__bindgen_anon_1.UsbDeviceInfo.ConnectionStatus = (*(*Child).m_Port).m_ConnectionStatus;

    /* The device sits one tier below its hub */
    (*Info).BusAddress = (*Hub).m_Parent.HubTopologyAddress;
    Depth = (*Hub).m_Parent.HubDepth;
    if Depth == 0 {
        (*Info).BusAddress.RootHubPortNumber = (*Pdo).m_PortNumber;
    } else if (Depth as usize) <= { (*Info).BusAddress.HubPortNumber }.len() {
        (*Info).BusAddress.HubPortNumber[(Depth - 1) as usize] = (*Pdo).m_PortNumber;
    }

    /* Truncated strings keep no NUL */
    HubWmiCopyProperty(Device,
                       DevicePropertyDeviceDescription,
                       core::ptr::addr_of_mut!((*Info).DeviceDescription) as PUCHAR,
                       core::mem::size_of_val(&{ (*Info).DeviceDescription }) as ULONG);
    HubWmiCopyProperty(Device,
                       DevicePropertyHardwareID,
                       core::ptr::addr_of_mut!((*Info).__bindgen_anon_1.UsbDeviceInfo.PnpHardwareId) as PUCHAR,
                       core::mem::size_of_val(&{ (*Info).__bindgen_anon_1.UsbDeviceInfo.PnpHardwareId }) as ULONG);
    HubWmiCopyProperty(Device,
                       DevicePropertyCompatibleIDs,
                       core::ptr::addr_of_mut!((*Info).__bindgen_anon_1.UsbDeviceInfo.PnpCompatibleId) as PUCHAR,
                       core::mem::size_of_val(&{ (*Info).__bindgen_anon_1.UsbDeviceInfo.PnpCompatibleId }) as ULONG);

    if !(*Child).m_SerialNumber.is_null() {
        core::ptr::copy_nonoverlapping(
            (*Child).m_SerialNumber as *const u8,
            core::ptr::addr_of_mut!((*Info).__bindgen_anon_1.UsbDeviceInfo.SerialNumberId) as *mut u8,
            core::cmp::min(
                (*Child).m_SerialNumberLength as usize,
                core::mem::size_of_val(&{ (*Info).__bindgen_anon_1.UsbDeviceInfo.SerialNumberId }),
            ),
        );
    }

    if !(*Child).m_FriendlyName.is_null() {
        core::ptr::copy_nonoverlapping(
            (*Child).m_FriendlyName as *const u8,
            core::ptr::addr_of_mut!((*Info).__bindgen_anon_1.UsbDeviceInfo.PnpDeviceDescription) as *mut u8,
            core::cmp::min(
                (*Child).m_FriendlyNameLength as ULONG as usize,
                core::mem::size_of_val(&{ (*Info).__bindgen_anon_1.UsbDeviceInfo.PnpDeviceDescription }),
            ),
        );
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubWmiResetOverCurrent(
    Hub: *mut HubFdo,
    Request: PUSB_CONNECTION_NOTIFICATION,
) -> NTSTATUS {
    let mut Port: *mut HubPort = (*Hub).FindPort((*Request).ConnectionNumber);
    let mut Previous: LONG;

    if Port.is_null() {
        DPRINT1!(
            "Hub %p over current reset for invalid port %lu\n",
            Hub,
            (*Request).ConnectionNumber
        );
        return STATUS_INVALID_PARAMETER;
    }

    Previous = InterlockedAnd(
        core::ptr::addr_of_mut!((*Port).m_Flags),
        !(PortFlag_OverCurrentResetArmed as LONG),
    );
    if (Previous & (PortFlag_OverCurrentResetArmed as LONG)) != 0 {
        DPRINT!(
            "Hub %p port %u over current reset requested by the user\n",
            Hub,
            (*Port).Number()
        );
        (*Port).Post(PortEvent_UserOverCurrentReset);
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubWmiBusInfo(
    Hub: *mut HubFdo,
    OutBufferSize: ULONG,
    Notification: PUSB_BUS_NOTIFICATION,
    BufferUsed: PULONG,
) -> NTSTATUS {
    let mut Name: USB_HUB_NAME = core::mem::zeroed();
    let mut Status: NTSTATUS;

    if OutBufferSize < core::mem::size_of::<USB_BUS_NOTIFICATION>() as ULONG {
        DPRINT1!("Hub %p WMI bus info buffer of %lu bytes too small\n", Hub, OutBufferSize);
        return (STATUS_BUFFER_TOO_SMALL);
    }

    Name.ActualLength = (0);
    (*core::ptr::addr_of_mut!(Name.HubName[0]).add((0) as usize)) = (UNICODE_NULL);

    Status = HubQueryControllerName(
        Hub,
        core::ptr::addr_of_mut!(Name),
        core::mem::size_of::<USB_HUB_NAME>() as ULONG,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p: controller name for WMI bus info failed 0x%lx\n", Hub, Status);
        return Status;
    }

    (*Notification).TotalBandwidth = (0);
    (*Notification).ConsumedBandwidth = (0);
    (*Notification).ControllerNameLength = Name.ActualLength;
    *BufferUsed = core::mem::size_of::<USB_BUS_NOTIFICATION>() as ULONG;
    return (STATUS_SUCCESS);
}

unsafe extern "system" fn HubWmiAcquireSizeValid(Request: PUSB_ACQUIRE_INFO, OutBufferSize: ULONG) -> BOOLEAN {
    if OutBufferSize >= HUB_WMI_MIN_ACQUIRE_SIZE
        && (*Request).TotalSize >= HUB_WMI_MIN_ACQUIRE_SIZE
        && (*Request).TotalSize <= OutBufferSize
    {
        return TRUE;
    }

    DPRINT1!(
        "WMI name request size %lu does not fit buffer of %lu bytes\n",
        if OutBufferSize >= HUB_WMI_MIN_ACQUIRE_SIZE { (*Request).TotalSize } else { 0 },
        OutBufferSize
    );
    return FALSE;
}

unsafe extern "system" fn HubWmiHubNameRequest(
    Hub: *mut HubFdo,
    OutBufferSize: ULONG,
    Request: PUSB_ACQUIRE_INFO,
    BufferUsed: PULONG,
) -> NTSTATUS {
    let Text: PUCHAR = (Request as PUCHAR).add(core::mem::offset_of!(USB_ACQUIRE_INFO, Buffer));
    let mut Room: ULONG;
    let mut NameLength: ULONG = core::mem::zeroed();
    let mut Name: PCWSTR;
    let mut Copy: ULONG;

    if HubWmiAcquireSizeValid(Request, OutBufferSize) == 0 {
        return STATUS_BUFFER_TOO_SMALL;
    }

    Room = (*Request).TotalSize - (core::mem::offset_of!(USB_ACQUIRE_INFO, Buffer) as ULONG);
    Name = HubWmiHubName(Hub, core::ptr::addr_of_mut!(NameLength));
    Copy = min(Room, NameLength);

    core::ptr::write_bytes(Text, 0, Room as usize);
    if Copy != 0 {
        core::ptr::copy_nonoverlapping(Name as *const u8, Text, Copy as usize);
    }

    *BufferUsed = (core::mem::offset_of!(USB_ACQUIRE_INFO, Buffer) as ULONG) + Copy;
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubWmiControllerNameRequest(Hub: *mut HubFdo, OutBufferSize: ULONG, Request: PUSB_ACQUIRE_INFO, BufferUsed: PULONG) -> NTSTATUS {
    let Name: PUSB_HUB_NAME = ((Request as PUCHAR).add(core::mem::offset_of!(USB_ACQUIRE_INFO, TotalSize))) as PUSB_HUB_NAME;
    let Total: ULONG;
    let Status: NTSTATUS;

    if HubWmiAcquireSizeValid(Request, OutBufferSize) == 0 {
        return STATUS_BUFFER_TOO_SMALL;
    }

    Total = (*Request).TotalSize;
    (*Request).TotalSize = Total - core::mem::size_of::<ULONG>() as ULONG;

    Status = HubQueryControllerName(Hub, Name, Total - core::mem::size_of::<ULONG>() as ULONG);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p: controller name for WMI failed 0x%lx\n", Hub, Status);
        return Status;
    }

    (*Name).ActualLength += core::mem::size_of::<ULONG>() as ULONG;
    *BufferUsed = Total;
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubWmiExecuteMethod(
    WmiInstance: WDFWMIINSTANCE,
    MethodId: ULONG,
    InBufferSize: ULONG,
    OutBufferSize: ULONG,
    Buffer: PVOID,
    BufferUsed: PULONG,
) -> NTSTATUS {
    let mut Hub: *mut HubFdo;

    UNREFERENCED_PARAMETER!(MethodId);
    UNREFERENCED_PARAMETER!(InBufferSize);

    *BufferUsed = 0;
    if OutBufferSize < (core::mem::size_of::<USB_NOTIFICATION>()) as u32 {
        DPRINT1!("WMI method buffer of %lu bytes too small\n", OutBufferSize);
        return STATUS_BUFFER_TOO_SMALL;
    }

    Hub = HubFdo::FromDevice(WdfWmiInstanceGetDevice(WmiInstance));

    match (*(Buffer as PUSB_NOTIFICATION)).NotificationType {
        ResetOvercurrent => {
            if OutBufferSize < (core::mem::size_of::<USB_CONNECTION_NOTIFICATION>()) as u32 {
                DPRINT1!("Hub %p over current reset buffer of %lu bytes too small\n", Hub, OutBufferSize);
                return STATUS_BUFFER_TOO_SMALL;
            }
            return HubWmiResetOverCurrent(Hub, Buffer as PUSB_CONNECTION_NOTIFICATION);
        }

        AcquireBusInfo => {
            return HubWmiBusInfo(Hub, OutBufferSize, Buffer as PUSB_BUS_NOTIFICATION, BufferUsed);
        }

        AcquireHubName => {
            return HubWmiHubNameRequest(Hub, OutBufferSize, Buffer as PUSB_ACQUIRE_INFO, BufferUsed);
        }

        AcquireControllerName => {
            return HubWmiControllerNameRequest(Hub, OutBufferSize, Buffer as PUSB_ACQUIRE_INFO, BufferUsed);
        }

        _ => {
            return STATUS_SUCCESS;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiRegister(Hub: *mut HubFdo) {
    let mut Instance: WDFWMIINSTANCE = core::mem::zeroed();
    let mut Status: NTSTATUS;

    // Runs on every start; earlier instances stay registered
    Status = HubWmiCreateInstance((*Hub).m_Device,
                                  core::ptr::addr_of!(GUID_USB_WMI_STD_DATA),
                                  0,
                                  None,
                                  Some(HubWmiExecuteMethod),
                                  core::ptr::null_mut(), // WDF_NO_OBJECT_ATTRIBUTES
                                  core::ptr::addr_of_mut!(Instance));
    if NT_SUCCESS!(Status) {
        (*Hub).m_WmiInstance = Instance;
    } else {
        DPRINT1!("Hub %p: WMI notification provider failed 0x%lx\n", Hub, Status);
    }

    Status = HubWmiCreateInstance((*Hub).m_Device,
                                  core::ptr::addr_of!(GUID_USB_WMI_NODE_INFO),
                                  0,
                                  Some(HubWmiQueryHubNode),
                                  None,
                                  core::ptr::null_mut(), // WDF_NO_OBJECT_ATTRIBUTES
                                  core::ptr::null_mut());
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p: WMI node info provider failed 0x%lx\n", Hub, Status);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiRegisterDevice(Pdo: WDFDEVICE) {
    let mut Status: NTSTATUS;

    Status = HubWmiCreateInstance(Pdo,
                                  core::ptr::addr_of!(GUID_USB_WMI_NODE_INFO),
                                  0,
                                  Some(HubWmiQueryDeviceNode),
                                  None,
                                  core::ptr::null_mut(), // WDF_NO_OBJECT_ATTRIBUTES
                                  core::ptr::null_mut());
    if !NT_SUCCESS!(Status) {
        DPRINT1!("PDO %p: WMI node info provider failed 0x%lx\n", Pdo, Status);
    }
}

unsafe extern "system" fn HubWmiEvtSurpriseRemovalCleanup(Object: WDFOBJECT) {
    let Guard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!(HubWmiSurpriseLock));

    if HubDriver.SurpriseRemovalWmi == Object as WDFWMIINSTANCE {
        HubDriver.SurpriseRemovalWmi = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiRegisterBootSurpriseRemoval(Pdo: WDFDEVICE) {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Instance: WDFWMIINSTANCE = core::mem::zeroed();
    let mut Status: NTSTATUS;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.EvtCleanupCallback = Some(HubWmiEvtSurpriseRemovalCleanup);

    Status = HubWmiCreateInstance(
        Pdo,
        core::ptr::addr_of!(HubWmiSurpriseRemovalGuid),
        1, // WdfWmiProviderEventOnly
        None,
        None,
        core::ptr::addr_of_mut!(Attributes),
        core::ptr::addr_of_mut!(Instance),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("PDO %p: WMI surprise removal provider failed 0x%lx\n", Pdo, Status);
        return;
    }

    /* One for the whole driver; the latest boot device wins */
    let Guard: HubSpinLockGuard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!(HubWmiSurpriseLock));
    HubDriver.SurpriseRemovalWmi = Instance;
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiNotifyBootSurpriseRemoval() {
    let mut Instance: WDFWMIINSTANCE = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    {
        let mut Guard = HubSpinLockGuard__make_0(core::ptr::addr_of_mut!(HubWmiSurpriseLock));

        /* Nothing to send when no boot device registered one */
        Instance = HubDriver.SurpriseRemovalWmi;
        if Instance.is_null() {
            return;
        }

        WdfObjectReference(Instance as *mut core::ffi::c_void);
    }

    if WdfWmiProviderIsEnabled(WdfWmiInstanceGetProvider(Instance), (1i32) as u32 /* WdfWmiEventControl */) != 0 {
        Status = WdfWmiInstanceFireEvent(Instance, 0, core::ptr::null_mut());
        if !NT_SUCCESS!(Status) {
            DPRINT1!("WMI surprise removal event failed 0x%lx\n", Status);
        }
    }

    WdfObjectDereference(Instance as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn HubWmiNotifyOverCurrent(Hub: *mut HubFdo, PortNumber: ULONG) {
    HubWmiFirePortEvent(Hub, PortNumber, (HubChange_OverCurrent) as USB_NOTIFICATION_TYPE);
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiNotifyEnumerationFailure(Hub: *mut HubFdo, PortNumber: ULONG) {
    HubWmiFirePortEvent(Hub, PortNumber, EnumerationFailure);
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiNotifyHubNestedTooDeeply(Hub: *mut HubFdo, PortNumber: ULONG) {
    HubWmiFirePortEvent(Hub, PortNumber, HubNestedTooDeeply);
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiNotifyInsufficientPower(Hub: *mut HubFdo, PortNumber: ULONG) {
    HubWmiFirePortEvent(Hub, PortNumber, InsufficentPower);
}
#[no_mangle]
pub unsafe extern "system" fn HubWmiNotifyInsufficientBandwidth(Hub: *mut HubFdo, PortNumber: ULONG) {
    HubWmiFirePortEvent(Hub, PortNumber, InsufficentBandwidth);
}
