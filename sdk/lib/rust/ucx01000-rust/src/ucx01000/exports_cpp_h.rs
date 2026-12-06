use crate::ucx01000::userreq_cpp_h::UcxDispatchUserIoctl;
use crate::prelude::*;
use ntkrnl_sys::ddk::{PUNICODE_STRING};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[no_mangle]
pub static mut UcxExportTable: [PFN_UCXFUNC; 24] = [None; 24];
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiIoDeviceControl(DriverGlobals: PUCX_DRIVER_GLOBALS, Device: WDFDEVICE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: u32) -> u8 {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxDispatchUserIoctl(Device, Request, OutputBufferLength, InputBufferLength, IoControlCode);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiIoDeviceControl(DriverGlobals: PUCX_DRIVER_GLOBALS, Device: WDFDEVICE, Request: WDFREQUEST, OutputBufferLength: usize, InputBufferLength: usize, IoControlCode: u32) -> u8 {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxDispatchUserIoctl(Device, Request, OutputBufferLength, InputBufferLength, IoControlCode);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiControllerCreate(DriverGlobals: PUCX_DRIVER_GLOBALS, Device: WDFDEVICE, Config: PUCX_CONTROLLER_CONFIG, Attributes: PWDF_OBJECT_ATTRIBUTES, Controller: *mut UCXCONTROLLER) -> NTSTATUS {
    return UcxController::Create(DriverGlobals, Device, Config, Attributes, Controller);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiControllerCreate(DriverGlobals: PUCX_DRIVER_GLOBALS, Device: WDFDEVICE, Config: PUCX_CONTROLLER_CONFIG, Attributes: PWDF_OBJECT_ATTRIBUTES, Controller: *mut UCXCONTROLLER) -> NTSTATUS {
    return UcxController::Create(DriverGlobals, Device, Config, Attributes, Controller);
}

#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiControllerNeedsReset(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).NeedsReset();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiControllerNeedsReset(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).NeedsReset();
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiControllerResetComplete(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    Controller: UCXCONTROLLER,
    Info: PUCX_CONTROLLER_RESET_COMPLETE_INFO,
) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).ResetComplete(Info);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiControllerResetComplete(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    Controller: UCXCONTROLLER,
    Info: PUCX_CONTROLLER_RESET_COMPLETE_INFO,
) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).ResetComplete(Info);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiControllerSetFailed(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).SetFailed();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiControllerSetFailed(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).SetFailed();
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiRootHubCreate(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER, Config: PUCX_ROOTHUB_CONFIG, Attributes: PWDF_OBJECT_ATTRIBUTES, RootHub: *mut UCXROOTHUB) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxRootHub::Create(Controller, Config, Attributes, RootHub);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiRootHubCreate(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER, Config: PUCX_ROOTHUB_CONFIG, Attributes: PWDF_OBJECT_ATTRIBUTES, RootHub: *mut UCXROOTHUB) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxRootHub::Create(Controller, Config, Attributes, RootHub);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiRootHubPortChanged(DriverGlobals: PUCX_DRIVER_GLOBALS, RootHub: UCXROOTHUB) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxRootHub::FromHandle(RootHub)).PortChanged();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiRootHubPortChanged(DriverGlobals: PUCX_DRIVER_GLOBALS, RootHub: UCXROOTHUB) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxRootHub::FromHandle(RootHub)).PortChanged();
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiUsbDeviceCreate(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    Controller: UCXCONTROLLER,
    Init: *mut PUCXUSBDEVICE_INIT,
    Attributes: PWDF_OBJECT_ATTRIBUTES,
    UsbDevice: *mut UCXUSBDEVICE,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxUsbDevice::Create(Controller, Init, Attributes, UsbDevice);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiUsbDeviceCreate(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    Controller: UCXCONTROLLER,
    Init: *mut PUCXUSBDEVICE_INIT,
    Attributes: PWDF_OBJECT_ATTRIBUTES,
    UsbDevice: *mut UCXUSBDEVICE,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxUsbDevice::Create(Controller, Init, Attributes, UsbDevice);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiUsbDeviceInitSetEventCallbacks(DriverGlobals: PUCX_DRIVER_GLOBALS, Init: PUCXUSBDEVICE_INIT, Callbacks: PUCX_USBDEVICE_EVENT_CALLBACKS) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    UcxUsbDevice::InitSetEventCallbacks(Init, Callbacks);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiUsbDeviceInitSetEventCallbacks(DriverGlobals: PUCX_DRIVER_GLOBALS, Init: PUCXUSBDEVICE_INIT, Callbacks: PUCX_USBDEVICE_EVENT_CALLBACKS) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    UcxUsbDevice::InitSetEventCallbacks(Init, Callbacks);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiUsbDeviceRemoteWakeNotification(DriverGlobals: PUCX_DRIVER_GLOBALS, UsbDevice: UCXUSBDEVICE, Interface: ULONG) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxUsbDevice::FromHandle(UsbDevice)).RemoteWakeNotification(Interface);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiUsbDeviceRemoteWakeNotification(DriverGlobals: PUCX_DRIVER_GLOBALS, UsbDevice: UCXUSBDEVICE, Interface: ULONG) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxUsbDevice::FromHandle(UsbDevice)).RemoteWakeNotification(Interface);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointCreate(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    UsbDevice: UCXUSBDEVICE,
    Init: *mut PUCXENDPOINT_INIT,
    Attributes: PWDF_OBJECT_ATTRIBUTES,
    Endpoint: *mut UCXENDPOINT,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxEndpoint::Create(UsbDevice, Init, Attributes, Endpoint);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointCreate(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    UsbDevice: UCXUSBDEVICE,
    Init: *mut PUCXENDPOINT_INIT,
    Attributes: PWDF_OBJECT_ATTRIBUTES,
    Endpoint: *mut UCXENDPOINT,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxEndpoint::Create(UsbDevice, Init, Attributes, Endpoint);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointGetStaticStreamsReferenced(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT, Tag: PVOID) -> UCXSSTREAMS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return (*UcxEndpoint::FromHandle(Endpoint)).GetStaticStreamsReferenced(Tag);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointGetStaticStreamsReferenced(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT, Tag: PVOID) -> UCXSSTREAMS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return (*UcxEndpoint::FromHandle(Endpoint)).GetStaticStreamsReferenced(Tag);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointNeedToCancelTransfers(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).NeedToCancelTransfers();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointNeedToCancelTransfers(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).NeedToCancelTransfers();
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointInitSetEventCallbacks(DriverGlobals: PUCX_DRIVER_GLOBALS, Init: PUCXENDPOINT_INIT, Callbacks: PUCX_ENDPOINT_EVENT_CALLBACKS) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    UcxEndpoint::InitSetEventCallbacks(Init, Callbacks);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointInitSetEventCallbacks(DriverGlobals: PUCX_DRIVER_GLOBALS, Init: PUCXENDPOINT_INIT, Callbacks: PUCX_ENDPOINT_EVENT_CALLBACKS) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    UcxEndpoint::InitSetEventCallbacks(Init, Callbacks);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiDefaultEndpointInitSetEventCallbacks(DriverGlobals: PUCX_DRIVER_GLOBALS, Init: PUCXENDPOINT_INIT, Callbacks: PUCX_DEFAULT_ENDPOINT_EVENT_CALLBACKS) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    UcxEndpoint::InitSetDefaultEventCallbacks(Init, Callbacks);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiDefaultEndpointInitSetEventCallbacks(DriverGlobals: PUCX_DRIVER_GLOBALS, Init: PUCXENDPOINT_INIT, Callbacks: PUCX_DEFAULT_ENDPOINT_EVENT_CALLBACKS) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    UcxEndpoint::InitSetDefaultEventCallbacks(Init, Callbacks);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointSetWdfIoQueue(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT, Queue: WDFQUEUE) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).SetWdfIoQueue(Queue);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointSetWdfIoQueue(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT, Queue: WDFQUEUE) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).SetWdfIoQueue(Queue);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointPurgeComplete(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).Post(EpEvent_PurgeDone);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointPurgeComplete(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).Post(EpEvent_PurgeDone);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointAbortComplete(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).Post(EpEvent_AbortDone);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointAbortComplete(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxEndpoint::FromHandle(Endpoint)).Post(EpEvent_AbortDone);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiEndpointNoPingResponseError(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*(*UcxEndpoint::FromHandle(Endpoint)).m_Device).m_PendingNoPingResponse = 1;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiEndpointNoPingResponseError(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*(*UcxEndpoint::FromHandle(Endpoint)).m_Device).m_PendingNoPingResponse = 1;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiStaticStreamsSetStreamInfo(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    StaticStreams: UCXSSTREAMS,
    StreamInfo: PSTREAM_INFO,
) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    let this_ = UcxStaticStreams::FromHandle(StaticStreams);
    (*this_).SetStreamInfo(StreamInfo);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiStaticStreamsSetStreamInfo(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    StaticStreams: UCXSSTREAMS,
    StreamInfo: PSTREAM_INFO,
) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    let this_ = UcxStaticStreams::FromHandle(StaticStreams);
    (*this_).SetStreamInfo(StreamInfo);
}

