//! The `FORCEINLINE` initializers and helper macros of the WDF headers that are NOT table
//! dispatches, so gen_kmdf_dispatch.py does not emit them -- each a faithful port of its body
//! in vendor/wdf/include/kmdf/1.17. A translated KMDF driver calls them by their C names.
//! (cdrom hand-wrote its own in ddk_shims.rs before these existed; its explicit imports
//! outrank this glob.)
#![allow(non_snake_case)]

use crate::dispatch::{
    WdfDeviceResumeIdleActual, WdfDeviceStopIdleActual, WdfObjectDereferenceActual,
    WdfObjectReferenceActual,
};
use crate::enum_consts::*;
use crate::types::*;
use ntkrnl_sys::ddk::*;

/// Zero `*p` and set its `Size` -- the opening two lines of every `*_INIT` below.
macro_rules! zero_sized {
    ($p:expr, $t:ty) => {{
        core::ptr::write_bytes($p, 0, 1);
        (*$p).Size = core::mem::size_of::<$t>() as ULONG;
    }};
}

/// `WDF_QUERY_INTERFACE_CONFIG_INIT` (wdfqueryinterface.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_QUERY_INTERFACE_CONFIG_INIT(
    InterfaceConfig: PWDF_QUERY_INTERFACE_CONFIG,
    Interface: PINTERFACE,
    InterfaceType: *const GUID,
    EvtDeviceProcessQueryInterfaceRequest: PFN_WDF_DEVICE_PROCESS_QUERY_INTERFACE_REQUEST,
) {
    core::ptr::write_bytes(InterfaceConfig, 0, 1);
    (*InterfaceConfig).Size = core::mem::size_of::<WDF_QUERY_INTERFACE_CONFIG>() as _;
    (*InterfaceConfig).Interface = Interface;
    (*InterfaceConfig).InterfaceType = InterfaceType;
    (*InterfaceConfig).EvtDeviceProcessQueryInterfaceRequest =
        EvtDeviceProcessQueryInterfaceRequest;
}

/// `WDF_DEVICE_PROPERTY_DATA_INIT` (wdfdevice.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_DEVICE_PROPERTY_DATA_INIT(
    PropertyData: PWDF_DEVICE_PROPERTY_DATA,
    PropertyKey: *const ntkrnl_sys::ddk::DEVPROPKEY,
) {
    core::ptr::write_bytes(PropertyData, 0, 1);
    (*PropertyData).Size = core::mem::size_of::<WDF_DEVICE_PROPERTY_DATA>() as _;
    (*PropertyData).PropertyKey = PropertyKey;
}

/// `WdfObjectReferenceWithTag(Handle, Tag)` -> `WdfObjectReferenceActual(Handle, Tag,
/// __LINE__, __FILE__)` (wdfobject.h macro). Line/file are leak-tracking diagnostics only.
#[inline]
pub unsafe fn WdfObjectReferenceWithTag(Handle: WDFOBJECT, Tag: PVOID) {
    WdfObjectReferenceActual(Handle, Tag, 0, core::ptr::null_mut());
}

/// `WdfObjectDereferenceWithTag(Handle, Tag)`, as above.
#[inline]
pub unsafe fn WdfObjectDereferenceWithTag(Handle: WDFOBJECT, Tag: PVOID) {
    WdfObjectDereferenceActual(Handle, Tag, 0, core::ptr::null_mut());
}

/// `WdfDeviceStopIdle(Device, WaitForD0)` -> `WdfDeviceStopIdleWithTag(.., NULL)` ->
/// `WdfDeviceStopIdleActual(.., Tag, __LINE__, __FILE__)` (wdfdevice.h macros).
#[inline]
pub unsafe fn WdfDeviceStopIdle(Device: WDFDEVICE, WaitForD0: BOOLEAN) -> NTSTATUS {
    WdfDeviceStopIdleActual(Device, WaitForD0, core::ptr::null_mut(), 0, core::ptr::null_mut())
}

#[inline]
pub unsafe fn WdfDeviceStopIdleWithTag(Device: WDFDEVICE, WaitForD0: BOOLEAN, Tag: PVOID) -> NTSTATUS {
    WdfDeviceStopIdleActual(Device, WaitForD0, Tag, 0, core::ptr::null_mut())
}

/// `WdfDeviceResumeIdle(Device)` -> `WdfDeviceResumeIdleActual(.., NULL, __LINE__, __FILE__)`.
#[inline]
pub unsafe fn WdfDeviceResumeIdle(Device: WDFDEVICE) {
    WdfDeviceResumeIdleActual(Device, core::ptr::null_mut(), 0, core::ptr::null_mut())
}

#[inline]
pub unsafe fn WdfDeviceResumeIdleWithTag(Device: WDFDEVICE, Tag: PVOID) {
    WdfDeviceResumeIdleActual(Device, Tag, 0, core::ptr::null_mut())
}

