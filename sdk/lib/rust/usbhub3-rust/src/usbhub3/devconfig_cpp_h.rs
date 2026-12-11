use crate::usbhub3::devhcd_cpp_h::HubChildDeleteInterface;
use crate::usbhub3::childpdo_cpp_h::HubNtStatusToUsbd;
use crate::prelude::*;
use core::ffi::c_void;






unsafe extern "system" fn HubChildClientUrb(Child: *mut HubChild) -> PURB {
    let mut Params: WDF_REQUEST_PARAMETERS = core::mem::zeroed();

    WDF_REQUEST_PARAMETERS_INIT(core::ptr::addr_of_mut!(Params));
    WdfRequestGetParameters((*Child).m_ClientRequest, core::ptr::addr_of_mut!(Params));
    return Params.Parameters.Others.as_ref().Arg1 as PURB;
}

unsafe extern "system" fn HubChildSettingFiltered(Child: *mut HubChild, InterfaceNumber: UCHAR, AlternateSetting: UCHAR) -> BOOLEAN {
    let Filter: *mut ULONG = (*Child).m_AlternateSettingFilter as *mut ULONG;
    let Pairs: PUCHAR;
    let mut Index: ULONG;

    if Filter.is_null() {
        return FALSE;
    }

    Pairs = Filter.add(1) as PUCHAR;
    Index = 0;
    while Index < *Filter {
        if *Pairs.add((Index * 2) as usize) == InterfaceNumber
            && *Pairs.add((Index * 2 + 1) as usize) == AlternateSetting
        {
            return TRUE;
        }
        Index += 1;
    }

    return FALSE;
}

unsafe extern "system" fn HubChildFreeEndpointArrays(Child: *mut HubChild) {
    let Arrays: [*mut *mut UCXENDPOINT; 3] = [
        core::ptr::addr_of_mut!((*Child).m_EndpointsToEnable),
        core::ptr::addr_of_mut!((*Child).m_EndpointsUnchanged),
        core::ptr::addr_of_mut!((*Child).m_EndpointsToDisable),
    ];
    let mut Index: ULONG;

    (*Child).m_EndpointArrayCapacity = 0;

    Index = 0;
    while (Index as usize) < RTL_NUMBER_OF!(Arrays) as usize {
        if !(*Arrays[Index as usize]).is_null() {
            ExFreePoolWithTag(*Arrays[Index as usize] as PVOID, HUB_TAG_DEVICE);
            *Arrays[Index as usize] = core::ptr::null_mut();
        }
        Index += 1;
    }
}
unsafe extern "system" fn HubChildSizeEndpointArrays(Child: *mut HubChild, Count: ULONG) -> NTSTATUS {
    let mut Fresh: [*mut UCXENDPOINT; 3] =
        [core::ptr::null_mut(); 3];
    let mut Index: ULONG;

    (*Child).m_EnableCount = 0;
    (*Child).m_DisableCount = 0;
    (*Child).m_UnchangedCount = 0;

    if Count <= (*Child).m_EndpointArrayCapacity {
        return STATUS_SUCCESS;
    }

    Index = 0;
    while (Index as usize) < RTL_NUMBER_OF!(Fresh) as usize {
        Fresh[Index as usize] = ExAllocatePoolZero(
            NonPagedPool,
            ((Count as usize) * core::mem::size_of::<UCXENDPOINT>()) as _,
            HUB_TAG_DEVICE,
        ) as *mut UCXENDPOINT;
        if Fresh[Index as usize].is_null() {
            DPRINT1!("Device %p no memory for %lu endpoint handles\n", Child, Count);
            loop {
                let __old = Index;
                Index = Index.wrapping_sub(1);
                if __old == 0 {
                    break;
                }
                ExFreePoolWithTag(Fresh[Index as usize] as PVOID, HUB_TAG_DEVICE);
            }
            return STATUS_INSUFFICIENT_RESOURCES;
        }
        Index += 1;
    }

    HubChildFreeEndpointArrays(Child);
    (*Child).m_EndpointsToEnable = Fresh[0 as usize];
    (*Child).m_EndpointsUnchanged = Fresh[1 as usize];
    (*Child).m_EndpointsToDisable = Fresh[2 as usize];
    (*Child).m_EndpointArrayCapacity = Count;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubChildCollectForDisable(Child: *mut HubChild, Interface: *mut HubInterface) {
    let mut Pipe: *mut HubPipe;
    let mut Index: ULONG;

    Index = 0;
    while Index < (*Interface).PipeCount {
        Pipe = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*Interface).Pipes[0]).add(Index as usize)));

        match (*Pipe).State {
            PipeState_Enabled => {
                (*Pipe).State = PipeState_PendingDisable;
                let DisableIdx: ULONG = (*Child).m_DisableCount;
                (*Child).m_DisableCount += 1;
                *(*Child).m_EndpointsToDisable.add(DisableIdx as usize) = (*Pipe).Endpoint;
            }

            PipeState_Disabled => {
                let UnchangedIdx: ULONG = (*Child).m_UnchangedCount;
                (*Child).m_UnchangedCount += 1;
                *(*Child).m_EndpointsUnchanged.add(UnchangedIdx as usize) = (*Pipe).Endpoint;
            }

            PipeState_NotCreated => {
            }

            _ => {
                DPRINT1!("Device %p pipe %lu in unexpected state %u\n", Child, Index, ((*Pipe).State as UCHAR) as core::ffi::c_uint);
            }
        }

        Index += 1;
    }
}

