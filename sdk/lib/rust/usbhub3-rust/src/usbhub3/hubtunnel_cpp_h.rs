// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_4C9BCC00262F: [WCHAR; 10] = [0x0025, 0x0077, 0x0073, 0x0055, 0x0053, 0x0042, 0x002D, 0x0025, 0x0070, 0x0000];
pub static CPP_COM_WSTR_6ECFA115A5E7: [WCHAR; 7] = [0x0025, 0x0075, 0x0023, 0x0025, 0x0077, 0x005A, 0x0000];
pub static CPP_COM_WSTR_B57EA0E858A9: [WCHAR; 10] = [0x0025, 0x0049, 0x0036, 0x0034, 0x0078, 0x005F, 0x0025, 0x006C, 0x0075, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVPROPTYPE, IoRegisterPlugPlayNotification, IoSetDevicePropertyData, IoUnregisterPlugPlayNotification, PCUNICODE_STRING, PDEVICE_INTERFACE_CHANGE_NOTIFICATION, RtlEqualUnicodeString, RtlInitUnicodeString};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(HubUsb4TargetContext, HubUsb4GetTargetContext)
// expands to the context-type-info static below plus an accessor function
// `HubUsb4GetTargetContext`. The accessor is a function definition, so it is
// not emitted here.
// The initializer comes from the WDF macro expansion, which is not in this
// source. The zeroed initializer is a placeholder until that expansion is known.

// WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(HubUsb4OpenContext, HubUsb4GetOpenContext)
// Same situation as above: the accessor is omitted and the initializer is a placeholder.






#[no_mangle]
pub unsafe extern "system" fn HubUsb4Initialize(Hub: *mut HubFdo) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Hub).m_Device).cast();

    Status = WdfCollectionCreate(core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!((*Hub).m_Usb4Hosts));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p USB4 host list not created 0x%lx\n", Hub, Status);
        return Status;
    }

    Status = WdfWaitLockCreate(core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!((*Hub).m_Usb4HostsLock));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p USB4 host list lock not created 0x%lx\n", Hub, Status);
    }

    return Status;
}
unsafe extern "system" fn HubUsb4HostAt(Hub: *mut HubFdo, Index: ULONG) -> *mut HubUsb4Host {
    let Item: WDFOBJECT = WdfCollectionGetItem((*Hub).m_Usb4Hosts, Index);

    if Item.is_null() {
        return core::ptr::null_mut();
    }

    return WdfMemoryGetBuffer(Item as WDFMEMORY, core::ptr::null_mut()) as *mut HubUsb4Host;
}
unsafe extern "system" fn HubUsb4FindHost(Hub: *mut HubFdo, Name: PCUNICODE_STRING) -> *mut HubUsb4Host {
    let mut HostName: _UNICODE_STRING = core::mem::zeroed();
    let mut Host: *mut HubUsb4Host = core::ptr::null_mut();
    let Count: ULONG = WdfCollectionGetCount((*Hub).m_Usb4Hosts);
    let mut Index: ULONG;

    Index = 0;
    while Index < Count {
        Host = HubUsb4HostAt(Hub, Index);
        if Host.is_null() {
            break;
        }

        WdfStringGetUnicodeString((*Host).Name, core::ptr::addr_of_mut!(HostName));
        if RtlEqualUnicodeString(
            core::ptr::addr_of_mut!(HostName),
            Name,
            TRUE,
        ) != 0
        {
            return Host;
        }
        Index += 1;
    }

    core::ptr::null_mut()
}
unsafe extern "system" fn HubUsb4FindPortHost(Port: *mut HubPort) -> *mut HubUsb4Host {
    let mut Hub: *mut HubFdo = (*Port).m_Hub;
    let mut Name: _UNICODE_STRING = core::mem::zeroed();

    WdfStringGetUnicodeString((*Port).m_Usb4HostName, core::ptr::addr_of_mut!(Name));

    let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);
    return HubUsb4FindHost(Hub, core::ptr::addr_of_mut!(Name));
}

unsafe extern "system" fn HubUsb4EscapeName(Name: WDFSTRING) {
    let mut Text: _UNICODE_STRING = core::mem::zeroed();
    let mut Index: ULONG;

    WdfStringGetUnicodeString(Name, core::ptr::addr_of_mut!(Text));

    Index = 0;
    while Index < (Text.Length as ULONG) / (core::mem::size_of::<WCHAR>() as ULONG) {
        if *Text.Buffer.add(Index as usize) == 0x005Cu16
            || *Text.Buffer.add(Index as usize) == 0x002Fu16
            || *Text.Buffer.add(Index as usize) == HUB_USB4_FIELD_SEPARATOR
        {
            *Text.Buffer.add(Index as usize) = 0x0023u16;
        }
        Index += 1;
    }
}