/// wdfdevice.h `WDF_DEVICE_PNP_CAPABILITIES_INIT`.
#[inline]
pub unsafe fn WDF_DEVICE_PNP_CAPABILITIES_INIT(Caps: PWDF_DEVICE_PNP_CAPABILITIES) {
    zero_sized!(Caps, WDF_DEVICE_PNP_CAPABILITIES);
    (*Caps).LockSupported = WdfUseDefault;
    (*Caps).EjectSupported = WdfUseDefault;
    (*Caps).Removable = WdfUseDefault;
    (*Caps).DockDevice = WdfUseDefault;
    (*Caps).UniqueID = WdfUseDefault;
    (*Caps).SilentInstall = WdfUseDefault;
    (*Caps).SurpriseRemovalOK = WdfUseDefault;
    (*Caps).HardwareDisabled = WdfUseDefault;
    (*Caps).NoDisplayInUI = WdfUseDefault;
    (*Caps).Address = -1i32 as ULONG;
    (*Caps).UINumber = -1i32 as ULONG;
}

/// wdfdevice.h `WDF_DEVICE_POWER_CAPABILITIES_INIT`.
#[inline]
pub unsafe fn WDF_DEVICE_POWER_CAPABILITIES_INIT(Caps: PWDF_DEVICE_POWER_CAPABILITIES) {
    zero_sized!(Caps, WDF_DEVICE_POWER_CAPABILITIES);
    (*Caps).DeviceD1 = WdfUseDefault;
    (*Caps).DeviceD2 = WdfUseDefault;
    (*Caps).WakeFromD0 = WdfUseDefault;
    (*Caps).WakeFromD1 = WdfUseDefault;
    (*Caps).WakeFromD2 = WdfUseDefault;
    (*Caps).WakeFromD3 = WdfUseDefault;
    for s in (*Caps).DeviceState.iter_mut() {
        *s = _DEVICE_POWER_STATE_PowerDeviceMaximum;
    }
    (*Caps).DeviceWake = _DEVICE_POWER_STATE_PowerDeviceMaximum;
    (*Caps).SystemWake = _SYSTEM_POWER_STATE_PowerSystemMaximum;
    (*Caps).D1Latency = -1i32 as ULONG;
    (*Caps).D2Latency = -1i32 as ULONG;
    (*Caps).D3Latency = -1i32 as ULONG;
    (*Caps).IdealDxStateForSx = _DEVICE_POWER_STATE_PowerDeviceMaximum;
}

/// wdfio.h `WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_DEFAULT_INIT`.
#[inline]
pub unsafe fn WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_DEFAULT_INIT(
    Policy: PWDF_IO_QUEUE_FORWARD_PROGRESS_POLICY,
    TotalForwardProgressRequests: ULONG,
) {
    zero_sized!(Policy, WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY);
    (*Policy).TotalForwardProgressRequests = TotalForwardProgressRequests;
    (*Policy).ForwardProgressReservedPolicy =
        WdfIoForwardProgressReservedPolicyAlwaysUseReservedRequest;
}

/// wdfio.h `WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_EXAMINE_INIT`.
#[inline]
pub unsafe fn WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY_EXAMINE_INIT(
    Policy: PWDF_IO_QUEUE_FORWARD_PROGRESS_POLICY,
    TotalForwardProgressRequests: ULONG,
    EvtIoWdmIrpForForwardProgress: PFN_WDF_IO_WDM_IRP_FOR_FORWARD_PROGRESS,
) {
    zero_sized!(Policy, WDF_IO_QUEUE_FORWARD_PROGRESS_POLICY);
    (*Policy).TotalForwardProgressRequests = TotalForwardProgressRequests;
    (*Policy).ForwardProgressReservedPolicy = WdfIoForwardProgressReservedPolicyUseExamine;
    (*Policy).ForwardProgressReservePolicySettings.Policy.ExaminePolicy.EvtIoWdmIrpForForwardProgress =
        EvtIoWdmIrpForForwardProgress;
}

/// wdfpdo.h `WDF_PDO_EVENT_CALLBACKS_INIT`.
#[inline]
pub unsafe fn WDF_PDO_EVENT_CALLBACKS_INIT(Callbacks: PWDF_PDO_EVENT_CALLBACKS) {
    zero_sized!(Callbacks, WDF_PDO_EVENT_CALLBACKS);
}

/// wdfrequest.h `WDF_REQUEST_FORWARD_OPTIONS_INIT`.
#[inline]
pub unsafe fn WDF_REQUEST_FORWARD_OPTIONS_INIT(ForwardOptions: PWDF_REQUEST_FORWARD_OPTIONS) {
    zero_sized!(ForwardOptions, WDF_REQUEST_FORWARD_OPTIONS);
    (*ForwardOptions).Flags |= WDF_REQUEST_FORWARD_OPTION_SEND_AND_FORGET as ULONG;
}