#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiStaticStreamsCreate(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT, Init: *mut PUCXSSTREAMS_INIT, Attributes: PWDF_OBJECT_ATTRIBUTES, StaticStreams: *mut UCXSSTREAMS) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxStaticStreams::Create(Endpoint, Init, Attributes, StaticStreams);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiStaticStreamsCreate(DriverGlobals: PUCX_DRIVER_GLOBALS, Endpoint: UCXENDPOINT, Init: *mut PUCXSSTREAMS_INIT, Attributes: PWDF_OBJECT_ATTRIBUTES, StaticStreams: *mut UCXSSTREAMS) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return UcxStaticStreams::Create(Endpoint, Init, Attributes, StaticStreams);
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiInitializeDeviceInit(DriverGlobals: PUCX_DRIVER_GLOBALS, DeviceInit: PWDFDEVICE_INIT) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);
    UNREFERENCED_PARAMETER!(DeviceInit);

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiInitializeDeviceInit(DriverGlobals: PUCX_DRIVER_GLOBALS, DeviceInit: PWDFDEVICE_INIT) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);
    UNREFERENCED_PARAMETER!(DeviceInit);

    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiControllerSetIdStrings(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER, Manufacturer: PUNICODE_STRING, ModelName: PUNICODE_STRING, ModelNumber: PUNICODE_STRING) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return (*UcxController::FromHandle(Controller)).SetIdStrings(Manufacturer, ModelName, ModelNumber);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiControllerSetIdStrings(DriverGlobals: PUCX_DRIVER_GLOBALS, Controller: UCXCONTROLLER, Manufacturer: PUNICODE_STRING, ModelName: PUNICODE_STRING, ModelNumber: PUNICODE_STRING) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    return (*UcxController::FromHandle(Controller)).SetIdStrings(Manufacturer, ModelName, ModelNumber);
}