unsafe extern "system" fn HubUsb4CreateHost(Hub: *mut HubFdo, Name: WDFSTRING) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Host: *mut HubUsb4Host = core::ptr::null_mut();
    let mut Memory: WDFMEMORY = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Hub).m_Device).cast();

    Status = WdfMemoryCreate(
        core::ptr::addr_of_mut!(Attributes),
        NonPagedPool,
        HUB_TAG_HUB,
        core::mem::size_of::<HubUsb4Host>(),
        core::ptr::addr_of_mut!(Memory),
        core::ptr::addr_of_mut!(Host) as *mut PVOID,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p USB4 host record not created 0x%lx\n", Hub, Status);
        return Status;
    }

    RtlZeroMemory!(Host as PVOID, core::mem::size_of::<HubUsb4Host>());

    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(
        core::ptr::addr_of_mut!(Attributes),
        HubUsb4TargetContext,
    );
    Attributes.ParentObject = (Memory).cast();

    'Failed: {
        Status = WdfIoTargetCreate(
            (*Hub).m_Device,
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!((*Host).Target),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 host target not created 0x%lx\n", Hub, Status);
            break 'Failed;
        }

        (*HubUsb4GetTargetContext((*Host).Target)).Hub = Hub;

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = (Memory).cast();

        Status = WdfWaitLockCreate(
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!((*Host).Lock),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 host lock not created 0x%lx\n", Hub, Status);
            break 'Failed;
        }

        (*Host).Name = Name;

        {
            let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);
            Status = WdfCollectionAdd((*Hub).m_Usb4Hosts, (Memory).cast());
        }

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 host record not listed 0x%lx\n", Hub, Status);
            break 'Failed;
        }

        return STATUS_SUCCESS;
    }

    // Failed:
    WdfObjectDelete((Memory).cast());
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4BindPort(Hub: *mut HubFdo, Port: *mut HubPort, Name: WDFSTRING) -> NTSTATUS {
    let mut Text: _UNICODE_STRING = core::mem::zeroed();
    let mut Host: *mut HubUsb4Host;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    /* QUIRK: never cleared, even when no port is bound on a later start */
    if (*Hub).m_HasUsb4Ports == 0 {
        DPRINT!("Hub %p has ports behind a USB4 host router\n", Hub);
        (*Hub).m_HasUsb4Ports = TRUE;
    }

    HubUsb4EscapeName(Name);
    WdfStringGetUnicodeString(Name, core::ptr::addr_of_mut!(Text));

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);
        Host = HubUsb4FindHost(Hub, core::ptr::addr_of_mut!(Text));
    }

    if Host.is_null() {
        Status = HubUsb4CreateHost(Hub, Name);
        if !NT_SUCCESS!(Status) {
            return Status;
        }
    }

    (*Port).m_Usb4HostName = Name;
    (*Port).SetFlag(PortFlag_Usb4Host);

    DPRINT!("Port %u belongs to USB4 host %wZ\n", (*Port).Number(), core::ptr::addr_of_mut!(Text));
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4MapDvsecHosts(Hub: *mut HubFdo) {
    let mut Property: WDF_DEVICE_PROPERTY_DATA = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Buffer: [WCHAR; (HUB_USB4_DVSEC_NAME_CHARS as _)] = [0; (HUB_USB4_DVSEC_NAME_CHARS as _)];
    let mut Text: _UNICODE_STRING = core::mem::zeroed();
    let mut Memory: WDFMEMORY = core::mem::zeroed();
    let mut Name: WDFSTRING = core::mem::zeroed();
    let mut Type: DEVPROPTYPE = core::mem::zeroed();
    let mut Nibbles: PUCHAR = core::ptr::null_mut();
    let mut Bytes: usize = 0;
    let mut Serial: ULONG64 = 0;
    let mut Required: ULONG = 0;
    let mut PortNumber: ULONG = 0;
    let mut HostIndex: ULONG = 0;
    let mut Port: *mut HubPort = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    PAGED_CODE!();

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);
        if WdfCollectionGetCount((*Hub).m_Usb4Hosts) != 0 {
            return;
        }
    }

    WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), core::ptr::addr_of!(HubKeyPciSerialNumber));
    Status = WdfDeviceQueryPropertyEx(
        (*Hub).m_Device,
        core::ptr::addr_of_mut!(Property),
        core::mem::size_of::<ULONG64>() as ULONG,
        core::ptr::addr_of_mut!(Serial) as PVOID,
        core::ptr::addr_of_mut!(Required),
        core::ptr::addr_of_mut!(Type),
    );
    if !NT_SUCCESS!(Status) {
        if Status != STATUS_OBJECT_NAME_NOT_FOUND {
            DPRINT1!("Hub %p PCI serial number query failed 0x%lx\n", Hub, Status);
        }
        return;
    }

    WDF_DEVICE_PROPERTY_DATA_INIT(core::ptr::addr_of_mut!(Property), core::ptr::addr_of!(HubKeyPciUsb4PortAttributes));
    Status = WdfDeviceAllocAndQueryPropertyEx(
        (*Hub).m_Device,
        core::ptr::addr_of_mut!(Property),
        PagedPool,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(Memory),
        core::ptr::addr_of_mut!(Type),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p has a PCI serial number but no USB4 port attributes 0x%lx\n", Hub, Status);
        return;
    }

    Nibbles = WdfMemoryGetBuffer(Memory, core::ptr::addr_of_mut!(Bytes)) as PUCHAR;
    if Nibbles.is_null() {
        DPRINT1!("Hub %p USB4 port attributes are empty\n", Hub);
        WdfObjectDelete((Memory).cast());
        return;
    }

    /* Port N is the low nibble of byte (N - 1) / 2 when N is odd, the high one when even */
    PortNumber = 1;
    'ports: while (PortNumber as usize) <= 2 * Bytes {
        'body: {
            HostIndex = *Nibbles.add(((PortNumber - 1) / 2) as usize) as ULONG;
            if (PortNumber & 1) == 0 {
                HostIndex >>= 4;
            }
            HostIndex &= HUB_USB4_HOST_INDEX_MASK;

            if HostIndex == HUB_USB4_NO_HOST {
                break 'body;
            }

            Port = (*Hub).FindPort(PortNumber);
            if Port.is_null() {
                DPRINT1!("Hub %p USB4 port attributes name port %lu, which does not exist\n", Hub, PortNumber);
                break 'body;
            }

            if (*Port).IsUsb30() == 0 {
                DPRINT1!("Hub %p USB4 port attributes name port %lu, which is not a USB 3 port\n", Hub, PortNumber);
                break 'body;
            }

            RtlInitEmptyUnicodeString(
                core::ptr::addr_of_mut!(Text),
                core::ptr::addr_of_mut!(Buffer) as *mut WCHAR,
                core::mem::size_of::<[WCHAR; (HUB_USB4_DVSEC_NAME_CHARS as _)]>() as USHORT,
            );
            Status = RtlUnicodeStringPrintf!(
                core::ptr::addr_of_mut!(Text),
                CPP_COM_WSTR_B57EA0E858A9.as_ptr(),
                Serial,
                HostIndex,
            );
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Port %lu USB4 host name not formatted 0x%lx\n", PortNumber, Status);
                break 'ports;
            }

            /* Parented to the hub so a restart does not leak them */
            WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
            Attributes.ParentObject = ((*Hub).m_Device).cast();

            Status = WdfStringCreate(
                core::ptr::addr_of_mut!(Text),
                core::ptr::addr_of_mut!(Attributes),
                core::ptr::addr_of_mut!(Name),
            );
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Port %lu USB4 host name string not created 0x%lx\n", PortNumber, Status);
                break 'ports;
            }

            Status = HubUsb4BindPort(Hub, Port, Name);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Port %lu not bound to its USB4 host 0x%lx\n", PortNumber, Status);
                WdfObjectDelete((Name).cast());
                break 'ports;
            }
        }
        PortNumber += 1;
    }

    WdfObjectDelete((Memory).cast());
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4AssignPortMappings(Hub: *mut HubFdo) -> NTSTATUS {
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Entry: PLIST_ENTRY = core::ptr::null_mut();
    let mut Port: *mut HubPort = core::ptr::null_mut();
    let mut Buffer: PWCHAR = core::ptr::null_mut();
    let mut Cursor: PWCHAR = core::ptr::null_mut();
    let mut End: PWCHAR = core::ptr::null_mut();
    let mut Remaining: usize = 0;
    let mut Total: SIZE_T = 0;
    let mut Add: SIZE_T = 0;
    let mut Used: ULONG = 0;
    let mut Status: NTSTATUS = 0;

    PAGED_CODE!();

    Entry = (*Hub).m_Mux.Ports.Flink;
    while Entry != core::ptr::addr_of_mut!((*Hub).m_Mux.Ports) {
        'body: {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            if (*Port).m_Usb4HostName.is_null() {
                break 'body;
            }

            WdfStringGetUnicodeString((*Port).m_Usb4HostName, core::ptr::addr_of_mut!(Name));
            Add = (Name.Length as SIZE_T) + (HUB_USB4_MAPPING_EXTRA_BYTES as SIZE_T);
            if Total.wrapping_add(Add) < Total {
                DPRINT1!("Hub %p USB4 port mapping size overflows\n", Hub);
                return STATUS_INTEGER_OVERFLOW;
            }

            Total += Add;
        }
        Entry = (*Entry).Flink;
    }

    if Total == 0 {
        return STATUS_SUCCESS;
    }

    Total += core::mem::size_of::<WCHAR>() as SIZE_T;
    if Total > (MAXULONG as SIZE_T) {
        DPRINT1!("Hub %p USB4 port mapping is too large\n", Hub);
        return STATUS_INTEGER_OVERFLOW;
    }

    Buffer = ExAllocatePoolWithTag(NonPagedPool, Total, HUB_TAG_HUB) as PWCHAR;
    if Buffer.is_null() {
        DPRINT1!("Hub %p no memory for the USB4 port mapping\n", Hub);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    'Done: {
        Cursor = Buffer;
        Remaining = Total as usize;
        Status = STATUS_SUCCESS;

        Entry = (*Hub).m_Mux.Ports.Flink;
        while Entry != core::ptr::addr_of_mut!((*Hub).m_Mux.Ports) {
            Port = CONTAINING_RECORD!(Entry, HubPort, m_HubLink);
            if (*Port).m_Usb4HostName.is_null() {
                Entry = (*Entry).Flink;
                continue;
            }

            WdfStringGetUnicodeString((*Port).m_Usb4HostName, core::ptr::addr_of_mut!(Name));
            Status = RtlStringCbPrintfExW!(
                Cursor,
                Remaining,
                core::ptr::addr_of_mut!(End),
                core::ptr::addr_of_mut!(Remaining),
                0,
                CPP_COM_WSTR_6ECFA115A5E7.as_ptr(),
                (*Port).Number() as core::ffi::c_uint,
                core::ptr::addr_of_mut!(Name),
            );
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Port %u USB4 port mapping for %wZ not formatted 0x%lx\n", (*Port).Number() as core::ffi::c_uint, core::ptr::addr_of_mut!(Name), Status);
                break 'Done;
            }

            /* This entry's NUL and the list's final NUL must still fit */
            if Remaining < (2 as usize) * core::mem::size_of::<WCHAR>() {
                DPRINT1!("Hub %p USB4 port mapping buffer overflowed\n", Hub);
                Status = STATUS_BUFFER_OVERFLOW;
                break 'Done;
            }

            Cursor = End.offset(1 as isize);
            Remaining -= core::mem::size_of::<WCHAR>();

            Entry = (*Entry).Flink;
        }

        *Cursor = UNICODE_NULL;
        Used = ((Cursor.offset(1 as isize).offset_from(Buffer) as isize)
            * (core::mem::size_of::<WCHAR>() as isize)) as ULONG;

        Status = IoSetDevicePropertyData(
            (*Hub).m_WdmPdo,
            core::ptr::addr_of_mut!(HubKeyUsb4PortMappings),
            LOCALE_NEUTRAL,
            0,
            DEVPROP_TYPE_STRING_LIST,
            Used,
            Buffer as PVOID,
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 port mapping property not written 0x%lx\n", Hub, Status);
        }
    }

    ExFreePoolWithTag(Buffer as PVOID, HUB_TAG_HUB);
    return Status;
}
unsafe extern "system" fn HubUsb4AddPowerRelation(
    Hub: *mut HubFdo,
    Host: *mut HubUsb4Host,
) {
    // DPRINT("Hub %p would depend on USB4 host router PDO %p; PoFx component relations are not available\n", Hub, Host->PowerPdo);
}
unsafe extern "system" fn HubUsb4InvalidatePowerRelations(Hub: *mut HubFdo) {
    // DPRINT("Hub %p power relations are not reported\n", Hub);
}

