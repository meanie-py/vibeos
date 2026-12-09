use crate::usbhub3::hubregistry_cpp_h::HubCacheMsOs20SetInfo;
use crate::usbhub3::hubregistry_cpp_h::HubFlushSqmFlags;
use crate::usbhub3::hubregistry_cpp_h::HubPurgeUxdState;
use crate::usbhub3::hubregistry_cpp_h::HubReadDeviceHardwareValues;
use crate::usbhub3::hubregistry_cpp_h::HubRecordSelectiveSuspend;
use crate::usbhub3::hubregistry_cpp_h::HubWriteDeviceString;
use crate::usbhub3::hubregistry_cpp_h::HubWriteEnumerationData;
use crate::usbhub3::hubregistry_cpp_h::HubWriteEnumerationFailureCode;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_17B680A5797C: [WCHAR; 58] = [0x0044, 0x003A, 0x0050, 0x0028, 0x0041, 0x003B, 0x003B, 0x0047, 0x0041, 0x003B, 0x003B, 0x003B, 0x0053, 0x0059, 0x0029, 0x0028, 0x0041, 0x003B, 0x003B, 0x0047, 0x0052, 0x0047, 0x0057, 0x0047, 0x0058, 0x003B, 0x003B, 0x003B, 0x0042, 0x0041, 0x0029, 0x0028, 0x0041, 0x003B, 0x003B, 0x0047, 0x0052, 0x0047, 0x0057, 0x003B, 0x003B, 0x003B, 0x0057, 0x0044, 0x0029, 0x0028, 0x0041, 0x003B, 0x003B, 0x0047, 0x0052, 0x003B, 0x003B, 0x003B, 0x0052, 0x0043, 0x0029, 0x0000];
pub static CPP_COM_WSTR_2B53B2675772: [WCHAR; 18] = [0x005C, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x005C, 0x0055, 0x0053, 0x0042, 0x0050, 0x0044, 0x004F, 0x002D, 0x0025, 0x0064, 0x0000];
pub static CPP_COM_WSTR_30BBA7A3BCCB: [WCHAR; 8] = [0x0055, 0x0053, 0x0042, 0x0028, 0x0025, 0x0064, 0x0029, 0x0000];
pub static CPP_COM_WSTR_39F45EC5E99F: [WCHAR; 13] = [0x0053, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0069, 0x0063, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static CPP_COM_WSTR_7BB1EA61F387: [WCHAR; 22] = [0x0050, 0x006F, 0x0053, 0x0065, 0x0074, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0057, 0x0061, 0x006B, 0x0065, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{D3COLD_SUPPORT_INTERFACE, _KWAIT_REASON_Executive, GUID, IO_STACK_LOCATION, IoSetDevicePropertyData, KEVENT, KeInitializeEvent, KeWaitForSingleObject, LPCGUID, LPGUID, MmGetSystemRoutineAddress, _EVENT_TYPE_NotificationEvent, PCSTR, PD3COLD_LAST_TRANSITION_STATUS, PD3COLD_SUPPORT_INTERFACE, PDEVICE_OBJECT, PDEVICE_WAKE_DEPTH, PINTERFACE, PIO_STACK_LOCATION, PIRP, PKEVENT, PMDL, PNP_LOCATION_INTERFACE, POWER_ACTION, PUNICODE_STRING, PZZWSTR, RtlInitUnicodeString};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(HubPdoIrpWork, HubGetPdoIrpWork): function-like macro, its expansion is handled by the caller's context-type setup.
pub type PFN_HUB_SET_SYSTEM_WAKE_DEVICE =
    Option<unsafe extern "system" fn(DeviceObject: PDEVICE_OBJECT)>;

pub static HubTagPdo: [u8; 14] = *b"hub child pdo\0";


pub static mut HubSetSystemWakeDevice: PFN_HUB_SET_SYSTEM_WAKE_DEVICE = None;

pub static mut HubSetSystemWakeDeviceResolved: BOOLEAN = 0;

// Pointer typedef produced by WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(HubPdoIrpWork, ...)
pub type WDF_POINTER_TYPE_HubPdoIrpWork = *mut HubPdoIrpWork;

















































#[no_mangle]
pub unsafe extern "system" fn HubNtStatusToUsbd(Status: NTSTATUS) -> USBD_STATUS {
    match Status {
        STATUS_SUCCESS => {
            return USBD_STATUS_SUCCESS;
        }

        /* The first one is the hub's own addition to the shared table */
        STATUS_DEVICE_NOT_CONNECTED | STATUS_NO_SUCH_DEVICE => {
            return USBD_STATUS_DEVICE_GONE;
        }

        STATUS_INSUFFICIENT_RESOURCES => {
            return USBD_STATUS_INSUFFICIENT_RESOURCES;
        }

        STATUS_NOT_SUPPORTED => {
            return USBD_STATUS_NOT_SUPPORTED;
        }

        STATUS_CANCELLED => {
            return USBD_STATUS_CANCELED;
        }

        _ => {
            return USBD_STATUS_INVALID_PARAMETER;
        }
    }
}

unsafe extern "system" fn HubUsbdStatusToNt(Status: USBD_STATUS) -> NTSTATUS {
    match Status {
        USBD_STATUS_SUCCESS | USBD_STATUS_PORT_OPERATION_PENDING => {
            return STATUS_SUCCESS;
        }

        USBD_STATUS_INSUFFICIENT_RESOURCES => {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        USBD_STATUS_INVALID_URB_FUNCTION | USBD_STATUS_INVALID_PARAMETER | USBD_STATUS_INVALID_PIPE_HANDLE | USBD_STATUS_BAD_START_FRAME => {
            return STATUS_INVALID_PARAMETER;
        }

        USBD_STATUS_NOT_SUPPORTED => {
            return STATUS_NOT_SUPPORTED;
        }

        USBD_STATUS_DEVICE_GONE => {
            return STATUS_NO_SUCH_DEVICE;
        }

        USBD_STATUS_CANCELED => {
            return STATUS_CANCELLED;
        }

        _ => {
            return STATUS_UNSUCCESSFUL;
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubPdoPostAndWait(Child: *mut HubChild, Event: DsmEvent, What: PCSTR) -> NTSTATUS {
    PAGED_CODE!();

    KeClearEvent(core::ptr::addr_of_mut!((*Child).m_PnpEvent));
    (*Child).Post(Event);
    HubWaitForPnpEvent(core::ptr::addr_of_mut!((*Child).m_PnpEvent), What, (*Child).m_Object);
    return (*Child).m_PnpStatus;
}

unsafe extern "system" fn HubPdoPreStart(Child: *mut HubChild) {
    PAGED_CODE!();

    KeClearEvent(core::ptr::addr_of_mut!((*Child).m_PreStartEvent));
    (*Child).Post(DsmEvent_PdoPreStart);
    HubWaitForPnpEvent(
        core::ptr::addr_of_mut!((*Child).m_PreStartEvent),
        b"PdoPreStart\0".as_ptr() as *const i8,
        (*Child).m_Object,
    );
}

unsafe extern "system" fn HubPdoCompleteIrp(Irp: PIRP, Status: NTSTATUS) -> NTSTATUS {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}

unsafe extern "system" fn HubPdoCompleteAsIs(Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS = (*Irp).IoStatus.__bindgen_anon_1.Status;

    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}

unsafe extern "system" fn HubPdoPassDown(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    IoSkipCurrentIrpStackLocation(Irp);
    return WdfDeviceWdmDispatchPreprocessedIrp(Device, Irp);
}
unsafe extern "system" fn HubPdoToController(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    if (*Pdo).m_ControllerTarget.is_null() {
        DPRINT1!("Port %u has no controller target for IRP %p\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Irp);
        return HubPdoCompleteIrp(Irp, STATUS_NO_SUCH_DEVICE);
    }

    IoSkipCurrentIrpStackLocation(Irp);
    return IoCallDriver((*Pdo).m_ControllerTarget, Irp);
}

unsafe extern "system" fn HubPdoSignalCompletion(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DeviceObject);
    UNREFERENCED_PARAMETER!(Irp);

    KeSetEvent(Context as PKEVENT, (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    return STATUS_MORE_PROCESSING_REQUIRED;
}

unsafe extern "system" fn HubPdoDispatchAndWait(Device: WDFDEVICE, Irp: PIRP) {
    let mut Event: KEVENT = core::mem::zeroed();

    KeInitializeEvent(core::ptr::addr_of_mut!(Event), _EVENT_TYPE_NotificationEvent, FALSE);
    IoCopyCurrentIrpStackLocationToNext(Irp);
    IoSetCompletionRoutine(Irp, Some(HubPdoSignalCompletion), core::ptr::addr_of_mut!(Event) as *mut core::ffi::c_void, TRUE, TRUE, TRUE);

    WdfDeviceWdmDispatchPreprocessedIrp(Device, Irp);
    KeWaitForSingleObject((core::ptr::addr_of_mut!(Event)).cast(), _KWAIT_REASON_Executive, (0i32) as KPROCESSOR_MODE, FALSE, core::ptr::null_mut());
}

unsafe extern "system" fn HubPdoPublishBillboard(Pdo: *mut HubPdo) {
    let Descriptor: PUSB_DEVICE_CAPABILITY_BILLBOARD_DESCRIPTOR = (*(*(*Pdo).m_Child).m_Billboard).Descriptor;
    let Count: ULONG = (*Descriptor).bNumberOfAlternateModes as ULONG;
    let Size: ULONG = core::mem::size_of::<HubBillboardHeader>() as ULONG + Count * core::mem::size_of::<HubBillboardMode>() as ULONG;
    let mut Header: *mut HubBillboardHeader;
    let mut Modes: *mut HubBillboardMode;
    let mut Index: ULONG;
    let mut Bit: ULONG;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    Header = ExAllocatePoolZero(PagedPool, (Size) as _, HUB_TAG_DEVICE) as *mut HubBillboardHeader;
    if Header.is_null()
    {
        DPRINT1!("No memory for the billboard property\n");
        return;
    }

    (*Header).NumberOfAlternateModes = Count as UCHAR;
    (*Header).PreferredModeEntry = (*Descriptor).bPreferredAlternateMode;

    /* Two bmConfigured bits per mode, the even bit is the low one */
    Modes = Header.add(1) as *mut HubBillboardMode;
    Index = 0;
    while Index < Count
    {
        Bit = Index * 2;
        (*Modes.add(Index as usize)).SVid = (*core::ptr::addr_of!((*Descriptor).AlternateMode[0]).add(Index as usize)).wSVID;
        (*Modes.add(Index as usize)).Mode = (*core::ptr::addr_of!((*Descriptor).AlternateMode[0]).add(Index as usize)).bAlternateMode;
        (*Modes.add(Index as usize)).Status = (((*Descriptor).bmConfigured[(Bit / 8) as usize] as ULONG) >> (Bit % 8)) & 3;
        Index += 1;
    }

    Status = IoSetDevicePropertyData(WdfDeviceWdmGetDeviceObject((*Pdo).m_Device),
                                     core::ptr::addr_of!(HubKeyBillboardInfo),
                                     LOCALE_NEUTRAL,
                                     0,
                                     DEVPROP_TYPE_BINARY,
                                     Size,
                                     Header as PVOID);
    if !NT_SUCCESS!(Status)
    {
        DPRINT1!("Billboard property failed 0x%lx\n", Status);
    }

    ExFreePoolWithTag(Header as PVOID, HUB_TAG_DEVICE);
}
unsafe extern "system" fn HubPdoReleaseBillboard(Pdo: *mut HubPdo) {
    let Child: *mut HubChild = (*Pdo).m_Child;

    PAGED_CODE!();

    if (*Child).m_Billboard.is_null() {
        return;
    }

    IoSetDevicePropertyData(
        WdfDeviceWdmGetDeviceObject((*Pdo).m_Device),
        core::ptr::addr_of!(HubKeyBillboardInfo),
        LOCALE_NEUTRAL,
        0,
        DEVPROP_TYPE_EMPTY,
        0,
        core::ptr::null_mut(),
    );

    HubFreeBillboardInfo(Child);
}
unsafe extern "system" fn HubPdoPublishDualRole(Pdo: *mut HubPdo) {
    let mut Features: ULONG = (*(*Pdo).m_Child).m_DualRolePartnerFeatures;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    Status = IoSetDevicePropertyData(
        WdfDeviceWdmGetDeviceObject((*Pdo).m_Device),
        core::ptr::addr_of!(HubKeyDualRoleFeatures),
        LOCALE_NEUTRAL,
        0,
        DEVPROP_TYPE_UINT32,
        core::mem::size_of::<ULONG>() as ULONG,
        core::ptr::addr_of_mut!(Features) as PVOID,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Dual role property failed 0x%lx\n", Status);
    }
}

unsafe extern "system" fn HubPdoPublishTunnelState(Pdo: *mut HubPdo) {
    let Hub: *mut HubFdo = (*Pdo).m_Hub;
    let mut State: ULONG;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    State = if (*Hub).IsRootHub() != 0 {
        (*(*Pdo).m_Child).m_TunnelState
    } else {
        (*Hub).m_Parent.TunnelState
    };
    if State < HUB_TUNNEL_STATE_NOT_USB4 || State > HUB_TUNNEL_STATE_UNKNOWN {
        DPRINT1!("Port %u has no valid USB4 tunnel state (%lu)\n", (*Pdo).m_PortNumber as core::ffi::c_uint, State);
        return;
    }

    Status = IoSetDevicePropertyData(
        WdfDeviceWdmGetDeviceObject((*Pdo).m_Device),
        core::ptr::addr_of!(HubKeyUsb4TunnelState),
        LOCALE_NEUTRAL,
        0,
        DEVPROP_TYPE_UINT32,
        core::mem::size_of::<ULONG>() as ULONG,
        core::ptr::addr_of_mut!(State) as PVOID,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u USB4 tunnel state property failed 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
    }
}

unsafe extern "system" fn HubD3ColdReference(Context: PVOID) {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    if let Some(f) = (*Pdo).m_AcpiD3Cold.InterfaceReference {
        f((*Pdo).m_AcpiD3Cold.Context);
    }
}
unsafe extern "system" fn HubD3ColdDereference(Context: PVOID) {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    if let Some(InterfaceDereference) = (*Pdo).m_AcpiD3Cold.InterfaceDereference {
        InterfaceDereference((*Pdo).m_AcpiD3Cold.Context);
    }
}

unsafe extern "system" fn HubD3ColdSetSupport(Context: PVOID, D3ColdSupport: BOOLEAN) {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    if let Some(SetD3ColdSupport) = (*Pdo).m_AcpiD3Cold.SetD3ColdSupport {
        SetD3ColdSupport((*Pdo).m_AcpiD3Cold.Context, D3ColdSupport);
    }

    if D3ColdSupport != 0 {
        (*(*Pdo).m_Child).SetState(ChildState_D3ColdEnabledByDriver);
    } else {
        (*(*Pdo).m_Child).ClearState(ChildState_D3ColdEnabledByDriver);
    }
}

unsafe extern "system" fn HubD3ColdGetIdleWakeInfo(
    Context: PVOID,
    SystemPowerState: SYSTEM_POWER_STATE,
    DeepestWakeableDstate: PDEVICE_WAKE_DEPTH,
) -> NTSTATUS {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Status: NTSTATUS;

    // PAGED_CODE()
    ASSERT!(KeGetCurrentIrql() <= (APC_LEVEL as u8));

    if let Some(GetIdleWakeInfo) = (*Pdo).m_AcpiD3Cold.GetIdleWakeInfo {
        Status = GetIdleWakeInfo(
            (*Pdo).m_AcpiD3Cold.Context,
            SystemPowerState,
            DeepestWakeableDstate,
        );
        if NT_SUCCESS!(Status) {
            return Status;
        }
    }

    if (*(*Pdo).m_Hub).m_Capabilities.SystemWake >= SystemPowerState
        && ((*Child).HasProperty(ChildProperty_RemoteWakeCapable) != 0
            || (*Child).HasProperty(ChildProperty_IsHub) != 0)
    {
        *DeepestWakeableDstate = DeviceWakeDepthD2;
    } else {
        *DeepestWakeableDstate = DeviceWakeDepthNotWakeable;
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubD3ColdGetCapability(Context: PVOID, D3ColdSupported: PBOOLEAN) -> NTSTATUS {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;
    let Status: NTSTATUS;

    // PAGED_CODE(): IRQL must be <= APC_LEVEL (1)
    ASSERT!(KeGetCurrentIrql() <= 1);

    if (*Pdo).m_AcpiD3Cold.GetD3ColdCapability.is_none() {
        *D3ColdSupported = FALSE;
        return STATUS_SUCCESS;
    }

    Status = ((*Pdo).m_AcpiD3Cold.GetD3ColdCapability.unwrap_unchecked())((*Pdo).m_AcpiD3Cold.Context, D3ColdSupported);
    if NT_SUCCESS!(Status) && (*D3ColdSupported != 0) &&
        (((*(*(*Pdo).m_Child).m_Port).HasProperty(PortProperty_Removable)) != 0)
    {
        DPRINT1!("Platform claims D3cold for a removable port %u\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
    }

    return Status;
}

unsafe extern "system" fn HubD3ColdGetBusDriverSupport(
    Context: PVOID,
    D3ColdSupported: PBOOLEAN,
) -> NTSTATUS {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    // PAGED_CODE()
    ASSERT!(KeGetCurrentIrql() <= 1); // APC_LEVEL

    *D3ColdSupported = (((*(*(*Pdo).m_Child).m_Port).HasProperty(PortProperty_Removable) == 0) as BOOLEAN);
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubD3ColdGetLastTransition(Context: PVOID, LastTransitionStatus: PD3COLD_LAST_TRANSITION_STATUS) {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    *LastTransitionStatus = LastDStateTransitionD3hot;

    if let Some(GetLastTransitionStatus) = (*Pdo).m_AcpiD3Cold.GetLastTransitionStatus {
        GetLastTransitionStatus((*Pdo).m_AcpiD3Cold.Context, LastTransitionStatus);
        if *LastTransitionStatus == LastDStateTransitionD3cold {
            return;
        }
    }

    if (*Pdo).HasFlag(PdoFlag_WasResetAtResume) != 0 {
        *LastTransitionStatus = LastDStateTransitionD3cold;
    }
}

unsafe extern "system" fn HubPdoQueryAcpiD3Cold(Pdo: *mut HubPdo) {
    let mut Open: WDF_IO_TARGET_OPEN_PARAMS = core::mem::zeroed();
    let mut Interface: D3COLD_SUPPORT_INTERFACE = core::mem::zeroed();
    let mut Target: WDFIOTARGET = core::mem::zeroed();
    let mut Supported: BOOLEAN = FALSE;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    Status = WdfIoTargetCreate((*Pdo).m_Device, core::ptr::null_mut(), core::ptr::addr_of_mut!(Target));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("D3cold query target on port %u not created 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
        return;
    }

    WDF_IO_TARGET_OPEN_PARAMS_INIT_EXISTING_DEVICE(core::ptr::addr_of_mut!(Open), WdfDeviceWdmGetDeviceObject((*Pdo).m_Device));

    Status = WdfIoTargetOpen(Target, core::ptr::addr_of_mut!(Open));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("D3cold query target on port %u not opened 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
    }

    if NT_SUCCESS!(Status) {
        RtlZeroMemory!(core::ptr::addr_of_mut!(Interface) as *mut core::ffi::c_void, core::mem::size_of::<D3COLD_SUPPORT_INTERFACE>());
        Status = WdfIoTargetQueryForInterface(Target,
            &GUID_D3COLD_SUPPORT_INTERFACE,
            core::ptr::addr_of_mut!(Interface) as PINTERFACE,
            core::mem::size_of::<D3COLD_SUPPORT_INTERFACE>() as u16,
            1,
            Pdo as PVOID);

        // Expected without an ACPI filter
        if !NT_SUCCESS!(Status) {
            DPRINT!("No ACPI D3cold interface on port %u, 0x%lx\n", (*Pdo).m_PortNumber, Status);
        }

        if NT_SUCCESS!(Status) {
            if Interface.GetD3ColdCapability.is_some()
                && NT_SUCCESS!((Interface.GetD3ColdCapability.unwrap_unchecked())(Interface.Context, core::ptr::addr_of_mut!(Supported)))
                && Supported != 0
            {
                (*(*Pdo).m_Child).SetProperty(ChildProperty_AcpiAllowsD3Cold);
            }

            if Interface.InterfaceDereference.is_some() {
                (Interface.InterfaceDereference.unwrap_unchecked())(Interface.Context);
            }
        }
    }

    WdfObjectDelete((Target).cast());
}
unsafe extern "system" fn HubPdoAnswerD3Cold(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Interface: PD3COLD_SUPPORT_INTERFACE = (*Stack).Parameters.QueryInterface.Interface as PD3COLD_SUPPORT_INTERFACE;

    if (*Stack).Parameters.QueryInterface.Size as usize != core::mem::size_of::<D3COLD_SUPPORT_INTERFACE>()
        || (*Stack).Parameters.QueryInterface.Version != 1
    {
        DPRINT!("D3cold query on port %u with size %u version %u left alone\n",
               (*Pdo).m_PortNumber, (*Stack).Parameters.QueryInterface.Size, (*Stack).Parameters.QueryInterface.Version);
        return HubPdoCompleteAsIs(Irp);
    }

    /* An ACPI filter above already filled it on the way down; keep its copy */
    if (*Irp).IoStatus.__bindgen_anon_1.Status == STATUS_SUCCESS {
        if (*Interface).Size as usize != core::mem::size_of::<D3COLD_SUPPORT_INTERFACE>()
            || (*Interface).Version != 1
        {
            DPRINT1!("ACPI D3cold interface on port %u has size %u version %u\n",
                    (*Pdo).m_PortNumber as core::ffi::c_uint, (*Interface).Size as core::ffi::c_uint, (*Interface).Version as core::ffi::c_uint);
            return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
        }

        (*Pdo).m_AcpiD3Cold = *Interface;
    } else {
        (*Interface).Size = core::mem::size_of::<D3COLD_SUPPORT_INTERFACE>() as _;
        (*Interface).Version = 1;
    }

    (*Interface).Context = Pdo as PVOID;
    (*Interface).InterfaceReference = Some(HubD3ColdReference);
    (*Interface).InterfaceDereference = Some(HubD3ColdDereference);
    (*Interface).SetD3ColdSupport = Some(HubD3ColdSetSupport);
    (*Interface).GetIdleWakeInfo = Some(HubD3ColdGetIdleWakeInfo);
    (*Interface).GetD3ColdCapability = Some(HubD3ColdGetCapability);
    (*Interface).GetBusDriverD3ColdSupport = Some(HubD3ColdGetBusDriverSupport);
    (*Interface).GetLastTransitionStatus = Some(HubD3ColdGetLastTransition);

    return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
}
unsafe extern "system" fn HubPdoQueryInterface(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Type: *const GUID = (*Stack).Parameters.QueryInterface.InterfaceType;
    let Client: PUSBD_CLIENT_INTERFACE;
    let Child: *mut HubChild = (*Pdo).m_Child;

    /* Placeholders answer nothing; the PDO's own D3cold probe is left to ACPI */
    if (((*Child).HasState(ChildState_WorkingDevice)) == 0)
        || (*Stack).Parameters.QueryInterface.InterfaceSpecificData == Pdo as PVOID
    {
        DPRINT!("Interface query on port %u left alone\n", (*Pdo).m_PortNumber);
        return HubPdoCompleteAsIs(Irp);
    }

    if IsEqualGUID!(&(*Type), &(USB_BUS_INTERFACE_USBDI_GUID)) != false {
        (*Stack).Parameters.QueryInterface.InterfaceSpecificData = ((*Child).m_UsbDevice).cast();
        return HubPdoToController(Pdo, Irp);
    }

    /* The contract is recorded for every 602 or later client, not only exact matches */
    if IsEqualGUID!(&(*Type), &(GUID_USBD_CLIENT_INTERFACE)) != false {
        (*Stack).Parameters.QueryInterface.InterfaceSpecificData = ((*Child).m_UsbDevice).cast();
        Client = (*Stack).Parameters.QueryInterface.Interface as PUSBD_CLIENT_INTERFACE;

        if ((*Stack).Parameters.QueryInterface.Size as usize) >= core::mem::size_of::<USBD_CLIENT_INTERFACE>()
            || (*Stack).Parameters.QueryInterface.Version >= (USBD_CLIENT_INTERFACE_VERSION as u16)
        {
            (*Pdo).m_ClientContractVersion = (*Client).ClientContractVersion;
        }

        return HubPdoToController(Pdo, Irp);
    }

    if IsEqualGUID!(&(*Type), &(GUID_UCXHUB_STACK_INTERFACE)) != false {
        return HubPdoToController(Pdo, Irp);
    }

    if IsEqualGUID!(&(*Type), &(GUID_D3COLD_SUPPORT_INTERFACE)) != false {
        return HubPdoAnswerD3Cold(Pdo, Irp);
    }

    return HubPdoPassDown((*Pdo).m_Device, Irp);
}

unsafe extern "system" fn HubPdoWasProgrammingLost(Context: PVOID) -> BOOLEAN {
    return (*(Context as *mut HubPdo)).TestAndClearFlag(PdoFlag_ProgrammingLostOnReset);
}
unsafe extern "system" fn HubPdoWasHubReset(Context: PVOID) -> BOOLEAN {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    if (*Pdo).HasFlag(PdoFlag_WasResetAtResume) == 0 {
        return FALSE;
    }

    (*Pdo).ClearFlag(PdoFlag_WasResetAtResume);
    (*Pdo).ClearFlag(PdoFlag_ReportPortDisabled);
    return TRUE;
}

unsafe extern "system" fn HubPdoGetSymbolicLink(Context: PVOID, SymbolicLinkName: PUNICODE_STRING) {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    RtlInitEmptyUnicodeString(SymbolicLinkName, core::ptr::null_mut(), 0);

    if !(*Pdo).m_SymbolicLink.is_null() {
        WdfStringGetUnicodeString((*Pdo).m_SymbolicLink, SymbolicLinkName);
    }
}

unsafe extern "system" fn HubPdoIsEnhancedSuperSpeed(Child: *mut HubChild) -> BOOLEAN {
    return ((((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0) && ((*Child).m_SublinkSpeedAttrCount != 0)) as BOOLEAN;
}

unsafe extern "system" fn HubPdoEvtParentInterfaceQuery(Device: WDFDEVICE, InterfaceType: LPGUID, ExposedInterface: PINTERFACE, ExposedInterfaceSpecificData: PVOID) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Hub: *mut HubFdo = (*Pdo).m_Hub;
    let Port: *mut HubPort = (*Child).m_Port;
    let Parent: PUCXHUB_PARENT_INTERFACE = ExposedInterface as PUCXHUB_PARENT_INTERFACE;
    let Depth: UCHAR;

    UNREFERENCED_PARAMETER!(InterfaceType);
    UNREFERENCED_PARAMETER!(ExposedInterfaceSpecificData);

    if (*Child).HasProperty(ChildProperty_IsHub) == 0 {
        DPRINT1!("Parent interface query on port %u, which is not a hub\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        return STATUS_UNSUCCESSFUL;
    }

    Depth = (*Hub).m_Parent.HubDepth + 1;

    (*Parent).Header.Size = core::mem::size_of::<UCXHUB_PARENT_INTERFACE>() as _;
    (*Parent).Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
    (*Parent).Header.Context = Pdo as PVOID;
    (*Parent).Header.InterfaceReference = Some(WdfDeviceInterfaceReferenceNoOp);
    (*Parent).Header.InterfaceDereference = Some(WdfDeviceInterfaceDereferenceNoOp);

    (*Parent).HubDepth = Depth;
    (*Parent).ParentCanWake = (*Child).HasProperty(ChildProperty_RemoteWakeCapable);

    (*Parent).HubTopologyAddress = (*Hub).m_Parent.HubTopologyAddress;
    if Depth == 1 {
        (*Parent).HubTopologyAddress.RootHubPortNumber = (*Pdo).m_PortNumber;
    } else if (Depth as i32 - 2 as i32)
        < (RTL_NUMBER_OF!((*Parent).HubTopologyAddress.HubPortNumber) as UCHAR as i32)
    {
        (*Parent).HubTopologyAddress.HubPortNumber
            [(Depth as i32 - 2 as i32) as usize] = (*Pdo).m_PortNumber;
    }

    (*Parent).HubSpeed = (*Child).Speed();
    (*Parent).IsEnhancedSuperSpeed = HubPdoIsEnhancedSuperSpeed(Child);
    (*Parent).Hub = (*Child).m_UsbDevice;

    /* A hub on a root port hands down its own tunnel state; deeper hubs inherit it */
    (*Parent).TunnelState = if Depth == 1 {
        (*Child).m_TunnelState
    } else {
        (*Hub).m_Parent.TunnelState
    };

    (*Parent).ParentLostStateDuringResume = Some(HubPdoWasProgrammingLost);
    (*Parent).ParentResetDuringResume = Some(HubPdoWasHubReset);
    (*Parent).ConnectorId = core::ptr::addr_of_mut!((*Port).m_ConnectorId).cast();
    (*Parent).QueryHubLinkName = Some(HubPdoGetSymbolicLink);

    if (*Port).HasProperty(PortProperty_IntegratedHub) != 0 {
        (*Parent).FirstCompanionPort = (*Port).m_FirstCompanionPort;
        (*Parent).LastCompanionPort = (*Port).m_LastCompanionPort;

        if (*Hub).HasFlag(HubFlag_NoSelectiveSuspendIntegrated) != 0 {
            (*Parent).ParentCanWake = FALSE;
        }
    }

    (*Pdo).m_ChildHubFdo = (*Parent).ChildHubObject;
    DPRINT!("Child hub %p on port %u at depth %u\n", (*Pdo).m_ChildHubFdo, (*Pdo).m_PortNumber, Depth);
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoGetLocationString(Context: PVOID, LocationStrings: *mut PZZWSTR) -> NTSTATUS {
    let Child: *mut HubChild = Context as *mut HubChild;
    const Count: SIZE_T = 10;
    let mut Buffer: PWCHAR;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    *LocationStrings = core::ptr::null_mut();

    Buffer = ExAllocatePoolWithTag(PagedPool, Count * (core::mem::size_of::<WCHAR>()) as SIZE_T, HUB_TAG_DEVICE) as PWCHAR;
    if Buffer.is_null() {
        DPRINT1!("No memory for the location string of port %u\n", (*(*Child).m_Port).Number() as core::ffi::c_uint);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    /* Filling behind the NUL leaves the second NUL of the multi string */
    Status = RtlStringCchPrintfExW!(Buffer, Count, core::ptr::null_mut(), core::ptr::null_mut(), STRSAFE_FILL_BEHIND_NULL,
                                   CPP_COM_WSTR_30BBA7A3BCCB.as_ptr(), (*(*Child).m_Port).Number() as core::ffi::c_uint);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Location string failed 0x%lx\n", Status);
    }

    *LocationStrings = Buffer;
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubPdoPreStartOnQueryId(Pdo: *mut HubPdo, Irp: PIRP) {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let HubDevice: WDFDEVICE = (*(*Pdo).m_Hub).m_Device;
    let mut Status: NTSTATUS;

    if (*Pdo).HasFlag(PdoFlag_Started) != 0
        || (*Stack).Parameters.QueryId.IdType != BusQueryDeviceID
        || KeGetCurrentIrql() != (PASSIVE_LEVEL as u8)
    {
        return;
    }

    Status = WdfDeviceStopIdle(HubDevice, TRUE);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub did not power up for pre start 0x%lx\n", Status);
        return;
    }

    HubPdoPreStart((*Pdo).m_Child);
    WdfDeviceResumeIdle(HubDevice);
}
unsafe extern "system" fn HubPdoPreprocessPnp(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let EntryStatus: NTSTATUS = (*Irp).IoStatus.__bindgen_anon_1.Status;

    match (*Stack).MinorFunction {
        __c if __c == IRP_MN_QUERY_INTERFACE as _ => {
            return HubPdoQueryInterface(Pdo, Irp);
        }

        __c if __c == IRP_MN_QUERY_DEVICE_TEXT as _ => {
            return HubIdQueryDeviceText(Child, Irp);
        }

        __c if __c == IRP_MN_QUERY_ID as _ => {
            HubPdoPreStartOnQueryId(Pdo, Irp);
            return HubPdoPassDown(Device, Irp);
        }

        __c if __c == IRP_MN_REMOVE_DEVICE as _ => {
            (*Pdo).m_ChildHubFdo = core::ptr::null_mut();
            return HubPdoPassDown(Device, Irp);
        }

        /* KMDF leaves STATUS_NOT_SUPPORTED here; the EHCI stack answered success */
        ntkrnl_sys::driver_ddk::IRP_MN_DEVICE_ENUMERATED => {
            HubPdoDispatchAndWait(Device, Irp);

            HubPdoQueryAcpiD3Cold(Pdo);
            if !(*Child).m_Billboard.is_null() {
                HubPdoPublishBillboard(Pdo);
            }
            if (*Child).HasProperty(ChildProperty_DualRole) != 0 {
                HubPdoPublishDualRole(Pdo);
            }
            HubPdoPublishTunnelState(Pdo);

            return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
        }

        /* Kept synchronous; the EHCI stack never pended these */
        IRP_MN_START_DEVICE | IRP_MN_SURPRISE_REMOVAL => {
            HubPdoDispatchAndWait(Device, Irp);
            return HubPdoCompleteAsIs(Irp);
        }

        /* KMDF writes success; the status from above is returned instead */
        IRP_MN_QUERY_RESOURCE_REQUIREMENTS => {
            HubPdoDispatchAndWait(Device, Irp);
            return HubPdoCompleteIrp(Irp, EntryStatus);
        }

        __c if __c == IRP_MN_QUERY_PNP_DEVICE_STATE as _ => {
            HubPdoDispatchAndWait(Device, Irp);

            if (*Irp).IoStatus.Information == 0 {
                return HubPdoCompleteIrp(Irp, EntryStatus);
            }

            if (*Child).m_EnumMessageId != 0 {
                DPRINT1!("Port %u reports enumeration problem %lu\n", (*Pdo).m_PortNumber as core::ffi::c_uint, (*Child).m_EnumMessageId);
                HubWriteEnumerationFailureCode(Child);
                HubReportPnpProblem(Device, (*Child).m_EnumMessageId);
            }

            return HubPdoCompleteAsIs(Irp);
        }

        _ => {
            return HubPdoPassDown(Device, Irp);
        }
    }
}

unsafe extern "system" fn HubPdoEvtCompletePowerIrp(WorkItem: WDFWORKITEM) {
    IoCompleteRequest((*HubGetPdoIrpWork(WorkItem as WDFOBJECT)).Irp, (IO_NO_INCREMENT as i8));
    WdfObjectDelete(WorkItem as WDFOBJECT);
}

unsafe extern "system" fn HubPdoPowerIrpComplete(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;
    let mut Config: WDF_WORKITEM_CONFIG = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut WorkItem: WDFWORKITEM = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    WDF_WORKITEM_CONFIG_INIT(core::ptr::addr_of_mut!(Config), Some(HubPdoEvtCompletePowerIrp));
    Config.AutomaticSerialization = FALSE;
    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubPdoIrpWork);
    Attributes.ParentObject = ((*Pdo).m_Device).cast();

    Status = WdfWorkItemCreate(
        core::ptr::addr_of_mut!(Config),
        core::ptr::addr_of_mut!(Attributes),
        core::ptr::addr_of_mut!(WorkItem),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Port %u power IRP %p completes inline, work item failed 0x%lx\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            Irp,
            Status
        );
        return STATUS_CONTINUE_COMPLETION;
    }

    (*HubGetPdoIrpWork(WorkItem)).Irp = Irp;
    WdfWorkItemEnqueue(WorkItem);
    return STATUS_MORE_PROCESSING_REQUIRED;
}

unsafe extern "system" fn HubPdoPreprocessSetPower(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Target: DEVICE_POWER_STATE;
    let Status: NTSTATUS;

    if (*Stack).Parameters.Power.Type != DevicePowerState {
        return HubPdoPassDown(Device, Irp);
    }

    Target = (*Stack).Parameters.Power.State.DeviceState;
    DPRINT!("Port %u device power IRP to D%d\n", (*Pdo).m_PortNumber, (Target as i32) - 1);

    if Target == PowerDeviceD3 && (*Child).m_PowerState == PowerDeviceD2 {
        /* Fails when no wait wake IRP is pending, which is fine */
        Status = WdfDeviceIndicateWakeStatus(Device, STATUS_POWER_STATE_INVALID);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Port %u D2 to D3 wake status not taken 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
        }

        (*Pdo).m_Idle.Post(IdleEvent_PoweringDown, core::ptr::null_mut());
    }

    (*Child).m_PowerState = Target;

    /* The completion may finish the IRP later on a work item, so it is always pending */
    IoMarkIrpPending(Irp);
    IoCopyCurrentIrpStackLocationToNext(Irp);
    IoSetCompletionRoutine(Irp, Some(HubPdoPowerIrpComplete), Pdo as PVOID, TRUE, TRUE, TRUE);
    WdfDeviceWdmDispatchPreprocessedIrp(Device, Irp);
    return STATUS_PENDING;
}

unsafe extern "system" fn HubPdoEvtPrepareHardware(
    Device: WDFDEVICE,
    ResourcesRaw: WDFCMRESLIST,
    ResourcesTranslated: WDFCMRESLIST,
) -> NTSTATUS {
    let SymbolicName = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_39F45EC5E99F.as_ptr());
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Hub: *mut HubFdo = (*Pdo).m_Hub;
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let InterfaceGuid: *const GUID;
    let mut Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(ResourcesRaw);
    UNREFERENCED_PARAMETER!(ResourcesTranslated);

    PAGED_CODE!();

    DPRINT!("Child PDO %p on port %u prepare hardware\n", Device, (*Pdo).m_PortNumber);

    /* From here on a device id query no longer pre starts the device */
    (*Pdo).SetFlag(PdoFlag_Started);

    HubReadDeviceHardwareValues(Child);

    /* The state is the controller's answer from the device update, which ran before */
    if HubUsb4NeedsHostPower(Child) != 0 {
        if (*Hub).m_TunneledDevicesSkipU2 != 0 {
            DPRINT!("Port %u keeps U2 off for its tunneled device\n", (*Pdo).m_PortNumber);
            InterlockedOr(
                core::ptr::addr_of_mut!((*Child).m_Hacks) as PLONG,
                ChildHack_DisableLpm as LONG,
            );
        }

        HubUsb4AcquireHostPower((*Child).m_Port);
    }

    HubCacheMsOs20SetInfo(Child);
    HubFlushSqmFlags(Child);
    HubWriteEnumerationData(Child);

    if (*Child).HasProperty(ChildProperty_IsHub) != 0 {
        if ((*Hub).m_Parent.HubDepth) as u32 >= (*(*Child).m_Port).m_Info.TotalHubDepth {
            DPRINT1!(
                "Hub on port %u nested too deeply, depth %u\n",
                (*Pdo).m_PortNumber as core::ffi::c_uint,
                (*Hub).m_Parent.HubDepth as core::ffi::c_uint
            );
            (*(*Child).m_Port).m_ConnectionStatus = DeviceHubNestedTooDeeply;
            HubWmiNotifyHubNestedTooDeeply(Hub, ((*Pdo).m_PortNumber) as ULONG);
            return STATUS_UNSUCCESSFUL;
        }

        InterfaceGuid = &GUID_DEVINTERFACE_USB_HUB as *const GUID;
    } else {
        InterfaceGuid = &GUID_DEVINTERFACE_USB_DEVICE as *const GUID;
    }

    Status = WdfDeviceCreateDeviceInterface(Device, InterfaceGuid, core::ptr::null_mut());
    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Port %u device interface not created 0x%lx\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            Status
        );
        return Status;
    }

    if (*Pdo).m_SymbolicLink.is_null() {
        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = (Device).cast();

        Status = WdfStringCreate(
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(Attributes),
            core::ptr::addr_of_mut!((*Pdo).m_SymbolicLink),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                "Port %u symbolic link string not created 0x%lx\n",
                (*Pdo).m_PortNumber as core::ffi::c_uint,
                Status
            );
            return Status;
        }
    }

    Status = WdfDeviceRetrieveDeviceInterfaceString(
        Device,
        InterfaceGuid,
        core::ptr::null_mut(),
        (*Pdo).m_SymbolicLink,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Port %u symbolic link not retrieved 0x%lx\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            Status
        );
        return Status;
    }

    Status = HubWriteDeviceString(
        Child,
        core::ptr::addr_of!(SymbolicName),
        (*Pdo).m_SymbolicLink,
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "Port %u symbolic link not written to the registry 0x%lx\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            Status
        );
        return Status;
    }

    if (*Pdo).HasFlag(PdoFlag_DeviceGone) == 0 && (*Child).HasState(ChildState_WorkingDevice) != 0 {
        (*Pdo).m_FailRequests = FALSE;
    }

    if (*Child).HasProperty(ChildProperty_IsHub) == 0
        && (*Child).HasProperty(ChildProperty_IsComposite) == 0
    {
        HubWmiRegisterDevice(Device);
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoEvtReleaseHardware(
    Device: WDFDEVICE,
    ResourcesTranslated: WDFCMRESLIST,
) -> NTSTATUS {
    let mut Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let mut Child: *mut HubChild = (*Pdo).m_Child;

    UNREFERENCED_PARAMETER!(ResourcesTranslated);

    PAGED_CODE!();

    DPRINT!("Child PDO %p on port %u release hardware\n", Device, (*Pdo).m_PortNumber);

    (*Pdo).m_FailRequests = TRUE;
    (*Pdo).ClearFlag(PdoFlag_Started);

    /* A rebalance keeps the UXD and dual role state */
    if (*Pdo).TestAndClearFlag(PdoFlag_QueryStopped) != 0 {
        return STATUS_SUCCESS;
    }

    if (*Pdo).TestAndClearFlag(PdoFlag_QueryRemoved) != 0 {
        HubPurgeUxdState(Child, HubUxdEvent_Disable);
    }

    if (*Child).HasProperty(ChildProperty_DualRole) != 0 {
        (*Child).ClearProperty(ChildProperty_DualRole);
    }

    /* A rebalance stop returns early above and skips this release, so the restart takes another reference */
    if HubUsb4NeedsHostPower(Child) != 0 {
        HubUsb4ReleaseHostPower((*Child).m_Port);
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoEvtQueryStop(Device: WDFDEVICE) -> NTSTATUS {
    (*HubGetPdoContext(Device)).SetFlag(PdoFlag_QueryStopped);
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoEvtQueryRemove(Device: WDFDEVICE) -> NTSTATUS {
    (*HubGetPdoContext(Device)).SetFlag(PdoFlag_QueryRemoved);
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubPdoEvtSurpriseRemoval(Device: WDFDEVICE) {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Hub: *mut HubFdo = (*Pdo).m_Hub;

    PAGED_CODE!();

    DPRINT!("Child PDO %p on port %u surprise removed\n", Device, (*Pdo).m_PortNumber);

    if (*Hub).m_Stack.IsDeviceDisconnected.is_some()
        && (((*Hub).m_Stack.IsDeviceDisconnected.unwrap_unchecked()((*Hub).UsbDevice())) != 0)
        && !(*Child).m_SerialNumber.is_null()
    {
        USBD_RemoveDeviceFromGlobalList((Child).cast());
    }

    (*Pdo).m_FailRequests = TRUE;
    HubPdoReleaseBillboard(Pdo);
}

unsafe extern "system" fn HubPdoEvtReportedMissing(Device: WDFDEVICE) {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);

    DPRINT!("Child PDO %p on port %u reported missing\n", Device, (*Pdo).m_PortNumber);
    (*(*Pdo).m_Child).Post(DsmEvent_PdoReportedMissing);
}

unsafe extern "system" fn HubPdoEvtResourceRequirementsQuery(Device: WDFDEVICE, IoResourceRequirementsList: WDFIORESREQLIST) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let HubDevice: WDFDEVICE = (*(*Pdo).m_Hub).m_Device;
    let Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(IoResourceRequirementsList);

    PAGED_CODE!();

    Status = WdfDeviceStopIdle(HubDevice, TRUE);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Hub did not power up for the resource query 0x%lx\n", Status);
        return STATUS_SUCCESS;
    }

    /* The driver wait timer may have disabled the device meanwhile */
    if (*Pdo).HasFlag(PdoFlag_Started) == 0 {
        HubPdoPreStart((*Pdo).m_Child);
    }

    HubPdoPostAndWait((*Pdo).m_Child, DsmEvent_PdoInstallMsOsExt, b"PdoInstallMsOsExt\0".as_ptr() as *const i8);

    WdfDeviceResumeIdle(HubDevice);
    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubPdoEvtCleanup(Object: WDFOBJECT) {
    let mut Pdo: *mut HubPdo = HubGetPdoContext(Object);
    let mut Child: *mut HubChild = (*Pdo).m_Child;
    let mut Hub: *mut HubFdo = (*Pdo).m_Hub;
    let mut StopIdle: UCXHUB_STOP_IDLE_CONTEXT = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;
    let mut Index: ULONG = 0;

    PAGED_CODE!();

    DPRINT!("Child PDO %p on port %u cleanup, reported %u\n", Object, (*Pdo).m_PortNumber, (*Pdo).m_Reported);

    Index = 0;
    while Index < HUB_PDO_LPM_SETTINGS {
        'body: {
            if (*Pdo).m_LpmSettings[Index as usize].is_null() {
                break 'body;
            }

            Status = (HubDriver.UnregisterPowerSetting.unwrap_unchecked())((*Pdo).m_LpmSettings[Index as usize]);
            if !NT_SUCCESS!(Status) {
                DPRINT1!("LPM setting %lu unregister failed 0x%lx\n", Index, Status);
            }
            (*Pdo).m_LpmSettings[Index as usize] = core::ptr::null_mut();
        }
        Index += 1;
    }

    if (*Pdo).HasFlag(PdoFlag_IdleMachineStarted) != 0 {
        (*Pdo).m_Idle.Post(IdleEvent_Cleanup, core::ptr::null_mut());
    }

    if (*Pdo).m_Reported != 0 {
        /* The device machine deletes the device from a controller that may be idle */
        RtlZeroMemory!(
            core::ptr::addr_of_mut!(StopIdle) as *mut core::ffi::c_void,
            core::mem::size_of::<UCXHUB_STOP_IDLE_CONTEXT>(),
        );
        ((*Hub).m_Stack.BlockControllerIdle.unwrap_unchecked())((*Hub).UsbDevice(), core::ptr::addr_of_mut!(StopIdle));

        HubPdoPostAndWait(Child, DsmEvent_PdoCleanup, b"PdoCleanup\0".as_ptr() as PCSTR);
        HubPdoReleaseBillboard(Pdo);

        ((*Hub).m_Stack.AllowControllerIdle.unwrap_unchecked())((*Hub).UsbDevice(), core::ptr::addr_of_mut!(StopIdle));
    }

    WdfObjectDereferenceWithTag((*Child).m_Object, HubTagPdo.as_ptr() as *mut core::ffi::c_void);

    if !(*Pdo).m_StartFailData.is_null() {
        ExFreePoolWithTag((*Pdo).m_StartFailData, HUB_TAG_DEVICE);
        (*Pdo).m_StartFailData = core::ptr::null_mut();
    }
}

unsafe extern "system" fn HubPdoEvtSelfManagedIoStart(Device: WDFDEVICE) -> NTSTATUS {
    (*HubGetPdoContext(Device)).SetFlag(PdoFlag_InD0);
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoEvtSelfManagedIoSuspend(Device: WDFDEVICE) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);

    (*Pdo).ClearFlag(PdoFlag_InD0);
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoEvtD0Entry(Device: WDFDEVICE, PreviousState: WDF_POWER_DEVICE_STATE) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let mut Status: NTSTATUS;

    UNREFERENCED_PARAMETER!(PreviousState);

    PAGED_CODE!();

    DPRINT!("Child PDO %p on port %u D0 entry from %d\n", Device, (*Pdo).m_PortNumber, PreviousState as i32);

    (*Pdo).m_WdfPowerState = WdfPowerDeviceD0 as WDF_POWER_DEVICE_STATE; // C name; was 1
    (*Pdo).m_Idle.Post(IdleEvent_PoweredUp, core::ptr::null_mut());

    /* Activating the hub's PoFx component for the host router is not supported */
    if HubUsb4NeedsHostPower((*Pdo).m_Child) != 0 {
        DPRINT!("Port %u USB4 power component activation is not available\n", (*Pdo).m_PortNumber);
    }

    Status = HubPdoPostAndWait((*Pdo).m_Child, DsmEvent_PdoPowerUp, b"PdoPowerUp\0".as_ptr() as PCSTR);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u D0 entry failed 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
    }

    return Status;
}

unsafe extern "system" fn HubPdoEvtD0Exit(Device: WDFDEVICE, TargetState: WDF_POWER_DEVICE_STATE) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let mut Action: POWER_ACTION;
    let mut Event: DsmEvent;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    (*Pdo).m_WdfPowerState = TargetState;
    KeClearEvent(core::ptr::addr_of_mut!((*Child).m_PnpEvent));
    Action = WdfDeviceGetSystemPowerAction(Device);

    DPRINT!("Child PDO %p on port %u D0 exit to %d, action %d\n",
           Device, (*Pdo).m_PortNumber, TargetState as i32, Action as i32);

    if TargetState != 5 /* WdfPowerDeviceD3Final */ && Action == PowerActionNone {
        HubRecordSelectiveSuspend(Child);
    }

    if TargetState == 5 /* WdfPowerDeviceD3Final */ && Action == PowerActionNone {
        Event = DsmEvent_PdoPowerDownFinal;
    } else if TargetState == 6 /* WdfPowerDevicePrepareForHibernation */ {
        Event = DsmEvent_PdoPrepareHibernate;
    } else {
        /* Wait wake and idle IRPs complete when the device goes to D3 */
        if TargetState == 4 /* WdfPowerDeviceD3 */ {
            if (((*Pdo).HasFlag(PdoFlag_WakeArmRequested)) != 0) {
                Status = WdfDeviceIndicateWakeStatus(Device, STATUS_POWER_STATE_INVALID);
                if !NT_SUCCESS!(Status) {
                    DPRINT1!("Wake status not taken 0x%lx\n", Status);
                }
                (*Pdo).ClearFlag(PdoFlag_WakeArmRequested);
            }

            if (((*Child).HasProperty(ChildProperty_AllowIdleIrpInD3)) == 0) {
                (*Pdo).m_Idle.Post(IdleEvent_PoweringDown, core::ptr::null_mut());
            }
        }

        Event = DsmEvent_PdoPowerDown;
    }

    (*Child).Post(Event);
    HubWaitForPnpEvent(
        core::ptr::addr_of_mut!((*Child).m_PnpEvent),
        b"PdoPowerDown\0".as_ptr() as *const i8,
        (*Child).m_Object,
    );
    Status = (*Child).m_PnpStatus;
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Port %u D0 exit failed 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
    }

    if WdfTimerStop((*Child).m_BandwidthRetryTimer, TRUE) != 0 {
        DPRINT1!("Port %u ran out of bandwidth\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        HubWmiNotifyInsufficientBandwidth((*Pdo).m_Hub, ((*Pdo).m_PortNumber) as ULONG);
    }

    /* Idling the hub's PoFx component for the host router is not supported */
    if HubUsb4NeedsHostPower(Child) != 0 {
        DPRINT!("Port %u USB4 power component idling is not available\n", (*Pdo).m_PortNumber);
    }

    Status
}
unsafe extern "system" fn HubPdoIndicateWake(Pdo: *mut HubPdo) {
    let mut Status: NTSTATUS;
    let mut OldIrql: KIRQL = 0;

    KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
    Status = WdfDeviceIndicateWakeStatus((*Pdo).m_Device, STATUS_SUCCESS);
    KeLowerIrql(OldIrql);

    if !NT_SUCCESS!(Status) {
        DPRINT1!("Wake status not taken 0x%lx\n", Status);
    }
}
unsafe extern "system" fn HubPdoWakeNotificationComplete(
    Request: WDFREQUEST,
    Target: WDFIOTARGET,
    Params: PWDF_REQUEST_COMPLETION_PARAMS,
    Context: WDFCONTEXT,
) {
    let Pdo: *mut HubPdo = Context as *mut HubPdo;

    UNREFERENCED_PARAMETER!(Request);
    UNREFERENCED_PARAMETER!(Target);
    UNREFERENCED_PARAMETER!(Params);

    DPRINT!("Port %u wake notification done 0x%lx\n", (*Pdo).m_PortNumber, (*Params).IoStatus.__bindgen_anon_1.Status);
    HubPdoIndicateWake(Pdo);
    KeSetEvent(core::ptr::addr_of_mut!((*Pdo).m_WakeDone), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
}

unsafe extern "system" fn HubPdoSendWakeNotification(Pdo: *mut HubPdo) -> NTSTATUS {
    let mut Reuse: WDF_REQUEST_REUSE_PARAMS = core::mem::zeroed();
    let mut Stack: IO_STACK_LOCATION = core::mem::zeroed();
    let Request: WDFREQUEST = (*Pdo).m_WakeRequest;
    let mut Status: NTSTATUS;

    WDF_REQUEST_REUSE_PARAMS_INIT(core::ptr::addr_of_mut!(Reuse), WDF_REQUEST_REUSE_NO_FLAGS, STATUS_SUCCESS);
    Status = WdfRequestReuse(Request, core::ptr::addr_of_mut!(Reuse));
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Wake request reuse failed 0x%lx\n", Status);
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*Pdo).m_WakeBlock) as *mut core::ffi::c_void,
        core::mem::size_of::<REQUEST_REMOTE_WAKE_NOTIFICATION>(),
    );
    (*Pdo).m_WakeBlock.Size = core::mem::size_of::<REQUEST_REMOTE_WAKE_NOTIFICATION>() as _;
    KeClearEvent(core::ptr::addr_of_mut!((*Pdo).m_WakeDone));

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Stack) as *mut core::ffi::c_void,
        core::mem::size_of::<IO_STACK_LOCATION>(),
    );
    Stack.MajorFunction = (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8);
    Stack.Parameters.Others.Argument1 = core::ptr::addr_of_mut!((*Pdo).m_WakeBlock) as *mut core::ffi::c_void;
    Stack.Parameters.Others.Argument2 = ((*(*Pdo).m_Child).m_UsbDevice).cast();
    Stack.Parameters.DeviceIoControl.IoControlCode = IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION;

    WdfRequestWdmFormatUsingStackLocation(Request, core::ptr::addr_of_mut!(Stack));
    WdfRequestSetCompletionRoutine(Request, Some(HubPdoWakeNotificationComplete), (Pdo).cast());

    if ((WdfRequestSend(Request, (*(*Pdo).m_Hub).m_RootHubTarget, core::ptr::null_mut())) == 0) {
        Status = WdfRequestGetStatus(Request);
        DPRINT1!("Port %u wake notification not sent 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Status);
        return Status;
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoEvtEnableWakeAtBus(Device: WDFDEVICE, PowerState: SYSTEM_POWER_STATE) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let mut Status: NTSTATUS = STATUS_SUCCESS;

    DPRINT!("Port {} enable wake for S{}\n", (*Pdo).m_PortNumber, (PowerState as i32) - 1);

    (*Pdo).SetFlag(PdoFlag_WaitWakePending);

    /* Hubs pass their children's wake on but are not armed for Sx here */
    if (*Child).HasProperty(ChildProperty_IsHub) != 0 && PowerState != PowerSystemWorking {
        return STATUS_SUCCESS;
    }

    if (*Child).HasProperty(ChildProperty_RemoteWakeCapable) == 0 {
        DPRINT1!("Port {} device cannot wake\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        return STATUS_NOT_SUPPORTED;
    }

    if (*Pdo).HasFlag(PdoFlag_ClientDoesFunctionSuspend) != 0 {
        return STATUS_SUCCESS;
    }

    if ((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0 {
        Status = HubPdoSendWakeNotification(Pdo);
        if NT_SUCCESS!(Status) {
            (*Pdo).SetFlag(PdoFlag_WakeNotificationSent);
        }
    }

    (*Pdo).SetFlag(PdoFlag_WakeArmRequested);
    return Status;
}
unsafe extern "system" fn HubPdoEvtDisableWakeAtBus(Device: WDFDEVICE) {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);

    PAGED_CODE!();

    DPRINT!("Port %u disable wake\n", (*Pdo).m_PortNumber);

    (*Pdo).ClearFlag(PdoFlag_WakeArmRequested);
    (*Pdo).ClearFlag(PdoFlag_WaitWakePending);

    if (*Pdo).HasFlag(PdoFlag_ClientDoesFunctionSuspend) != 0 {
        return;
    }

    if (*Pdo).TestAndClearFlag(PdoFlag_WakeNotificationSent) != 0 {
        WdfRequestCancelSentRequest((*Pdo).m_WakeRequest);
        KeWaitForSingleObject(
            core::ptr::addr_of_mut!((*Pdo).m_WakeDone) as PVOID,
            _KWAIT_REASON_Executive,
            (0i32) as KPROCESSOR_MODE,
            FALSE,
            core::ptr::null_mut(),
        );
    }
}

unsafe extern "system" fn HubPdoLpmSettingChanged(SettingGuid: LPCGUID, Value: PVOID, ValueLength: ULONG, Context: PVOID) -> NTSTATUS {
    let mut Child: *mut HubChild = Context as *mut HubChild;
    let mut Policy: ULONG = (*Child).m_LpmPolicy;
    let mut Slot: ULONG;
    let mut Setting: ULONG;
    let mut Accept: ULONG;
    let mut Initiate: ULONG;

    Slot = 0;
    while Slot < HUB_PDO_LPM_SETTINGS {
        if IsEqualGUID!(core::ptr::addr_of!(*SettingGuid), core::ptr::addr_of!(HubLpmDeviceSettings[Slot as usize])) != false
            || IsEqualGUID!(core::ptr::addr_of!(*SettingGuid), core::ptr::addr_of!(HubLpmHubSettings[Slot as usize])) != false
        {
            break;
        }
        Slot += 1;
    }

    if Slot == HUB_PDO_LPM_SETTINGS {
        return STATUS_SUCCESS;
    }

    if Slot != (HubLpmPolicy as ULONG) && (ValueLength as usize) < core::mem::size_of::<ULONG>() {
        DPRINT1!("LPM setting %lu of %p has only %lu bytes\n", Slot, Child, ValueLength);
        return STATUS_INVALID_PARAMETER;
    }

    Setting = *(Value as PULONG);

    'sw: {
        match (Slot) as i32 {
            HubLpmPolicy => {
                if Setting > 3 {
                    DPRINT1!("LPM policy %lu of %p is out of range\n", Setting, Child);
                    return STATUS_INVALID_PARAMETER;
                }

                if Setting == 0 {
                    Policy = 0;
                    break 'sw;
                }

                Policy |= HUB_LPM_POLICY_LINK_BITS;
                Policy &= !(HUB_LPM_POLICY_CONSERVATIVE | HUB_LPM_POLICY_AGGRESSIVE);
                if Setting == 1 {
                    Policy |= HUB_LPM_POLICY_CONSERVATIVE;
                } else if Setting == 3 {
                    Policy |= HUB_LPM_POLICY_AGGRESSIVE;
                }
                break 'sw;
            }

            HubLpmU1Enable => {
                if Setting != 0 {
                    Policy |= HUB_LPM_POLICY_U1_ENABLED;
                } else {
                    Policy &= !HUB_LPM_POLICY_U1_ENABLED;
                }
                break 'sw;
            }

            HubLpmU2Enable => {
                if Setting != 0 {
                    Policy |= HUB_LPM_POLICY_U2_ENABLED;
                } else {
                    Policy &= !HUB_LPM_POLICY_U2_ENABLED;
                }
                break 'sw;
            }

            _ => {
                Accept = if Slot == (HubLpmU1Timeout as ULONG) { HUB_LPM_POLICY_U1_ACCEPT } else { HUB_LPM_POLICY_U2_ACCEPT };
                Initiate = if Slot == (HubLpmU1Timeout as ULONG) { HUB_LPM_POLICY_U1_INITIATE } else { HUB_LPM_POLICY_U2_INITIATE };

                if Setting == 0 {
                    Policy |= Accept | Initiate;
                } else if Setting == 1 {
                    Policy = (Policy | Accept) & !Initiate;
                } else if Setting == 2 {
                    Policy &= !(Accept | Initiate);
                }
                break 'sw;
            }
        }
    }

    if Policy != (*Child).m_LpmPolicy {
        DPRINT!("LPM policy of %p now 0x%lx\n", Child, Policy);
        (*Child).m_LpmPolicy = Policy;
        (*Child).Post(DsmEvent_LpmSettingChanged);
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubPdoRegisterLpmSettings(Pdo: *mut HubPdo) {
    let mut Child: *mut HubChild = (*Pdo).m_Child;
    let mut Settings: *const GUID;
    let mut Status: NTSTATUS;
    let mut Index: ULONG;

    PAGED_CODE!();

    if HubDriver.RegisterPowerSetting.is_none() {
        return;
    }

    Settings = if (*Child).HasProperty(ChildProperty_IsHub) != 0 {
        core::ptr::addr_of!(HubLpmHubSettings) as *const GUID
    } else {
        core::ptr::addr_of!(HubLpmDeviceSettings) as *const GUID
    };

    Index = 0;
    while Index < HUB_PDO_LPM_SETTINGS {
        Status = (HubDriver.RegisterPowerSetting.unwrap_unchecked())(
            WdfDeviceWdmGetDeviceObject((*Pdo).m_Device),
            Settings.add(Index as usize),
            Some(HubPdoLpmSettingChanged),
            Child as PVOID,
            (core::ptr::addr_of_mut!((*Pdo).m_LpmSettings[Index as usize]) as PVOID).cast(),
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("LPM setting %lu register failed 0x%lx\n", Index, Status);
            (*Pdo).m_LpmSettings[Index as usize] = core::ptr::null_mut();
        }
        Index += 1;
    }
}

unsafe extern "system" fn HubPdoSyncComplete(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Status: NTSTATUS = (*Irp).IoStatus.__bindgen_anon_1.Status;

    UNREFERENCED_PARAMETER!(DeviceObject);

    if !NT_SUCCESS!(Status) &&
        (*Stack).Parameters.DeviceIoControl.IoControlCode == IOCTL_INTERNAL_USB_SUBMIT_URB
    {
        let Urb: PURB = (*Stack).Parameters.Others.Argument1 as PURB;
        if (*Urb).__bindgen_anon_1.UrbHeader.Status == USBD_STATUS_SUCCESS {
            (*Urb).__bindgen_anon_1.UrbHeader.Status = HubNtStatusToUsbd(Status);
        }
    }

    KeSetEvent(Context as PKEVENT, (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    return STATUS_MORE_PROCESSING_REQUIRED;
}

unsafe extern "system" fn HubPdoQueueAndWait(Pdo: *mut HubPdo, Irp: PIRP, Queue: WDFQUEUE) -> NTSTATUS {
    let mut Event: KEVENT = core::mem::zeroed();
    let mut Status: NTSTATUS;

    KeInitializeEvent(core::ptr::addr_of_mut!(Event), _EVENT_TYPE_NotificationEvent, FALSE);
    IoCopyCurrentIrpStackLocationToNext(Irp);
    IoSetCompletionRoutine(Irp, Some(HubPdoSyncComplete), (core::ptr::addr_of_mut!(Event)).cast(), TRUE, TRUE, TRUE);

    /* On failure KMDF completes the IRP, so the completion routine still runs */
    Status = WdfDeviceWdmDispatchIrpToIoQueue((*Pdo).m_Device, Irp, Queue, WDF_DISPATCH_IRP_TO_IO_QUEUE_PREPROCESSED_IRP);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("Dispatch to queue failed 0x%lx\n", Status);
    }

    KeWaitForSingleObject((core::ptr::addr_of_mut!(Event)).cast(), _KWAIT_REASON_Executive, (0i32) as KPROCESSOR_MODE, FALSE, core::ptr::null_mut());

    Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}

unsafe extern "system" fn HubPdoQueueAsync(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    IoCopyCurrentIrpStackLocationToNext(Irp);
    return WdfDeviceWdmDispatchIrpToIoQueue((*Pdo).m_Device, Irp, (*Pdo).m_Queue, WDF_DISPATCH_IRP_TO_IO_QUEUE_PREPROCESSED_IRP);
}

unsafe extern "system" fn HubPdoStampUrb(Pdo: *mut HubPdo, Urb: PURB) {
    (*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle = ((*(*Pdo).m_Child).m_UsbDevice).cast();
}

unsafe extern "system" fn HubPdoValidateUrb(Urb: PURB) -> NTSTATUS {
    let Function: USHORT = (*Urb).__bindgen_anon_1.UrbHeader.Function;

    if ((*Urb).__bindgen_anon_1.UrbHeader.Length as usize) < core::mem::size_of::<_URB_HEADER>() {
        DPRINT1!("URB %p header length %u too small\n", Urb, (*Urb).__bindgen_anon_1.UrbHeader.Length as core::ffi::c_uint);
    }

    (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_SUCCESS;
    (*Urb).__bindgen_anon_1.UrbHeader.UsbdFlags = 0;

    if Function > (HUB_URB_FUNCTION_LAST as USHORT) {
        DPRINT1!("URB %p has invalid function 0x%x\n", Urb, Function as core::ffi::c_uint);
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_INVALID_URB_FUNCTION;
        return STATUS_INVALID_PARAMETER;
    }

    if (Function == (URB_FUNCTION_SYNC_RESET_PIPE_AND_CLEAR_STALL as USHORT)
        || Function == (URB_FUNCTION_SYNC_RESET_PIPE as USHORT)
        || Function == (URB_FUNCTION_SYNC_CLEAR_STALL as USHORT))
        && ((*Urb).__bindgen_anon_1.UrbHeader.Length as usize) != core::mem::size_of::<_URB_PIPE_REQUEST>()
    {
        DPRINT1!(
            "Pipe URB %p length %u, expected %lu\n",
            Urb,
            (*Urb).__bindgen_anon_1.UrbHeader.Length as core::ffi::c_uint,
            (core::mem::size_of::<_URB_PIPE_REQUEST>() as ULONG)
        );
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_INVALID_URB_FUNCTION;
        return STATUS_INVALID_PARAMETER;
    }

    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoUrbBuffer(Pointer: PVOID, Mdl: PMDL) -> PVOID {
    if !Mdl.is_null() {
        return MmGetSystemAddressForMdlSafe!(Mdl, NormalPagePriority);
    }

    Pointer
}
unsafe extern "system" fn HubPdoCachedDescriptor(Pdo: *mut HubPdo, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let Request: *mut _URB_CONTROL_DESCRIPTOR_REQUEST = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbControlDescriptorRequest);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Source: PVOID;
    let Buffer: PVOID;
    let Size: ULONG;
    let Status: NTSTATUS;

    if (*Child).m_DeviceDescriptor.bcdUSB <= 0x0200
    {
        HubPdoStampUrb(Pdo, Urb);
        return HubPdoToController(Pdo, Irp);
    }

    Status = HubPdoValidateUrb(Urb);
    if !NT_SUCCESS!(Status)
    {
        return HubPdoCompleteIrp(Irp, Status);
    }

    Buffer = HubPdoUrbBuffer((*Request).TransferBuffer, (*Request).TransferBufferMDL);
    if Buffer.is_null()
    {
        DPRINT1!("Port %u descriptor URB %p has no buffer\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Urb);
        (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_INVALID_PARAMETER;
        return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
    }

    if (*Request).DescriptorType == (USB_DEVICE_DESCRIPTOR_TYPE as u8)
    {
        Source = core::ptr::addr_of_mut!((*Child).m_DeviceDescriptor) as PVOID;
        Size = min(core::mem::size_of::<USB_DEVICE_DESCRIPTOR>() as ULONG, (*Request).TransferBufferLength);
    }
    else if (*Request).DescriptorType == (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8) &&
             (*Request).Index == 0 &&
             !(*Child).m_ConfigDescriptor.is_null()
    {
        Source = (*Child).m_ConfigDescriptor as PVOID;
        Size = min((*(*Child).m_ConfigDescriptor).wTotalLength as ULONG, (*Request).TransferBufferLength);
    }
    else
    {
        HubPdoStampUrb(Pdo, Urb);
        return HubPdoToController(Pdo, Irp);
    }

    /* Compat: a default pipe request reads back as a control transfer */
    (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags |= USBD_TRANSFER_DIRECTION_IN;
    if (*Urb).__bindgen_anon_1.UrbControlTransfer.TransferFlags & USBD_DEFAULT_PIPE_TRANSFER != 0
    {
        (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_CONTROL_TRANSFER as u16);
    }

    core::ptr::copy_nonoverlapping(Source as *const u8, Buffer as *mut u8, Size as usize);
    (*Request).TransferBufferLength = Size;
    return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
}
unsafe extern "system" fn HubPdoMsFeatureDescriptor(Pdo: *mut HubPdo, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let Request: *mut _URB_OS_FEATURE_DESCRIPTOR_REQUEST = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbOSFeatureDescriptorRequest);
    let Child: *mut HubChild = (*Pdo).m_Child;
    let BcdUsb: USHORT = (*Child).m_DeviceDescriptor.bcdUSB;
    let mut Set: *const HubMsOs20SetHeader;
    let mut Buffer: PVOID;
    let mut Size: ULONG;

    if (*Request).MS_FeatureDescriptorIndex == (HUB_MSOS20_SET_INDEX as u16) {
        Set = (*Child).m_MsOs20Set as *const HubMsOs20SetHeader;
        if Set.is_null() {
            DPRINT1!("Port %u has no MS OS 2.0 descriptor set\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
            return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
        }

        Buffer = HubPdoUrbBuffer((*Request).TransferBuffer, (*Request).TransferBufferMDL);
        if Buffer.is_null() {
            DPRINT1!("Port %u MS OS 2.0 URB %p has no buffer\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Urb);
            return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
        }

        Size = min((*Set).wTotalLength as ULONG, (*Request).TransferBufferLength);
        RtlCopyMemory!(Buffer, Set as *const core::ffi::c_void, Size as usize);
        (*Request).TransferBufferLength = Size;
        return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
    }

    if ((BcdUsb >= 0x0200 || BcdUsb < 0x0100) && (*Child).HasProperty(ChildProperty_MsOsNotSupported) == 0)
        || (*Child).HasHack(ChildHack_AlwaysQueryMsOs) != 0
    {
        /* The device's own vendor code goes into the request */
        (*Urb).__bindgen_anon_1.UrbControlVendorClassRequest.Request = (*Child).m_MsOsVendorCode;
        HubPdoStampUrb(Pdo, Urb);
        return HubPdoToController(Pdo, Irp);
    }

    DPRINT1!("Port %u device does not support MS OS descriptors\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
    return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
}

unsafe extern "system" fn HubPdoSelectLikeComplete(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
    Context: PVOID,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DeviceObject);

    if (*Irp).PendingReturned != 0 {
        IoMarkIrpPending(Irp);
    }

    if NT_SUCCESS!((*Irp).IoStatus.__bindgen_anon_1.Status) {
        (*(Context as *mut HubChild)).SetState(ChildState_ConfigurationValid);
    }

    return STATUS_CONTINUE_COMPLETION;
}
unsafe extern "system" fn HubPdoForwardSelectLike(Pdo: *mut HubPdo, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    if (*Pdo).m_ControllerTarget.is_null() {
        DPRINT1!("Port %u has no controller target for URB %p\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Urb);
        return HubPdoCompleteIrp(Irp, STATUS_NO_SUCH_DEVICE);
    }

    HubPdoStampUrb(Pdo, Urb);
    IoCopyCurrentIrpStackLocationToNext(Irp);
    IoSetCompletionRoutine(Irp, Some(HubPdoSelectLikeComplete), ((*Pdo).m_Child).cast(), TRUE, TRUE, TRUE);
    return IoCallDriver((*Pdo).m_ControllerTarget, Irp);
}

unsafe extern "system" fn HubPdoRouteUrb(Pdo: *mut HubPdo, Irp: PIRP, Urb: PURB) -> NTSTATUS {
    let mut Status: NTSTATUS = 0;

    match ((*Urb).__bindgen_anon_1.UrbHeader.Function) as u32 {
        URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER
        | URB_FUNCTION_ISOCH_TRANSFER
        | HUB_URB_FUNCTION_FAST_PATH_1
        | HUB_URB_FUNCTION_FAST_PATH_2 => {
            HubPdoStampUrb(Pdo, Urb);
            return HubPdoToController(Pdo, Irp);
        }

        URB_FUNCTION_GET_DESCRIPTOR_FROM_DEVICE => {
            return HubPdoCachedDescriptor(Pdo, Irp, Urb);
        }

        URB_FUNCTION_SELECT_CONFIGURATION
        | URB_FUNCTION_SELECT_INTERFACE
        | URB_FUNCTION_SYNC_RESET_PIPE_AND_CLEAR_STALL
        | URB_FUNCTION_SYNC_RESET_PIPE
        | URB_FUNCTION_SYNC_CLEAR_STALL => {
            Status = HubPdoValidateUrb(Urb);
            if !NT_SUCCESS!(Status) {
                return HubPdoCompleteIrp(Irp, Status);
            }

            if (((*(*Pdo).m_Child).HasProperty(ChildProperty_IsHub)) != 0) {
                return HubPdoQueueAsync(Pdo, Irp);
            }

            return HubPdoQueueAndWait(Pdo, Irp, (*Pdo).m_Queue);
        }

        HUB_URB_FUNCTION_SELECT_LIKE => {
            return HubPdoForwardSelectLike(Pdo, Irp, Urb);
        }

        URB_FUNCTION_GET_MS_FEATURE_DESCRIPTOR => {
            return HubPdoMsFeatureDescriptor(Pdo, Irp, Urb);
        }

        URB_FUNCTION_OPEN_STATIC_STREAMS
        | URB_FUNCTION_CLOSE_STATIC_STREAMS => {
            HubPdoStampUrb(Pdo, Urb);
            return HubPdoQueueAndWait(Pdo, Irp, (*Pdo).m_Queue);
        }

        URB_FUNCTION_GET_STATUS_FROM_DEVICE => {
            if (((*Pdo).HasFlag(PdoFlag_FailGetStatus)) != 0) {
                DPRINT1!(
                    "Port %u GET_STATUS failed, the client said it is unsupported\n",
                    (*Pdo).m_PortNumber as core::ffi::c_uint
                );
                return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
            }

            HubPdoStampUrb(Pdo, Urb);
            return HubPdoToController(Pdo, Irp);
        }

        // UCX validates everything else
        _ => {
            HubPdoStampUrb(Pdo, Urb);
            return HubPdoToController(Pdo, Irp);
        }
    }
}
unsafe extern "system" fn HubPdoGetHubName(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    let mut Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let mut HubName: PUSB_HUB_NAME = (*Irp).AssociatedIrp.SystemBuffer as PUSB_HUB_NAME;
    let mut OutputLength: ULONG = (*Stack).Parameters.DeviceIoControl.OutputBufferLength;
    let mut Link: _UNICODE_STRING = core::mem::zeroed();
    let mut Name: PWCHAR = core::ptr::null_mut();
    let mut Chars: ULONG = 0;
    let mut Index: ULONG = 0;
    let mut NameBytes: ULONG = 0;

    if HubName.is_null() {
        DPRINT1!("Port %u hub name request has no buffer\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
    }

    if (OutputLength as usize) < core::mem::size_of::<USB_HUB_NAME>() {
        DPRINT1!(
            "Port %u hub name buffer of %lu bytes too small\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            OutputLength
        );
        return HubPdoCompleteIrp(Irp, STATUS_BUFFER_TOO_SMALL);
    }

    if (((*(*Pdo).m_Child).HasProperty(ChildProperty_IsHub)) == 0) {
        (*HubName).ActualLength = core::mem::size_of::<USB_HUB_NAME>() as _;
        (*core::ptr::addr_of_mut!((*HubName).HubName).cast::<WCHAR>().add(0 as usize)) = UNICODE_NULL;
        (*Irp).IoStatus.Information = core::mem::size_of::<USB_HUB_NAME>() as _;
        return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
    }

    RtlZeroMemory!(HubName as PVOID, OutputLength as usize);
    HubPdoGetSymbolicLink(Pdo as PVOID, core::ptr::addr_of_mut!(Link));

    /* Drop the leading "\xxx\" of the symbolic link */
    Name = Link.Buffer;
    Chars = (Link.Length as ULONG) / (core::mem::size_of::<WCHAR>() as ULONG);
    if Chars != 0 && *Name.add(0 as usize) == 0x005Cu16 {
        Index = 1;
        while Index < Chars && *Name.add(Index as usize) != 0x005Cu16 {
            Index += 1;
        }

        if Index < Chars {
            Name = Name.add((Index + 1) as usize);
            NameBytes = (Chars - Index - 1) * (core::mem::size_of::<WCHAR>() as ULONG);
        }
    }

    if NameBytes != 0
        && OutputLength >= NameBytes + (core::mem::size_of::<USB_HUB_NAME>() as ULONG)
    {
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*HubName).HubName) as PVOID,
            Name as PVOID,
            NameBytes as usize,
        );
    }

    (*HubName).ActualLength = NameBytes + (core::mem::size_of::<USB_HUB_NAME>() as ULONG);
    (*Irp).IoStatus.Information = (*HubName).ActualLength as _;
    return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
}

unsafe extern "system" fn HubPdoRecordFailure(Pdo: *mut HubPdo, Data: *mut HubStartFailHeader) -> NTSTATUS {
    let mut Copy: *mut HubStartFailHeader;
    let mut Length: ULONG;

    if !(*Pdo).m_StartFailData.is_null() || Data.is_null() {
        DPRINT1!("Port %u start failure not recorded, data %p, already %p\n",
                (*Pdo).m_PortNumber as core::ffi::c_uint, Data, (*Pdo).m_StartFailData);
        return STATUS_INVALID_PARAMETER;
    }

    if (*Data).LengthInBytes > HUB_START_FAIL_MAX {
        DPRINT1!("Port %u start failure data of %lu bytes cut down\n", (*Pdo).m_PortNumber as core::ffi::c_uint, (*Data).LengthInBytes);
    }

    Length = min((*Data).LengthInBytes, HUB_START_FAIL_MAX as ULONG);
    if (Length as usize) < core::mem::size_of::<HubStartFailHeader>() {
        DPRINT1!("Port %u start failure data of %lu bytes too small\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Length);
        return STATUS_BUFFER_TOO_SMALL;
    }

    Copy = ExAllocatePoolWithTag(NonPagedPool, (Length) as SIZE_T, HUB_TAG_DEVICE) as *mut HubStartFailHeader;
    if Copy.is_null() {
        DPRINT1!("No memory for %lu bytes of port %u start failure data\n", Length, (*Pdo).m_PortNumber as core::ffi::c_uint);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(Copy as *mut core::ffi::c_void, Data as *const core::ffi::c_void, Length as usize);
    (*Pdo).m_StartFailData = Copy as PVOID;
    (*(*(*Pdo).m_Child).m_Port).m_ConnectionStatus = (*Copy).ConnectStatus as USB_CONNECTION_STATUS;
    return STATUS_SUCCESS;
}

unsafe extern "system" fn HubPdoDeviceConfigInfo(
    Pdo: *mut HubPdo,
    Info: PHUB_DEVICE_CONFIG_INFO,
) -> NTSTATUS {
    let mut Child: *mut HubChild = (*Pdo).m_Child;
    let mut Hub: *mut HubFdo = (*Pdo).m_Hub;
    let mut FriendlyName: USB_ID_STRING = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;

    if Info.is_null() || (*Info).Version != 1 {
        DPRINT1!("Port %u config info %p has a bad version\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Info);
        return STATUS_INVALID_PARAMETER;
    }

    if (*Info).Length != core::mem::size_of::<HUB_DEVICE_CONFIG_INFO>() as ULONG {
        DPRINT1!(
            "Port %u config info length %lu, expected %lu\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            (*Info).Length,
            core::mem::size_of::<HUB_DEVICE_CONFIG_INFO>() as ULONG
        );
        return STATUS_BUFFER_TOO_SMALL;
    }

    RtlZeroMemory!(
        Info as *mut core::ffi::c_void,
        core::mem::size_of::<HUB_DEVICE_CONFIG_INFO>(),
    );
    (*Info).Version = 1;
    (*Info).Length = core::mem::size_of::<HUB_DEVICE_CONFIG_INFO>() as ULONG;

    if ((*Hub).m_ParentInfo.Flags & HUB_PARENT_HIGH_SPEED_CAPABLE) != 0
        || (*Hub).m_ParentInfo.DeviceDescriptor.bcdUSB >= 0x0200
    {
        (*Info).HubFlags.set_HubIsHighSpeedCapable((1) as _);
    }

    if (*Hub).HasFlag(HubFlag_MultiTtHub) != 0 {
        (*Info).HubFlags.set_HubIsMultiTt((1) as _);
        (*Info).HubFlags.set_HubIsMultiTtCapable((1) as _);
    }

    if (*Hub).m_Parent.HubSpeed == UsbHighSpeed {
        (*Info).HubFlags.set_HubIsHighSpeed((1) as _);
    }
    if (*Hub).HasFlag(HubFlag_WakeOnConnect) != 0 {
        (*Info).HubFlags.set_HubIsArmedWakeOnConnect((1) as _);
    }
    if (*Hub).IsRootHub() != 0 {
        (*Info).HubFlags.set_HubIsRoot((1) as _);
    }
    if (*Hub).m_MaxPortPower == 100 {
        (*Info).HubFlags.set_HubIsBusPowered((1) as _);
    }

    /* Reserved[18] bit 0 says the UXD settings below are valid */
    if (*Child).HasProperty(ChildProperty_UxdReserved) != 0 {
        (*Info).Reserved[18 as usize] = 1;
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Info).UxdSettings) as *mut core::ffi::c_void,
            core::ptr::addr_of!((*Child).m_Uxd) as *const core::ffi::c_void,
            core::mem::size_of_val(&(*Info).UxdSettings),
        );
    }

    Status = HubIdBuildCompatibleIds(
        Child,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*Info).CompatibleIds),
    );
    if NT_SUCCESS!(Status) {
        Status = HubIdBuildHardwareIds(
            Child,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*Info).HardwareIds),
        );
    }

    if NT_SUCCESS!(Status) {
        RtlZeroMemory!(
            core::ptr::addr_of_mut!(FriendlyName) as *mut core::ffi::c_void,
            core::mem::size_of::<USB_ID_STRING>(),
        );
        FriendlyName.LengthInBytes = ((*Child).m_FriendlyNameLength) as _;
        FriendlyName.Buffer = (*Child).m_FriendlyName;
        Status = HubIdListCopy(
            core::ptr::addr_of_mut!((*Info).DeviceDescription),
            core::ptr::addr_of_mut!(FriendlyName),
        );
    }

    if !NT_SUCCESS!(Status) {
        HubIdListFree(core::ptr::addr_of_mut!((*Info).CompatibleIds));
        HubIdListFree(core::ptr::addr_of_mut!((*Info).HardwareIds));
        HubIdListFree(core::ptr::addr_of_mut!((*Info).DeviceDescription));
    }

    return Status;
}

unsafe extern "system" fn HubPdoTopologyAddress(Pdo: *mut HubPdo, Address: PUSB_TOPOLOGY_ADDRESS) -> NTSTATUS {
    let Hub: *mut HubFdo = (*Pdo).m_Hub;
    let Depth: UCHAR = (*Hub).m_Parent.HubDepth;

    if Address.is_null() {
        DPRINT1!("Port %u topology address request has no buffer\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        return STATUS_INVALID_PARAMETER;
    }

    *Address = (*Hub).m_Parent.HubTopologyAddress;

    if Depth == 0 {
        (*Address).RootHubPortNumber = (*Pdo).m_PortNumber;
    } else if ((Depth as i32) - (1 as i32)) < ((RTL_NUMBER_OF!((*Address).HubPortNumber) as UCHAR) as i32) {
        (*Address).HubPortNumber[((Depth as i32) - (1 as i32)) as usize] = (*Pdo).m_PortNumber;
    }

    return STATUS_SUCCESS;
}
unsafe extern "system" fn HubPdoFillHubInfo(Pdo: *mut HubPdo, Info: *mut HubParentInfo) {
    let Child: *mut HubChild = (*Pdo).m_Child;
    let Hub: *mut HubFdo = (*Pdo).m_Hub;
    let Mine: *const HubParentInfo = core::ptr::addr_of!((*Hub).m_ParentInfo);

    (*Info).RootHubPdo = (*Mine).RootHubPdo;
    (*Info).DeviceDescriptor = (*Child).m_DeviceDescriptor;
    (*Info).U1ExitLatency = (*Child).m_U1ExitLatency;
    (*Info).U2ExitLatency = (*Child).m_U2ExitLatency;
    (*Info).SublinkSpeedAttr = (*Child).m_SublinkSpeedAttr;
    (*Info).SublinkSpeedAttrCount = (*Child).m_SublinkSpeedAttrCount;
    (*Info).TotalHubDepth = (*(*Child).m_Port).m_Info.TotalHubDepth as UCHAR;
    (*Info).HostInitiatedU1ExitLatency = (*Child).m_HostU1ExitLatency;
    (*Info).HostInitiatedU2ExitLatency = (*Child).m_HostU2ExitLatency;
    (*Info).TotalTpPropagationDelay = ((*Mine).TotalTpPropagationDelay as i32
        + (*Hub).m_HubDescriptor.Usb30.wHubDelay as i32
        + (*Child).m_TxTpDelay as i32) as USHORT;

    if (*Child).m_SlowestLinkU1 != 0 {
        (*Info).SlowestLinkU1ExitLatency = ((*Child).m_Sel.U1Pel) as _;
        (*Info).SlowestLinkU1Depth = (*Hub).m_Parent.HubDepth;
    } else {
        (*Info).SlowestLinkU1ExitLatency = (*Mine).SlowestLinkU1ExitLatency;
        (*Info).SlowestLinkU1Depth = (*Mine).SlowestLinkU1Depth;
    }

    if (*Child).m_SlowestLinkU2 != 0 {
        (*Info).SlowestLinkU2ExitLatency = (*Child).m_Sel.U2Pel;
        (*Info).SlowestLinkU2Depth = (*Hub).m_Parent.HubDepth;
    } else {
        (*Info).SlowestLinkU2ExitLatency = (*Mine).SlowestLinkU2ExitLatency;
        (*Info).SlowestLinkU2Depth = (*Mine).SlowestLinkU2Depth;
    }

    if (*Mine).Flags & HUB_PARENT_DISABLE_LPM != 0 {
        (*Info).Flags |= HUB_PARENT_DISABLE_LPM;
    }
    if (*Child).HasProperty(ChildProperty_HighSpeedCapable) != 0 {
        (*Info).Flags |= HUB_PARENT_HIGH_SPEED_CAPABLE;
    }
}
unsafe extern "system" fn HubPdoQueryCapability(
    Pdo: *mut HubPdo,
    Irp: PIRP,
    Query: PUCXHUB_QUERY_CAPABILITY,
) -> NTSTATUS {
    let Kind: ULONG = (*(*Pdo).m_Child).m_Kind;
    let Type: *const GUID = core::ptr::addr_of!((*Query).CapabilityType);
    let mut Supported: BOOLEAN;

    (*Query).ResultLength = 0;

    DPRINT!("Port %u capability query {%08lx-...}\n", (*Pdo).m_PortNumber, (*Type).Data1);

    if IsEqualGUID!(&(*Type), &(GUID_USB_CAPABILITY_FUNCTION_SUSPEND)) != false {
        return HubPdoCompleteIrp(
            Irp,
            if (Kind & DSM_KIND_PORT20) != 0 { STATUS_NOT_SUPPORTED } else { STATUS_SUCCESS },
        );
    }

    if IsEqualGUID!(&(*Type), &(GUID_USB_CAPABILITY_STATIC_STREAMS)) != false {
        if (Kind & DSM_KIND_PORT20) != 0 {
            return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
        }

        return HubPdoToController(Pdo, Irp);
    }

    /* Answered here, without output */
    if IsEqualGUID!(&(*Type), &(GUID_USB_CAPABILITY_SSP_ISOCH_PIPE_FLAGS)) != false {
        return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
    }

    if IsEqualGUID!(&(*Type), &(GUID_USB_CAPABILITY_DEVICE_CONNECTION_SUPER_SPEED_COMPATIBLE)) != false {
        Supported = ((Kind & DSM_KIND_SUPER_SPEED) != 0) as BOOLEAN;
    } else if IsEqualGUID!(&(*Type), &(GUID_USB_CAPABILITY_DEVICE_CONNECTION_HIGH_SPEED_COMPATIBLE)) != false {
        Supported = ((Kind & (DSM_KIND_SUPER_SPEED | DSM_KIND_HIGH_SPEED)) != 0) as BOOLEAN;
    } else if IsEqualGUID!(&(*Type), &(HubCapFullSpeedCompatible)) != false {
        Supported = ((Kind & (DSM_KIND_SUPER_SPEED | DSM_KIND_HIGH_SPEED | DSM_KIND_FULL_SPEED)) != 0) as BOOLEAN;
    } else if IsEqualGUID!(&(*Type), &(HubCapLowSpeedCompatible)) != false {
        Supported = TRUE;
    } else {
        return HubPdoToController(Pdo, Irp);
    }

    return HubPdoCompleteIrp(
        Irp,
        if Supported != 0 { STATUS_SUCCESS } else { STATUS_NOT_SUPPORTED },
    );
}
unsafe extern "system" fn HubPdoCyclePort(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    if KeGetCurrentIrql() > (PASSIVE_LEVEL as u8) {
        DPRINT1!("Port %u cycle request above passive level\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
    }

    if InterlockedCompareExchange(core::ptr::addr_of_mut!((*Pdo).m_CycleQueued), 1, 0) == 0 {
        DPRINT1!("Client cycles port %u\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
        (*(*Pdo).m_Child).Post(DsmEvent_ClientCyclePort);
    } else {
        DPRINT1!("Port %u cycle ignored, one was already requested\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
    }

    return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
}

unsafe extern "system" fn HubPdoDispatchIoctl(Pdo: *mut HubPdo, Irp: PIRP) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Argument1: PVOID = (*Stack).Parameters.Others.Argument1;
    let Child: *mut HubChild = (*Pdo).m_Child;
    let mut Composite: PREGISTER_COMPOSITE_DEVICE;
    let mut Dump: PUCXHUB_DUMP_DEVICE_INFO;
    let mut PortStatus: PULONG;
    let Code: ULONG = (*Stack).Parameters.DeviceIoControl.IoControlCode;
    let mut Status: NTSTATUS;

    match Code {
        IOCTL_INTERNAL_USB_RESET_PORT => {
            if (((*Pdo).HasFlag(PdoFlag_InD0)) == 0) {
                DPRINT1!("Port %u reset refused, the device is not in D0\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
                return HubPdoCompleteIrp(Irp, STATUS_POWER_STATE_INVALID);
            }
            if KeGetCurrentIrql() > (PASSIVE_LEVEL as u8) {
                DPRINT1!("Port %u reset requested above passive level\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
                return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
            }
            return HubPdoQueueAndWait(Pdo, Irp, (*Pdo).m_Queue);
        }

        IOCTL_UCXHUB_RESET_PORT_ASYNC => {
            if (((*Pdo).HasFlag(PdoFlag_InD0)) == 0) {
                DPRINT1!("Port %u async reset refused, the device is not in D0\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
                return HubPdoCompleteIrp(Irp, STATUS_POWER_STATE_INVALID);
            }
            if KeGetCurrentIrql() > (DISPATCH_LEVEL as u8) {
                DPRINT1!("Port %u async reset requested above dispatch level\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
                return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
            }
            return HubPdoQueueAsync(Pdo, Irp);
        }

        IOCTL_INTERNAL_USB_GET_PORT_STATUS => {
            PortStatus = Argument1 as PULONG;
            if KeGetCurrentIrql() > (PASSIVE_LEVEL as u8) || PortStatus.is_null() {
                DPRINT1!("Port %u status request refused, buffer %p\n", (*Pdo).m_PortNumber as core::ffi::c_uint, PortStatus);
                return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
            }

            /* The hub machine reads the port and clears ReportPortDisabled through Argument2 */
            *PortStatus = 0;
            (*Stack).Parameters.Others.Argument2 = Pdo as PVOID;
            return HubPdoQueueAndWait(Pdo, Irp, WdfDeviceGetDefaultQueue((*(*Pdo).m_Hub).m_Device));
        }

        IOCTL_INTERNAL_USB_ENABLE_PORT | IOCTL_INTERNAL_USB_GET_HUB_COUNT => {
            return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
        }

        IOCTL_INTERNAL_USB_CYCLE_PORT => {
            return HubPdoCyclePort(Pdo, Irp);
        }

        IOCTL_INTERNAL_USB_GET_HUB_NAME => {
            return HubPdoGetHubName(Pdo, Irp);
        }

        IOCTL_INTERNAL_USB_SUBMIT_IDLE_NOTIFICATION => {
            return HubPdoSubmitIdleRequest(Pdo, Irp);
        }

        IOCTL_INTERNAL_USB_RECORD_FAILURE => {
            return HubPdoCompleteIrp(Irp, HubPdoRecordFailure(Pdo, Argument1 as *mut HubStartFailHeader));
        }

        IOCTL_INTERNAL_USB_GET_BUS_INFO => {
            return HubPdoCompleteIrp(Irp, HubQueryDeviceBusInfo(Child, Argument1 as PUSB_BUS_NOTIFICATION));
        }

        IOCTL_INTERNAL_USB_GET_CONTROLLER_NAME => {
            return HubPdoCompleteIrp(Irp, HubQueryControllerName((*Pdo).m_Hub,
                                                                 Argument1 as PUSB_HUB_NAME,
                                                                 ((*Stack).Parameters.Others.Argument2 as ULONG_PTR) as ULONG));
        }

        IOCTL_INTERNAL_USB_GET_DEVICE_HANDLE => {
            if Argument1.is_null() {
                DPRINT1!("Port %u device handle request has no buffer\n", (*Pdo).m_PortNumber as core::ffi::c_uint);
                return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
            }
            return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
        }

        IOCTL_INTERNAL_USB_GET_ROOTHUB_PDO | IOCTL_INTERNAL_USB_GET_PARENT_HUB_INFO | IOCTL_INTERNAL_USB_GET_DEVICE_HANDLE_EX | IOCTL_INTERNAL_USB_GET_TT_DEVICE_HANDLE | IOCTL_INTERNAL_USB_NOTIFY_IDLE_READY => {
            DPRINT1!("Port %u internal IOCTL 0x%lx is not supported\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Code);
            return HubPdoCompleteIrp(Irp, STATUS_NOT_SUPPORTED);
        }

        IOCTL_INTERNAL_USB_GET_TOPOLOGY_ADDRESS => {
            return HubPdoCompleteIrp(Irp, HubPdoTopologyAddress(Pdo, Argument1 as PUSB_TOPOLOGY_ADDRESS));
        }

        IOCTL_INTERNAL_USB_GET_DEVICE_CONFIG_INFO => {
            return HubPdoCompleteIrp(Irp, HubPdoDeviceConfigInfo(Pdo, Argument1 as PHUB_DEVICE_CONFIG_INFO));
        }

        IOCTL_INTERNAL_USB_REGISTER_COMPOSITE_DEVICE => {
            Composite = Argument1 as PREGISTER_COMPOSITE_DEVICE;
            (*Stack).Parameters.Others.Argument2 = (*Child).m_UsbDevice as PVOID;
            if !Composite.is_null() && (*Composite).CapabilityFlags.CapabilityFunctionSuspend() != 0 {
                (*Pdo).SetFlag(PdoFlag_ClientDoesFunctionSuspend);
            }
            return HubPdoToController(Pdo, Irp);
        }

        IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE | IOCTL_INTERNAL_USB_REQUEST_REMOTE_WAKE_NOTIFICATION | IOCTL_UCXHUB_SET_FUNCTION_HANDLE_DATA => {
            (*Stack).Parameters.Others.Argument2 = (*Child).m_UsbDevice as PVOID;
            return HubPdoToController(Pdo, Irp);
        }

        IOCTL_UCXHUB_GET_HUB_INFO => {
            HubPdoFillHubInfo(Pdo, Argument1 as *mut HubParentInfo);
            return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
        }

        IOCTL_UCXHUB_QUERY_USB_CAPABILITY => {
            return HubPdoQueryCapability(Pdo, Irp, Argument1 as PUCXHUB_QUERY_CAPABILITY);
        }

        IOCTL_UCXHUB_GET_DUMP_DATA => {
            Dump = (*Irp).AssociatedIrp.SystemBuffer as PUCXHUB_DUMP_DEVICE_INFO;
            (*Dump).Device = (*Child).m_UsbDevice;
            return HubPdoToController(Pdo, Irp);
        }

        IOCTL_UCXHUB_FREE_DUMP_DATA => {
            return HubPdoToController(Pdo, Irp);
        }

        IOCTL_UCXHUB_NOTIFY_FORWARD_PROGRESS => {
            (*(Argument1 as PUCXHUB_FORWARD_PROGRESS_INFO)).Device = (*Child).m_UsbDevice;
            return HubPdoToController(Pdo, Irp);
        }

        _ => {
            Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Port %u unknown internal IOCTL 0x%lx completed 0x%lx\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Code, Status);
            }
            return HubPdoCompleteAsIs(Irp);
        }
    }
}
unsafe extern "system" fn HubPdoPreprocessInternalIoctl(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Code: ULONG = (*Stack).Parameters.DeviceIoControl.IoControlCode;
    let mut Urb: PURB = core::ptr::null_mut();
    let mut Exempt: BOOLEAN = FALSE;

    match Code {
        IOCTL_INTERNAL_USB_SUBMIT_URB => {
            Urb = (*Stack).Parameters.Others.Argument1 as PURB;
            Exempt = (((*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_OPEN_STATIC_STREAMS as USHORT))
                || ((*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_CLOSE_STATIC_STREAMS as USHORT))) as BOOLEAN;
        }

        IOCTL_INTERNAL_USB_UNREGISTER_COMPOSITE_DEVICE | IOCTL_UCXHUB_QUERY_USB_CAPABILITY => {
            Exempt = TRUE;
        }

        IOCTL_UCXHUB_RESET_PORT_ASYNC => {
            Exempt = (*Pdo).HasFlag(PdoFlag_InBootPath);
        }

        IOCTL_INTERNAL_USB_FAIL_GET_STATUS_FROM_DEVICE => {
            DPRINT!("Port %u client says GET_STATUS is unsupported\n", (*Pdo).m_PortNumber);
            (*Pdo).SetFlag(PdoFlag_FailGetStatus);
            return HubPdoCompleteIrp(Irp, STATUS_SUCCESS);
        }

        _ => {}
    }

    /* A failed URB carries an invalid parameter status, like the USB 2.0 hub */
    if (*Pdo).m_FailRequests != 0 && Exempt == 0 {
        DPRINT1!("Port %u IRP %p IOCTL 0x%lx failed, the device is not present\n", (*Pdo).m_PortNumber as core::ffi::c_uint, Irp, Code);

        if !Urb.is_null() {
            (*Urb).__bindgen_anon_1.UrbHeader.Status = USBD_STATUS_INVALID_PARAMETER;
        }

        return HubPdoCompleteIrp(Irp, STATUS_NO_SUCH_DEVICE);
    }

    if !Urb.is_null() {
        return HubPdoRouteUrb(Pdo, Irp, Urb);
    }

    return HubPdoDispatchIoctl(Pdo, Irp);
}
unsafe extern "system" fn HubPdoStampAndForward(Pdo: *mut HubPdo, Irp: PIRP, Size: ULONG) -> NTSTATUS {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Buffer: PUCHAR = (*Irp).AssociatedIrp.SystemBuffer as PUCHAR;
    let mut UsbDevice: UCXUSBDEVICE = (*(*Pdo).m_Child).m_UsbDevice;

    if (*Stack).Parameters.DeviceIoControl.InputBufferLength != Size
        || (*Stack).Parameters.DeviceIoControl.OutputBufferLength != Size
        || Buffer.is_null()
    {
        DPRINT1!(
            "Port %u IOCTL 0x%lx buffers %lu/%lu, expected %lu\n",
            (*Pdo).m_PortNumber as core::ffi::c_uint,
            (*Stack).Parameters.DeviceIoControl.IoControlCode,
            (*Stack).Parameters.DeviceIoControl.InputBufferLength,
            (*Stack).Parameters.DeviceIoControl.OutputBufferLength,
            Size
        );
        return HubPdoCompleteIrp(Irp, STATUS_INVALID_PARAMETER);
    }

    RtlCopyMemory!(
        Buffer.add(HUB_STAMPED_HANDLE_OFFSET as usize) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(UsbDevice) as *const core::ffi::c_void,
        core::mem::size_of::<UCXUSBDEVICE__>(),
    );
    return HubPdoToController(Pdo, Irp);
}

unsafe extern "system" fn HubPdoPreprocessIoctl(Device: WDFDEVICE, Irp: PIRP) -> NTSTATUS {
    let Pdo: *mut HubPdo = HubGetPdoContext(Device);
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);

    match (*Stack).Parameters.DeviceIoControl.IoControlCode {
        HUB_IOCTL_GET_TRANSPORT_CHARACTERISTICS
        | HUB_IOCTL_NOTIFY_TRANSPORT_CHANGE
        | HUB_IOCTL_UNREGISTER_TRANSPORT_CHANGE
        | HUB_IOCTL_START_TIME_SYNC
        | HUB_IOCTL_GET_TIME_SYNC
        | HUB_IOCTL_STOP_TIME_SYNC => {
            return HubPdoToController(Pdo, Irp);
        }
        HUB_IOCTL_REGISTER_TRANSPORT_CHANGE => {
            return HubPdoStampAndForward(Pdo, Irp, (HUB_TRANSPORT_REGISTRATION_SIZE) as ULONG);
        }
        HUB_IOCTL_GET_DEVICE_CHARACTERISTICS => {
            return HubPdoStampAndForward(Pdo, Irp, HUB_DEVICE_CHARACTERISTICS_SIZE);
        }
        _ => {
            return HubPdoPassDown(Device, Irp);
        }
    }
}

unsafe extern "system" fn HubPdoEvtIoInternalDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let mut Pdo: *mut HubPdo = HubGetPdoContext(WdfIoQueueGetDevice(Queue));
    let mut Child: *mut HubChild = (*Pdo).m_Child;
    let mut Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(WdfRequestWdmGetIrp(Request));
    let mut Urb: PURB;
    let mut Event: DsmEvent = DsmEvent_Count;

    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    match IoControlCode {
        IOCTL_INTERNAL_USB_SUBMIT_URB => {
            Urb = (*Stack).Parameters.Others.Argument1 as PURB;

            match ((*Urb).__bindgen_anon_1.UrbHeader.Function) as u32 {
                /* The device handle goes in; an unconfigure drops the handle */
                URB_FUNCTION_SELECT_CONFIGURATION => {
                    (*Urb).__bindgen_anon_1.UrbHeader.UsbdDeviceHandle = ((*Child).m_UsbDevice).cast();
                    if (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationDescriptor.is_null() {
                        (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationHandle = core::ptr::null_mut();
                        Event = DsmEvent_ClientUnconfigure;
                    } else {
                        Event = DsmEvent_ClientSelectConfig;
                    }
                    // break
                }

                URB_FUNCTION_SELECT_INTERFACE => {
                    Event = DsmEvent_ClientSetInterface;
                    // break
                }

                URB_FUNCTION_SYNC_RESET_PIPE_AND_CLEAR_STALL => {
                    DPRINT1!(b"Client resets pipe %p on port %u\n\0".as_ptr() as *const i8, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle, (*Pdo).m_PortNumber as core::ffi::c_uint);
                    Event = DsmEvent_ClientResetPipe;
                    // break
                }

                URB_FUNCTION_SYNC_RESET_PIPE => {
                    DPRINT1!(b"Client sync resets pipe %p on port %u\n\0".as_ptr() as *const i8, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle, (*Pdo).m_PortNumber as core::ffi::c_uint);
                    Event = DsmEvent_ClientSyncResetPipe;
                    // break
                }

                URB_FUNCTION_SYNC_CLEAR_STALL => {
                    DPRINT1!(b"Client clears stall on pipe %p on port %u\n\0".as_ptr() as *const i8, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle, (*Pdo).m_PortNumber as core::ffi::c_uint);
                    Event = DsmEvent_ClientClearStall;
                    // break
                }

                URB_FUNCTION_OPEN_STATIC_STREAMS | URB_FUNCTION_CLOSE_STATIC_STREAMS => {
                    Event = DsmEvent_ClientStreams;
                    // break
                }

                _ => {
                    // break
                }
            }
            // break
        }

        IOCTL_INTERNAL_USB_RESET_PORT | IOCTL_UCXHUB_RESET_PORT_ASYNC => {
            DPRINT1!(b"Client reset of port %u starts\n\0".as_ptr() as *const i8, (*Pdo).m_PortNumber as core::ffi::c_uint);
            (*(*Child).m_Port).m_ConnectionStatus = DeviceReset;
            Event = DsmEvent_ClientResetDevice;
            // break
        }

        _ => {
            // break
        }
    }

    if Event == DsmEvent_Count {
        DPRINT1!(b"Port %u queue got IOCTL 0x%lx it cannot handle\n\0".as_ptr() as *const i8, (*Pdo).m_PortNumber as core::ffi::c_uint, IoControlCode);
        WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
        return;
    }

    DPRINT!(b"Port %u client request %p, IOCTL 0x%lx\n\0".as_ptr() as *const i8, (*Pdo).m_PortNumber, Request, IoControlCode);
    (*Child).m_ClientRequest = Request;
    (*Child).Post(Event);
}
unsafe extern "system" fn HubPdoEvtIoDeviceControl(
    Queue: WDFQUEUE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let Irp: PIRP = WdfRequestWdmGetIrp(Request);

    UNREFERENCED_PARAMETER!(Queue);
    UNREFERENCED_PARAMETER!(OutputBufferLength);
    UNREFERENCED_PARAMETER!(InputBufferLength);

    match IoControlCode {
        HUB_IOCTL_MEDIA_SERIAL_NUMBER => {
            DPRINT!("Media serial number request on a USB PDO is not supported\n");
            WdfRequestComplete(Request, STATUS_NOT_SUPPORTED);
        }
        _ => {
            DPRINT!("PDO IOCTL 0x%lx completed 0x%lx\n", IoControlCode, (*Irp).IoStatus.__bindgen_anon_1.Status);
            WdfRequestComplete(Request, (*Irp).IoStatus.__bindgen_anon_1.Status);
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn HubEvtBandwidthRetryTimer(Timer: WDFTIMER) {
    let Port: *mut HubPort = HubPort::FromObject(WdfTimerGetParentObject(Timer));
    let Child: *mut HubChild = (*Port).m_Child;

    /* The timer outlives a device that left the port; only the current one reports */
    if Child.is_null() || (*Child).m_BandwidthRetryTimer != Timer {
        return;
    }

    DPRINT1!("Port %u ran out of bandwidth\n", (*Port).Number() as core::ffi::c_uint);
    HubWmiNotifyInsufficientBandwidth((*Port).m_Hub, ((*Port).Number()) as ULONG);
}
#[no_mangle]
pub unsafe extern "system" fn HubNoPingResponse(HubContext: UCXHUB_HUB_CONTEXT, DeviceContext: UCXHUB_DEVICE_CONTEXT) {
    UNREFERENCED_PARAMETER!(HubContext);

    DPRINT1!("Device %p did not answer a ping\n", DeviceContext);
    (*(DeviceContext as *mut HubChild)).Post(DsmEvent_NoPingResponse);
}

unsafe extern "system" fn HubPdoAssignPreprocess(Init: PWDFDEVICE_INIT) -> NTSTATUS {
    static mut PnpMinors: [u8; 9] = [
        IRP_MN_QUERY_INTERFACE,
        IRP_MN_QUERY_DEVICE_TEXT,
        IRP_MN_REMOVE_DEVICE,
        (IRP_MN_DEVICE_ENUMERATED as u8),
        IRP_MN_START_DEVICE,
        IRP_MN_SURPRISE_REMOVAL,
        IRP_MN_QUERY_RESOURCE_REQUIREMENTS,
        IRP_MN_QUERY_PNP_DEVICE_STATE,
        IRP_MN_QUERY_ID,
    ];
    static mut PowerMinors: [u8; 1] = [IRP_MN_SET_POWER];
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
        Init,
        Some(HubPdoPreprocessInternalIoctl),
        (IRP_MJ_INTERNAL_DEVICE_CONTROL as u8),
        core::ptr::null_mut(),
        0,
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
        Init,
        Some(HubPdoPreprocessPnp),
        (IRP_MJ_PNP as u8),
        core::ptr::addr_of_mut!(PnpMinors) as *mut u8,
        RTL_NUMBER_OF!(PnpMinors),
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Status = WdfDeviceInitAssignWdmIrpPreprocessCallback(
        Init,
        Some(HubPdoPreprocessSetPower),
        (IRP_MJ_POWER as u8),
        core::ptr::addr_of_mut!(PowerMinors) as *mut u8,
        RTL_NUMBER_OF!(PowerMinors),
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    /* Device IOCTLs that go to UCX */
    return WdfDeviceInitAssignWdmIrpPreprocessCallback(
        Init,
        Some(HubPdoPreprocessIoctl),
        (IRP_MJ_DEVICE_CONTROL as u8),
        core::ptr::null_mut(),
        0,
    );
}
unsafe extern "system" fn HubPdoSetCallbacks(Init: PWDFDEVICE_INIT) {
    let mut PnpPower: WDF_PNPPOWER_EVENT_CALLBACKS = core::mem::zeroed();
    let mut PdoEvents: WDF_PDO_EVENT_CALLBACKS = core::mem::zeroed();

    PAGED_CODE!();

    WDF_PNPPOWER_EVENT_CALLBACKS_INIT(core::ptr::addr_of_mut!(PnpPower));
    PnpPower.EvtDeviceD0Entry = Some(HubPdoEvtD0Entry);
    PnpPower.EvtDeviceD0Exit = Some(HubPdoEvtD0Exit);
    PnpPower.EvtDevicePrepareHardware = Some(HubPdoEvtPrepareHardware);
    PnpPower.EvtDeviceReleaseHardware = Some(HubPdoEvtReleaseHardware);
    PnpPower.EvtDeviceSurpriseRemoval = Some(HubPdoEvtSurpriseRemoval);
    PnpPower.EvtDeviceSelfManagedIoInit = Some(HubPdoEvtSelfManagedIoStart);
    PnpPower.EvtDeviceSelfManagedIoRestart = Some(HubPdoEvtSelfManagedIoStart);
    PnpPower.EvtDeviceSelfManagedIoSuspend = Some(HubPdoEvtSelfManagedIoSuspend);
    PnpPower.EvtDeviceUsageNotificationEx = Some(HubPdoEvtUsageNotificationEx);
    PnpPower.EvtDeviceQueryStop = Some(HubPdoEvtQueryStop);
    PnpPower.EvtDeviceQueryRemove = Some(HubPdoEvtQueryRemove);
    WdfDeviceInitSetPnpPowerEventCallbacks(Init, core::ptr::addr_of_mut!(PnpPower));

    WDF_PDO_EVENT_CALLBACKS_INIT(core::ptr::addr_of_mut!(PdoEvents));
    PdoEvents.EvtDeviceEnableWakeAtBus = Some(HubPdoEvtEnableWakeAtBus);
    PdoEvents.EvtDeviceDisableWakeAtBus = Some(HubPdoEvtDisableWakeAtBus);
    PdoEvents.EvtDeviceReportedMissing = Some(HubPdoEvtReportedMissing);
    PdoEvents.EvtDeviceResourceRequirementsQuery = Some(HubPdoEvtResourceRequirementsQuery);
    WdfPdoInitSetEventCallbacks(Init, core::ptr::addr_of_mut!(PdoEvents));
}
unsafe extern "system" fn HubPdoCreateNamed(Init: *mut PWDFDEVICE_INIT, Device: *mut WDFDEVICE) -> NTSTATUS {
    /* SDDL_DEVOBJ_SYS_ALL_ADM_RWX_WORLD_RW_RES_R: SYSTEM all, Administrators read/write/execute,
     * Everyone read/write, restricted code read only */
    let mut Sddl: _UNICODE_STRING = DECLARE_CONST_UNICODE_STRING!(CPP_COM_WSTR_17B680A5797C.as_ptr());
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Buffer: [u16; 32] = [0u16; 32];
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Status: NTSTATUS = 0;
    let mut Index: ULONG = 0;

    PAGED_CODE!();

    Status = WdfDeviceInitAssignSDDLString(*Init, core::ptr::addr_of_mut!(Sddl));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE!(core::ptr::addr_of_mut!(Attributes), HubPdo);
    Attributes.EvtCleanupCallback = Some(HubPdoEvtCleanup);

    Index = 0;
    loop {
        Status = RtlStringCchPrintfW!(
            core::ptr::addr_of_mut!(Buffer) as *mut u16,
            RTL_NUMBER_OF!(Buffer),
            CPP_COM_WSTR_2B53B2675772.as_ptr(),
            Index,
        );
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        RtlInitUnicodeString(core::ptr::addr_of_mut!(Name), core::ptr::addr_of_mut!(Buffer) as *mut u16);
        Status = WdfDeviceInitAssignName(*Init, core::ptr::addr_of_mut!(Name));
        if !NT_SUCCESS!(Status) {
            return Status;
        }

        Status = WdfDeviceCreate(Init, core::ptr::addr_of_mut!(Attributes), Device);
        if Status != STATUS_OBJECT_NAME_COLLISION {
            return Status;
        }

        DPRINT!("PDO name %wZ is taken, trying the next\n", core::ptr::addr_of_mut!(Name));

        Index += 1;
    }
}

unsafe extern "system" fn HubPdoAddInterfaces(Pdo: *mut HubPdo) -> NTSTATUS {
    let mut Parent: UCXHUB_PARENT_INTERFACE = core::mem::zeroed();
    let mut Location: PNP_LOCATION_INTERFACE = core::mem::zeroed();
    let mut Config: WDF_QUERY_INTERFACE_CONFIG = core::mem::zeroed();
    let Child: *mut HubChild = (*Pdo).m_Child;
    let mut Status: NTSTATUS;

    PAGED_CODE!();

    if (*Child).HasProperty(ChildProperty_IsHub) != 0 {
        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Parent) as PVOID,
            core::mem::size_of::<UCXHUB_PARENT_INTERFACE>() as SIZE_T,
        );
        Parent.Header.Size = core::mem::size_of::<UCXHUB_PARENT_INTERFACE>() as _;
        Parent.Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
        Parent.Header.InterfaceReference = Some(WdfDeviceInterfaceReferenceNoOp);
        Parent.Header.InterfaceDereference = Some(WdfDeviceInterfaceDereferenceNoOp);
        Parent.HubDepth = (*(*Pdo).m_Hub).m_Parent.HubDepth + 1;
        Parent.HubSpeed = (*Child).Speed();
        Parent.IsEnhancedSuperSpeed = HubPdoIsEnhancedSuperSpeed(Child);
        Parent.Hub = (*Child).m_UsbDevice;

        WDF_QUERY_INTERFACE_CONFIG_INIT(
            core::ptr::addr_of_mut!(Config),
            core::ptr::addr_of_mut!(Parent) as PINTERFACE,
            &GUID_UCXHUB_PARENT_INTERFACE as LPCGUID,
            Some(HubPdoEvtParentInterfaceQuery),
        );
        Config.ImportInterface = TRUE;

        Status = WdfDeviceAddQueryInterface((*Pdo).m_Device, core::ptr::addr_of_mut!(Config));
        if !NT_SUCCESS!(Status) {
            return Status;
        }
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Location) as PVOID,
        core::mem::size_of::<PNP_LOCATION_INTERFACE>() as SIZE_T,
    );
    Location.Size = core::mem::size_of::<PNP_LOCATION_INTERFACE>() as _;
    Location.Version = (PNP_LOCATION_INTERFACE_VERSION as u16);
    Location.Context = Child as PVOID;
    Location.InterfaceReference = Some(WdfDeviceInterfaceReferenceNoOp);
    Location.InterfaceDereference = Some(WdfDeviceInterfaceDereferenceNoOp);
    Location.GetLocationString = Some(HubPdoGetLocationString);

    WDF_QUERY_INTERFACE_CONFIG_INIT(
        core::ptr::addr_of_mut!(Config),
        core::ptr::addr_of_mut!(Location) as PINTERFACE,
        &GUID_PNP_LOCATION_INTERFACE as LPCGUID,
        None,
    );
    return WdfDeviceAddQueryInterface((*Pdo).m_Device, core::ptr::addr_of_mut!(Config));
}

unsafe extern "system" fn HubPdoCreateQueue(Pdo: *mut HubPdo) -> NTSTATUS {
    let mut Config: WDF_IO_QUEUE_CONFIG = core::mem::zeroed();

    PAGED_CODE!();

    WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE(core::ptr::addr_of_mut!(Config), WdfIoQueueDispatchSequential);
    Config.PowerManaged = WdfFalse;
    Config.EvtIoInternalDeviceControl = Some(HubPdoEvtIoInternalDeviceControl);
    Config.EvtIoDeviceControl = Some(HubPdoEvtIoDeviceControl);

    return WdfIoQueueCreate(
        (*Pdo).m_Device,
        core::ptr::addr_of_mut!(Config),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*Pdo).m_Queue),
    );
}
unsafe extern "system" fn HubPdoSetPnpCapabilities(Pdo: *mut HubPdo) {
    let mut Caps: WDF_DEVICE_PNP_CAPABILITIES = core::mem::zeroed();
    let mut Child: *mut HubChild = (*Pdo).m_Child;

    PAGED_CODE!();

    WDF_DEVICE_PNP_CAPABILITIES_INIT(core::ptr::addr_of_mut!(Caps));
    Caps.Removable = if (*Child).HasProperty(ChildProperty_NotRemovable) != 0 { WdfFalse } else { WdfTrue };
    Caps.UniqueID = if !(*Child).m_SerialNumber.is_null() { WdfTrue } else { WdfFalse };
    Caps.SurpriseRemovalOK = WdfFalse;
    Caps.Address = ((*Pdo).m_PortNumber) as _;
    Caps.UINumber = MAXULONG;
    WdfDeviceSetPnpCapabilities((*Pdo).m_Device, core::ptr::addr_of_mut!(Caps));
}

unsafe extern "system" fn HubPdoSetPowerCapabilities(Pdo: *mut HubPdo) -> NTSTATUS {
    let mut Caps: WDF_DEVICE_POWER_CAPABILITIES = core::mem::zeroed();
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let Child: *mut HubChild = (*Pdo).m_Child;
    let SystemWake: SYSTEM_POWER_STATE = ((*(*Pdo).m_Hub)).m_Capabilities.SystemWake;
    let mut Wake: BOOLEAN;
    let mut State: ULONG;

    PAGED_CODE!();

    Wake = (((*Child).HasProperty(ChildProperty_RemoteWakeCapable) != 0) || ((*Child).HasProperty(ChildProperty_IsHub) != 0)) as BOOLEAN;

    WDF_DEVICE_POWER_CAPABILITIES_INIT(core::ptr::addr_of_mut!(Caps));
    Caps.SystemWake = SystemWake;
    Caps.DeviceState[PowerSystemWorking as usize] = PowerDeviceD0;
    State = PowerSystemSleeping1;
    while State <= PowerSystemShutdown {
        Caps.DeviceState[State as usize] = if State <= (SystemWake as ULONG) {
            PowerDeviceD2
        } else {
            PowerDeviceD3
        };
        State += 1;
    }

    Caps.DeviceWake = if Wake != 0 { PowerDeviceD2 } else { PowerDeviceD0 };
    Caps.WakeFromD0 = WdfTrue;
    Caps.WakeFromD1 = if Wake != 0 { WdfTrue } else { WdfFalse };
    Caps.WakeFromD2 = if Wake != 0 { WdfTrue } else { WdfFalse };
    Caps.WakeFromD3 = WdfFalse;
    Caps.DeviceD1 = if Wake != 0 { WdfTrue } else { WdfFalse };
    Caps.DeviceD2 = if Wake != 0 { WdfTrue } else { WdfFalse };
    Caps.D1Latency = 0;
    Caps.D2Latency = 0;
    Caps.D3Latency = 0;
    WdfDeviceSetPowerCapabilities((*Pdo).m_Device, core::ptr::addr_of_mut!(Caps));

    if Wake == 0 || (((*Child).m_Kind & DSM_KIND_SUPER_SPEED) == 0) {
        return STATUS_SUCCESS;
    }

    WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
    Attributes.ParentObject = ((*Pdo).m_Device).cast();

    return WdfRequestCreate(
        core::ptr::addr_of_mut!(Attributes),
        WdfDeviceGetIoTarget((*(*Pdo).m_Hub).m_Device),
        core::ptr::addr_of_mut!((*Pdo).m_WakeRequest),
    );
}

unsafe extern "system" fn HubPdoResolveSystemWake() {
    let mut Name: _UNICODE_STRING = core::mem::zeroed();

    PAGED_CODE!();

    if HubSetSystemWakeDeviceResolved != 0 {
        return;
    }

    RtlInitUnicodeString(core::ptr::addr_of_mut!(Name), CPP_COM_WSTR_7BB1EA61F387.as_ptr());
    HubSetSystemWakeDevice = core::mem::transmute::<*mut core::ffi::c_void, PFN_HUB_SET_SYSTEM_WAKE_DEVICE>(
        MmGetSystemRoutineAddress(core::ptr::addr_of_mut!(Name)) as *mut core::ffi::c_void,
    );
    HubSetSystemWakeDeviceResolved = TRUE;
}
unsafe extern "system" fn HubPdoCreate(Child: *mut HubChild, Known: BOOLEAN) -> BOOLEAN {
    let mut Hub: *mut HubFdo = (*Child).m_Hub;
    let mut Port: *mut HubPort = (*Child).m_Port;
    let mut RemoveLock: WDF_REMOVE_LOCK_OPTIONS = core::mem::zeroed();
    let mut Init: PWDFDEVICE_INIT = core::ptr::null_mut();
    let mut Device: WDFDEVICE = core::ptr::null_mut();
    let mut Referenced: BOOLEAN = FALSE;
    let mut Pdo: *mut HubPdo = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    PAGED_CODE!();

    HubPdoResolveSystemWake();

    if Known != 0 {
        (*Child).SetState(ChildState_WorkingDevice);
    } else {
        (*Child).ClearState(ChildState_WorkingDevice);
        DPRINT1!("Port %u device failed enumeration, creating a placeholder PDO\n", (*Port).Number() as core::ffi::c_uint);

        /* The "device not recognized" popup, except for fixed ports ACPI describes */
        if !((*Hub).HasFlag(HubFlag_InAcpiNamespace) != 0 && (*Child).HasProperty(ChildProperty_NotRemovable) != 0) {
            HubWmiNotifyEnumerationFailure(Hub, ((*Port).Number()) as ULONG);
        }
    }

    Init = WdfPdoInitAllocate((*Hub).m_Device);
    if Init.is_null() {
        DPRINT1!("No PDO init for port %u\n", (*Port).Number() as core::ffi::c_uint);
        return FALSE;
    }

    HubPdoSetCallbacks(Init);
    WdfDeviceInitSetDeviceType(Init, FILE_DEVICE_UNKNOWN);
    WdfDeviceInitSetExclusive(Init, FALSE);

    Status = HubPdoAssignPreprocess(Init);
    'failed: {
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        WdfPdoInitAllowForwardingRequestToParent(Init);

        /* Some clients keep the PDO referenced and send I/O after remove */
        WDF_REMOVE_LOCK_OPTIONS_INIT(core::ptr::addr_of_mut!(RemoveLock), WDF_REMOVE_LOCK_OPTION_ACQUIRE_FOR_IO);
        WdfDeviceInitSetRemoveLockOptions(Init, core::ptr::addr_of_mut!(RemoveLock));

        Status = HubIdAssignPdoIds(Child, Init);
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        /* Lets the null driver start a failed device so it can be invalidated later */
        if Known == 0 {
            Status = WdfPdoInitAssignRawDevice(Init, core::ptr::addr_of_mut!(HubClassUnknown));
            if !NT_SUCCESS!(Status) {
                DPRINT1!("Raw device assignment failed 0x%lx\n", Status);
            }
        }

        WdfObjectReferenceWithTag((*Child).m_Object, HubTagPdo.as_ptr() as PVOID);
        Referenced = TRUE;

        Status = HubPdoCreateNamed(core::ptr::addr_of_mut!(Init), core::ptr::addr_of_mut!(Device));
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        /* The cleanup callback owns the device reference from here on */
        Referenced = FALSE;

        Pdo = HubPdo__new_in_0((HubGetPdoContext(Device)) as *mut HubPdo);
        (*Pdo).m_Device = Device;
        (*Pdo).m_Hub = Hub;
        (*Pdo).m_Child = Child;
        (*Pdo).m_PortNumber = (*Port).Number();
        (*Pdo).m_WdfPowerState = 5; /* WdfPowerDeviceD3Final */
        (*Pdo).m_ClientContractVersion = HUB_PDO_CONTRACT_UNKNOWN;
        KeInitializeEvent(core::ptr::addr_of_mut!((*Pdo).m_WakeDone), _EVENT_TYPE_NotificationEvent, FALSE);

        /* Bus filters may still send I/O to a placeholder */
        if Known != 0 {
            (*Pdo).m_ControllerTarget = (*Hub).m_ParentInfo.RootHubPdo;
        } else {
            (*Pdo).m_FailRequests = TRUE;
        }

        Status = HubPdoAddInterfaces(Pdo);
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        WdfDeviceSetSpecialFileSupport(Device, 1 /* WdfSpecialFilePaging */, TRUE);
        WdfDeviceSetSpecialFileSupport(Device, 2 /* WdfSpecialFileHibernation */, TRUE);
        WdfDeviceSetSpecialFileSupport(Device, 3 /* WdfSpecialFileDump */, TRUE);
        WdfDeviceSetSpecialFileSupport(Device, 4 /* WdfSpecialFileBoot */, TRUE);

        (*Child).m_Pdo = Pdo;

        Status = HubPdoCreateQueue(Pdo);
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        HubPdoSetPnpCapabilities(Pdo);

        Status = HubPdoSetPowerCapabilities(Pdo);
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        (*Pdo).m_Idle.Initialize(Pdo);
        Status = HubPdoCreateIdleWorkItem(Pdo);
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        (*Pdo).m_Idle.Post(IdleEvent_Start, core::ptr::null_mut());
        (*Pdo).SetFlag(PdoFlag_IdleMachineStarted);

        Status = WdfFdoAddStaticChild((*Hub).m_Device, Device);
        if !NT_SUCCESS!(Status) {
            break 'failed;
        }

        (*Pdo).m_Reported = TRUE;

        (*Child).m_LpmPolicy |= HUB_LPM_POLICY_LINK_BITS;
        HubPdoRegisterLpmSettings(Pdo);

        DPRINT1!("Child PDO %p for port %u, VID %04x PID %04x\n",
            Device, (*Pdo).m_PortNumber as core::ffi::c_uint, (*Child).m_DeviceDescriptor.idVendor as core::ffi::c_uint, (*Child).m_DeviceDescriptor.idProduct as core::ffi::c_uint);
        return TRUE;
    }

    // Failed:
    DPRINT1!("Child PDO creation on port %u failed 0x%lx\n", (*Port).Number() as core::ffi::c_uint, Status);

    if !Init.is_null() {
        WdfDeviceInitFree(Init);
    }

    if !Device.is_null() {
        (*Child).m_Pdo = core::ptr::null_mut();
        WdfObjectDelete((Device).cast());
    }

    if Referenced != 0 {
        WdfObjectDereferenceWithTag((*Child).m_Object, HubTagPdo.as_ptr() as PVOID);
    }

    return FALSE;
}

unsafe extern "system" fn HubClientUrb(Request: WDFREQUEST, IoControlCode: PULONG) -> PURB {
    let Stack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(WdfRequestWdmGetIrp(Request));

    *IoControlCode = (*Stack).Parameters.DeviceIoControl.IoControlCode;
    if *IoControlCode != IOCTL_INTERNAL_USB_SUBMIT_URB {
        return core::ptr::null_mut();
    }

    return (*Stack).Parameters.Others.Argument1 as PURB;
}

unsafe extern "system" fn HubPatchFailedSelect(Child: *mut HubChild, Urb: PURB) {
    if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_SELECT_INTERFACE as USHORT) {
        (*Child).SetState(ChildState_ConfigurationValid);
        (*Urb).__bindgen_anon_1.UrbSelectInterface.Interface.InterfaceHandle =
            (-(1 as LONG_PTR)) as USBD_INTERFACE_HANDLE;
    } else if (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_SELECT_CONFIGURATION as USHORT) {
        (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationHandle = core::ptr::null_mut();
    }
}

unsafe extern "system" fn HubTakeClientRequest(Child: *mut HubChild) -> WDFREQUEST {
    let Request: WDFREQUEST = (*Child).m_ClientRequest;

    (*Child).m_ClientRequest = core::ptr::null_mut();
    (*Child).ClearState(ChildState_ActivityIdSet);
    return Request;
}

unsafe extern "system" fn HubCheckConfigDescriptor(
    Child: *mut HubChild,
    Descriptor: PUSB_CONFIGURATION_DESCRIPTOR,
) -> USBD_STATUS {
    let mut Context: HubDescContext = HubDescContext__make_0();
    let mut Touch: UCHAR;

    if (*Descriptor).bDescriptorType != (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8)
        || ((*Descriptor).bLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
        || (*Descriptor).wTotalLength == 0
    {
        return USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR;
    }

    /* A bad client buffer faults here rather than deep in the validator */
    Touch = core::ptr::read_volatile(
        (Descriptor as *const UCHAR).add(0 as usize),
    );
    Touch = core::ptr::read_volatile(
        (Descriptor as *const UCHAR).add(
            ((*Descriptor).wTotalLength as usize) - (1 as usize),
        ),
    );
    let _ = Touch;

    HubDescInitDeviceContext(
        core::ptr::addr_of_mut!(Context),
        (*Child).m_DeviceDescriptor.bcdUSB,
        (*Child).Speed(),
        (*Child).HasHack(ChildHack_UseWin8DescriptorValidation),
        (*(*Child).m_Port).m_Info.SspIsochBurstCount,
        (*Child).m_ValidationBits.as_mut_ptr(),
    );

    if HubDescCheckConfiguration(
        core::ptr::addr_of_mut!(Context),
        Descriptor,
        ((*Descriptor).wTotalLength) as ULONG,
        core::ptr::null_mut(),
    ) == 0
    {
        return USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR;
    }

    return USBD_STATUS_SUCCESS;
}

unsafe extern "system" fn HubFailClientCheck(Child: *mut HubChild, UsbdStatus: USBD_STATUS) -> BOOLEAN {
    (*Child).m_LastUsbdStatus = UsbdStatus;
    (*Child).m_LastNtStatus = HubUsbdStatusToNt(UsbdStatus);
    DPRINT1!("Port %u client select check failed, USBD status 0x%lx\n", (*(*Child).m_Port).Number() as core::ffi::c_uint, UsbdStatus);
    return FALSE;
}

unsafe extern "system" fn HubFindSelectedInterface(
    Config: PUSB_CONFIGURATION_DESCRIPTOR,
    Number: UCHAR,
    Alternate: UCHAR,
) -> PUSB_INTERFACE_DESCRIPTOR {
    let mut Position: PUCHAR = Config as PUCHAR;
    let mut End: PUCHAR;
    let mut Common: PUSB_COMMON_DESCRIPTOR = core::ptr::null_mut();
    let mut Interface: PUSB_INTERFACE_DESCRIPTOR;
    let mut Found: PUSB_INTERFACE_DESCRIPTOR = core::ptr::null_mut();
    let mut NumberSeen: BOOLEAN = FALSE;
    let mut Endpoints: ULONG = 0;

    if ((*Config).bLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
        || (*Config).bDescriptorType != (USB_CONFIGURATION_DESCRIPTOR_TYPE as u8)
        || ((*Config).wTotalLength as usize) < core::mem::size_of::<USB_CONFIGURATION_DESCRIPTOR>()
    {
        return core::ptr::null_mut();
    }

    End = Position.add((*Config).wTotalLength as usize);

    'scan: loop {
        if !(Position.add(core::mem::size_of::<USB_COMMON_DESCRIPTOR>()) <= End) {
            break 'scan;
        }
        'body: {
            Common = Position as PUSB_COMMON_DESCRIPTOR;
            if (*Common).bLength == 0
                || Position.add((*Common).bLength as usize) > End
            {
                break 'scan;
            }

            if (*Common).bDescriptorType == (USB_INTERFACE_DESCRIPTOR_TYPE as u8) {
                if ((*Common).bLength as usize) < core::mem::size_of::<USB_INTERFACE_DESCRIPTOR>() {
                    break 'body;
                }

                Interface = Common as PUSB_INTERFACE_DESCRIPTOR;
                if (*Interface).bInterfaceNumber != Number {
                    if NumberSeen != 0 {
                        break 'scan;
                    }
                    break 'body;
                }

                NumberSeen = TRUE;
                if !Found.is_null() {
                    break 'scan;
                }
                if (*Interface).bAlternateSetting == Alternate {
                    Found = Interface;
                }
            } else if (*Common).bDescriptorType == (USB_ENDPOINT_DESCRIPTOR_TYPE as u8) && !Found.is_null() {
                if ((*Common).bLength as usize) < core::mem::size_of::<USB_ENDPOINT_DESCRIPTOR>() {
                    return core::ptr::null_mut();
                }
                Endpoints += 1;
            }
        }
        Position = Position.add((*Common).bLength as usize);
    }

    if !Found.is_null() && ((*Found).bNumEndpoints as ULONG) > Endpoints {
        return core::ptr::null_mut();
    }

    Found
}

unsafe extern "system" fn HubInitInterfaceInformation(
    Config: PUSB_CONFIGURATION_DESCRIPTOR,
    Info: PUSBD_INTERFACE_INFORMATION,
) -> USBD_STATUS {
    let mut Descriptor: PUSB_INTERFACE_DESCRIPTOR;
    let mut Pipe: PUSBD_PIPE_INFORMATION;
    let mut Position: PUCHAR;
    let mut Status: USBD_STATUS = USBD_STATUS_SUCCESS;
    let mut Needed: ULONG;
    let mut Index: ULONG;

    Descriptor = HubFindSelectedInterface(Config, (*Info).InterfaceNumber, (*Info).AlternateSetting);
    if Descriptor.is_null() {
        (*Info).Length = 0;
        return USBD_STATUS_INTERFACE_NOT_FOUND;
    }

    Needed = (core::mem::offset_of!(USBD_INTERFACE_INFORMATION, Pipes)
        + ((*Descriptor).bNumEndpoints as usize) * core::mem::size_of::<USBD_PIPE_INFORMATION>())
        as ULONG;

    if (((*Info).Length) as u32) < Needed {
        (*Info).Length = Needed as USHORT;
        return USBD_STATUS_BUFFER_TOO_SMALL;
    }

    (*Info).Class = (*Descriptor).bInterfaceClass;
    (*Info).SubClass = (*Descriptor).bInterfaceSubClass;
    (*Info).Protocol = (*Descriptor).bInterfaceProtocol;
    (*Info).Reserved = 0;
    (*Info).InterfaceHandle = core::ptr::null_mut();
    (*Info).NumberOfPipes = ((*Descriptor).bNumEndpoints) as _;

    Position = Descriptor as PUCHAR;
    Index = 0;
    while Index < (*Descriptor).bNumEndpoints as ULONG {
        /* HubFindSelectedInterface proved this many endpoints follow */
        loop {
            Position = Position.add((*(Position as PUSB_COMMON_DESCRIPTOR)).bLength as usize);
            if !((*(Position as PUSB_COMMON_DESCRIPTOR)).bDescriptorType != (USB_ENDPOINT_DESCRIPTOR_TYPE as u8)) {
                break;
            }
        }

        Pipe = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!((*Info).Pipes[0]).add(Index as usize)));
        (*Pipe).EndpointAddress = (*(Position as PUSB_ENDPOINT_DESCRIPTOR)).bEndpointAddress;
        (*Pipe).Interval = (*(Position as PUSB_ENDPOINT_DESCRIPTOR)).bInterval;
        (*Pipe).PipeType = UsbdPipeTypeControl;
        (*Pipe).PipeHandle = core::ptr::null_mut();

        if (*Pipe).PipeFlags & !(USBD_PF_VALID_MASK) != 0 {
            Status = USBD_STATUS_INVALID_PIPE_FLAGS;
        }

        if !((*Pipe).PipeFlags & USBD_PF_CHANGE_MAX_PACKET != 0) {
            (*Pipe).MaximumPacketSize = 0;
        }

        Index += 1;
    }

    (*Info).Length = Needed as USHORT;
    return Status;
}

impl DeviceMachine {
    pub unsafe fn ReferenceHubPower(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut OldIrql: KIRQL = 0;

        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
        Status = WdfDeviceStopIdle(((*(*(*this_).m_Device).m_Hub)).m_Device, FALSE);
        KeLowerIrql(OldIrql);

        if NT_SUCCESS!(Status) {
            (*(*this_).m_Device).m_HubPowerReferenceHeld = TRUE;
        } else {
            DPRINT1!("Port %u hub power reference failed 0x%lx\n", (*(*(*this_).m_Device).m_Port).Number() as core::ffi::c_uint, Status);
        }

        return TRUE;
    }
    pub unsafe fn DereferenceHubPower(&mut self) {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = 0;

        if (*(*this_).m_Device).m_HubPowerReferenceHeld == 0 {
            return;
        }

        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
        WdfDeviceResumeIdle((*(*(*this_).m_Device).m_Hub).m_Device);
        KeLowerIrql(OldIrql);

        (*(*this_).m_Device).m_HubPowerReferenceHeld = FALSE;
    }
    pub unsafe fn SignalPnpWaiter(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_PnpStatus = STATUS_SUCCESS;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Device).m_PnpEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
        (*(*this_).m_Device).ClearState(ChildState_ActivityIdSet);
    }
    pub unsafe fn SignalPnpPowerFailure(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_PnpStatus = STATUS_UNSUCCESSFUL;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Device).m_PnpEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
        (*(*this_).m_Device).ClearState(ChildState_ActivityIdSet);
    }
    pub unsafe fn FailClientRequest(&mut self) {
        let this_: *mut Self = self;
        DPRINT1!("Port %u client request %p failed\n", (*(*(*this_).m_Device).m_Port).Number() as core::ffi::c_uint, (*(*this_).m_Device).m_ClientRequest);
        WdfRequestComplete((*(*this_).m_Device).m_ClientRequest, STATUS_UNSUCCESSFUL);
        (*(*this_).m_Device).ClearState(ChildState_ActivityIdSet);
    }
    pub unsafe fn AckPreStart(&mut self) {
        let this_: *mut Self = self;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Device).m_PreStartEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn CyclePortForClient(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Port).Post(PortEvent_CycleRequest);
    }
    pub unsafe fn SignalQueryText(&mut self) {
        let this_: *mut Self = self;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Device).m_QueryTextEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn ReleasePnpWaiter(&mut self) {
        let this_: *mut Self = self;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Device).m_PnpEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn CreatePdo(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        PAGED_CODE!();

        (*Child).m_EnumMessageId = 0;

        if HubPdoCreate(Child, TRUE) == 0 {
            (*(*Child).m_Port).m_ConnectionStatus = DeviceGeneralFailure;
            return FALSE;
        }

        HubChildSetPdo(Child, WdfDeviceWdmGetDeviceObject((*(*Child).m_Pdo).m_Device));
        (*(*Child).m_Port).m_ConnectionStatus = _USB_CONNECTION_STATUS_DeviceConnected;
        return TRUE;
    }
    pub unsafe fn CreatePlaceholderPdo(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        PAGED_CODE!();

        (*(*(*this_).m_Device).m_Port).m_ConnectionStatus = DeviceFailedEnumeration;
        return HubPdoCreate((*this_).m_Device, FALSE);
    }
    pub unsafe fn ReportEnumFailure(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;

        DPRINT1!("Port %u enumeration failed, message %lu\n", (*(*Child).m_Port).Number() as core::ffi::c_uint, (*Child).m_EnumMessageId);
        HubCreateReport((*(*Child).m_Hub).m_Device, HubReport_DeviceEnumerationFailed, (*Child).m_EnumMessageId);
        WdfDeviceSetFailed((*(*Child).m_Pdo).m_Device, WdfDeviceFailedAttemptRestart);
    }
    pub unsafe fn ReportDeviceMissing(&mut self) {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut OldIrql: KIRQL = core::mem::zeroed();

        DPRINT!("Port %u device marked missing\n", (*(*(*this_).m_Device).m_Port).Number());

        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));
        Status = WdfPdoMarkMissing((*(*(*this_).m_Device).m_Pdo).m_Device);
        KeLowerIrql(OldIrql);

        if !NT_SUCCESS!(Status) {
            DPRINT1!("Marking the PDO missing failed 0x%lx\n", Status);
            NT_ASSERT!(FALSE);
        }
    }
    pub unsafe fn NotifyDisconnected(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Pdo: *mut HubPdo = (*Child).m_Pdo;

        PAGED_CODE!();

        DPRINT!("Port %u device disconnected\n", (*Pdo).m_PortNumber);

        (*Pdo).SetFlag(PdoFlag_DeviceGone);
        (*Pdo).m_FailRequests = TRUE;

        if (((*Pdo).HasFlag(PdoFlag_InBootPath)) == 0) && (*Pdo).m_CycleQueued == 0 {
            HubPurgeUxdState(Child, HubUxdEvent_Disconnect);
        }
    }
    pub unsafe fn StartDriverWaitTimer(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).m_Timer.Start(HUB_PDO_DRIVER_WAIT_TIME);
    }
    pub unsafe fn ForceResetOnNextStart(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).m_Device).SetState(ChildState_HotResetOnEnumeration);
    }
    pub unsafe fn CompletePreStart(&mut self) {
        let this_: *mut Self = self;
        KeSetEvent(
            core::ptr::addr_of_mut!((*(*this_).m_Device).m_PreStartEvent) as PKEVENT,
            (IO_NO_INCREMENT) as KPRIORITY,
            FALSE,
        );
    }
    pub unsafe fn AllowIo(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Pdo).m_FailRequests = FALSE;
    }
    pub unsafe fn CompleteClientRequest(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Pdo: *mut HubPdo = (*Child).m_Pdo;
        let mut Request: WDFREQUEST = (*Child).m_ClientRequest;
        let mut Stack: PIO_STACK_LOCATION = core::ptr::null_mut();
        let mut Flags: *mut UCXHUB_RESET_FLAGS = core::ptr::null_mut();
        let mut PowerLost: BOOLEAN = 0;
        let mut ProgrammingLost: BOOLEAN = 0;
        let mut Urb: PURB = core::ptr::null_mut();
        let mut Code: ULONG = 0;

        Urb = HubClientUrb(Request, core::ptr::addr_of_mut!(Code));

        if !Urb.is_null() {
            if ((*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_SELECT_CONFIGURATION as USHORT) &&
                 !(*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationDescriptor.is_null()) ||
                (*Urb).__bindgen_anon_1.UrbHeader.Function == (URB_FUNCTION_SELECT_INTERFACE as USHORT)
            {
                (*Child).SetState(ChildState_ConfigurationValid);
            }
        }
        else if Code == IOCTL_UCXHUB_RESET_PORT_ASYNC
        {
            Stack = IoGetCurrentIrpStackLocation(WdfRequestWdmGetIrp(Request));
            Flags = (*Stack).Parameters.Others.Argument1 as *mut UCXHUB_RESET_FLAGS;
            PowerLost = (*Pdo).TestAndClearFlag(PdoFlag_PowerLostOnReset);
            ProgrammingLost = (*Pdo).TestAndClearFlag(PdoFlag_ProgrammingLostOnReset);

            if !Flags.is_null()
            {
                (*Flags).AsUlong = 0;
                (*Flags).set_PortPowerInterrupted((PowerLost) as _);
                (*Flags).set_HostContextLost((ProgrammingLost) as _);
            }
        }

        HubTakeClientRequest(Child);
        (*(*Child).m_Port).m_ConnectionStatus = _USB_CONNECTION_STATUS_DeviceConnected;
        DPRINT!("Port %u client request %p done\n", (*Pdo).m_PortNumber, Request);
        WdfRequestComplete(Request, STATUS_SUCCESS);
    }
    pub unsafe fn PdoStarted(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return ((!(*(*this_).m_Device).m_Pdo.is_null())
            && ((*(*(*this_).m_Device).m_Pdo).HasFlag(PdoFlag_Started) != 0)) as BOOLEAN;
    }
    pub unsafe fn CompleteQueryText(&mut self) {
        let this_: *mut Self = self;
        KeSetEvent(core::ptr::addr_of_mut!((*(*this_).m_Device).m_QueryTextEvent), (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    pub unsafe fn ClearResetAtResume(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Pdo).ClearFlag(PdoFlag_WasResetAtResume);
        (*(*(*this_).m_Device).m_Pdo).ClearFlag(PdoFlag_ReportPortDisabled);
    }
    pub unsafe fn FinishWaitWake(&mut self) {
        let this_: *mut Self = self;
        HubPdoIndicateWake((*(*this_).m_Device).m_Pdo);
    }
    pub unsafe fn MarkResetAtResume(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Pdo).SetFlag(PdoFlag_WasResetAtResume);
        (*(*(*this_).m_Device).m_Pdo).SetFlag(PdoFlag_ReportPortDisabled);
    }
    pub unsafe fn ResetAtResumeMarked(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Device).m_Pdo).HasFlag(PdoFlag_WasResetAtResume);
    }
    pub unsafe fn MarkSystemWakeSource(&mut self) {
        let this_: *mut Self = self;
        DPRINT!("Port %u device is the system wake source\n", (*(*(*this_).m_Device).m_Port).Number());

        if HubSetSystemWakeDevice.is_some() {
            (HubSetSystemWakeDevice.unwrap_unchecked())(WdfDeviceWdmGetDeviceObject((*(*(*this_).m_Device).m_Pdo).m_Device));
        }
    }
    pub unsafe fn IsBootDevice(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*this_).m_Device).m_Pdo != core::ptr::null_mut()) && ((*(*(*this_).m_Device).m_Pdo).HasFlag(PdoFlag_InBootPath) != 0)) as BOOLEAN;
    }
    pub unsafe fn SelectInterfaceValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Pdo: *mut HubPdo = (*Child).m_Pdo;
        let Current: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Code: ULONG = 0;
        let Urb: PURB = HubClientUrb((*Child).m_ClientRequest, core::ptr::addr_of_mut!(Code));
        let Select: *mut _URB_SELECT_INTERFACE = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectInterface);
        let mut Handle: USBD_CONFIGURATION_HANDLE = (*Select).ConfigurationHandle;
        let Expected: USHORT;
        let UsbdStatus: USBD_STATUS;

        /* Clients that never declared a USBD contract (pre Windows 8 style), like a buggy KMDF usbser filter, send no handle */
        if Handle.is_null() && (*Pdo).m_ClientContractVersion == HUB_PDO_CONTRACT_UNKNOWN && !Current.is_null() {
            DPRINT1!("Select interface without a configuration handle\n");
            Handle = Current as USBD_CONFIGURATION_HANDLE;
            (*Select).ConfigurationHandle = Handle;
        }

        if Current.is_null() || Handle != Current as USBD_CONFIGURATION_HANDLE {
            return HubFailClientCheck(Child, USBD_STATUS_INVALID_PARAMETER);
        }

        (*Select).Interface.InterfaceHandle = (-(1 as isize)) as USBD_INTERFACE_HANDLE;

        /* Clients commonly get the URB length wrong */
        Expected = ((*Select).Interface.Length as usize
            + core::mem::size_of::<_URB_HEADER>()
            + core::mem::size_of::<PVOID>()) as USHORT;
        if (*Select).Hdr.Length != Expected {
            (*Select).Hdr.Length = Expected;
        }

        UsbdStatus = HubInitInterfaceInformation(
            core::ptr::addr_of_mut!((*Current).Descriptor),
            core::ptr::addr_of_mut!((*Select).Interface),
        );
        if UsbdStatus != USBD_STATUS_SUCCESS {
            return HubFailClientCheck(Child, UsbdStatus);
        }

        return TRUE;
    }
    pub unsafe fn FindClientPipe(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let Config: *mut HubConfiguration = (*Child).m_CurrentConfig;
        let mut Code: ULONG = 0;
        let Urb: PURB = HubClientUrb((*Child).m_ClientRequest, core::ptr::addr_of_mut!(Code));
        let Pipe: *mut HubPipe;

        Pipe = HubFindPipeByHandle(Config, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle);
        if !Pipe.is_null() {
            (*Child).m_TargetPipe = Pipe;
            return TRUE;
        }

        DPRINT1!("Port %u client pipe handle %p not found\n", (*(*Child).m_Port).Number() as core::ffi::c_uint, (*Urb).__bindgen_anon_1.UrbPipeRequest.PipeHandle);
        (*Child).m_LastUsbdStatus = USBD_STATUS_INVALID_PIPE_HANDLE;
        (*Child).m_LastNtStatus = STATUS_INVALID_PARAMETER;
        return FALSE;
    }
    pub unsafe fn PipeIsZeroBandwidth(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (*(*(*this_).m_Device).m_TargetPipe).ZeroBandwidth;
    }
    pub unsafe fn PipeIsIsochronous(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        return (((*(*(*(*this_).m_Device).m_TargetPipe).Descriptor).bmAttributes & (USB_ENDPOINT_TYPE_MASK as u8)) == (USB_ENDPOINT_TYPE_ISOCHRONOUS as u8)) as u8;
    }
    pub unsafe fn CompleteClientRequestLastStatus(&mut self) {
        let this_: *mut Self = self;
        let Child: *mut HubChild = (*this_).m_Device;
        let mut Status: NTSTATUS = (*Child).m_LastNtStatus;
        let Request: WDFREQUEST;
        let Urb: PURB;
        let mut Code: ULONG = 0;

        Request = HubTakeClientRequest(Child);
        Urb = HubClientUrb(Request, core::ptr::addr_of_mut!(Code));
        if !Urb.is_null() {
            (*Urb).__bindgen_anon_1.UrbHeader.Status = (*Child).m_LastUsbdStatus;
            HubPatchFailedSelect(Child, Urb);
        }

        (*Child).m_LastNtStatus = STATUS_SUCCESS;
        (*Child).m_LastUsbdStatus = USBD_STATUS_SUCCESS;

        /* Only reached on failure, so a recorded success must not complete the request as one */
        if NT_SUCCESS!(Status) {
            Status = STATUS_UNSUCCESSFUL;
        }

        DPRINT1!("Port %u client request %p IOCTL 0x%lx failed 0x%lx, URB status 0x%lx\n",
                (*(*Child).m_Port).Number() as core::ffi::c_uint,
                Request, Code, Status,
                if !Urb.is_null() { (*Urb).__bindgen_anon_1.UrbHeader.Status } else { USBD_STATUS_SUCCESS });
        WdfRequestComplete(Request, Status);
    }
    pub unsafe fn CompleteClientRequestFailed(&mut self) {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Request: WDFREQUEST = HubTakeClientRequest(Child);
        let mut Urb: PURB;
        let mut Code: ULONG = 0;

        Urb = HubClientUrb(Request, core::ptr::addr_of_mut!(Code));
        if !Urb.is_null() {
            (*Urb).__bindgen_anon_1.UrbHeader.Status = HubNtStatusToUsbd(STATUS_UNSUCCESSFUL);
            HubPatchFailedSelect(Child, Urb);
        }

        DPRINT1!("Port %u client request %p IOCTL 0x%lx failed\n", (*(*Child).m_Port).Number() as core::ffi::c_uint, Request, Code);
        WdfRequestComplete(Request, STATUS_UNSUCCESSFUL);
    }
    pub unsafe fn SelectConfigValid(&mut self) -> BOOLEAN {
        let this_: *mut Self = self;
        let mut Child: *mut HubChild = (*this_).m_Device;
        let mut Pdo: *mut HubPdo = (*Child).m_Pdo;
        let mut Hub: *mut HubFdo = (*Child).m_Hub;
        let mut Code: ULONG = 0;
        let mut Urb: PURB = HubClientUrb((*Child).m_ClientRequest, core::ptr::addr_of_mut!(Code));
        let mut Descriptor: PUSB_CONFIGURATION_DESCRIPTOR = (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationDescriptor;
        let mut Entry: PUCHAR = core::ptr::null_mut();
        let mut End: PUCHAR = core::ptr::null_mut();
        let mut Interface: PUSBD_INTERFACE_INFORMATION = core::ptr::null_mut();
        let mut UsbdStatus: USBD_STATUS = 0;
        let mut Count: ULONG = 0;

        PAGED_CODE!();

        if Descriptor.is_null() {
            (*Pdo).m_ConfigPowerDraw = 0;
            return TRUE;
        }

        UsbdStatus = HubCheckConfigDescriptor(Child, Descriptor);
        if UsbdStatus != USBD_STATUS_SUCCESS {
            return HubFailClientCheck(Child, UsbdStatus);
        }

        (*Pdo).m_ConfigPowerDraw = ((*Descriptor).MaxPower as ULONG) * 2;
        if ((*Hub).IsRootHub() == 0) && (*Pdo).m_ConfigPowerDraw > (*Hub).m_MaxPortPower {
            DPRINT1!(b"Port %u configuration needs %lu mA, the port has %lu mA\n\0".as_ptr() as *const i8,
                    (*Pdo).m_PortNumber as core::ffi::c_uint, (*Pdo).m_ConfigPowerDraw, (*Hub).m_MaxPortPower);
            (*Child).m_LastNtStatus = STATUS_INSUFFICIENT_RESOURCES;
            (*Child).m_LastUsbdStatus = USBD_STATUS_INSUFFICIENT_RESOURCES;
            (*(*Child).m_Port).m_ConnectionStatus = DeviceNotEnoughPower;
            HubWmiNotifyInsufficientPower(Hub, ((*Pdo).m_PortNumber) as ULONG);
            return FALSE;
        }

        /* SuperSpeed units are 8 mA with a 150 or 900 mA budget; only reported, for compatibility */
        if (((*Child).m_Kind & DSM_KIND_SUPER_SPEED) != 0) &&
            ((*Descriptor).MaxPower as ULONG) * 8 > (if (*Hub).m_MaxPortPower == 100 { 150 } else { 900 })
        {
            DPRINT1!(b"Port %u SuperSpeed configuration asks for more power than the port has\n\0".as_ptr() as *const i8,
                    (*Pdo).m_PortNumber as core::ffi::c_uint);
        }

        Entry = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectConfiguration.Interface) as PUCHAR;
        End = (Urb as PUCHAR).add((*Urb).__bindgen_anon_1.UrbHeader.Length as usize);

        while Entry.add(core::mem::size_of::<USHORT>()) < End && Count < (*Descriptor).bNumInterfaces as ULONG {
            Interface = Entry as PUSBD_INTERFACE_INFORMATION;
            if ((*Interface).Length as usize) < FIELD_OFFSET!(USBD_INTERFACE_INFORMATION, Pipes) as usize ||
                Entry.add((*Interface).Length as usize) > End
            {
                DPRINT1!(b"Port %u select config interface %lu has bad length %u\n\0".as_ptr() as *const i8,
                        (*Pdo).m_PortNumber as core::ffi::c_uint, Count, (*Interface).Length as ULONG);
                (*Child).m_LastNtStatus = STATUS_UNSUCCESSFUL;
                (*Child).m_LastUsbdStatus = USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR;
                return FALSE;
            }

            Count += 1;
            Entry = Entry.add((*Interface).Length as usize);
        }

        if (*Descriptor).bNumInterfaces as ULONG == 0 || Count != (*Descriptor).bNumInterfaces as ULONG {
            return HubFailClientCheck(Child, USBD_STATUS_INVALID_CONFIGURATION_DESCRIPTOR);
        }

        return TRUE;
    }
    pub unsafe fn MarkPowerLost(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Pdo).SetFlag(PdoFlag_PowerLostOnReset);
    }
    pub unsafe fn SetFailIo(&mut self) {
        let this_: *mut Self = self;
        (*(*(*this_).m_Device).m_Pdo).m_FailRequests = TRUE;
    }
    pub unsafe fn NotifyReconnected(&mut self) {
        let this_: *mut Self = self;
        let mut Pdo: *mut HubPdo = (*(*this_).m_Device).m_Pdo;

        DPRINT!("Port %u device reconnected\n", (*Pdo).m_PortNumber);

        (*Pdo).m_FailRequests = FALSE;
        (*Pdo).ClearFlag(PdoFlag_DeviceGone);
    }
}

impl HubPdo {
    pub unsafe fn FromDevice(Device: WDFDEVICE) -> *mut HubPdo {
        HubGetPdoContext(Device)
    }
}

impl HubStartFailHeader {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubBillboardHeader {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubBillboardMode {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl HubPdoIrpWork {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
