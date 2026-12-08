use crate::usbhub3::hubregistry_cpp_h::HubBumpBootSurpriseRemovalCount;
use crate::usbhub3::hubregistry_cpp_h::HubFlushSqmFlags;
use crate::usbhub3::devreq_cpp_h::HubReadPortStatusForBootDevice;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_2335FD53DF91: [WCHAR; 26] = [0x0045, 0x0078, 0x004E, 0x006F, 0x0074, 0x0069, 0x0066, 0x0079, 0x0042, 0x006F, 0x006F, 0x0074, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0052, 0x0065, 0x006D, 0x006F, 0x0076, 0x0061, 0x006C, 0x0000];
pub static CPP_COM_WSTR_8ED7A38BEFF4: [WCHAR; 21] = [0x0045, 0x0078, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0042, 0x006F, 0x006F, 0x0074, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVPROPTYPE, IoGetDevicePropertyData, MmGetSystemRoutineAddress, PDEVICE_OBJECT, RtlInitUnicodeString};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type PFN_HUB_BOOT_DEVICE_READY =
    Option<unsafe extern "system" fn(Pdo: PDEVICE_OBJECT, Context: PVOID) -> BOOLEAN>;




unsafe extern "system" fn HubBootIsExternal(Device: WDFDEVICE) -> BOOLEAN {
    let mut InMachine: BOOLEAN = FALSE;
    let mut Type: DEVPROPTYPE = 0;
    let mut Size: ULONG = 0;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    Status = IoGetDevicePropertyData(
        WdfDeviceWdmGetDeviceObject(Device),
        &DEVPKEY_Device_InLocalMachineContainer as *const _,
        LOCALE_NEUTRAL,
        0,
        core::mem::size_of::<BOOLEAN>() as ULONG,
        core::ptr::addr_of_mut!(InMachine) as PVOID,
        core::ptr::addr_of_mut!(Size),
        core::ptr::addr_of_mut!(Type),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT!("No container answer for %p (0x%lx), treated as external\n", Device, Status);
        return TRUE;
    }

    return ((InMachine) as i32 == (DEVPROP_FALSE) as i32) as BOOLEAN;
}