unsafe extern "system" fn HubAllocateConfiguration(Source: PUSB_CONFIGURATION_DESCRIPTOR, Result: *mut *mut HubConfiguration) -> NTSTATUS {
    let mut Config: *mut HubConfiguration = core::ptr::null_mut();
    let mut Memory: WDFMEMORY = core::ptr::null_mut();
    let mut Size: ULONG = 0;
    let mut Status: NTSTATUS = 0;

    Size = core::mem::offset_of!(HubConfiguration, Descriptor) as ULONG + (*Source).wTotalLength as ULONG;
    Size = max(Size, core::mem::size_of::<HubConfiguration>() as ULONG);

    Status = WdfMemoryCreate(core::ptr::null_mut(),
                             NonPagedPool,
                             HUB_TAG_DEVICE,
                             (Size) as _,
                             core::ptr::addr_of_mut!(Memory),
                             core::ptr::addr_of_mut!(Config) as *mut PVOID);
    if !NT_SUCCESS!(Status)
    {
        DPRINT1!("Configuration record of %lu bytes not allocated 0x%lx\n", Size, Status);
        *Result = core::ptr::null_mut();
        return Status;
    }

    RtlZeroMemory!(Config as PVOID, Size as SIZE_T);
    (*Config).Memory = Memory;
    InitializeListHead(core::ptr::addr_of_mut!((*Config).Interfaces));
    RtlCopyMemory!(core::ptr::addr_of_mut!((*Config).Descriptor) as PVOID, Source as PVOID, (*Source).wTotalLength as SIZE_T);

    *Result = Config;
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubAllocateInterface(Descriptor: PUSB_INTERFACE_DESCRIPTOR, HasAlternates: BOOLEAN, Result: *mut *mut HubInterface) -> NTSTATUS {
    let mut Interface: *mut HubInterface = core::ptr::null_mut();
    let mut Memory: WDFMEMORY = core::mem::zeroed();
    let mut Size: ULONG;
    let mut Status: NTSTATUS;

    Size = core::mem::offset_of!(HubInterface, Pipes) as ULONG + ((*Descriptor).bNumEndpoints as ULONG) * (core::mem::size_of::<HubPipe>() as ULONG);
    Size = max(Size, core::mem::size_of::<HubInterface>() as ULONG);

    Status = WdfMemoryCreate(core::ptr::null_mut(),
                             NonPagedPool,
                             HUB_TAG_DEVICE,
                             (Size) as _,
                             core::ptr::addr_of_mut!(Memory),
                             core::ptr::addr_of_mut!(Interface) as *mut PVOID);
    if !NT_SUCCESS!(Status)
    {
        DPRINT1!("Interface %u record not allocated 0x%lx\n", (*Descriptor).bInterfaceNumber as core::ffi::c_uint, Status);
        *Result = core::ptr::null_mut();
        return Status;
    }

    RtlZeroMemory!(Interface as PVOID, Size as SIZE_T);
    (*Interface).Memory = Memory;
    (*Interface).Descriptor = Descriptor;
    (*Interface).PipeCount = (*Descriptor).bNumEndpoints as ULONG;
    (*Interface).HasAlternateSettings = HasAlternates;
    (*Interface).NeedsSetInterface = HasAlternates;

    *Result = Interface;
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubFreeConfiguration(Child: *mut HubChild, Config: *mut HubConfiguration) {
    let mut Entry: PLIST_ENTRY;
    let mut Irql: KIRQL = 0;

    // Pop under m_ConfigLock, the lock SelectConfiguration inserts under; delete outside it
    // (the delete reaches WDF). The C pops bare. Most of this driver reads m_CurrentConfig
    // without the lock, so "nobody else can see this config" is not provable here.
    loop {
        KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), core::ptr::addr_of_mut!(Irql));
        if IsListEmpty(core::ptr::addr_of_mut!((*Config).Interfaces)) != 0 {
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);
            break;
        }
        Entry = RemoveHeadList(core::ptr::addr_of_mut!((*Config).Interfaces));
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);
        HubChildDeleteInterface(Child, CONTAINING_RECORD!(Entry, HubInterface, Link));
    }

    WdfObjectDelete(((*Config).Memory).cast());
}
#[no_mangle]
pub unsafe extern "system" fn HubTypeFits(Walk: PUCHAR, End: PUCHAR) -> BOOLEAN {
    (Walk.add(1 as usize) < End) as BOOLEAN
}
unsafe extern "system" fn HubPickCompanions(Pipe: *mut HubPipe, Client: PUSBD_PIPE_INFORMATION, mut Walk: PUCHAR, End: PUCHAR) {
    let mut Companion: PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR;
    let mut SspCompanion: PUSB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR;

    if HubTypeFits(Walk, End) == 0 {
        return;
    }

    Companion = Walk as PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR;
    if (*Companion).bDescriptorType != (USB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR_TYPE) as _ ||
        (*Companion).bLength == (0) as _ ||
        Walk.add((COMPANION_LENGTH) as usize) > End
    {
        return;
    }

    (*Pipe).Companion = Companion;

    if ((*(*Pipe).Descriptor).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8)) != (USB_ENDPOINT_TYPE_ISOCHRONOUS as u8) {
        return;
    }

    if (*Pipe).ZeroBandwidth == 0 {
        (*Client).MaximumPacketSize = (*Companion).wBytesPerInterval;
    }

    if (*Companion).bmAttributes.Isochronous.SspCompanion() == 0 {
        return;
    }

    Walk = Walk.add((*Companion).bLength as usize);
    if HubTypeFits(Walk, End) == 0 {
        return;
    }

    SspCompanion = Walk as PUSB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR;
    if (*SspCompanion).bDescriptorType == (USB_SUPERSPEEDPLUS_ISOCH_ENDPOINT_COMPANION_DESCRIPTOR_TYPE) as _ &&
        (*SspCompanion).bLength != (0) as _ &&
        Walk.add((SSP_COMPANION_LENGTH) as usize) <= End
    {
        (*Pipe).IsochCompanion = SspCompanion;
    }
}
unsafe extern "system" fn HubChildInitPipes(
    Child: *mut HubChild,
    Info: PUSBD_INTERFACE_INFORMATION,
    Interface: *mut HubInterface,
    mut Walk: PUCHAR,
    End: PUCHAR,
) -> NTSTATUS {
    let mut Client: PUSBD_PIPE_INFORMATION;
    let mut Endpoint: PUSB_ENDPOINT_DESCRIPTOR;
    let mut Pipe: *mut HubPipe;
    let mut Packet: USHORT;
    let mut Index: ULONG;

    Index = 0;
    while Index < (*Info).NumberOfPipes {
        Client = ((*Info).Pipes.as_mut_ptr()).add(Index as usize);
        Pipe = ((*Interface).Pipes.as_mut_ptr()).add(Index as usize);

        if Walk >= End {
            DPRINT1!(
                "Device %p interface %u has fewer than %lu endpoint descriptors\n",
                Child,
                (*Info).InterfaceNumber as core::ffi::c_uint,
                (*Info).NumberOfPipes
            );
            return STATUS_UNSUCCESSFUL;
        }

        (*Pipe).PipeFlags = (*Client).PipeFlags;
        (*Pipe).State = PipeState_NotCreated;

        if HubTypeFits(Walk, End) == 0 {
            DPRINT1!(
                "Device %p interface %u descriptor runs past the configuration\n",
                Child,
                (*Info).InterfaceNumber as core::ffi::c_uint
            );
            return STATUS_UNSUCCESSFUL;
        }

        while (*(Walk as PUSB_COMMON_DESCRIPTOR)).bDescriptorType != (USB_ENDPOINT_DESCRIPTOR_TYPE as u8) {
            if *Walk.add(0 as usize) == 0 {
                DPRINT1!(
                    "Device %p interface %u has a zero length descriptor\n",
                    Child,
                    (*Info).InterfaceNumber as core::ffi::c_uint
                );
                return STATUS_UNSUCCESSFUL;
            }

            Walk = Walk.add(*Walk.add(0 as usize) as usize);
            if HubTypeFits(Walk, End) == 0 {
                DPRINT1!(
                    "Device %p interface %u has fewer than %lu endpoint descriptors\n",
                    Child,
                    (*Info).InterfaceNumber as core::ffi::c_uint,
                    (*Info).NumberOfPipes
                );
                return STATUS_UNSUCCESSFUL;
            }
        }

        if Walk.add(core::mem::size_of::<USB_ENDPOINT_DESCRIPTOR>()) > End {
            DPRINT1!(
                "Device %p interface %u endpoint descriptor runs past the configuration\n",
                Child,
                (*Info).InterfaceNumber as core::ffi::c_uint
            );
            return STATUS_UNSUCCESSFUL;
        }

        Endpoint = Walk as PUSB_ENDPOINT_DESCRIPTOR;

        /* The cached copy is what UCX sees, so the override goes there */
        if ((*Pipe).PipeFlags & USBD_PF_CHANGE_MAX_PACKET) != 0 {
            (*Endpoint).wMaxPacketSize = (*Client).MaximumPacketSize;
        }

        (*Pipe).Descriptor = Endpoint;
        (*Pipe).BytesToEnd = End.offset_from(Walk) as ULONG;

        Packet = (*Endpoint).wMaxPacketSize;
        if (*Child).m_DeviceDescriptor.bcdUSB < (BCD_USB_25 as u16) {
            Packet = ((Packet & 0x7FF)
                * (((Packet >> 11) & 3)
                    + 1)) as USHORT;
        }

        (*Client).MaximumPacketSize = Packet;
        (*Client).Interval = min((*Endpoint).bInterval, (CLIENT_INTERVAL_CAP as u8));
        (*Client).EndpointAddress = (*Endpoint).bEndpointAddress;
        (*Client).PipeType = ((*Endpoint).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8)) as USBD_PIPE_TYPE;

        if (*Client).MaximumPacketSize == 0 {
            (*Pipe).ZeroBandwidth = TRUE;
        }

        if (*Endpoint).bLength == 0 {
            DPRINT1!(
                "Device %p endpoint 0x%x has a zero length\n",
                Child,
                (*Endpoint).bEndpointAddress as core::ffi::c_uint
            );
            return STATUS_UNSUCCESSFUL;
        }

        Walk = Walk.add((*Endpoint).bLength as usize);
        HubPickCompanions(Pipe, Client, Walk, End);

        Index += 1;
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubInterfaceHasEndpointZero(Interface: *mut HubInterface) -> BOOLEAN {
    let mut Index: ULONG;

    Index = 0;
    while Index < (*Interface).PipeCount {
        if ((*(*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).Descriptor).bEndpointAddress & (USB_ENDPOINT_ADDRESS_MASK as u8)) == 0 {
            return TRUE;
        }
        Index += 1;
    }

    return FALSE;
}
unsafe extern "system" fn HubConfigHasEndpointZero(Config: *mut HubConfiguration) -> BOOLEAN {
    let mut Entry: PLIST_ENTRY;

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
        if HubInterfaceHasEndpointZero(CONTAINING_RECORD!(Entry, HubInterface, Link)) != 0 {
            return TRUE;
        }
        Entry = (*Entry).Flink;
    }

    return FALSE;
}