unsafe extern "system" fn HubUsb4RemovePowerRelation(Hub: *mut HubFdo, Host: *mut HubUsb4Host) {
    if (*Host).RelationAdded == 0 {
        return;
    }

    DPRINT!("Hub %p drops its dependency on USB4 host router PDO %p\n", Hub, (*Host).PowerPdo);
    (*Host).RelationAdded = FALSE;
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4NeedsHostPower(Child: *mut HubChild) -> BOOLEAN {
    let Flag: bool = ((*(*Child).m_Port).HasFlag(PortFlag_Usb4Host) != 0)
        && ((*Child).m_TunnelState == HUB_TUNNEL_STATE_TUNNELED
            || (*Child).m_TunnelState == HUB_TUNNEL_STATE_UNKNOWN);
    return Flag as BOOLEAN;
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4AcquireHostPower(Port: *mut HubPort) {
    let Hub: *mut HubFdo = (*Port).m_Hub;
    let mut Host: *mut HubUsb4Host;

    PAGED_CODE!();

    if (((*Port).HasFlag(PortFlag_Usb4Host)) == 0) {
        return;
    }

    Host = HubUsb4FindPortHost(Port);
    if Host.is_null() {
        DPRINT1!("Port %u has no USB4 host record\n", (*Port).Number() as core::ffi::c_uint);
        return;
    }

    let Guard = HubWaitLockGuard__make_0((*Host).Lock);

    (*Host).PowerReferences += 1;
    if (*Host).PowerReferences == 1 && !(*Host).PowerPdo.is_null() {
        HubUsb4AddPowerRelation(Hub, Host);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4ReleaseHostPower(Port: *mut HubPort) {
    let Hub: *mut HubFdo = (*Port).m_Hub;
    let mut Host: *mut HubUsb4Host;
    let mut Invalidate: BOOLEAN = FALSE;

    PAGED_CODE!();

    if (((*Port).HasFlag(PortFlag_Usb4Host)) == 0) {
        return;
    }

    Host = HubUsb4FindPortHost(Port);
    if Host.is_null() {
        return;
    }

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);

        (*Host).PowerReferences -= 1;
        if (*Host).PowerReferences == 0 && (*Host).RelationAdded != 0 {
            HubUsb4RemovePowerRelation(Hub, Host);
            Invalidate = TRUE;
        }
    }

    if Invalidate != 0 {
        HubUsb4InvalidatePowerRelations(Hub);
    }
}

unsafe extern "system" fn HubUsb4UpdatePowerRelations(Hub: *mut HubFdo, Host: *mut HubUsb4Host) {
    {
        let mut Guard = HubWaitLockGuard__make_0((*Host).Lock);

        if (*Host).PowerReferences != 0 && (*Host).RelationAdded == 0 {
            HubUsb4AddPowerRelation(Hub, Host);
        }
    }

    HubUsb4InvalidatePowerRelations(Hub);
}
unsafe extern "system" fn HubUsb4CloseHost(Context: *mut HubUsb4TargetContext) {
    let mut Host: *mut HubUsb4Host = (*Context).Host;
    let mut Close: BOOLEAN = FALSE;

    if Host.is_null() {
        return;
    }

    DPRINT!("Hub %p closing USB4 host target %p\n", (*Context).Hub, (*Host).Target);

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);

        HubUsb4RemovePowerRelation((*Context).Hub, Host);
        (*Host).PowerPdo = core::ptr::null_mut();

        if (*Host).State != HubUsb4TargetState_Closing {
            (*Host).State = HubUsb4TargetState_Closing;
            Close = TRUE;
        }
    }

    if Close == 0 {
        return;
    }

    WdfIoTargetClose((*Host).Target);

    let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);
    (*Host).State = HubUsb4TargetState_Closed;
}