unsafe extern "system" fn HubBootRecoveryWorkItem(WorkItem: WDFWORKITEM) {
    UNREFERENCED_PARAMETER!(WorkItem);

    DPRINT!("Boot device recovered after a surprise removal\n");
    HubWmiNotifyBootSurpriseRemoval();
    HubBumpBootSurpriseRemovalCount();
}
unsafe extern "system" fn HubBootAfterRecovery(Child: *mut HubChild) {
    let mut Config: WDF_WORKITEM_CONFIG = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut WorkItem: WDFWORKITEM = core::mem::zeroed();
    let mut Status: NTSTATUS = core::mem::zeroed();

    if (((*(*Child).m_Port).HasFlag(PortFlag_PendingRecoveryUpdate)) == 0) {
        return;
    }

    (*(*Child).m_Port).ClearFlag(PortFlag_PendingRecoveryUpdate);

    WDF_WORKITEM_CONFIG_INIT(core::ptr::addr_of_mut!(Config), Some(HubBootRecoveryWorkItem));
    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*(*Child).m_Pdo).m_Device).cast();

    Status = WdfWorkItemCreate(
        core::ptr::addr_of_mut!(Config),
        core::ptr::addr_of_mut!(Attributes),
        core::ptr::addr_of_mut!(WorkItem),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Boot recovery work item failed 0x%lx\n", Status);
        return;
    }

    WdfWorkItemEnqueue(WorkItem);
}
unsafe extern "system" fn HubBootDeviceReady(Pdo: PDEVICE_OBJECT, Context: PVOID) -> BOOLEAN {
    let Child: *mut HubChild = Context as *mut HubChild;
    let Port: *mut HubPort = (*Child).m_Port;
    let mut PortStatus: ULONG = 0;
    let mut Status: USHORT = 0;
    let mut Change: USHORT = 0;
    let mut ReadStatus: NTSTATUS = 0;
    let mut Ready: BOOLEAN = FALSE;

    UNREFERENCED_PARAMETER!(Pdo);

    PAGED_CODE!();

    'Done: {
        /* The hub reset that is running finishes the recovery */
        if (*(*Child).m_Hub).IsHubResetInProgress() != 0 {
            DPRINT!("Boot device on port %u counted present during a hub reset\n", (*Port).Number());
            Ready = TRUE;
            break 'Done;
        }

        InterlockedExchange(core::ptr::addr_of_mut!((*Child).m_BootReportedMissing), 0);

        /* A failed status read answers not ready; a hub reset follows */
        ReadStatus = HubReadPortStatusForBootDevice(Child, core::ptr::addr_of_mut!(PortStatus));
        if !NT_SUCCESS!(ReadStatus) {
            DPRINT1!("Boot device port %u status read failed 0x%lx\n", (*Port).Number() as core::ffi::c_uint, ReadStatus);
            break 'Done;
        }

        Status = (PortStatus & 0xFFFF) as USHORT;
        Change = (PortStatus >> 16) as USHORT;

        if (*Child).HasState(ChildState_DifferentDeviceOnBootPort) != 0 && (Change & (PC_CONNECT as USHORT)) == 0 {
            DPRINT!("Boot port %u still holds a different device\n", (*Port).Number());
            break 'Done;
        }

        if (*Port).m_ConnectionStatus == DeviceFailedEnumeration {
            DPRINT!("Boot device on port %u failed its last enumeration\n", (*Port).Number());
            break 'Done;
        }

        if (Status & (PS_CONNECTED as USHORT)) != 0 {
            DPRINT!("Boot device on port %u is connected\n", (*Port).Number());
            Ready = TRUE;
            break 'Done;
        }

        /* A real disconnect passes through SS.Inactive for at most about 20 ms */
        if ((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0 && HubLinkState(Status) == (LINK_SS_INACTIVE as u16) {
            if (*Port).HasFlag(PortFlag_SsInactiveSeenForBoot) != 0 {
                DPRINT!("Boot port %u stayed in SS.Inactive, device counted present\n", (*Port).Number());
                Ready = TRUE;
                break 'Done;
            }

            DPRINT!("Boot port %u in SS.Inactive for the first time\n", (*Port).Number());
            (*Port).SetFlag(PortFlag_SsInactiveSeenForBoot);
            break 'Done;
        }

        (*Port).ClearFlag(PortFlag_SsInactiveSeenForBoot);
        DPRINT!("Boot device on port %u still missing, status 0x%lx\n", (*Port).Number(), PortStatus);
    }

    /* Another thread reported it missing again meanwhile */
    if Ready == 0 && InterlockedExchange(core::ptr::addr_of_mut!((*Child).m_BootReportedMissing), 1) == 1 {
        DPRINT!("Boot device on port %u reported missing again, answering ready\n", (*Port).Number());
        Ready = TRUE;
    }

    if Ready != 0 {
        (*Port).ClearFlag(PortFlag_SsInactiveSeenForBoot);
        HubBootAfterRecovery(Child);
    }

    return Ready;
}

unsafe extern "system" fn HubBootRegister(Child: *mut HubChild) -> NTSTATUS {
    let mut Registration: HubBootRegistration = HubBootRegistration__make_0();
    let mut Name: _UNICODE_STRING = core::mem::zeroed();

    PAGED_CODE!();

    if (HubDriver.RegisterBootDevice).map_or(0, |f| f as usize) as usize == 0 {
        RtlInitUnicodeString(core::ptr::addr_of_mut!(Name), CPP_COM_WSTR_8ED7A38BEFF4.as_ptr());
        HubDriver.RegisterBootDevice = core::mem::transmute(
            MmGetSystemRoutineAddress(core::ptr::addr_of_mut!(Name)),
        );

        RtlInitUnicodeString(core::ptr::addr_of_mut!(Name), CPP_COM_WSTR_2335FD53DF91.as_ptr());
        HubDriver.NotifyBootDeviceRemoval = core::mem::transmute(
            MmGetSystemRoutineAddress(core::ptr::addr_of_mut!(Name)),
        );
    }

    if (HubDriver.RegisterBootDevice).map_or(0, |f| f as usize) as usize == 0 {
        return STATUS_NOT_SUPPORTED;
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Registration) as *mut core::ffi::c_void,
        core::mem::size_of::<HubBootRegistration>(),
    );
    Registration.Version = HUB_BOOT_REGISTRATION_VERSION;
    Registration.DriverObject = HubDriver.DriverObject;
    Registration.IsBootDeviceReady = Some(HubBootDeviceReady);
    Registration.Context = Child as PVOID;

    ((HubDriver.RegisterBootDevice).unwrap_unchecked())(
        (core::ptr::addr_of_mut!(Registration)).cast(),
        core::ptr::addr_of_mut!((*Child).m_BootHandle),
    )
}
unsafe extern "system" fn HubBootAddToPath(Pdo: *mut HubPdo, WinPe: BOOLEAN, External: BOOLEAN) -> NTSTATUS {
    let mut Child: *mut HubChild = (*Pdo).m_Child;
    let mut Hub: *mut HubFdo = (*Pdo).m_Hub;
    let mut Status: NTSTATUS = 0;

    PAGED_CODE!();

    if (((*Pdo).HasFlag(PdoFlag_InBootPath)) != 0) {
        return STATUS_SUCCESS;
    }

    if (*Child).m_BootControl.Request.is_null() {
        Status = (*Child).m_BootControl.Create((*Child).m_Object, WdfDeviceGetIoTarget((*Hub).m_Device));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Boot request on port %u not created 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
            return Status;
        }
    }

    if (((*(*Child).m_Port).HasFlag(PortFlag_DeviceConnected)) == 0) {
        DPRINT1!("Boot device on port %u left before its usage notice\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        return STATUS_NO_SUCH_DEVICE;
    }

    if WinPe == 0 {
        /* Internal devices are not registered; saves memory where SATA was replaced by USB */
        if External != 0 {
            Status = HubBootRegister(Child);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Boot device registration failed 0x%lx\n", Status);
            }

            if (((*Child).HasProperty(ChildProperty_IsHub)) == 0) {
                HubWmiRegisterBootSurpriseRemoval((*Pdo).m_Device);
            }
        } else {
            DPRINT1!("Boot device on port %u is internal, not registered\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        }

        (*Pdo).SetFlag(PdoFlag_InBootPath);
        (*(*Child).m_Port).SetFlag(PortFlag_SupportsReattach);
    }

    /* The port machine follows the hub's forward progress setting */
    (*Child).m_NeedsForwardProgress = TRUE;
    DPRINT!("Port %u device is now in the boot path\n", (*Pdo).m_PortNumber);
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HubPdoEvtUsageNotificationEx(Device: WDFDEVICE, NotificationType: WDF_SPECIAL_FILE_TYPE, IsInNotificationPath: BOOLEAN) -> NTSTATUS {
    let mut Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let mut Child: *mut HubChild = (*Pdo).m_Child;
    let mut WinPe: BOOLEAN;
    let mut External: BOOLEAN = FALSE;

    PAGED_CODE!();

    WinPe = HubIsWinPe();

    DPRINT!("Port %u usage notice %d, in path %u\n", (*Pdo).m_PortNumber, NotificationType as i32, IsInNotificationPath);

    if ((*Child).m_SqmFlags & (ChildSqm_HoldsPagingFiles as LONG)) == 0
    {
        InterlockedOr(core::ptr::addr_of_mut!((*Child).m_SqmFlags), (ChildSqm_HoldsPagingFiles as LONG));
        HubFlushSqmFlags(Child);
    }

    match NotificationType {
        /* Paging on an external disk that is not the boot disk is refused */
        WdfSpecialFilePaging => {
            if WinPe == 0 {
                External = HubBootIsExternal(Device);
                if External != 0 {
                    if (*Pdo).HasFlag(PdoFlag_InBootPath) != 0 {
                        return STATUS_SUCCESS;
                    }

                    DPRINT1!("Paging refused on external port %u device\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
                    return STATUS_NOT_SUPPORTED;
                }
            }
            return HubBootAddToPath(Pdo, WinPe, External);
        }

        WdfSpecialFileBoot => {
            if WinPe == 0 && (*Pdo).HasFlag(PdoFlag_InBootPath) == 0 {
                External = HubBootIsExternal(Device);
            }
            return HubBootAddToPath(Pdo, WinPe, External);
        }

        WdfSpecialFileHibernation => {
            if IsInNotificationPath != 0 {
                (*Child).m_NeedsForwardProgress = TRUE;
            }
            return STATUS_SUCCESS;
        }

        _ => {
            return STATUS_SUCCESS;
        }
    }
}

impl DeviceMachine {
    pub unsafe fn NotifyWrongDevice(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("A different device is on boot port %u\n", (*(*(*this_).m_Device).m_Port).Number() as core::ffi::c_uint);
        (*(*this_).m_Device).SetState(ChildState_DifferentDeviceOnBootPort);
        HubNotifyBootDeviceRemoval((*(*this_).m_Device).m_BootHandle);
    }
}

impl HubBootRegistration {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