#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxApiControllerNotifyTransportCharacteristicsChange(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    Controller: UCXCONTROLLER,
    Characteristics: PUCX_CONTROLLER_TRANSPORT_CHARACTERISTICS,
) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).NotifyTransportCharacteristicsChange(Characteristics);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxApiControllerNotifyTransportCharacteristicsChange(
    DriverGlobals: PUCX_DRIVER_GLOBALS,
    Controller: UCXCONTROLLER,
    Characteristics: PUCX_CONTROLLER_TRANSPORT_CHARACTERISTICS,
) {
    UNREFERENCED_PARAMETER!(DriverGlobals);

    (*UcxController::FromHandle(Controller)).NotifyTransportCharacteristicsChange(Characteristics);
}
#[no_mangle]
pub unsafe extern "system" fn UcxBuildExportTable() {
    let Table: *mut PFN_UCXFUNC =
        core::ptr::addr_of_mut!(UcxExportTable) as *mut PFN_UCXFUNC;

    *Table.add(UcxIoDeviceControlTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiIoDeviceControl as *const ());
    *Table.add(UcxControllerCreateTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiControllerCreate as *const ());
    *Table.add(UcxControllerNeedsResetTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiControllerNeedsReset as *const ());
    *Table.add(UcxControllerResetCompleteTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiControllerResetComplete as *const ());
    *Table.add(UcxControllerSetFailedTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiControllerSetFailed as *const ());
    *Table.add(UcxRootHubCreateTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiRootHubCreate as *const ());
    *Table.add(UcxRootHubPortChangedTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiRootHubPortChanged as *const ());
    *Table.add(UcxUsbDeviceCreateTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiUsbDeviceCreate as *const ());
    *Table.add(UcxUsbDeviceInitSetEventCallbacksTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiUsbDeviceInitSetEventCallbacks as *const ());
    *Table.add(UcxUsbDeviceRemoteWakeNotificationTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiUsbDeviceRemoteWakeNotification as *const ());
    *Table.add(UcxEndpointCreateTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointCreate as *const ());
    *Table.add(UcxEndpointGetStaticStreamsReferencedTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointGetStaticStreamsReferenced as *const ());
    *Table.add(UcxEndpointNeedToCancelTransfersTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointNeedToCancelTransfers as *const ());
    *Table.add(UcxEndpointInitSetEventCallbacksTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointInitSetEventCallbacks as *const ());
    *Table.add(UcxDefaultEndpointInitSetEventCallbacksTableIndex as usize) =
        core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiDefaultEndpointInitSetEventCallbacks as *const ());
    *Table.add(UcxEndpointSetWdfIoQueueTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointSetWdfIoQueue as *const ());
    *Table.add(UcxEndpointPurgeCompleteTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointPurgeComplete as *const ());
    *Table.add(UcxEndpointAbortCompleteTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointAbortComplete as *const ());
    *Table.add(UcxEndpointNoPingResponseErrorTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiEndpointNoPingResponseError as *const ());
    *Table.add(UcxStaticStreamsSetStreamInfoTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiStaticStreamsSetStreamInfo as *const ());
    *Table.add(UcxStaticStreamsCreateTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiStaticStreamsCreate as *const ());
    *Table.add(UcxInitializeDeviceInitTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiInitializeDeviceInit as *const ());
    *Table.add(UcxControllerSetIdStringsTableIndex as usize) = core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiControllerSetIdStrings as *const ());
    *Table.add(UcxControllerNotifyTransportCharacteristicsChangeTableIndex as usize) =
        core::mem::transmute::<*const (), PFN_UCXFUNC>(UcxApiControllerNotifyTransportCharacteristicsChange as *const ());
}