unsafe extern "system" fn HubUsb4TargetQueryRemove(Target: WDFIOTARGET) -> NTSTATUS {
    DPRINT!("USB4 host target %p query remove\n", Target);
    WdfIoTargetCloseForQueryRemove(Target);
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubUsb4TargetRemoveCanceled(Target: WDFIOTARGET) {
    // DPRINT("USB4 host target %p remove canceled\n", Target);
}
unsafe extern "system" fn HubUsb4TargetRemoveComplete(Target: WDFIOTARGET) {
    let mut Context: *mut HubUsb4TargetContext = HubUsb4GetTargetContext(Target);
    let mut Hub: *mut HubFdo = (*Context).Hub;

    DPRINT!("USB4 host target %p removed\n", Target);

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);
        HubUsb4CloseHost(Context);
    }

    HubUsb4InvalidatePowerRelations(Hub);
}

unsafe extern "system" fn HubUsb4OpenWorkItem(WorkItem: WDFWORKITEM) {
    let mut Open: *mut HubUsb4OpenContext = HubUsb4GetOpenContext(WorkItem);
    let mut Hub: *mut HubFdo = HubFdo::FromDevice(WdfWorkItemGetParentObject(WorkItem) as WDFDEVICE);
    let mut Host: *mut HubUsb4Host = (*Open).Host;
    let mut Buffer: [WCHAR; (HUB_USB4_OPEN_NAME_CHARS) as _] = [0; (HUB_USB4_OPEN_NAME_CHARS) as _];
    let mut Params: WDF_IO_TARGET_OPEN_PARAMS = core::mem::zeroed();
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Status: NTSTATUS;

    RtlInitEmptyUnicodeString(core::ptr::addr_of_mut!(Name), Buffer.as_mut_ptr(), core::mem::size_of::<[WCHAR; (HUB_USB4_OPEN_NAME_CHARS) as _]>() as USHORT);
    Status = RtlUnicodeStringPrintf!(core::ptr::addr_of_mut!(Name), CPP_COM_WSTR_4C9BCC00262F.as_ptr(), (*Open).SymbolicLink.as_ptr(), Hub);
    'failed: {
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 host target name not formatted 0x%lx\n", Hub, Status);
            break 'failed;
        }

        WDF_IO_TARGET_OPEN_PARAMS_INIT_OPEN_BY_NAME(core::ptr::addr_of_mut!(Params), core::ptr::addr_of_mut!(Name), FILE_READ_DATA);
        Params.ShareAccess = FILE_SHARE_READ;
        Params.CreateOptions = FILE_NON_DIRECTORY_FILE;
        Params.EvtIoTargetQueryRemove = Some(HubUsb4TargetQueryRemove);
        Params.EvtIoTargetRemoveCanceled = Some(HubUsb4TargetRemoveCanceled);
        Params.EvtIoTargetRemoveComplete = Some(HubUsb4TargetRemoveComplete);

        Status = WdfIoTargetOpen((*Host).Target, core::ptr::addr_of_mut!(Params));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 host target %wZ not opened 0x%lx\n", Hub, core::ptr::addr_of_mut!(Name), Status);
            break 'failed;
        }

        {
            let mut ListGuard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);
            let mut HostGuard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);

            if (*Host).State == HubUsb4TargetState_Opening {
                (*Host).State = HubUsb4TargetState_Open;
            }

            (*Host).PowerPdo = WdfIoTargetWdmGetTargetPhysicalDevice((*Host).Target);
            (*HubUsb4GetTargetContext((*Host).Target)).Host = Host;
        }

        HubUsb4UpdatePowerRelations(Hub, Host);

        DPRINT!("Hub %p opened USB4 host target %wZ, PDO %p\n", Hub, core::ptr::addr_of_mut!(Name), (*Host).PowerPdo);
        WdfObjectDelete((WorkItem).cast());
        return;
    }

    // Failed:
    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);
        (*Host).State = HubUsb4TargetState_Idle;
    }

    WdfObjectDelete((WorkItem).cast());
}
unsafe extern "system" fn HubUsb4QueueOpen(Hub: *mut HubFdo, Host: *mut HubUsb4Host, SymbolicLink: PCUNICODE_STRING) {
    let mut Config: WDF_WORKITEM_CONFIG = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Open: *mut HubUsb4OpenContext = core::ptr::null_mut();
    let mut WorkItem: WDFWORKITEM = core::ptr::null_mut();
    let mut Chars: ULONG = 0;
    let mut Status: NTSTATUS = 0;

    WDF_WORKITEM_CONFIG_INIT(core::ptr::addr_of_mut!(Config), Some(HubUsb4OpenWorkItem));
    Config.AutomaticSerialization = TRUE;

    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubUsb4OpenContext);
    Attributes.ParentObject = ((*Hub).m_Device).cast();

    'Failed: {
        Status = WdfWorkItemCreate(core::ptr::addr_of_mut!(Config), core::ptr::addr_of_mut!(Attributes), core::ptr::addr_of_mut!(WorkItem));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Hub %p USB4 host open work item not created 0x%lx\n", Hub, Status);
            break 'Failed;
        }

        Open = HubUsb4GetOpenContext(WorkItem);
        (*Open).Host = Host;

        Chars = ((*SymbolicLink).Length as ULONG) / (core::mem::size_of::<WCHAR>() as ULONG);
        if ((*SymbolicLink).Length & 1) != 0
            || (*SymbolicLink).Length > (*SymbolicLink).MaximumLength
            || ((*SymbolicLink).Buffer.is_null() && (*SymbolicLink).Length != 0)
        {
            Status = STATUS_INVALID_PARAMETER;
        } else if Chars >= HUB_USB4_LINK_CHARS {
            Status = STATUS_BUFFER_OVERFLOW;
        } else {
            RtlCopyMemory!(
                core::ptr::addr_of_mut!((*Open).SymbolicLink) as *mut WCHAR as *mut core::ffi::c_void,
                (*SymbolicLink).Buffer as *const core::ffi::c_void,
                (*SymbolicLink).Length as usize,
            );
            (*Open).SymbolicLink[Chars as usize] = UNICODE_NULL;
            WdfWorkItemEnqueue(WorkItem);
            return;
        }

        DPRINT1!("Hub %p USB4 host symbolic link %wZ not copied 0x%lx\n", Hub, SymbolicLink, Status);
        WdfObjectDelete((WorkItem).cast());
    }

    let Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);
    (*Host).State = HubUsb4TargetState_Idle;
}