/// wdfrequest.h `WDF_REQUEST_REUSE_PARAMS_SET_NEW_IRP`.
#[inline]
pub unsafe fn WDF_REQUEST_REUSE_PARAMS_SET_NEW_IRP(Params: PWDF_REQUEST_REUSE_PARAMS, NewIrp: PIRP) {
    (*Params).Flags |= WDF_REQUEST_REUSE_SET_NEW_IRP as ULONG;
    (*Params).NewIrp = NewIrp;
}

/// wdfwmi.h `WDF_WMI_INSTANCE_CONFIG_INIT_PROVIDER_CONFIG`.
#[inline]
pub unsafe fn WDF_WMI_INSTANCE_CONFIG_INIT_PROVIDER_CONFIG(
    Config: PWDF_WMI_INSTANCE_CONFIG,
    ProviderConfig: PWDF_WMI_PROVIDER_CONFIG,
) {
    zero_sized!(Config, WDF_WMI_INSTANCE_CONFIG);
    (*Config).ProviderConfig = ProviderConfig;
}

/// wdfwmi.h `WDF_WMI_PROVIDER_CONFIG_INIT`.
#[inline]
pub unsafe fn WDF_WMI_PROVIDER_CONFIG_INIT(Config: PWDF_WMI_PROVIDER_CONFIG, Guid: *const GUID) {
    zero_sized!(Config, WDF_WMI_PROVIDER_CONFIG);
    core::ptr::copy_nonoverlapping(Guid, core::ptr::addr_of_mut!((*Config).Guid), 1);
}

// The rest of the common `*_INIT`s. ucx01000 was the first KMDF driver after cdrom to need
// them; cdrom's ddk_shims.rs copies were never linkable from another binary (they are its own
// `#[no_mangle]` bodies), and copying their declarations failed ucx01000's link on all eight.

/// `WDF_DRIVER_CONFIG_INIT` (wdfdriver.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_DRIVER_CONFIG_INIT(
    Config: PWDF_DRIVER_CONFIG,
    EvtDriverDeviceAdd: PFN_WDF_DRIVER_DEVICE_ADD,
) {
    zero_sized!(Config, WDF_DRIVER_CONFIG);
    (*Config).EvtDriverDeviceAdd = EvtDriverDeviceAdd;
}

/// `WDF_PNPPOWER_EVENT_CALLBACKS_INIT` (wdfdevice.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_PNPPOWER_EVENT_CALLBACKS_INIT(Callbacks: PWDF_PNPPOWER_EVENT_CALLBACKS) {
    zero_sized!(Callbacks, WDF_PNPPOWER_EVENT_CALLBACKS);
}

/// `WDF_IO_QUEUE_CONFIG_INIT` (wdfio.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_IO_QUEUE_CONFIG_INIT(
    Config: PWDF_IO_QUEUE_CONFIG,
    DispatchType: WDF_IO_QUEUE_DISPATCH_TYPE,
) {
    zero_sized!(Config, WDF_IO_QUEUE_CONFIG);
    (*Config).PowerManaged = WdfUseDefault;
    (*Config).DispatchType = DispatchType;
    if (*Config).DispatchType == WdfIoQueueDispatchParallel {
        (*Config).Settings.Parallel.as_mut().NumberOfPresentedRequests = ULONG::MAX;
    }
}

/// `WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE` (wdfio.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE(
    Config: PWDF_IO_QUEUE_CONFIG,
    DispatchType: WDF_IO_QUEUE_DISPATCH_TYPE,
) {
    WDF_IO_QUEUE_CONFIG_INIT(Config, DispatchType);
    (*Config).DefaultQueue = 1; // TRUE
}

/// `WDF_REQUEST_PARAMETERS_INIT` (wdfrequest.h FORCEINLINE). Its `Size` is a USHORT.
#[inline]
pub unsafe fn WDF_REQUEST_PARAMETERS_INIT(Parameters: PWDF_REQUEST_PARAMETERS) {
    core::ptr::write_bytes(Parameters, 0, 1);
    (*Parameters).Size = core::mem::size_of::<WDF_REQUEST_PARAMETERS>() as USHORT;
}

/// `WDF_REQUEST_REUSE_PARAMS_INIT` (wdfrequest.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_REQUEST_REUSE_PARAMS_INIT(
    Params: PWDF_REQUEST_REUSE_PARAMS,
    Flags: ULONG,
    Status: NTSTATUS,
) {
    zero_sized!(Params, WDF_REQUEST_REUSE_PARAMS);
    (*Params).Flags = Flags;
    (*Params).Status = Status;
}

/// `WDF_REQUEST_SEND_OPTIONS_INIT` (wdfrequest.h FORCEINLINE).
#[inline]
pub unsafe fn WDF_REQUEST_SEND_OPTIONS_INIT(Options: PWDF_REQUEST_SEND_OPTIONS, Flags: ULONG) {
    zero_sized!(Options, WDF_REQUEST_SEND_OPTIONS);
    (*Options).Flags = Flags;
}
