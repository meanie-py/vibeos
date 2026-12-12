use crate::usbhub3::hubid_h_h::HubClearPortProperty;
use crate::usbhub3::hubid_h_h::HubSetPortProperty;
use crate::prelude::*;
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn HubConnectorLock() {
    let _ = WdfWaitLockAcquire(HubDriver.CompanionPortLock, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "system" fn HubConnectorUnlock() {
    WdfWaitLockRelease(HubDriver.CompanionPortLock);
}

unsafe extern "system" fn HubConnectorIdsEqual(First: *const HubConnectorId, Second: *const HubConnectorId) -> BOOLEAN {
    let mut Index: ULONG;

    if (*First).Type != (*Second).Type ||
        (*First).Depth != (*Second).Depth ||
        (*First).TypeCConnectorId != (*Second).TypeCConnectorId ||
        RtlEqualMemory(
            (*First).Location.as_ptr() as *const core::ffi::c_void,
            (*Second).Location.as_ptr() as *const core::ffi::c_void,
            core::mem::size_of::<[UCHAR; 16]>(),
        ) == false
    {
        return FALSE;
    }

    Index = 0;
    while Index < HUB_CONNECTOR_MAX_PATH {
        if (*First).Path[Index as usize] != (*Second).Path[Index as usize] {
            return FALSE;
        }
        Index += 1;
    }

    return TRUE;
}
unsafe extern "system" fn HubConnectorFindById(Id: *const HubConnectorId) -> *mut HubConnectorNode {
    let mut Entry: PLIST_ENTRY;
    let mut Node: *mut HubConnectorNode;

    Entry = (*core::ptr::addr_of_mut!(HubDriver)).ConnectorMap.Flink;
    while Entry != core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(HubDriver)).ConnectorMap) {
        Node = CONTAINING_RECORD!(Entry, HubConnectorNode, Link);
        if HubConnectorIdsEqual(core::ptr::addr_of_mut!((*Node).Id), Id) != 0 {
            return Node;
        }
        Entry = (*Entry).Flink;
    }

    core::ptr::null_mut()
}
unsafe extern "system" fn HubConnectorFindByPort(Port: *mut HubPort) -> *mut HubConnectorNode {
    let mut Entry: PLIST_ENTRY;
    let mut Node: *mut HubConnectorNode;

    if (*Port).HasProperty(PortProperty_InConnectorMap) == 0 {
        return core::ptr::null_mut();
    }

    Entry = HubDriver.ConnectorMap.Flink;
    while Entry != core::ptr::addr_of_mut!(HubDriver.ConnectorMap) {
        Node = (Entry as *mut u8).sub(core::mem::offset_of!(HubConnectorNode, Link)) as *mut HubConnectorNode;
        if (*Node).Usb20 == Port || (*Node).Usb30 == Port || (*Node).Usb30Second == Port {
            return Node;
        }
        Entry = (*Entry).Flink;
    }

    core::ptr::null_mut()
}
unsafe extern "system" fn HubConnectorAddUsb20(Node: *mut HubConnectorNode, Port: *mut HubPort) -> NTSTATUS {
    let TypeC: BOOLEAN = (*Port).HasProperty(PortProperty_TypeCWithoutSwitch);

    if !(*Node).Usb20.is_null() {
        DPRINT1!("Port %u: connector already has a USB 2 port (platform compliance)\n", (*Port).Number() as core::ffi::c_uint);
        return STATUS_UNSUCCESSFUL;
    }

    if TypeC != 0 && !(*Node).Usb30.is_null() && (*(*Node).Usb30).HasProperty(PortProperty_TypeCWithoutSwitch) == 0 {
        DPRINT1!("Port %u: Type-C USB 2 port paired with a different USB 3 connector type (platform compliance)\n",
                (*Port).Number() as core::ffi::c_uint);
        return STATUS_UNSUCCESSFUL;
    }

    if TypeC != 0 {
        (*Port).m_InstancePortNumber = (*Port).Number();
    }

    (*Node).Usb20 = Port;
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubConnectorAddUsb30(Node: *mut HubConnectorNode, Port: *mut HubPort) -> NTSTATUS {
    let TypeC: BOOLEAN = (*Port).HasProperty(PortProperty_TypeCWithoutSwitch);
    let mut Shared: USHORT;

    if (*Node).Usb30.is_null() {
        if TypeC != 0 && !(*Node).Usb20.is_null() && (*(*Node).Usb20).HasProperty(PortProperty_TypeCWithoutSwitch) == 0 {
            DPRINT1!("Port %u: Type-C USB 3 port paired with a different USB 2 connector type (platform compliance)\n",
                    (*Port).Number() as core::ffi::c_uint);
            return STATUS_UNSUCCESSFUL;
        }

        if TypeC != 0 {
            (*Port).m_InstancePortNumber = (*Port).Number();
        }

        (*Node).Usb30 = Port;
        return STATUS_SUCCESS;
    }

    if TypeC == 0 ||
        !(*Node).Usb30Second.is_null() ||
        (*(*Node).Usb30).HasProperty(PortProperty_TypeCWithoutSwitch) == 0
    {
        DPRINT1!("Port %u: connector has no room for another USB 3 port (platform compliance)\n", (*Port).Number() as core::ffi::c_uint);
        return STATUS_UNSUCCESSFUL;
    }

    Shared = min((*Port).Number(), (*(*Node).Usb30).Number());
    (*Port).m_InstancePortNumber = Shared;
    (*(*Node).Usb30).m_InstancePortNumber = Shared;
    (*Node).Usb30Second = Port;
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubConnectorRegisterPort(Port: *mut HubPort) -> NTSTATUS {
    let Guard = HubWaitLockGuard__make_0(HubDriver.CompanionPortLock);
    let mut Node: *mut HubConnectorNode;
    let Status: NTSTATUS;

    Node = HubConnectorFindById(core::ptr::addr_of!((*Port).m_ConnectorId));
    if Node.is_null() {
        Node = ExAllocatePoolZero(
            NonPagedPool,
            (core::mem::size_of::<HubConnectorNode>()) as _,
            HUB_TAG_PORT,
        ) as *mut HubConnectorNode;
        if Node.is_null() {
            DPRINT1!("Port %u: connector node could not be allocated\n", (*Port).Number() as core::ffi::c_uint);
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        (*Node).Id = (*Port).m_ConnectorId;
        InsertTailList(
            core::ptr::addr_of_mut!(HubDriver.ConnectorMap),
            core::ptr::addr_of_mut!((*Node).Link),
        );
    }

    match ((*Port).m_Info.Protocol) as u32 {
        HUB_PROTOCOL_USB20 => {
            Status = HubConnectorAddUsb20(Node, Port);
        }
        HUB_PROTOCOL_USB30 => {
            Status = HubConnectorAddUsb30(Node, Port);
        }
        _ => {
            DPRINT1!(
                "Port %u has unknown protocol 0x%x\n",
                (*Port).Number() as core::ffi::c_uint,
                (*Port).m_Info.Protocol as core::ffi::c_uint
            );
            return STATUS_SUCCESS;
        }
    }

    if !NT_SUCCESS!(Status) {
        return Status;
    }

    HubSetPortProperty(Port, PortProperty_InConnectorMap);
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubConnectorUnregisterPort(Port: *mut HubPort) -> NTSTATUS {
    let Guard: HubWaitLockGuard = HubWaitLockGuard__make_0(HubDriver.CompanionPortLock);
    let Node: *mut HubConnectorNode;

    if (*Port).HasProperty(PortProperty_InConnectorMap) == 0 {
        return STATUS_SUCCESS;
    }

    Node = HubConnectorFindByPort(Port);
    HubClearPortProperty(Port, PortProperty_InConnectorMap);

    if Node.is_null() {
        DPRINT1!("Port %u: registered port has no connector\n", (*Port).Number() as core::ffi::c_uint);
        return STATUS_UNSUCCESSFUL;
    }

    if (*Node).Usb20 == Port {
        (*Node).Usb20 = core::ptr::null_mut();
    } else if (*Node).Usb30 == Port {
        (*Node).Usb30 = (*Node).Usb30Second;
        (*Node).Usb30Second = core::ptr::null_mut();
    } else {
        (*Node).Usb30Second = core::ptr::null_mut();
    }

    if (*Node).Usb20.is_null() && (*Node).Usb30.is_null() && (*Node).Usb30Second.is_null() {
        RemoveEntryList(core::ptr::addr_of_mut!((*Node).Link));
        ExFreePoolWithTag((Node).cast(), HUB_TAG_PORT);
    }

    STATUS_SUCCESS
}
#[no_mangle]
pub unsafe extern "system" fn HubConnectorFindCompanion(Port: *mut HubPort, Index: ULONG) -> *mut HubPort {
    let mut Node: *mut HubConnectorNode;

    if Index > 1 {
        DPRINT1!("Companion index %lu out of range\n", Index);
        return core::ptr::null_mut();
    }

    Node = HubConnectorFindByPort(Port);
    if Node.is_null() {
        if (*Port).HasProperty(PortProperty_InConnectorMap) != 0 {
            DPRINT1!("Port %u: registered port has no connector\n", (*Port).Number() as core::ffi::c_uint);
        }

        return core::ptr::null_mut();
    }

    if (*Port).IsUsb30() == 0 {
        return if Index == 0 {
            (*Node).Usb30
        } else {
            (*Node).Usb30Second
        };
    }

    if Index == 0 {
        return (*Node).Usb20;
    }

    if (*Node).Usb30 == Port {
        (*Node).Usb30Second
    } else {
        (*Node).Usb30
    }
}

#[no_mangle]
pub unsafe extern "system" fn HubConnectorNodeForPort(Port: *mut HubPort) -> PVOID {
    let mut Node: *mut HubConnectorNode;

    if (*Port).HasProperty(PortProperty_InConnectorMap) == 0 {
        return core::ptr::null_mut();
    }

    HubConnectorLock();
    Node = HubConnectorFindByPort(Port);
    HubConnectorUnlock();

    return Node as PVOID;
}

unsafe extern "system" fn HubConnectorSetRootId(Hub: *mut HubFdo, Port: *mut HubPort, Usb30Port: ULONG) {
    core::ptr::write_bytes(core::ptr::addr_of_mut!((*Port).m_ConnectorId), 0, 1); // count is in ELEMENTS of *p: the translation passed sizeof, overrunning by sizeof(T)^2 - sizeof(T)
    (*Port).m_ConnectorId.Type = HUB_CONNECTOR_ROOT;
    core::ptr::copy_nonoverlapping(
        core::ptr::addr_of!((*Hub).m_HubNumber) as *const u8,
        (*Port).m_ConnectorId.Location.as_mut_ptr() as *mut u8,
        core::mem::size_of::<ULONG>(),
    );
    (*Port).m_ConnectorId.Path[0 as usize] = Usb30Port;
}

unsafe extern "system" fn HubConnectorCopyParentId(Hub: *mut HubFdo, Id: *mut HubConnectorId) {
    let Parent: *const HubConnectorId = (*Hub).m_Parent.ConnectorId as *const HubConnectorId;

    if !Parent.is_null() {
        core::ptr::copy_nonoverlapping(Parent, Id, 1);
    } else {
        RtlZeroMemory!(Id as PVOID, core::mem::size_of::<HubConnectorId>());
    }
}
unsafe extern "system" fn HubConnectorMapAcpiPorts(Hub: *mut HubFdo) -> NTSTATUS {
    let mut Entry: PLIST_ENTRY;
    let mut Port: *mut HubPort;
    let mut Id: *mut HubConnectorId;
    let mut Status: NTSTATUS;

    Entry = (*Hub).m_Mux.Ports.Flink;
    while Entry != core::ptr::addr_of_mut!((*Hub).m_Mux.Ports) {
        Port = ((Entry as *mut u8).sub(core::mem::offset_of!(HubPort, m_HubLink))) as *mut HubPort;
        'body: {
            if (((*Port).HasProperty(PortProperty_AcpiPldValid)) == 0) || (((*Port).HasProperty(PortProperty_Removable)) == 0) {
                break 'body;
            }

            Id = core::ptr::addr_of_mut!((*Port).m_ConnectorId);
            RtlZeroMemory!(Id as PVOID, core::mem::size_of::<HubConnectorId>());
            (*Id).Type = HUB_CONNECTOR_ACPI;
            RtlCopyMemory!(
                core::ptr::addr_of_mut!((*Id).Location) as PVOID,
                core::ptr::addr_of!((*Port).m_AcpiPld) as PVOID,
                core::mem::size_of::<[UCHAR; 16]>(),
            );
            (*Id).TypeCConnectorId = (((*Port).m_AcpiPld.GroupToken() as ULONG64) << 8)
                | ((*Port).m_AcpiPld.GroupPosition() as ULONG64);

            Status = HubConnectorRegisterPort(Port);
            if !NT_SUCCESS!(Status) {
                return Status;
            }
        }
        Entry = (*Entry).Flink;
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubConnectorMapRootPorts(this_: *mut HubFdo) {
    let mut Port20: ULONG;
    let mut Port30: ULONG;
    let mut Mapped: ULONG;
    let mut Usb20: *mut HubPort;
    let mut Usb30: *mut HubPort;

    Port20 = (*this_).m_First20Port as ULONG;
    Port30 = (*this_).m_First30Port as ULONG;
    while (Port20 <= (*this_).m_Last20Port as ULONG) && (Port30 <= (*this_).m_Last30Port as ULONG) {
        'outer: {
            Usb20 = (*this_).FindPort(Port20);
            if Usb20.is_null() {
                break 'outer;
            }

            if (*Usb20).HasProperty(PortProperty_IntegratedHub) != 0 {
                if Port20 != (*this_).m_Last20Port as ULONG {
                    DPRINT1!("Hub %p: integrated hub on port %lu is not the last USB 2 port (platform compliance)\n",
                            this_, Port20);
                    return;
                }

                /* The integrated hub port itself keeps no path */
                (*Usb20).m_FirstCompanionPort = Port30 as USHORT;
                (*Usb20).m_LastCompanionPort = (*this_).m_Last30Port;
                HubConnectorSetRootId(this_, Usb20, 0);

                Mapped = Port30;
                while Mapped <= (*this_).m_Last30Port as ULONG {
                    'mapped: {
                        Usb30 = (*this_).FindPort(Mapped);
                        if Usb30.is_null() {
                            break 'mapped;
                        }

                        HubConnectorSetRootId(this_, Usb30, Mapped);
                        if !NT_SUCCESS!(HubConnectorRegisterPort(Usb30)) {
                            return;
                        }
                    }
                    Mapped += 1;
                }

                return;
            }

            HubConnectorSetRootId(this_, Usb20, Port30);

            /* A fixed USB 2 port leaves its USB 3 partner unmapped too */
            if (*Usb20).HasProperty(PortProperty_Removable) == 0 {
                break 'outer;
            }

            if !NT_SUCCESS!(HubConnectorRegisterPort(Usb20)) {
                return;
            }

            Usb30 = (*this_).FindPort(Port30);
            if Usb30.is_null() {
                DPRINT1!("Hub %p: no USB 3 partner %lu for port %lu (platform compliance)\n", this_, Port30, Port20);
                break 'outer;
            }

            HubConnectorSetRootId(this_, Usb30, Port30);
            if (*Usb30).HasProperty(PortProperty_Removable) == 0 {
                DPRINT1!("Hub %p: USB 3 port %lu is fixed but its partner is not (platform compliance)\n", this_, Port30);
            }

            if !NT_SUCCESS!(HubConnectorRegisterPort(Usb30)) {
                return;
            }
        }
        Port20 += 1;
        Port30 += 1;
    }
}
unsafe extern "system" fn HubConnectorMapIntegratedHubPorts(Hub: *mut HubFdo) {
    let mut Number: ULONG;
    let mut Port30: ULONG;
    let mut Port: *mut HubPort = core::ptr::null_mut();

    Number = 1;
    Port30 = ((*Hub).m_Parent.FirstCompanionPort) as ULONG;
    while Number <= (*Hub).m_PortCount && Port30 <= (((*Hub).m_Parent.LastCompanionPort) as ULONG) {
        Port = (*Hub).FindPort(Number);
        if Port.is_null() {
            return;
        }

        HubConnectorCopyParentId(Hub, core::ptr::addr_of_mut!((*Port).m_ConnectorId));
        (*Port).m_ConnectorId.Path[0] = Port30 as _;

        if (((*Port).HasProperty(PortProperty_Removable)) != 0) && !NT_SUCCESS!(HubConnectorRegisterPort(Port)) {
            return;
        }

        Number += 1;
        Port30 += 1;
    }
}
unsafe extern "system" fn HubConnectorMapExternalHubPorts(Hub: *mut HubFdo) {
    let mut Id: *mut HubConnectorId;
    let mut Port: *mut HubPort;
    let mut Number: ULONG;

    Number = 1;
    while Number <= (*Hub).m_PortCount {
        Port = (*Hub).FindPort(Number);
        if Port.is_null() {
            return;
        }

        Id = core::ptr::addr_of_mut!((*Port).m_ConnectorId);
        HubConnectorCopyParentId(Hub, Id);

        /* USB allows five tiers below the root, so this never runs past Path[5] */
        if (*Id).Depth + 1 >= (HUB_CONNECTOR_MAX_PATH as u16) {
            DPRINT1!("Hub %p is nested too deep for the connector map\n", Hub);
            return;
        }

        (*Id).Depth += 1;
        (*Id).Path[(*Id).Depth as usize] = Number;

        if (*Port).HasProperty(PortProperty_Removable) != 0
            && !NT_SUCCESS!(HubConnectorRegisterPort(Port))
        {
            return;
        }

        Number += 1;
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubConnectorUnmapPorts(Hub: *mut HubFdo) {
    let mut Number: ULONG = 0;
    let mut Port: *mut HubPort = core::ptr::null_mut();

    PAGED_CODE!();

    Number = (*Hub).m_First20Port as ULONG;
    while Number <= (*Hub).m_Last20Port as ULONG {
        Port = (*Hub).FindPort(Number);
        if !Port.is_null() {
            HubConnectorUnregisterPort(Port);
        }
        Number += 1;
    }

    Number = (*Hub).m_First30Port as ULONG;
    while Number <= (*Hub).m_Last30Port as ULONG {
        Port = (*Hub).FindPort(Number);
        if !Port.is_null() {
            HubConnectorUnregisterPort(Port);
        }
        Number += 1;
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubConnectorMapPorts(Hub: *mut HubFdo) {
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    if (((*Hub).HasFlag(HubFlag_InAcpiNamespace)) != 0) {
        Status = HubConnectorMapAcpiPorts(Hub);
        if NT_SUCCESS!(Status) {
            DPRINT!("Hub %p connectors mapped from ACPI\n", Hub);
            return;
        }

        DPRINT1!("Hub %p: ACPI connector map failed 0x%lx, using the topology (platform compliance)\n",
                Hub, Status);
        HubConnectorUnmapPorts(Hub);
        (*Hub).ClearFlag(HubFlag_InAcpiNamespace);
    }

    if (((*Hub).IsRootHub()) != 0) {
        HubConnectorMapRootPorts(Hub);
    } else if (*Hub).m_Parent.FirstCompanionPort != 0 {
        HubConnectorMapIntegratedHubPorts(Hub);
    } else {
        HubConnectorMapExternalHubPorts(Hub);
    }
}

impl HubConnectorNode {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