unsafe extern "system" fn HubUsb4InterfaceChange(NotificationStructure: PVOID, Context: PVOID) -> NTSTATUS {
    let Change: PDEVICE_INTERFACE_CHANGE_NOTIFICATION = NotificationStructure as PDEVICE_INTERFACE_CHANGE_NOTIFICATION;
    let Hub: *mut HubFdo = HubFdo::FromDevice(Context as WDFDEVICE);
    let mut Reference = [0u16; HUB_USB4_REFERENCE_CHARS as usize];
    let mut AcpiName: _UNICODE_STRING = core::mem::zeroed();
    let mut DvsecName: _UNICODE_STRING = core::mem::zeroed();
    let mut Host: *mut HubUsb4Host = core::ptr::null_mut();
    let mut AcpiField: PWCHAR = core::ptr::null_mut();
    let mut DvsecField: PWCHAR = core::ptr::null_mut();
    let mut Mark: PWCHAR = core::ptr::null_mut();
    let mut Type: DEVPROPTYPE = 0;
    let mut Required: ULONG = 0;
    let mut Open: BOOLEAN = FALSE;
    let mut Status: NTSTATUS = 0;

    PAGED_CODE!();

    if IsEqualGUID!(core::ptr::addr_of_mut!((*Change).InterfaceClassGuid), core::ptr::addr_of_mut!(HubUsb4PowerPdoInterface)) == false {
        DPRINT!("Hub %p ignores an interface change of another class\n", Hub);
        return STATUS_SUCCESS;
    }

    if HubDriver.GetInterfaceProperty.is_none() {
        DPRINT1!("Hub %p cannot read USB4 power interface properties on this kernel\n", Hub);
        return STATUS_SUCCESS;
    }

    Status = (HubDriver.GetInterfaceProperty.unwrap_unchecked())((*Change).SymbolicLinkName,
                                            core::ptr::addr_of!(DEVPKEY_DeviceInterface_ReferenceString) as *mut _,
                                            LOCALE_NEUTRAL,
                                            0,
                                            core::mem::size_of_val(&Reference) as ULONG,
                                            (Reference.as_mut_ptr()).cast(),
                                            core::ptr::addr_of_mut!(Required),
                                            core::ptr::addr_of_mut!(Type));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p USB4 power interface reference string query failed 0x%lx\n", Hub, Status);
        return STATUS_SUCCESS;
    }

    if Type != DEVPROP_TYPE_STRING {
        DPRINT1!("Hub %p USB4 power interface reference string has type 0x%lx\n", Hub, Type);
        return STATUS_SUCCESS;
    }

    Reference[(RTL_NUMBER_OF!(Reference) - 1) as usize] = UNICODE_NULL;

    if _wcsnicmp(Reference.as_mut_ptr(), HUB_USB4_REFERENCE_PREFIX, (HUB_USB4_REFERENCE_PREFIX_CHARS as _)) != 0 {
        DPRINT1!("Hub %p USB4 power interface has an invalid reference string %ws\n", Hub, Reference.as_mut_ptr());
        return STATUS_SUCCESS;
    }

    Mark = wcschr(Reference.as_mut_ptr().add(HUB_USB4_REFERENCE_PREFIX_CHARS as usize), HUB_USB4_FIELD_SEPARATOR);
    if Mark.is_null() {
        DPRINT1!("Hub %p USB4 power interface reference string %ws has no fields\n", Hub, Reference.as_mut_ptr());
        return STATUS_SUCCESS;
    }

    AcpiField = Mark.add(1 as usize);
    Mark = wcschr(AcpiField, HUB_USB4_FIELD_SEPARATOR);
    if !Mark.is_null() {
        *Mark = UNICODE_NULL;
        DvsecField = Mark.add(1 as usize);

        Mark = wcschr(DvsecField, HUB_USB4_FIELD_SEPARATOR);
        if !Mark.is_null() {
            *Mark = UNICODE_NULL;
        }
    }

    RtlInitUnicodeString(core::ptr::addr_of_mut!(AcpiName), AcpiField);

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);

        if AcpiName.Length != 0 {
            Host = HubUsb4FindHost(Hub, core::ptr::addr_of_mut!(AcpiName));
        }

        if Host.is_null() && !DvsecField.is_null() {
            RtlInitUnicodeString(core::ptr::addr_of_mut!(DvsecName), DvsecField);
            Host = HubUsb4FindHost(Hub, core::ptr::addr_of_mut!(DvsecName));
        }
    }

    if Host.is_null() {
        DPRINT1!("Hub %p has no USB4 host for %ws\n", Hub, Reference.as_mut_ptr());
        return STATUS_SUCCESS;
    }

    /* Removal is handled by the target's remove callbacks */
    if IsEqualGUID!(core::ptr::addr_of_mut!((*Change).Event), core::ptr::addr_of!(GUID_DEVICE_INTERFACE_ARRIVAL)) == false {
        DPRINT!("Hub %p USB4 host %p power interface removed\n", Hub, Host);
        return STATUS_SUCCESS;
    }

    DPRINT!("Hub %p USB4 host %p power interface arrived\n", Hub, Host);

    {
        let mut Guard: HubWaitLockGuard = HubWaitLockGuard__make_0((*Host).Lock);

        if (*Host).State == HubUsb4TargetState_Idle || (*Host).State == HubUsb4TargetState_Closed {
            (*Host).State = HubUsb4TargetState_Opening;
            Open = TRUE;
        }
    }

    if Open != 0 {
        HubUsb4QueueOpen(Hub, Host, (*Change).SymbolicLinkName);
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4RegisterNotification(Hub: *mut HubFdo) {
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    if (*Hub).m_HasUsb4Ports == 0 || !(*Hub).m_Usb4Notification.is_null() {
        return;
    }

    Status = IoRegisterPlugPlayNotification(EventCategoryDeviceInterfaceChange,
                                            PNPNOTIFY_DEVICE_INTERFACE_INCLUDE_EXISTING_INTERFACES,
                                            core::ptr::addr_of_mut!(HubUsb4PowerPdoInterface) as PVOID,
                                            WdfDriverWdmGetDriverObject(WdfGetDriver()),
                                            Some(HubUsb4InterfaceChange),
                                            ((*Hub).m_Device).cast(),
                                            core::ptr::addr_of_mut!((*Hub).m_Usb4Notification));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub %p USB4 power interface notification not registered 0x%lx\n", Hub, Status);
        (*Hub).m_Usb4Notification = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4UnregisterNotification(Hub: *mut HubFdo) {
    PAGED_CODE!();

    if (*Hub).m_Usb4Notification == core::ptr::null_mut() {
        return;
    }

    IoUnregisterPlugPlayNotification((*Hub).m_Usb4Notification);
    (*Hub).m_Usb4Notification = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn HubUsb4CloseAllHosts(Hub: *mut HubFdo) {
    let mut Host: *mut HubUsb4Host;
    let mut Count: ULONG;
    let mut Index: ULONG;

    PAGED_CODE!();

    if (*Hub).m_HasUsb4Ports != 0 && !(*Hub).m_Usb4Hosts.is_null() {
        let Guard = HubWaitLockGuard__make_0((*Hub).m_Usb4HostsLock);

        Count = WdfCollectionGetCount((*Hub).m_Usb4Hosts);
        Index = 0;
        while Index < Count {
            Host = HubUsb4HostAt(Hub, Index);
            if Host.is_null() {
                break;
            }

            if !(*Host).Target.is_null() {
                HubUsb4CloseHost(HubUsb4GetTargetContext((*Host).Target));
            }
            Index += 1;
        }
    }

    HubUsb4InvalidatePowerRelations(Hub);
}

impl HubUsb4Host {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubUsb4TargetContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubUsb4OpenContext {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