unsafe extern "system" fn HubConfigCheckDuplicates(Config: *mut HubConfiguration) -> NTSTATUS {
    let mut Seen: [USHORT; 3] = [0, 0, 0];
    let mut Endpoint: PUSB_ENDPOINT_DESCRIPTOR = core::ptr::null_mut();
    let mut Interface: *mut HubInterface = core::ptr::null_mut();
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Bit: USHORT = 0;
    let mut Map: ULONG = 0;
    let mut Index: ULONG = 0;

    Entry = (*Config).Interfaces.Flink;
    while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
        Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;

        Index = 0;
        while Index < (*Interface).PipeCount {
            'body: {
                if (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).ZeroBandwidth != 0 {
                    break 'body;
                }

                Endpoint = (*core::ptr::addr_of!((*Interface).Pipes[0]).add(Index as usize)).Descriptor;
                Bit = ((1 << ((*Endpoint).bEndpointAddress & (USB_ENDPOINT_ADDRESS_MASK as u8))) as USHORT);

                if ((*Endpoint).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8)) == (USB_ENDPOINT_TYPE_CONTROL as u8) {
                    Map = 0;
                } else if USB_ENDPOINT_DIRECTION_IN!((*Endpoint).bEndpointAddress) != 0 {
                    Map = 1;
                } else {
                    Map = 2;
                }

                if ((Seen[0 as usize] | Seen[Map as usize]) & Bit) != 0 {
                    DPRINT1!("Configuration %p uses endpoint 0x%x twice\n", Config, (*Endpoint).bEndpointAddress as core::ffi::c_uint);
                    return STATUS_UNSUCCESSFUL;
                }

                Seen[Map as usize] |= Bit;
            }
            Index += 1;
        }

        Entry = (*Entry).Flink;
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubInterfacesShareEndpoints(First: *mut HubInterface, Second: *mut HubInterface) -> NTSTATUS {
    let mut A: PUSB_ENDPOINT_DESCRIPTOR;
    let mut B: PUSB_ENDPOINT_DESCRIPTOR;
    let mut I: ULONG;
    let mut J: ULONG;

    I = 0;
    while I < (*First).PipeCount {
        A = (*core::ptr::addr_of!((*First).Pipes[0]).add(I as usize)).Descriptor;

        J = 0;
        while J < (*Second).PipeCount {
            B = (*core::ptr::addr_of!((*Second).Pipes[0]).add(J as usize)).Descriptor;

            if (*A).bEndpointAddress == (*B).bEndpointAddress &&
                (*A).wMaxPacketSize != 0 &&
                (*B).wMaxPacketSize != 0
            {
                DPRINT1!("Endpoint 0x%x shared by interface %u alternate %u and interface %u alternate %u\n",
                        (*A).bEndpointAddress as core::ffi::c_uint,
                        (*(*First).Descriptor).bInterfaceNumber as core::ffi::c_uint, (*(*First).Descriptor).bAlternateSetting as core::ffi::c_uint,
                        (*(*Second).Descriptor).bInterfaceNumber as core::ffi::c_uint, (*(*Second).Descriptor).bAlternateSetting as core::ffi::c_uint);
                return STATUS_INVALID_PARAMETER;
            }
            J += 1;
        }
        I += 1;
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubChildRecordFailure(Child: *mut HubChild, Status: NTSTATUS) {
    (*Child).m_LastNtStatus = Status;
    if (*Child).m_LastUsbdStatus == 0 {
        (*Child).m_LastUsbdStatus = HubNtStatusToUsbd(Status);
    }
}

unsafe extern "system" fn HubChildExposePipe(Child: *mut HubChild, Pipe: *mut HubPipe) -> USBD_PIPE_HANDLE {
    let Stack: *mut UCXHUB_STACK_INTERFACE = core::ptr::addr_of_mut!((*(*Child).m_Hub).m_Stack);

    (*Pipe).PipeHandle = (((*Stack).EndpointGetPipeHandle).unwrap_unchecked())((*Pipe).Endpoint);
    if (*Pipe).PipeHandle == core::ptr::null_mut() {
        DPRINT1!("Endpoint 0x%x has no pipe handle\n", (*(*Pipe).Descriptor).bEndpointAddress as core::ffi::c_uint);
    }

    (((*Stack).MarkEndpointClientOwned).unwrap_unchecked())((*Pipe).Endpoint);
    return (*Pipe).PipeHandle;
}

impl DeviceMachine {
    pub unsafe fn PrepareConfigLists(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Urb: PURB = HubChildClientUrb(Child);
        let Select: *mut _URB_SELECT_CONFIGURATION = addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectConfiguration);
        let mut Config: *mut HubConfiguration = core::ptr::null_mut();
        let mut Info: PUSBD_INTERFACE_INFORMATION = core::ptr::null_mut();
        let mut Next: PUSBD_INTERFACE_INFORMATION = core::ptr::null_mut();
        let mut Descriptor: PUSB_INTERFACE_DESCRIPTOR = core::ptr::null_mut();
        let mut Interface: *mut HubInterface = core::ptr::null_mut();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut UrbEnd: *mut u8 = core::ptr::null_mut();
        let mut ConfigEnd: *mut u8 = core::ptr::null_mut();
        let mut HasAlternates: BOOLEAN = 0;
        let mut Total: ULONG = 0;
        let mut Status: NTSTATUS = 0;
        let mut Irql: KIRQL = 0;

        (*Child).m_EnableCount = 0;

        KeAcquireSpinLock(addr_of_mut!((*Child).m_ConfigLock), addr_of_mut!(Irql));
        (*Child).ClearState(ChildState_ConfigurationValid);
        (*Child).m_OldConfig = (*Child).m_CurrentConfig;
        (*Child).m_CurrentConfig = core::ptr::null_mut();
        (*Child).ClearState(ChildState_AltSettingFiltered);
        KeReleaseSpinLock(addr_of_mut!((*Child).m_ConfigLock), Irql);

        Status = HubAllocateConfiguration((*Select).ConfigurationDescriptor, addr_of_mut!(Config));
        'quit: {
            if !NT_SUCCESS!(Status) {
                break 'quit;
            }

            KeAcquireSpinLock(addr_of_mut!((*Child).m_ConfigLock), addr_of_mut!(Irql));
            (*Child).m_CurrentConfig = Config;
            KeReleaseSpinLock(addr_of_mut!((*Child).m_ConfigLock), Irql);

            ConfigEnd = (addr_of_mut!((*Config).Descriptor) as *mut u8)
                .add((*Config).Descriptor.wTotalLength as usize);
            UrbEnd = (Urb as *mut u8).add((*Urb).__bindgen_anon_1.UrbHeader.Length as usize);

            Info = addr_of_mut!((*Select).Interface) as PUSBD_INTERFACE_INFORMATION;
            while (Info as *mut u8).add(core::mem::size_of::<USHORT>()) < UrbEnd {
                Descriptor = HubDescFindInterface(
                    addr_of_mut!((*Config).Descriptor),
                    (addr_of_mut!((*Config).Descriptor)).cast(),
                    ((*Info).InterfaceNumber) as LONG,
                    ((*Info).AlternateSetting) as LONG,
                    -1,
                    -1,
                    -1,
                    addr_of_mut!(HasAlternates),
                );
                if Descriptor.is_null() || (*Info).Length == 0 {
                    DPRINT1!(
                        "Device %p SELECT_CONFIGURATION names missing interface %u alternate %u\n",
                        Child,
                        (*Info).InterfaceNumber as core::ffi::c_uint,
                        (*Info).AlternateSetting as core::ffi::c_uint
                    );
                    (*Child).m_LastUsbdStatus = USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR;
                    Status = STATUS_UNSUCCESSFUL;
                    break 'quit;
                }

                if HubChildSettingFiltered(Child, (*Info).InterfaceNumber, (*Info).AlternateSetting) != 0 {
                    DPRINT!(
                        "Device %p interface %u alternate %u is filtered\n",
                        Child,
                        (*Info).InterfaceNumber,
                        (*Info).AlternateSetting
                    );
                    (*Child).SetState(ChildState_AltSettingFiltered);
                }

                (*Info).NumberOfPipes = ((*Descriptor).bNumEndpoints) as _;
                Total += (*Descriptor).bNumEndpoints as ULONG;
                Next = ((Info as *mut u8).add((*Info).Length as usize)) as PUSBD_INTERFACE_INFORMATION;

                Status = HubAllocateInterface(Descriptor, HasAlternates, addr_of_mut!(Interface));
                if !NT_SUCCESS!(Status) {
                    break 'quit;
                }

                (*Info).InterfaceHandle = (Interface).cast();

                KeAcquireSpinLock(addr_of_mut!((*Child).m_ConfigLock), addr_of_mut!(Irql));
                InsertTailList(
                    addr_of_mut!((*Config).Interfaces),
                    addr_of_mut!((*Interface).Link),
                );
                KeReleaseSpinLock(addr_of_mut!((*Child).m_ConfigLock), Irql);

                (*Info).Class = (*Descriptor).bInterfaceClass;
                (*Info).SubClass = (*Descriptor).bInterfaceSubClass;
                (*Info).Protocol = (*Descriptor).bInterfaceProtocol;

                Status = HubChildInitPipes(
                    Child,
                    Info,
                    Interface,
                    (Descriptor as *mut u8).add((*Descriptor).bLength as usize),
                    ConfigEnd,
                );
                if !NT_SUCCESS!(Status) {
                    (*Child).m_LastUsbdStatus = USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR;
                    break 'quit;
                }

                Info = Next;
            }

            /* There is never a descriptor for endpoint zero */
            if HubConfigHasEndpointZero(Config) != 0 {
                DPRINT1!("Device %p configuration has an endpoint zero descriptor\n", Child);
                (*Child).m_LastUsbdStatus = USBD_STATUS_BAD_ENDPOINT_ADDRESS;
                Status = STATUS_UNSUCCESSFUL;
                break 'quit;
            }

            Status = HubConfigCheckDuplicates(Config);
            if !NT_SUCCESS!(Status) {
                (*Child).m_LastUsbdStatus = USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR;
                break 'quit;
            }

            (*Config).EndpointCount = Total;

            /* The old configuration's pipes are collected into the same arrays, so size for the larger count */
            Status = HubChildSizeEndpointArrays(
                Child,
                if !(*Child).m_OldConfig.is_null() {
                    max(Total, (*(*Child).m_OldConfig).EndpointCount)
                } else {
                    Total
                },
            );
            if !NT_SUCCESS!(Status) {
                break 'quit;
            }

            if !(*Child).m_OldConfig.is_null() {
                (*Child).m_UnchangedCount = 0;
                (*Child).m_DisableCount = 0;

                Entry = (*(*Child).m_OldConfig).Interfaces.Flink;
                while Entry != addr_of_mut!((*(*Child).m_OldConfig).Interfaces) {
                    HubChildCollectForDisable(Child, CONTAINING_RECORD!(Entry, HubInterface, Link));
                    Entry = (*Entry).Flink;
                }
            }

            (*Select).ConfigurationHandle = (Config).cast();
            return TRUE;
        }

        // Failed:
        HubChildRecordFailure(Child, Status);

        KeAcquireSpinLock(addr_of_mut!((*Child).m_ConfigLock), addr_of_mut!(Irql));
        (*Child).m_CurrentConfig = (*Child).m_OldConfig;
        (*Child).m_OldConfig = core::ptr::null_mut();
        (*Child).SetState(ChildState_ConfigurationValid);
        KeReleaseSpinLock(addr_of_mut!((*Child).m_ConfigLock), Irql);

        if !Config.is_null() {
            HubFreeConfiguration(Child, Config);
        }

        (*Select).ConfigurationHandle = core::ptr::null_mut();
        return FALSE;
    }
    pub unsafe fn SetConfigInfoInRequest(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let Urb: PURB = HubChildClientUrb(Child);
        let mut Info: PUSBD_INTERFACE_INFORMATION =
            core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectConfiguration.Interface);
        let mut Interface: *mut HubInterface;
        let mut Pipe: *mut HubPipe;
        let mut Entry: PLIST_ENTRY;
        let mut Index: ULONG;

        if Config.is_null() {
            return;
        }

        Entry = (*core::ptr::addr_of_mut!((*Config).Interfaces)).Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
            // CONTAINING_RECORD(Entry, HubInterface, Link)
            Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link))
                as *mut HubInterface;

            Index = 0;
            while Index < (*Interface).PipeCount {
                Pipe = core::ptr::addr_of_mut!((*Interface).Pipes)
                    .cast::<HubPipe>()
                    .add(Index as usize);

                let PipeInfo: *mut USBD_PIPE_INFORMATION =
                    core::ptr::addr_of_mut!((*Info).Pipes)
                        .cast::<USBD_PIPE_INFORMATION>()
                        .add(Index as usize);

                (*PipeInfo).PipeHandle = HubChildExposePipe(Child, Pipe);
                (*PipeInfo).MaximumTransferSize =
                    ((*(*Child).m_Hub).m_Stack.EndpointGetMaxTransferSize.unwrap_unchecked())((*Pipe).Endpoint);

                Index += 1;
            }

            Entry = (*Entry).Flink;
            Info = ((Info as *mut u8).add((*Info).Length as usize))
                as PUSBD_INTERFACE_INFORMATION;
        }
    }
    pub unsafe fn SetInterfaceInfoInRequest(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let Urb: PURB = HubChildClientUrb(Child);
        let Info: PUSBD_INTERFACE_INFORMATION = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectInterface.Interface);
        let mut Interface: *mut HubInterface;
        let mut Entry: PLIST_ENTRY;
        let mut Index: ULONG;

        if Config.is_null() {
            return;
        }

        Entry = (*Config).Interfaces.Flink;
        loop {
            if Entry == core::ptr::addr_of_mut!((*Config).Interfaces) {
                break;
            }
            'body: {
                Interface = CONTAINING_RECORD!(Entry, HubInterface, Link);
                if (*(*Interface).Descriptor).bInterfaceNumber != (*Info).InterfaceNumber {
                    break 'body;
                }

                Index = 0;
                while Index < (*Interface).PipeCount {
                    let pipes: *mut USBD_PIPE_INFORMATION =
                        core::ptr::addr_of_mut!((*Info).Pipes) as *mut USBD_PIPE_INFORMATION;
                    let src: *mut HubPipe =
                        core::ptr::addr_of_mut!((*Interface).Pipes).cast::<HubPipe>().add(Index as usize);
                    (*pipes.add(Index as usize)).PipeHandle = HubChildExposePipe(Child, src);
                    Index += 1;
                }

                return;
            }
            Entry = (*Entry).Flink;
        }

        DPRINT1!(
            "Device %p selected interface %u is not in the configuration\n",
            Child,
            (*Info).InterfaceNumber as core::ffi::c_uint
        );
    }
    pub unsafe fn PrepareInterfaceLists(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Urb: PURB = HubChildClientUrb(Child);
        let mut Info: PUSBD_INTERFACE_INFORMATION = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectInterface.Interface);
        let mut Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Descriptor: PUSB_INTERFACE_DESCRIPTOR = core::ptr::null_mut();
        let mut Interface: *mut HubInterface = core::ptr::null_mut();
        let mut Old: *mut HubInterface = core::ptr::null_mut();
        let mut Other: *mut HubInterface = core::ptr::null_mut();
        let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
        let mut HasAlternates: BOOLEAN = FALSE;
        let mut Total: ULONG = 0;
        let mut Index: ULONG = 0;
        let mut Status: NTSTATUS = 0;
        let mut Irql: KIRQL = 0;

        'quit: {
            (*Child).m_NewInterface = core::ptr::null_mut();
            (*Child).m_EnableCount = 0;
            (*Child).ClearState(ChildState_AltSettingFiltered);

            /* The PDO completion path sets it again whatever happens here */
            KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), core::ptr::addr_of_mut!(Irql));
            (*Child).ClearState(ChildState_ConfigurationValid);
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);

            if !Config.is_null() {
                Descriptor = HubDescFindInterface(
                    core::ptr::addr_of_mut!((*Config).Descriptor),
                    (core::ptr::addr_of_mut!((*Config).Descriptor)).cast(),
                    ((*Info).InterfaceNumber) as LONG,
                    ((*Info).AlternateSetting) as LONG,
                    -1,
                    -1,
                    -1,
                    core::ptr::addr_of_mut!(HasAlternates),
                );
            }

            if Descriptor.is_null() {
                DPRINT1!(
                    "Device %p SELECT_INTERFACE names missing interface %u alternate %u\n",
                    Child,
                    (*Info).InterfaceNumber as core::ffi::c_uint,
                    (*Info).AlternateSetting as core::ffi::c_uint
                );
                (*Child).m_LastUsbdStatus = USBD_STATUS_INTERFACE_NOT_FOUND;
                Status = STATUS_UNSUCCESSFUL;
                break 'quit;
            }

            if HubChildSettingFiltered(Child, (*Info).InterfaceNumber, (*Info).AlternateSetting) != 0 {
                DPRINT!(
                    "Device %p interface %u alternate %u is filtered\n",
                    Child,
                    (*Info).InterfaceNumber,
                    (*Info).AlternateSetting
                );
                (*Child).SetState(ChildState_AltSettingFiltered);
            }

            (*Info).Length = ((FIELD_OFFSET!(USBD_INTERFACE_INFORMATION, Pipes) as usize)
                + ((*Descriptor).bNumEndpoints as usize)
                    * core::mem::size_of::<USBD_PIPE_INFORMATION>()) as USHORT;
            (*Info).Class = 0;
            (*Info).SubClass = 0;
            (*Info).Protocol = 0;
            (*Info).Reserved = 0;
            (*Info).InterfaceHandle = core::ptr::null_mut();
            (*Info).NumberOfPipes = ((*Descriptor).bNumEndpoints) as _;

            Status = HubAllocateInterface(Descriptor, HasAlternates, core::ptr::addr_of_mut!(Interface));
            if !NT_SUCCESS!(Status) {
                break 'quit;
            }

            (*Child).m_NextInterface = if HasAlternates != 0 { Interface } else { core::ptr::null_mut() };

            (*Info).Class = (*Descriptor).bInterfaceClass;
            (*Info).SubClass = (*Descriptor).bInterfaceSubClass;
            (*Info).Protocol = (*Descriptor).bInterfaceProtocol;

            Status = HubChildInitPipes(
                Child,
                Info,
                Interface,
                (Descriptor as *mut UCHAR).add((*Descriptor).bLength as usize),
                (core::ptr::addr_of_mut!((*Config).Descriptor) as *mut UCHAR)
                    .add((*Config).Descriptor.wTotalLength as usize),
            );
            if !NT_SUCCESS!(Status) {
                (*Child).m_LastUsbdStatus = USBD_STATUS_INTERFACE_NOT_FOUND;
                break 'quit;
            }

            if HubInterfaceHasEndpointZero(Interface) != 0 {
                DPRINT1!(
                    "Device %p interface %u has an endpoint zero descriptor\n",
                    Child,
                    (*Info).InterfaceNumber as core::ffi::c_uint
                );
                (*Child).m_LastUsbdStatus = USBD_STATUS_BAD_ENDPOINT_ADDRESS;
                Status = STATUS_UNSUCCESSFUL;
                break 'quit;
            }

            /* The interface being replaced is only marked old once nothing can fail anymore */
            (*Child).m_OldInterface = core::ptr::null_mut();

            Entry = (*Config).Interfaces.Flink;
            while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
                'body: {
                    Other = CONTAINING_RECORD!(Entry, HubInterface, Link);

                    if (*(*Other).Descriptor).bInterfaceNumber == (*Info).InterfaceNumber {
                        Old = Other;
                        break 'body;
                    }

                    Status = HubInterfacesShareEndpoints(Other, Interface);
                    if !NT_SUCCESS!(Status) {
                        break 'quit;
                    }
                }
                Entry = (*Entry).Flink;
            }

            Total = (*Config).EndpointCount + (*Interface).PipeCount;

            Status = HubChildSizeEndpointArrays(Child, Total);
            if !NT_SUCCESS!(Status) {
                break 'quit;
            }

            if !Old.is_null() {
                Total -= (*Old).PipeCount;
            }

            (*Child).m_UnchangedCount = 0;
            (*Child).m_DisableCount = 0;

            if !Old.is_null() {
                KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), core::ptr::addr_of_mut!(Irql));
                RemoveEntryList(core::ptr::addr_of_mut!((*Old).Link));
                KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);

                (*Child).m_OldInterface = Old;
                HubChildCollectForDisable(Child, Old);
            }

            Entry = (*Config).Interfaces.Flink;
            while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
                Other = CONTAINING_RECORD!(Entry, HubInterface, Link);

                Index = 0;
                while Index < (*Other).PipeCount {
                    let __slot: usize = (*Child).m_UnchangedCount as usize;
                    (*Child).m_UnchangedCount += 1;
                    *(*Child).m_EndpointsUnchanged.add(__slot) =
                        (*core::ptr::addr_of!((*Other).Pipes[0]).add(Index as usize)).Endpoint;
                    Index += 1;
                }
                Entry = (*Entry).Flink;
            }

            KeAcquireSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), core::ptr::addr_of_mut!(Irql));
            InsertTailList(core::ptr::addr_of_mut!((*Config).Interfaces), core::ptr::addr_of_mut!((*Interface).Link));
            (*Config).EndpointCount = Total;
            KeReleaseSpinLock(core::ptr::addr_of_mut!((*Child).m_ConfigLock), Irql);

            (*Child).m_NewInterface = Interface;
            (*Info).InterfaceHandle = Interface as USBD_INTERFACE_HANDLE;
            return TRUE;
        }

        /* Failed: */
        HubChildRecordFailure(Child, Status);

        if !Interface.is_null() {
            if (*Child).m_NextInterface == Interface {
                (*Child).m_NextInterface = core::ptr::null_mut();
            }

            WdfObjectDelete(((*Interface).Memory).cast());
        }

        (*Info).InterfaceHandle = (-(1) as isize) as USBD_INTERFACE_HANDLE;
        return FALSE;
    }
    pub unsafe fn PrepareListsForReset(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Interface: *mut HubInterface;
        let mut Pipe: *mut HubPipe;
        let mut Entry: PLIST_ENTRY;
        let mut Index: ULONG;

        (*Child).m_EnableCount = 0;
        (*Child).m_DisableCount = 0;
        (*Child).m_UnchangedCount = 0;

        if Config.is_null() {
            return TRUE;
        }

        /* A failed earlier resize can leave the arrays short */
        if !NT_SUCCESS!(HubChildSizeEndpointArrays(Child, (*Config).EndpointCount)) {
            return FALSE;
        }

        Entry = (*Config).Interfaces.Flink;
        while Entry != core::ptr::addr_of_mut!((*Config).Interfaces) {
            Interface = (Entry as *mut u8).sub(core::mem::offset_of!(HubInterface, Link)) as *mut HubInterface;
            if (*Interface).HasAlternateSettings != 0 {
                (*Interface).NeedsSetInterface = TRUE;
            }

            Index = 0;
            while Index < (*Interface).PipeCount {
                Pipe = (*Interface).Pipes.as_mut_ptr().add(Index as usize);

                if (*Pipe).ZeroBandwidth != 0 {
                    (*Pipe).State = PipeState_Disabled;
                    let idx = (*Child).m_UnchangedCount;
                    (*Child).m_UnchangedCount = idx + 1;
                    *(*Child).m_EndpointsUnchanged.add(idx as usize) = (*Pipe).Endpoint;
                } else {
                    (*Pipe).State = PipeState_PendingEnable;
                    let idx = (*Child).m_EnableCount;
                    (*Child).m_EnableCount = idx + 1;
                    *(*Child).m_EndpointsToEnable.add(idx as usize) = (*Pipe).Endpoint;
                }

                Index += 1;
            }

            Entry = (*Entry).Flink;
        }

        return TRUE;
    }
}
