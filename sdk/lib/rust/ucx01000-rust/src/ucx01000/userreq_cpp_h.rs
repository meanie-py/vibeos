use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVICE_CAPABILITIES, LARGE_INTEGER, PCSTR, PSTR};
use core::ffi::c_void;

static mut UCX_LOOKUP_USER_REQUEST_SIZE_DUMMY: () = ();








#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxMapDevicePowerState(State: DEVICE_POWER_STATE) -> WDMUSB_POWER_STATE {
    if State >= PowerDeviceUnspecified && State <= PowerDeviceD3 {
        return (WdmUsbPowerDeviceUnspecified + State) as WDMUSB_POWER_STATE;
    }

    return WdmUsbPowerNotMapped;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxMapDevicePowerState(State: DEVICE_POWER_STATE) -> WDMUSB_POWER_STATE {
    if State >= PowerDeviceUnspecified && State <= PowerDeviceD3 {
        return (WdmUsbPowerDeviceUnspecified + State) as WDMUSB_POWER_STATE;
    }

    return WdmUsbPowerNotMapped;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxMapSystemPowerState(State: SYSTEM_POWER_STATE) -> WDMUSB_POWER_STATE {
    if State >= PowerSystemWorking && State <= PowerSystemShutdown {
        return (WdmUsbPowerSystemUnspecified + State) as WDMUSB_POWER_STATE;
    }

    WdmUsbPowerNotMapped
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxMapSystemPowerState(State: SYSTEM_POWER_STATE) -> WDMUSB_POWER_STATE {
    if State >= PowerSystemWorking && State <= PowerSystemShutdown {
        return (WdmUsbPowerSystemUnspecified + State) as WDMUSB_POWER_STATE;
    }

    WdmUsbPowerNotMapped
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetControllerInfo(User: &mut UcxUserRequest, Controller: *mut UcxController) {
    let Info: *mut USB_CONTROLLER_INFO_0 = User.Payload::<USB_CONTROLLER_INFO_0>();
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*Controller).m_Config.PciDeviceInfo);

    (*Info).PciVendorId = (*Pci).VendorId;
    (*Info).PciDeviceId = (*Pci).DeviceId;
    (*Info).PciRevision = ((*Pci).RevisionId) as _;

    /* USB 2.0 ports only, known once the hub asked for the root hub info */
    (*Info).NumberOfRootPorts = ((*(*Controller).m_RootHub).m_NumberOf20Ports) as _;
    (*Info).ControllerFlavor = USB_HcGeneric;
    (*Info).HcFeatureFlags = 0;

    User.SetStatus(UsbUserSuccess);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetControllerInfo(User: &mut UcxUserRequest, Controller: *mut UcxController) {
    let Info: *mut USB_CONTROLLER_INFO_0 = User.Payload::<USB_CONTROLLER_INFO_0>();
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*Controller).m_Config.PciDeviceInfo);

    (*Info).PciVendorId = (*Pci).VendorId;
    (*Info).PciDeviceId = (*Pci).DeviceId;
    (*Info).PciRevision = ((*Pci).RevisionId) as _;

    /* USB 2.0 ports only, known once the hub asked for the root hub info */
    (*Info).NumberOfRootPorts = ((*(*Controller).m_RootHub).m_NumberOf20Ports) as _;
    (*Info).ControllerFlavor = USB_HcGeneric;
    (*Info).HcFeatureFlags = 0;

    User.SetStatus(UsbUserSuccess);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetDriverKeyName(User: &mut UcxUserRequest, Fdo: WDFDEVICE) {
    let Name: PUSB_UNICODE_NAME = User.Payload::<USB_UNICODE_NAME>();
    let mut Space: ULONG = User.NameSpace();
    let mut ResultLength: ULONG = 0;
    let mut Status: NTSTATUS;

    if Space < UCX_USER_NAME_MIN {
        User.SetStatus(UsbUserBufferTooSmall);
        return;
    }

    Space -= UCX_USER_NAME_MIN;
    RtlZeroMemory!(Name as *mut core::ffi::c_void, Space as usize);

    Status = WdfDeviceQueryProperty(
        Fdo,
        DevicePropertyDriverKeyName,
        Space,
        core::ptr::addr_of_mut!((*Name).String) as PVOID,
        core::ptr::addr_of_mut!(ResultLength),
    );
    if NT_SUCCESS!(Status) {
        User.SetStatus(UsbUserSuccess);
        (*Name).Length = (ResultLength + core::mem::size_of::<WCHAR>() as ULONG) as _;
    } else if Status == STATUS_BUFFER_TOO_SMALL {
        User.SetStatus(UsbUserBufferTooSmall);
    } else {
        DPRINT1!("Driver key name query on %p failed 0x%lx\n", Fdo, Status);
        User.SetStatus(UsbUserInvalidParameter);
    }

    (*User.Header()).ActualBufferLength =
        (UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN + ResultLength) as _;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetDriverKeyName(User: &mut UcxUserRequest, Fdo: WDFDEVICE) {
    let Name: PUSB_UNICODE_NAME = User.Payload::<USB_UNICODE_NAME>();
    let mut Space: ULONG = User.NameSpace();
    let mut ResultLength: ULONG = 0;
    let mut Status: NTSTATUS;

    if Space < UCX_USER_NAME_MIN {
        User.SetStatus(UsbUserBufferTooSmall);
        return;
    }

    Space -= UCX_USER_NAME_MIN;
    RtlZeroMemory!(Name as *mut core::ffi::c_void, Space as usize);

    Status = WdfDeviceQueryProperty(
        Fdo,
        DevicePropertyDriverKeyName,
        Space,
        core::ptr::addr_of_mut!((*Name).String) as PVOID,
        core::ptr::addr_of_mut!(ResultLength),
    );
    if NT_SUCCESS!(Status) {
        User.SetStatus(UsbUserSuccess);
        (*Name).Length = (ResultLength + core::mem::size_of::<WCHAR>() as ULONG) as _;
    } else if Status == STATUS_BUFFER_TOO_SMALL {
        User.SetStatus(UsbUserBufferTooSmall);
    } else {
        DPRINT1!("Driver key name query on %p failed 0x%lx\n", Fdo, Status);
        User.SetStatus(UsbUserInvalidParameter);
    }

    (*User.Header()).ActualBufferLength =
        (UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN + ResultLength) as _;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxGetStrippedRootHubName(RootHub: *mut UcxRootHub, Stripped: *mut WDFSTRING) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Original: WDFSTRING = core::mem::zeroed();
    let mut Skip_local: USHORT = 0;
    let mut Count: USHORT;
    let mut Status: NTSTATUS;

    *Stripped = core::ptr::null_mut();

    if !NT_SUCCESS!((*RootHub).ReferenceSymbolicName(core::ptr::addr_of_mut!(Original))) {
        DPRINT!("Root hub %p has no symbolic name yet\n", RootHub);
        return STATUS_SUCCESS;
    }

    WdfStringGetUnicodeString(Original, core::ptr::addr_of_mut!(Name));
    Count = (Name.Length as usize / core::mem::size_of::<u16>()) as USHORT;

    if Count == 0 || Name.Buffer.is_null() {
        DPRINT1!("Root hub %p symbolic name is empty\n", RootHub);
        Status = STATUS_UNSUCCESSFUL;
    } else {
        /* Drop "\xxx\"; without a second backslash everything scanned goes */
        if *Name.Buffer.add(0 as usize) == 0x005Cu16 {
            Skip_local = 1;
            while Skip_local < Count {
                if *Name.Buffer.add(Skip_local as usize) == 0x005Cu16 || *Name.Buffer.add(Skip_local as usize) == UNICODE_NULL {
                    break;
                }
                Skip_local += 1;
            }

            if Skip_local < Count && *Name.Buffer.add(Skip_local as usize) == 0x005Cu16 {
                Skip_local += 1;
            }
        }

        Name.Buffer = Name.Buffer.add(Skip_local as usize);
        Name.Length = Name.Length.wrapping_sub((Skip_local as usize * core::mem::size_of::<u16>()) as USHORT);
        Name.MaximumLength = Name.MaximumLength.wrapping_sub((Skip_local as usize * core::mem::size_of::<u16>()) as USHORT);

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = ((*RootHub).m_Handle).cast();

        Status = WdfStringCreate(
            core::ptr::addr_of_mut!(Name),
            core::ptr::addr_of_mut!(Attributes),
            Stripped,
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Copying root hub %p name failed 0x%lx\n", RootHub, Status);
        }
    }

    WdfObjectDereferenceWithTag((Original).cast(), UCX_POOL_TAG as PVOID);
    return Status;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxGetStrippedRootHubName(RootHub: *mut UcxRootHub, Stripped: *mut WDFSTRING) -> NTSTATUS {
    let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Original: WDFSTRING = core::mem::zeroed();
    let mut Skip_local: USHORT = 0;
    let mut Count: USHORT;
    let mut Status: NTSTATUS;

    *Stripped = core::ptr::null_mut();

    if !NT_SUCCESS!((*RootHub).ReferenceSymbolicName(core::ptr::addr_of_mut!(Original))) {
        DPRINT!("Root hub %p has no symbolic name yet\n", RootHub);
        return STATUS_SUCCESS;
    }

    WdfStringGetUnicodeString(Original, core::ptr::addr_of_mut!(Name));
    Count = (Name.Length as usize / core::mem::size_of::<u16>()) as USHORT;

    if Count == 0 || Name.Buffer.is_null() {
        DPRINT1!("Root hub %p symbolic name is empty\n", RootHub);
        Status = STATUS_UNSUCCESSFUL;
    } else {
        /* Drop "\xxx\"; without a second backslash everything scanned goes */
        if *Name.Buffer.add(0 as usize) == 0x005Cu16 {
            Skip_local = 1;
            while Skip_local < Count {
                if *Name.Buffer.add(Skip_local as usize) == 0x005Cu16 || *Name.Buffer.add(Skip_local as usize) == UNICODE_NULL {
                    break;
                }
                Skip_local += 1;
            }

            if Skip_local < Count && *Name.Buffer.add(Skip_local as usize) == 0x005Cu16 {
                Skip_local += 1;
            }
        }

        Name.Buffer = Name.Buffer.add(Skip_local as usize);
        Name.Length = Name.Length.wrapping_sub((Skip_local as usize * core::mem::size_of::<u16>()) as USHORT);
        Name.MaximumLength = Name.MaximumLength.wrapping_sub((Skip_local as usize * core::mem::size_of::<u16>()) as USHORT);

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = ((*RootHub).m_Handle).cast();

        Status = WdfStringCreate(
            core::ptr::addr_of_mut!(Name),
            core::ptr::addr_of_mut!(Attributes),
            Stripped,
        );
        if !NT_SUCCESS!(Status) {
            DPRINT1!("Copying root hub %p name failed 0x%lx\n", RootHub, Status);
        }
    }

    WdfObjectDereferenceWithTag((Original).cast(), UCX_POOL_TAG as PVOID);
    return Status;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetRootHubName(User: &mut UcxUserRequest, RootHub: *mut UcxRootHub) {
    let mut Name = User.Payload::<USB_UNICODE_NAME>();
    let mut Space: ULONG = User.NameSpace();
    let mut Text: _UNICODE_STRING = core::mem::zeroed();
    let mut String: WDFSTRING = core::ptr::null_mut();
    let mut Size: ULONG = 0;

    if Space < UCX_USER_NAME_MIN {
        User.SetStatus(UsbUserBufferTooSmall);
        return;
    }

    Space -= UCX_USER_NAME_MIN;
    RtlZeroMemory!(Name, Space);

    if !NT_SUCCESS!(UcxGetStrippedRootHubName(RootHub, core::ptr::addr_of_mut!(String))) {
        User.SetStatus(UsbUserInvalidParameter);
        (*User.Header()).ActualBufferLength = UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN;
        return;
    }

    /* Not started: success with nothing written */
    if String == core::ptr::null_mut() {
        return;
    }

    WdfStringGetUnicodeString(String, core::ptr::addr_of_mut!(Text));
    Size = Text.Length as ULONG;

    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Name).String),
        Text.Buffer,
        min(Size, Space),
    );

    if Size > Space {
        User.SetStatus(UsbUserBufferTooSmall);
    } else {
        User.SetStatus(UsbUserSuccess);
        (*Name).Length = (Size + core::mem::size_of::<WCHAR>() as ULONG) as _;
    }

    (*User.Header()).ActualBufferLength = UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN + Size;
    WdfObjectDelete(String as _);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetRootHubName(User: &mut UcxUserRequest, RootHub: *mut UcxRootHub) {
    let mut Name = User.Payload::<USB_UNICODE_NAME>();
    let mut Space: ULONG = User.NameSpace();
    let mut Text: _UNICODE_STRING = core::mem::zeroed();
    let mut String: WDFSTRING = core::ptr::null_mut();
    let mut Size: ULONG = 0;

    if Space < UCX_USER_NAME_MIN {
        User.SetStatus(UsbUserBufferTooSmall);
        return;
    }

    Space -= UCX_USER_NAME_MIN;
    RtlZeroMemory!(Name, Space);

    if !NT_SUCCESS!(UcxGetStrippedRootHubName(RootHub, core::ptr::addr_of_mut!(String))) {
        User.SetStatus(UsbUserInvalidParameter);
        (*User.Header()).ActualBufferLength = UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN;
        return;
    }

    /* Not started: success with nothing written */
    if String == core::ptr::null_mut() {
        return;
    }

    WdfStringGetUnicodeString(String, core::ptr::addr_of_mut!(Text));
    Size = Text.Length as ULONG;

    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Name).String),
        Text.Buffer,
        min(Size, Space),
    );

    if Size > Space {
        User.SetStatus(UsbUserBufferTooSmall);
    } else {
        User.SetStatus(UsbUserSuccess);
        (*Name).Length = (Size + core::mem::size_of::<WCHAR>() as ULONG) as _;
    }

    (*User.Header()).ActualBufferLength = UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN + Size;
    WdfObjectDelete(String as _);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserPassThru(User: &mut UcxUserRequest) {
    let Length: ULONG = (*User.Payload::<USB_PASS_THRU_PARAMETERS>()).ParameterLength;

    if Length > UCX_PASS_THRU_MAX_LENGTH {
        DPRINT1!("Pass through parameter length %lu is too large\n", Length);
        User.SetStatus(UsbUserInvalidParameter);
    } else if UCX_USER_HEADER_SIZE + (FIELD_OFFSET!(USB_PASS_THRU_PARAMETERS, Parameters) as u32) + Length
        > (*User.Header()).RequestBufferLength
    {
        DPRINT1!("Pass through buffer too small for %lu parameter bytes\n", Length);
        User.SetStatus(UsbUserBufferTooSmall);
    } else {
        DPRINT!("Pass through request is not serviced\n");
        User.SetStatus(UsbUserMiniportError);
        (*User.Header()).ActualBufferLength = UCX_USER_HEADER_SIZE
            + core::mem::size_of::<USB_PASS_THRU_PARAMETERS>() as ULONG
            + Length;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserPassThru(User: &mut UcxUserRequest) {
    let Length: ULONG = (*User.Payload::<USB_PASS_THRU_PARAMETERS>()).ParameterLength;

    if Length > UCX_PASS_THRU_MAX_LENGTH {
        DPRINT1!("Pass through parameter length %lu is too large\n", Length);
        User.SetStatus(UsbUserInvalidParameter);
    } else if UCX_USER_HEADER_SIZE + (FIELD_OFFSET!(USB_PASS_THRU_PARAMETERS, Parameters) as u32) + Length
        > (*User.Header()).RequestBufferLength
    {
        DPRINT1!("Pass through buffer too small for %lu parameter bytes\n", Length);
        User.SetStatus(UsbUserBufferTooSmall);
    } else {
        DPRINT!("Pass through request is not serviced\n");
        User.SetStatus(UsbUserMiniportError);
        (*User.Header()).ActualBufferLength = UCX_USER_HEADER_SIZE
            + core::mem::size_of::<USB_PASS_THRU_PARAMETERS>() as ULONG
            + Length;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxMapWakeAndPower(HcCaps: *const DEVICE_CAPABILITIES, SleepState: SYSTEM_POWER_STATE, Info: PUSB_POWER_INFO) {
    let DeviceState: DEVICE_POWER_STATE = (*HcCaps).DeviceState[SleepState as usize];

    if SleepState <= (*HcCaps).SystemWake {
        (*Info).CanWakeup = (DeviceState != PowerDeviceUnspecified) as BOOLEAN;
        (*Info).IsPowered = (*Info).CanWakeup;
    } else {
        (*Info).CanWakeup = FALSE;
        (*Info).IsPowered = (DeviceState != PowerDeviceD3 && DeviceState != PowerDeviceUnspecified) as BOOLEAN;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxMapWakeAndPower(HcCaps: *const DEVICE_CAPABILITIES, SleepState: SYSTEM_POWER_STATE, Info: PUSB_POWER_INFO) {
    let DeviceState: DEVICE_POWER_STATE = (*HcCaps).DeviceState[SleepState as usize];

    if SleepState <= (*HcCaps).SystemWake {
        (*Info).CanWakeup = (DeviceState != PowerDeviceUnspecified) as BOOLEAN;
        (*Info).IsPowered = (*Info).CanWakeup;
    } else {
        (*Info).CanWakeup = FALSE;
        (*Info).IsPowered = (DeviceState != PowerDeviceD3 && DeviceState != PowerDeviceUnspecified) as BOOLEAN;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetPowerStateMap(User: &mut UcxUserRequest, Controller: *mut UcxController) {
    let Info: PUSB_POWER_INFO = User.Payload::<USB_POWER_INFO>();
    let RootHub: *mut UcxRootHub = (*Controller).m_RootHub;
    let RhCaps: *const WDF_DEVICE_POWER_CAPABILITIES = core::ptr::addr_of!((*RootHub).m_PowerCaps);
    let HcCaps: *const DEVICE_CAPABILITIES = core::ptr::addr_of!((*Controller).m_HcCaps);
    let mut State: SYSTEM_POWER_STATE;

    if (*RootHub).m_PdoStarted == 0 {
        DPRINT1!("Power state map requested before root hub %p started\n", RootHub);
        User.SetStatus(UsbUserDeviceNotStarted);
        return;
    }

    (*Info).RhDeviceWake = UcxMapDevicePowerState((*RhCaps).DeviceWake);
    (*Info).RhSystemWake = UcxMapSystemPowerState((*RhCaps).SystemWake);
    (*Info).HcDeviceWake = UcxMapDevicePowerState((*HcCaps).DeviceWake);
    (*Info).HcSystemWake = UcxMapSystemPowerState((*HcCaps).SystemWake);
    (*Info).LastSystemSleepState = UcxMapSystemPowerState((*RootHub).m_LastSystemSleepState);

    if (*Info).SystemState < WdmUsbPowerSystemWorking || (*Info).SystemState > WdmUsbPowerSystemHibernate {
        return;
    }

    State = ((*Info).SystemState - WdmUsbPowerSystemUnspecified) as SYSTEM_POWER_STATE;

    (*Info).RhDevicePowerState = UcxMapDevicePowerState((*RhCaps).DeviceState[State as usize]);
    (*Info).HcDevicePowerState = UcxMapDevicePowerState((*HcCaps).DeviceState[State as usize]);

    if State == PowerSystemWorking {
        (*Info).CanWakeup = FALSE;
        (*Info).IsPowered = FALSE;
    } else {
        UcxMapWakeAndPower(HcCaps, State, Info);
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetPowerStateMap(User: &mut UcxUserRequest, Controller: *mut UcxController) {
    let Info: PUSB_POWER_INFO = User.Payload::<USB_POWER_INFO>();
    let RootHub: *mut UcxRootHub = (*Controller).m_RootHub;
    let RhCaps: *const WDF_DEVICE_POWER_CAPABILITIES = core::ptr::addr_of!((*RootHub).m_PowerCaps);
    let HcCaps: *const DEVICE_CAPABILITIES = core::ptr::addr_of!((*Controller).m_HcCaps);
    let mut State: SYSTEM_POWER_STATE;

    if (*RootHub).m_PdoStarted == 0 {
        DPRINT1!("Power state map requested before root hub %p started\n", RootHub);
        User.SetStatus(UsbUserDeviceNotStarted);
        return;
    }

    (*Info).RhDeviceWake = UcxMapDevicePowerState((*RhCaps).DeviceWake);
    (*Info).RhSystemWake = UcxMapSystemPowerState((*RhCaps).SystemWake);
    (*Info).HcDeviceWake = UcxMapDevicePowerState((*HcCaps).DeviceWake);
    (*Info).HcSystemWake = UcxMapSystemPowerState((*HcCaps).SystemWake);
    (*Info).LastSystemSleepState = UcxMapSystemPowerState((*RootHub).m_LastSystemSleepState);

    if (*Info).SystemState < WdmUsbPowerSystemWorking || (*Info).SystemState > WdmUsbPowerSystemHibernate {
        return;
    }

    State = ((*Info).SystemState - WdmUsbPowerSystemUnspecified) as SYSTEM_POWER_STATE;

    (*Info).RhDevicePowerState = UcxMapDevicePowerState((*RhCaps).DeviceState[State as usize]);
    (*Info).HcDevicePowerState = UcxMapDevicePowerState((*HcCaps).DeviceState[State as usize]);

    if State == PowerSystemWorking {
        (*Info).CanWakeup = FALSE;
        (*Info).IsPowered = FALSE;
    } else {
        UcxMapWakeAndPower(HcCaps, State, Info);
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetBandwidthInformation(User: &mut UcxUserRequest) {
    let Info: PUSB_BANDWIDTH_INFO = User.Payload::<USB_BANDWIDTH_INFO>();

    RtlZeroMemory!(
        Info as *mut core::ffi::c_void,
        core::mem::size_of::<USB_BANDWIDTH_INFO>(),
    );
    (*Info).TotalBusBandwidth = UCX_BUS_BANDWIDTH;
    (*Info).Total32secBandwidth = UCX_BUS_BANDWIDTH * 32;
    (*Info).AllocedBulkAndControl = (UCX_BUS_BANDWIDTH / 5) * 32;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetBandwidthInformation(User: &mut UcxUserRequest) {
    let Info: PUSB_BANDWIDTH_INFO = User.Payload::<USB_BANDWIDTH_INFO>();

    RtlZeroMemory!(
        Info as *mut core::ffi::c_void,
        core::mem::size_of::<USB_BANDWIDTH_INFO>(),
    );
    (*Info).TotalBusBandwidth = UCX_BUS_BANDWIDTH;
    (*Info).Total32secBandwidth = UCX_BUS_BANDWIDTH * 32;
    (*Info).AllocedBulkAndControl = (UCX_BUS_BANDWIDTH / 5) * 32;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxReadFrameForStatistics(Controller: *mut UcxController, Frame: PULONG) {
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;

    if (*Controller).m_Config.EvtControllerGetCurrentFrameNumber != None {
        Status = (*Controller).GetCurrentFrameNumber(Frame);
    }

    if !NT_SUCCESS!(Status) {
        DPRINT!("Frame number read on controller %p failed 0x%lx, faking one\n", Controller, Status);
        (*Controller).m_SyntheticFrame = ((*Controller).m_SyntheticFrame + 1) & UCX_SYNTHETIC_FRAME_MASK;
        *Frame = (*Controller).m_SyntheticFrame;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxReadFrameForStatistics(Controller: *mut UcxController, Frame: PULONG) {
    let mut Status: NTSTATUS = STATUS_UNSUCCESSFUL;

    if (*Controller).m_Config.EvtControllerGetCurrentFrameNumber != None {
        Status = (*Controller).GetCurrentFrameNumber(Frame);
    }

    if !NT_SUCCESS!(Status) {
        DPRINT!("Frame number read on controller %p failed 0x%lx, faking one\n", Controller, Status);
        (*Controller).m_SyntheticFrame = ((*Controller).m_SyntheticFrame + 1) & UCX_SYNTHETIC_FRAME_MASK;
        *Frame = (*Controller).m_SyntheticFrame;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetBusStatistics(User: &mut UcxUserRequest, Controller: *mut UcxController) {
    let Stats = User.Payload::<USB_BUS_STATISTICS_0>();
    let RootHub = (*Controller).m_RootHub;
    let mut Now: LARGE_INTEGER = core::mem::zeroed();
    let mut Frame: ULONG = 0;

    (*Stats).DeviceCount = (*Controller).m_ChildDeviceCount;

    // The C's KeQuerySystemTime: the prelude binds the export on i386 and the inline
    // KUSER_SHARED_DATA read elsewhere (the model had inlined amd64's address everywhere).
    KeQuerySystemTime(core::ptr::addr_of_mut!(Now));
    core::ptr::copy_nonoverlapping(
        core::ptr::addr_of!(Now) as *const u8,
        core::ptr::addr_of_mut!((*Stats).CurrentSystemTime) as *mut u8,
        core::mem::size_of::<LARGE_INTEGER>(),
    );

    Frame = (*Stats).CurrentUsbFrame;
    UcxReadFrameForStatistics(Controller, core::ptr::addr_of_mut!(Frame));
    (*Stats).CurrentUsbFrame = Frame;

    (*Stats).BulkBytes = 0;
    (*Stats).IsoBytes = 0;
    (*Stats).InterruptBytes = 0;
    (*Stats).ControlDataBytes = 0;
    (*Stats).CommonBufferBytes = 0;

    /* Keeps tools from deciding the controller is stuck */
    (*Stats).PciInterruptCount = 1;

    (*Stats).HardResetCount = 0;
    (*Stats).WorkerSignalCount = 0;
    (*Stats).WorkerIdleTimeMs = 0;

    if (*RootHub).m_PdoStarted == 0 {
        (*Stats).RootHubEnabled = FALSE;
        (*Stats).RootHubDevicePowerState = 4;
    } else {
        (*Stats).RootHubEnabled = TRUE;
        (*Stats).RootHubDevicePowerState = if (*Controller).m_RootHubInD0 != 0 {
            0
        } else {
            2
        };
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetBusStatistics(User: &mut UcxUserRequest, Controller: *mut UcxController) {
    let Stats = User.Payload::<USB_BUS_STATISTICS_0>();
    let RootHub = (*Controller).m_RootHub;
    let mut Now: LARGE_INTEGER = core::mem::zeroed();
    let mut Frame: ULONG = 0;

    (*Stats).DeviceCount = (*Controller).m_ChildDeviceCount;

    // The C's KeQuerySystemTime: the prelude binds the export on i386 and the inline
    // KUSER_SHARED_DATA read elsewhere (the model had inlined amd64's address everywhere).
    KeQuerySystemTime(core::ptr::addr_of_mut!(Now));
    core::ptr::copy_nonoverlapping(
        core::ptr::addr_of!(Now) as *const u8,
        core::ptr::addr_of_mut!((*Stats).CurrentSystemTime) as *mut u8,
        core::mem::size_of::<LARGE_INTEGER>(),
    );

    Frame = (*Stats).CurrentUsbFrame;
    UcxReadFrameForStatistics(Controller, core::ptr::addr_of_mut!(Frame));
    (*Stats).CurrentUsbFrame = Frame;

    (*Stats).BulkBytes = 0;
    (*Stats).IsoBytes = 0;
    (*Stats).InterruptBytes = 0;
    (*Stats).ControlDataBytes = 0;
    (*Stats).CommonBufferBytes = 0;

    /* Keeps tools from deciding the controller is stuck */
    (*Stats).PciInterruptCount = 1;

    (*Stats).HardResetCount = 0;
    (*Stats).WorkerSignalCount = 0;
    (*Stats).WorkerIdleTimeMs = 0;

    if (*RootHub).m_PdoStarted == 0 {
        (*Stats).RootHubEnabled = FALSE;
        (*Stats).RootHubDevicePowerState = 4;
    } else {
        (*Stats).RootHubEnabled = TRUE;
        (*Stats).RootHubDevicePowerState = if (*Controller).m_RootHubInD0 != 0 {
            0
        } else {
            2
        };
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxUserGetDriverVersion(User: &mut UcxUserRequest) {
    let Version: PUSB_DRIVER_VERSION_PARAMETERS = User.Payload::<USB_DRIVER_VERSION_PARAMETERS>();

    (*Version).DriverTrackingCode = UCX_DRIVER_TRACKING_CODE;
    (*Version).USBDI_Version = UCX_REPORTED_USBDI_VERSION;
    (*Version).USBUSER_Version = USBUSER_VERSION;
    (*Version).CheckedPortDriver = TRUE;
    (*Version).CheckedMiniportDriver = TRUE;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxUserGetDriverVersion(User: &mut UcxUserRequest) {
    let Version: PUSB_DRIVER_VERSION_PARAMETERS = User.Payload::<USB_DRIVER_VERSION_PARAMETERS>();

    (*Version).DriverTrackingCode = UCX_DRIVER_TRACKING_CODE;
    (*Version).USBDI_Version = UCX_REPORTED_USBDI_VERSION;
    (*Version).USBUSER_Version = USBUSER_VERSION;
    (*Version).CheckedPortDriver = TRUE;
    (*Version).CheckedMiniportDriver = TRUE;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxLookupUserRequestSize(
    Request: ULONG,
    ParameterLength: PULONG,
) -> BOOLEAN {
    let mut Index: ULONG = 0;
    while Index < RTL_NUMBER_OF!(UcxUserRequestSizes) {
        if UcxUserRequestSizes[Index as usize].Request == Request {
            *ParameterLength = UcxUserRequestSizes[Index as usize].ParameterLength;
            return TRUE;
        }
        Index += 1;
    }

    return FALSE;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxLookupUserRequestSize(
    Request: ULONG,
    ParameterLength: PULONG,
) -> BOOLEAN {
    let mut Index: ULONG = 0;
    while Index < RTL_NUMBER_OF!(UcxUserRequestSizes) {
        if UcxUserRequestSizes[Index as usize].Request == Request {
            *ParameterLength = UcxUserRequestSizes[Index as usize].ParameterLength;
            return TRUE;
        }
        Index += 1;
    }

    return FALSE;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxRunUserRequest(User: &mut UcxUserRequest, Fdo: WDFDEVICE, Controller: *mut UcxController) {
    match (*User.Header()).UsbUserRequest {
        USBUSER_GET_CONTROLLER_INFO_0 => {
            UcxUserGetControllerInfo(User, Controller);
        }

        USBUSER_GET_CONTROLLER_DRIVER_KEY => {
            UcxUserGetDriverKeyName(User, Fdo);
        }

        USBUSER_PASS_THRU => {
            UcxUserPassThru(User);
        }

        USBUSER_GET_POWER_STATE_MAP => {
            UcxUserGetPowerStateMap(User, Controller);
        }

        USBUSER_GET_BANDWIDTH_INFORMATION => {
            UcxUserGetBandwidthInformation(User);
        }

        USBUSER_GET_BUS_STATISTICS_0 => {
            UcxUserGetBusStatistics(User, Controller);
        }

        USBUSER_GET_ROOTHUB_SYMBOLIC_NAME => {
            UcxUserGetRootHubName(User, (*Controller).m_RootHub);
        }

        USBUSER_GET_USB_DRIVER_VERSION => {
            UcxUserGetDriverVersion(User);
        }

        // Accepted and ignored
        USBUSER_USB_REFRESH_HCT_REG => {
        }

        // Unlike the other test operations
        USBUSER_OP_SEND_ONE_PACKET => {
            DPRINT1!("USBUSER send one packet is not supported\n");
            User.SetStatus(UsbUserInvalidHeaderParameter);
        }

        USBUSER_OP_RAW_RESET_PORT | USBUSER_SET_ROOTPORT_FEATURE | USBUSER_CLEAR_ROOTPORT_FEATURE | USBUSER_GET_ROOTPORT_STATUS => {
            DPRINT1!("USBUSER test request 0x%lx is disabled\n", (*User.Header()).UsbUserRequest);
            User.SetStatus(UsbUserFeatureDisabled);
        }

        _ => {
            // Only consumed by the assert, so it is unused in free builds
            let mut ParameterLength: ULONG = 0;

            DPRINT1!(
                "Unknown USBUSER request 0x%lx\n",
                (*User.Header()).UsbUserRequest
            );
            NT_ASSERT!(
                UcxLookupUserRequestSize((*User.Header()).UsbUserRequest, &mut ParameterLength)
                    == 0
            );
            UNREFERENCED_PARAMETER!(ParameterLength);
            User.SetStatus(UsbUserInvalidRequestCode);
        }
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxRunUserRequest(User: &mut UcxUserRequest, Fdo: WDFDEVICE, Controller: *mut UcxController) {
    match (*User.Header()).UsbUserRequest {
        USBUSER_GET_CONTROLLER_INFO_0 => {
            UcxUserGetControllerInfo(User, Controller);
        }

        USBUSER_GET_CONTROLLER_DRIVER_KEY => {
            UcxUserGetDriverKeyName(User, Fdo);
        }

        USBUSER_PASS_THRU => {
            UcxUserPassThru(User);
        }

        USBUSER_GET_POWER_STATE_MAP => {
            UcxUserGetPowerStateMap(User, Controller);
        }

        USBUSER_GET_BANDWIDTH_INFORMATION => {
            UcxUserGetBandwidthInformation(User);
        }

        USBUSER_GET_BUS_STATISTICS_0 => {
            UcxUserGetBusStatistics(User, Controller);
        }

        USBUSER_GET_ROOTHUB_SYMBOLIC_NAME => {
            UcxUserGetRootHubName(User, (*Controller).m_RootHub);
        }

        USBUSER_GET_USB_DRIVER_VERSION => {
            UcxUserGetDriverVersion(User);
        }

        // Accepted and ignored
        USBUSER_USB_REFRESH_HCT_REG => {
        }

        // Unlike the other test operations
        USBUSER_OP_SEND_ONE_PACKET => {
            DPRINT1!("USBUSER send one packet is not supported\n");
            User.SetStatus(UsbUserInvalidHeaderParameter);
        }

        USBUSER_OP_RAW_RESET_PORT | USBUSER_SET_ROOTPORT_FEATURE | USBUSER_CLEAR_ROOTPORT_FEATURE | USBUSER_GET_ROOTPORT_STATUS => {
            DPRINT1!("USBUSER test request 0x%lx is disabled\n", (*User.Header()).UsbUserRequest);
            User.SetStatus(UsbUserFeatureDisabled);
        }

        _ => {
            // Only consumed by the assert, so it is unused in free builds
            let mut ParameterLength: ULONG = 0;

            DPRINT1!(
                "Unknown USBUSER request 0x%lx\n",
                (*User.Header()).UsbUserRequest
            );
            NT_ASSERT!(
                UcxLookupUserRequestSize((*User.Header()).UsbUserRequest, &mut ParameterLength)
                    == 0
            );
            UNREFERENCED_PARAMETER!(ParameterLength);
            User.SetStatus(UsbUserInvalidRequestCode);
        }
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxHandleUserRequest(Fdo: WDFDEVICE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize) {
    let mut Controller: *mut UcxController = UcxController::FromFdo(Fdo);
    let mut Header: PUSBUSER_REQUEST_HEADER = core::ptr::null_mut();
    let mut ParameterLength: ULONG = 0;
    let mut Information: ULONG_PTR = 0;

    if InputBufferLength != OutputBufferLength {
        DPRINT1!("USBUSER IOCTL input length %Iu differs from output length %Iu\n", InputBufferLength, OutputBufferLength);
        WdfRequestCompleteWithInformation(Request, STATUS_INVALID_PARAMETER, 0);
        return;
    }

    if !NT_SUCCESS!(WdfRequestRetrieveOutputBuffer(Request, (UCX_USER_HEADER_SIZE) as _, core::ptr::addr_of_mut!(Header) as *mut PVOID, core::ptr::null_mut())) {
        DPRINT1!("USBUSER IOCTL buffer of %Iu bytes is too small\n", OutputBufferLength);
        WdfRequestCompleteWithInformation(Request, STATUS_BUFFER_TOO_SMALL, 0);
        return;
    }

    let mut User: UcxUserRequest = UcxUserRequest__make_0(Header, OutputBufferLength as ULONG);

    /* The request itself succeeds from here; problems go into the header */
    (*Header).UsbUserStatusCode = UsbUserSuccess;
    (*Header).ActualBufferLength = UCX_USER_HEADER_SIZE;

    if (*Header).RequestBufferLength != OutputBufferLength as ULONG {
        DPRINT1!("USBUSER header length %lu differs from buffer length %Iu\n",
                (*Header).RequestBufferLength, OutputBufferLength);
        User.SetStatus(UsbUserInvalidHeaderParameter);
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, UCX_USER_HEADER_SIZE);
        return;
    }

    /* A short parameter block reports the needed size but returns only the header */
    if UcxLookupUserRequestSize((*Header).UsbUserRequest, core::ptr::addr_of_mut!(ParameterLength)) != 0
        && User.CheckParameterLength(ParameterLength) == 0 {
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, UCX_USER_HEADER_SIZE);
        return;
    }

    UcxRunUserRequest(&mut User, Fdo, Controller);

    Information = min((*Header).RequestBufferLength as ULONG_PTR, (*Header).ActualBufferLength as ULONG_PTR);
    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, Information);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxHandleUserRequest(Fdo: WDFDEVICE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize) {
    let mut Controller: *mut UcxController = UcxController::FromFdo(Fdo);
    let mut Header: PUSBUSER_REQUEST_HEADER = core::ptr::null_mut();
    let mut ParameterLength: ULONG = 0;
    let mut Information: ULONG_PTR = 0;

    if InputBufferLength != OutputBufferLength {
        DPRINT1!("USBUSER IOCTL input length %Iu differs from output length %Iu\n", InputBufferLength, OutputBufferLength);
        WdfRequestCompleteWithInformation(Request, STATUS_INVALID_PARAMETER, 0);
        return;
    }

    if !NT_SUCCESS!(WdfRequestRetrieveOutputBuffer(Request, (UCX_USER_HEADER_SIZE as _), core::ptr::addr_of_mut!(Header) as *mut PVOID, core::ptr::null_mut())) {
        DPRINT1!("USBUSER IOCTL buffer of %Iu bytes is too small\n", OutputBufferLength);
        WdfRequestCompleteWithInformation(Request, STATUS_BUFFER_TOO_SMALL, 0);
        return;
    }

    let mut User: UcxUserRequest = UcxUserRequest__make_0(Header, OutputBufferLength as ULONG);

    /* The request itself succeeds from here; problems go into the header */
    (*Header).UsbUserStatusCode = UsbUserSuccess;
    (*Header).ActualBufferLength = UCX_USER_HEADER_SIZE;

    if (*Header).RequestBufferLength != OutputBufferLength as ULONG {
        DPRINT1!("USBUSER header length %lu differs from buffer length %Iu\n",
                (*Header).RequestBufferLength, OutputBufferLength);
        User.SetStatus(UsbUserInvalidHeaderParameter);
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (UCX_USER_HEADER_SIZE as _));
        return;
    }

    /* A short parameter block reports the needed size but returns only the header */
    if UcxLookupUserRequestSize((*Header).UsbUserRequest, core::ptr::addr_of_mut!(ParameterLength)) != 0
        && User.CheckParameterLength(ParameterLength) == 0 {
        WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (UCX_USER_HEADER_SIZE as _));
        return;
    }

    UcxRunUserRequest(&mut User, Fdo, Controller);

    Information = min((*Header).RequestBufferLength as ULONG_PTR, (*Header).ActualBufferLength as ULONG_PTR);
    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, Information);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxHandleLegacyName(
    Fdo: WDFDEVICE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let Controller: *mut UcxController = UcxController::FromFdo(Fdo);
    let mut Block: PUSBUSER_REQUEST_HEADER = core::ptr::null_mut();
    let mut Name: PUSB_UNICODE_NAME = core::ptr::null_mut();
    let mut Output: PUSB_ROOT_HUB_NAME = core::ptr::null_mut();
    let mut Size: ULONG = UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN;
    let mut Attempt: ULONG;
    let mut ActualLength: ULONG;
    let mut Fits: BOOLEAN;

    PAGED_CODE!();

    if OutputBufferLength < core::mem::size_of::<USB_ROOT_HUB_NAME>()
        || !NT_SUCCESS!(WdfRequestRetrieveOutputBuffer(
            Request,
            OutputBufferLength,
            core::ptr::addr_of_mut!(Output) as *mut PVOID,
            core::ptr::null_mut(),
        ))
    {
        DPRINT1!(
            "Name IOCTL 0x%lx buffer of %Iu bytes is too small\n",
            IoControlCode,
            OutputBufferLength
        );
        WdfRequestCompleteWithInformation(Request, STATUS_BUFFER_TOO_SMALL, 0);
        return;
    }

    Attempt = 0;
    while Attempt < UCX_LEGACY_NAME_ATTEMPTS {
        Block = ExAllocatePoolZero(PagedPool, Size, UCX_POOL_TAG)
            as PUSBUSER_REQUEST_HEADER;
        if Block.is_null() {
            DPRINT1!(
                "Name IOCTL 0x%lx could not allocate %lu bytes\n",
                IoControlCode,
                Size
            );
            WdfRequestCompleteWithInformation(Request, STATUS_INSUFFICIENT_RESOURCES, 0);
            return;
        }

        (*Block).RequestBufferLength = Size;

        let mut User: UcxUserRequest = UcxUserRequest__make_0(Block, Size);

        if IoControlCode == IOCTL_GET_HCD_DRIVERKEY_NAME {
            (*Block).UsbUserRequest = USBUSER_GET_CONTROLLER_DRIVER_KEY;
            UcxUserGetDriverKeyName(&mut User, Fdo);
        } else {
            (*Block).UsbUserRequest = USBUSER_GET_ROOTHUB_SYMBOLIC_NAME;
            UcxUserGetRootHubName(&mut User, (*Controller).m_RootHub);
        }

        if (*Block).UsbUserStatusCode != UsbUserBufferTooSmall {
            break;
        }

        Size = (*Block).ActualBufferLength;
        ExFreePoolWithTag((Block).cast(), UCX_POOL_TAG);
        Block = core::ptr::null_mut();

        Attempt += 1;
    }

    if Block.is_null() || (*Block).UsbUserStatusCode != UsbUserSuccess {
        DPRINT1!(
            "Name IOCTL 0x%lx failed, USBUSER status %d\n",
            IoControlCode,
            if !Block.is_null() {
                (*Block).UsbUserStatusCode as INT
            } else {
                -1
            }
        );

        if !Block.is_null() {
            ExFreePoolWithTag((Block).cast(), UCX_POOL_TAG);
        }

        WdfRequestCompleteWithInformation(Request, STATUS_UNSUCCESSFUL, 0);
        return;
    }

    Name = Block.add(1 as usize) as PUSB_UNICODE_NAME;

    /* An overflowing length never fits */
    if ((*Name).Length as ULONG)
        > MAXULONG - (FIELD_OFFSET!(USB_ROOT_HUB_NAME, RootHubName) as u32)
    {
        ActualLength = MAXULONG;
        Fits = FALSE;
    } else {
        ActualLength = (*Name).Length as ULONG
            + (FIELD_OFFSET!(USB_ROOT_HUB_NAME, RootHubName) as u32);
        Fits = (OutputBufferLength >= ActualLength as usize) as BOOLEAN;
    }

    (*Output).ActualLength = ActualLength;

    if Fits != 0 {
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Output).RootHubName).cast() as PVOID,
            core::ptr::addr_of!((*Name).String) as PVOID,
            (*Name).Length as usize,
        );
    } else {
        DPRINT!(
            "Name IOCTL 0x%lx needs %lu bytes, got %Iu\n",
            IoControlCode,
            ActualLength,
            OutputBufferLength
        );
        (*core::ptr::addr_of_mut!((*Output).RootHubName).cast::<WCHAR>()) = UNICODE_NULL;
        ActualLength = core::mem::size_of::<USB_ROOT_HUB_NAME>() as ULONG;
    }

    ExFreePoolWithTag((Block).cast(), UCX_POOL_TAG);
    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (ActualLength as usize) as _);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxHandleLegacyName(
    Fdo: WDFDEVICE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    IoControlCode: ULONG,
) {
    let Controller: *mut UcxController = UcxController::FromFdo(Fdo);
    let mut Block: PUSBUSER_REQUEST_HEADER = core::ptr::null_mut();
    let mut Name: PUSB_UNICODE_NAME = core::ptr::null_mut();
    let mut Output: PUSB_ROOT_HUB_NAME = core::ptr::null_mut();
    let mut Size: ULONG = UCX_USER_HEADER_SIZE + UCX_USER_NAME_MIN;
    let mut Attempt: ULONG;
    let mut ActualLength: ULONG;
    let mut Fits: BOOLEAN;

    PAGED_CODE!();

    if OutputBufferLength < core::mem::size_of::<USB_ROOT_HUB_NAME>()
        || !NT_SUCCESS!(WdfRequestRetrieveOutputBuffer(
            Request,
            OutputBufferLength,
            core::ptr::addr_of_mut!(Output) as *mut PVOID,
            core::ptr::null_mut(),
        ))
    {
        DPRINT1!(
            "Name IOCTL 0x%lx buffer of %Iu bytes is too small\n",
            IoControlCode,
            OutputBufferLength
        );
        WdfRequestCompleteWithInformation(Request, STATUS_BUFFER_TOO_SMALL, 0);
        return;
    }

    Attempt = 0;
    while Attempt < UCX_LEGACY_NAME_ATTEMPTS {
        Block = ExAllocatePoolZero(PagedPool, (Size) as _, UCX_POOL_TAG)
            as PUSBUSER_REQUEST_HEADER;
        if Block.is_null() {
            DPRINT1!(
                "Name IOCTL 0x%lx could not allocate %lu bytes\n",
                IoControlCode,
                Size
            );
            WdfRequestCompleteWithInformation(Request, STATUS_INSUFFICIENT_RESOURCES, 0);
            return;
        }

        (*Block).RequestBufferLength = Size;

        let mut User: UcxUserRequest = UcxUserRequest__make_0(Block, Size);

        if IoControlCode == IOCTL_GET_HCD_DRIVERKEY_NAME {
            (*Block).UsbUserRequest = USBUSER_GET_CONTROLLER_DRIVER_KEY;
            UcxUserGetDriverKeyName(&mut User, Fdo);
        } else {
            (*Block).UsbUserRequest = USBUSER_GET_ROOTHUB_SYMBOLIC_NAME;
            UcxUserGetRootHubName(&mut User, (*Controller).m_RootHub);
        }

        if (*Block).UsbUserStatusCode != UsbUserBufferTooSmall {
            break;
        }

        Size = (*Block).ActualBufferLength;
        ExFreePoolWithTag((Block).cast(), UCX_POOL_TAG);
        Block = core::ptr::null_mut();

        Attempt += 1;
    }

    if Block.is_null() || (*Block).UsbUserStatusCode != UsbUserSuccess {
        DPRINT1!(
            "Name IOCTL 0x%lx failed, USBUSER status %d\n",
            IoControlCode,
            if !Block.is_null() {
                (*Block).UsbUserStatusCode as INT
            } else {
                -1
            }
        );

        if !Block.is_null() {
            ExFreePoolWithTag((Block).cast(), UCX_POOL_TAG);
        }

        WdfRequestCompleteWithInformation(Request, STATUS_UNSUCCESSFUL, 0);
        return;
    }

    Name = Block.add(1 as usize) as PUSB_UNICODE_NAME;

    /* An overflowing length never fits */
    if ((*Name).Length as ULONG)
        > MAXULONG - (FIELD_OFFSET!(USB_ROOT_HUB_NAME, RootHubName) as u32)
    {
        ActualLength = MAXULONG;
        Fits = FALSE;
    } else {
        ActualLength = (*Name).Length as ULONG
            + (FIELD_OFFSET!(USB_ROOT_HUB_NAME, RootHubName) as u32);
        Fits = (OutputBufferLength >= ActualLength as usize) as BOOLEAN;
    }

    (*Output).ActualLength = ActualLength;

    if Fits != 0 {
        RtlCopyMemory!(
            core::ptr::addr_of_mut!((*Output).RootHubName).cast() as PVOID,
            core::ptr::addr_of!((*Name).String) as PVOID,
            (*Name).Length as usize,
        );
    } else {
        DPRINT!(
            "Name IOCTL 0x%lx needs %lu bytes, got %Iu\n",
            IoControlCode,
            ActualLength,
            OutputBufferLength
        );
        (*core::ptr::addr_of_mut!((*Output).RootHubName).cast::<WCHAR>()) = UNICODE_NULL;
        ActualLength = core::mem::size_of::<USB_ROOT_HUB_NAME>() as ULONG;
    }

    ExFreePoolWithTag((Block).cast(), UCX_POOL_TAG);
    WdfRequestCompleteWithInformation(Request, STATUS_SUCCESS, (ActualLength as usize) as _);
}
#[no_mangle]
pub unsafe extern "system" fn UcxDispatchUserIoctl(
    Fdo: WDFDEVICE,
    Request: WDFREQUEST,
    OutputBufferLength: usize,
    InputBufferLength: usize,
    IoControlCode: u32,
) -> u8 {
    match IoControlCode {
        IOCTL_USB_DIAGNOSTIC_MODE_ON | IOCTL_USB_DIAGNOSTIC_MODE_OFF => {
            WdfRequestComplete(Request, STATUS_SUCCESS);
            return TRUE;
        }

        IOCTL_USB_GET_ROOT_HUB_NAME | IOCTL_GET_HCD_DRIVERKEY_NAME => {
            UcxHandleLegacyName(Fdo, Request, OutputBufferLength, IoControlCode);
            return TRUE;
        }

        IOCTL_USB_USER_REQUEST => {
            UcxHandleUserRequest(Fdo, Request, OutputBufferLength, InputBufferLength);
            return TRUE;
        }

        _ => {
            return FALSE;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtWmiNodeInfoQueryInstance(
    WmiInstance: WDFWMIINSTANCE,
    OutBufferSize: ULONG,
    OutBuffer: PVOID,
    BufferUsed: PULONG,
) -> NTSTATUS {
    let Controller: *mut UcxController = UcxController::FromFdo(WdfWmiInstanceGetDevice(WmiInstance));
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*Controller).m_Config.PciDeviceInfo);
    let Node: PUSB_DEVICE_NODE_INFO = OutBuffer as PUSB_DEVICE_NODE_INFO;
    let RootHub: *mut UcxRootHub = (*Controller).m_RootHub;

    *BufferUsed = core::mem::size_of::<USB_DEVICE_NODE_INFO>() as ULONG;

    if OutBufferSize < core::mem::size_of::<USB_DEVICE_NODE_INFO>() as ULONG
    {
        DPRINT1!("WMI node info buffer of %lu bytes is too small\n", OutBufferSize);
        return STATUS_BUFFER_TOO_SMALL;
    }

    RtlZeroMemory!(OutBuffer, OutBufferSize as usize);

    (*Node).Sig = USB_NODE_INFO_SIG;
    (*Node).LengthInBytes = core::mem::size_of::<USB_DEVICE_NODE_INFO>() as _;
    RtlStringCbCopyA(
        (core::ptr::addr_of_mut!((*Node).DeviceDescription) as PSTR).cast(),
        core::mem::size_of_val(&{ (*Node).DeviceDescription }) as usize, // packed: measure a copy
        (core::ptr::addr_of!((*Controller).m_Config.DeviceDescription) as PCSTR).cast(),
    );

    (*Node).NodeType = UsbController;
    (*Node).BusAddress.PciBusNumber = (*Pci).BusNumber;
    (*Node).BusAddress.PciDeviceNumber = (*Pci).DeviceNumber;
    (*Node).BusAddress.PciFunctionNumber = (*Pci).FunctionNumber;

    (*Node).__bindgen_anon_1.ControllerDeviceInfo.PciVendorId = (*Pci).VendorId;
    (*Node).__bindgen_anon_1.ControllerDeviceInfo.PciDeviceId = (*Pci).DeviceId;
    (*Node).__bindgen_anon_1.ControllerDeviceInfo.PciRevision = ((*Pci).RevisionId) as _;
    (*Node).__bindgen_anon_1.ControllerDeviceInfo.NumberOfRootPorts = ((*RootHub).m_NumberOf20Ports + (*RootHub).m_NumberOf30Ports) as _;
    (*Node).__bindgen_anon_1.ControllerDeviceInfo.HcFeatureFlags = USB_HC_FEATURE_FLAG_SEL_SUSPEND;

    return STATUS_SUCCESS;
}

impl UcxUserRequest {
    pub unsafe fn __ctor_0(&mut self, Header: PUSBUSER_REQUEST_HEADER, BufferLength: ULONG) {
        let this_: *mut Self = self;
        (*this_).m_Header = Header;
        (*this_).m_BufferLength = BufferLength;
        {
        }
    }
    /// userreq.cpp's `template <typename T> T* Payload() const`: the payload sits right after
    /// the request header. A member function template, which cppapp does not instantiate;
    /// every caller already writes `User.Payload::<T>()`, so it is one generic method.
    pub unsafe fn Payload<T>(&mut self) -> *mut T {
        self.m_Header.add(1) as *mut T
    }
    pub unsafe fn Header(&mut self) -> PUSBUSER_REQUEST_HEADER {
        let this_: *mut Self = self;
        (*this_).m_Header
    }
    pub unsafe fn NameSpace(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return (*this_).m_BufferLength - UCX_USER_HEADER_SIZE;
    }
    pub unsafe fn SetStatus(&mut self, Status: USB_USER_ERROR_CODE) {
        let this_: *mut Self = self;
        (*(*this_).m_Header).UsbUserStatusCode = Status;
    }
    pub unsafe fn CheckParameterLength(&mut self, ParameterLength: ULONG) -> BOOLEAN {
        let this_: *mut Self = self;
        (*(*this_).m_Header).ActualBufferLength = UCX_USER_HEADER_SIZE + ParameterLength;

        if (*(*this_).m_Header).ActualBufferLength > (*(*this_).m_Header).RequestBufferLength {
            DPRINT1!("USBUSER request 0x%lx needs %lu bytes, got %lu\n",
                    (*(*this_).m_Header).UsbUserRequest, (*(*this_).m_Header).ActualBufferLength, (*(*this_).m_Header).RequestBufferLength);
            (*this_).SetStatus(UsbUserBufferTooSmall);
            return FALSE;
        }

        return TRUE;
    }
}

impl UcxUserRequestSize {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
