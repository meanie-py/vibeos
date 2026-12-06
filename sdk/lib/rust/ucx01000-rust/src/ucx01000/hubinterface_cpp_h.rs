use crate::ucx01000::clientif_cpp_h::UcxEvtQueryUsbdClientInterface;
use crate::ucx01000::clientif_cpp_h::UcxEvtQueryUsbdiInterface;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_1B4750F2463E: [WCHAR; 11] = [0x0055, 0x0053, 0x0042, 0x0052, 0x004F, 0x004F, 0x0054, 0x0028, 0x0030, 0x0029, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{LPGUID, PDEVICE_OBJECT, PINTERFACE, PNP_LOCATION_INTERFACE, PUNICODE_STRING, PZZWSTR};
use core::ffi::c_void;


#[no_mangle]
pub unsafe extern "system" fn UcxInterfaceNoOp(Context: PVOID) {
    UNREFERENCED_PARAMETER!(Context);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubDeviceCreate(Hub: UCXUSBDEVICE, CreateInfo: PUCXHUB_DEVICE_CREATE_INFO, Device: *mut UCXUSBDEVICE) -> NTSTATUS {
    return UcxUsbDevice::CreateFromHub(Hub, CreateInfo, Device);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubDeviceCreate(Hub: UCXUSBDEVICE, CreateInfo: PUCXHUB_DEVICE_CREATE_INFO, Device: *mut UCXUSBDEVICE) -> NTSTATUS {
    return UcxUsbDevice::CreateFromHub(Hub, CreateInfo, Device);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubDeviceDelete(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE) {
    UNREFERENCED_PARAMETER!(Hub);

    (*UcxUsbDevice::FromHandle(Device)).DeleteFromHub();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubDeviceDelete(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE) {
    UNREFERENCED_PARAMETER!(Hub);

    (*UcxUsbDevice::FromHandle(Device)).DeleteFromHub();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubDeviceDisconnect(Hub: UCXUSBDEVICE, PortNumber: ULONG) {
    let dev: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Hub);
    (*dev).DisconnectPort(PortNumber);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubDeviceDisconnect(Hub: UCXUSBDEVICE, PortNumber: ULONG) {
    let dev: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Hub);
    (*dev).DisconnectPort(PortNumber);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubDeviceSetPdo(
    Hub: UCXUSBDEVICE,
    Device: UCXUSBDEVICE,
    Pdo: PDEVICE_OBJECT,
) {
    UNREFERENCED_PARAMETER!(Hub);

    (*UcxUsbDevice::FromHandle(Device)).SetPdo(Pdo);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubDeviceSetPdo(
    Hub: UCXUSBDEVICE,
    Device: UCXUSBDEVICE,
    Pdo: PDEVICE_OBJECT,
) {
    UNREFERENCED_PARAMETER!(Hub);

    (*UcxUsbDevice::FromHandle(Device)).SetPdo(Pdo);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubCreateControlEndpoint(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE, MaxPacketSize: ULONG, Endpoint: *mut UCXENDPOINT) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Hub);

    return UcxEndpoint::CreateDefaultFromHub(Device, MaxPacketSize, Endpoint);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubCreateControlEndpoint(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE, MaxPacketSize: ULONG, Endpoint: *mut UCXENDPOINT) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Hub);

    return UcxEndpoint::CreateDefaultFromHub(Device, MaxPacketSize, Endpoint);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubAddress0Release(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE) {
    UNREFERENCED_PARAMETER!(Device);

    (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).Address0Release(Hub);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubAddress0Release(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE) {
    UNREFERENCED_PARAMETER!(Device);

    (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).Address0Release(Hub);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubEndpointCreate(
    Hub: UCXUSBDEVICE,
    Device: UCXUSBDEVICE,
    Descriptor: PUSB_ENDPOINT_DESCRIPTOR,
    DescriptorBufferLength: ULONG,
    Companion: PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR,
    Endpoint: *mut UCXENDPOINT,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Hub);

    return UcxEndpoint::CreateFromHub(Device, Descriptor, DescriptorBufferLength, Companion, Endpoint);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubEndpointCreate(
    Hub: UCXUSBDEVICE,
    Device: UCXUSBDEVICE,
    Descriptor: PUSB_ENDPOINT_DESCRIPTOR,
    DescriptorBufferLength: ULONG,
    Companion: PUSB_SUPERSPEED_ENDPOINT_COMPANION_DESCRIPTOR,
    Endpoint: *mut UCXENDPOINT,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Hub);

    return UcxEndpoint::CreateFromHub(Device, Descriptor, DescriptorBufferLength, Companion, Endpoint);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubEndpointDelete(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(Hub);
    UNREFERENCED_PARAMETER!(Device);

    (*UcxEndpoint::FromHandle(Endpoint)).DeleteFromHub();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubEndpointDelete(Hub: UCXUSBDEVICE, Device: UCXUSBDEVICE, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(Hub);
    UNREFERENCED_PARAMETER!(Device);

    (*UcxEndpoint::FromHandle(Endpoint)).DeleteFromHub();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubEndpointExposed(Endpoint: UCXENDPOINT) {
    (*UcxEndpoint::FromHandle(Endpoint)).m_ClientHoldsHandle = TRUE;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubEndpointExposed(Endpoint: UCXENDPOINT) {
    (*UcxEndpoint::FromHandle(Endpoint)).m_ClientHoldsHandle = TRUE;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubEndpointPipeHandle(Endpoint: UCXENDPOINT) -> USBD_PIPE_HANDLE {
    return (*UcxEndpoint::FromHandle(Endpoint)).m_Pipe.Handle();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubEndpointPipeHandle(Endpoint: UCXENDPOINT) -> USBD_PIPE_HANDLE {
    return (*UcxEndpoint::FromHandle(Endpoint)).m_Pipe.Handle();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubEndpointMaxTransfer(Endpoint: UCXENDPOINT) -> ULONG {
    return (*UcxEndpoint::FromHandle(Endpoint)).m_Pipe.MaximumTransferSize;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubEndpointMaxTransfer(Endpoint: UCXENDPOINT) -> ULONG {
    return (*UcxEndpoint::FromHandle(Endpoint)).m_Pipe.MaximumTransferSize;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubWorkItemAllocate(Hub: UCXUSBDEVICE, DeviceObject: PDEVICE_OBJECT, Flags: ULONG) -> PUCXHUB_WORKITEM {
    return UcxWorkItem::Allocate((*UcxUsbDevice::FromHandle(Hub)).m_Controller, DeviceObject, Flags);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubWorkItemAllocate(Hub: UCXUSBDEVICE, DeviceObject: PDEVICE_OBJECT, Flags: ULONG) -> PUCXHUB_WORKITEM {
    return UcxWorkItem::Allocate((*UcxUsbDevice::FromHandle(Hub)).m_Controller, DeviceObject, Flags);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubWorkItemDelete(WorkItem: PUCXHUB_WORKITEM) {
    (*WorkItem).Free();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubWorkItemDelete(WorkItem: PUCXHUB_WORKITEM) {
    (*WorkItem).Free();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubWorkItemEnqueue(WorkItem: PUCXHUB_WORKITEM, Routine: PUCXHUB_WORKITEM_ROUTINE, Context: PVOID, Options: UCXHUB_WORKITEM_ENQUEUE_OPTIONS) {
    (*WorkItem).Enqueue(Routine, Context, Options)
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubWorkItemEnqueue(WorkItem: PUCXHUB_WORKITEM, Routine: PUCXHUB_WORKITEM_ROUTINE, Context: PVOID, Options: UCXHUB_WORKITEM_ENQUEUE_OPTIONS) {
    (*WorkItem).Enqueue(Routine, Context, Options)
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubWorkItemFlush(WorkItem: PUCXHUB_WORKITEM) {
    (*WorkItem).Flush();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubWorkItemFlush(WorkItem: PUCXHUB_WORKITEM) {
    (*WorkItem).Flush();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubClearTtBufferComplete(Hub: UCXUSBDEVICE, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(Hub);

    (*UcxEndpoint::FromHandle(Endpoint)).ReleaseCancelSync();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubClearTtBufferComplete(Hub: UCXUSBDEVICE, Endpoint: UCXENDPOINT) {
    UNREFERENCED_PARAMETER!(Hub);

    (*UcxEndpoint::FromHandle(Endpoint)).ReleaseCancelSync();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubIsDeviceDisconnected(Device: UCXUSBDEVICE) -> BOOLEAN {
    return (*UcxUsbDevice::FromHandle(Device)).m_Disconnected;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubIsDeviceDisconnected(Device: UCXUSBDEVICE) -> BOOLEAN {
    return (*UcxUsbDevice::FromHandle(Device)).m_Disconnected;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubStreamsSupported(Hub: UCXUSBDEVICE) -> BOOLEAN {
    return (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).QueryStreamsSupported();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubStreamsSupported(Hub: UCXUSBDEVICE) -> BOOLEAN {
    return (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).QueryStreamsSupported();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubBlockControllerIdle(Hub: UCXUSBDEVICE, Context: PUCXHUB_STOP_IDLE_CONTEXT) -> NTSTATUS {
    return (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).StopIdle(Context);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubBlockControllerIdle(Hub: UCXUSBDEVICE, Context: PUCXHUB_STOP_IDLE_CONTEXT) -> NTSTATUS {
    return (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).StopIdle(Context);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubAllowControllerIdle(Hub: UCXUSBDEVICE, Context: PUCXHUB_STOP_IDLE_CONTEXT) {
    (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).ResumeIdle(Context);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubAllowControllerIdle(Hub: UCXUSBDEVICE, Context: PUCXHUB_STOP_IDLE_CONTEXT) {
    (*(*UcxUsbDevice::FromHandle(Hub)).m_Controller).ResumeIdle(Context);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubQueryControllerBus(Hub: UCXUSBDEVICE, Info: PUCXHUB_CONTROLLER_INFO) {
    let HubDevice: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Hub);

    (*(*HubDevice).m_Controller).GetInfo((Info).cast(), (*HubDevice).m_HubUsesGrownInterface);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubQueryControllerBus(Hub: UCXUSBDEVICE, Info: PUCXHUB_CONTROLLER_INFO) {
    let HubDevice: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Hub);

    (*(*HubDevice).m_Controller).GetInfo((Info).cast(), (*HubDevice).m_HubUsesGrownInterface);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubDeviceGetTimestamp(Device: UCXUSBDEVICE) -> ULONG64 {
    return (*UcxUsbDevice::FromHandle(Device)).Timestamp();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubDeviceGetTimestamp(Device: UCXUSBDEVICE) -> ULONG64 {
    return (*UcxUsbDevice::FromHandle(Device)).Timestamp();
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxHubEndpointSetPriority(
    Hub: UCXUSBDEVICE,
    Device: UCXUSBDEVICE,
    Endpoint: UCXENDPOINT,
    Priority: ULONG,
) {
    let Context: *mut UcxEndpoint = UcxEndpoint::FromHandle(Endpoint);
    let mut Characteristic: UCX_ENDPOINT_CHARACTERISTIC = core::mem::zeroed();

    UNREFERENCED_PARAMETER!(Hub);
    UNREFERENCED_PARAMETER!(Device);

    if (*Context).m_Callbacks.SetCharacteristic.is_none() {
        return;
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Characteristic) as PVOID,
        core::mem::size_of::<UCX_ENDPOINT_CHARACTERISTIC>(),
    );
    Characteristic.Size = core::mem::size_of::<UCX_ENDPOINT_CHARACTERISTIC>() as _;
    Characteristic.CharacteristicType = UCX_ENDPOINT_CHARACTERISTIC_TYPE_PRIORITY;
    Characteristic.__bindgen_anon_1.Priority = Priority as UCX_CONTROLLER_ENDPOINT_CHARACTERISTIC_PRIORITY;

    // Checked non-NULL above, as the C does.
    let Some(SetCharacteristic) = (*Context).m_Callbacks.SetCharacteristic else {
        return;
    };
    SetCharacteristic(Endpoint, core::ptr::addr_of_mut!(Characteristic));
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxHubEndpointSetPriority(
    Hub: UCXUSBDEVICE,
    Device: UCXUSBDEVICE,
    Endpoint: UCXENDPOINT,
    Priority: ULONG,
) {
    let Context: *mut UcxEndpoint = UcxEndpoint::FromHandle(Endpoint);
    let mut Characteristic: UCX_ENDPOINT_CHARACTERISTIC = core::mem::zeroed();

    UNREFERENCED_PARAMETER!(Hub);
    UNREFERENCED_PARAMETER!(Device);

    if (*Context).m_Callbacks.SetCharacteristic.is_none() {
        return;
    }

    RtlZeroMemory!(
        core::ptr::addr_of_mut!(Characteristic) as PVOID,
        core::mem::size_of::<UCX_ENDPOINT_CHARACTERISTIC>(),
    );
    Characteristic.Size = core::mem::size_of::<UCX_ENDPOINT_CHARACTERISTIC>() as _;
    Characteristic.CharacteristicType = UCX_ENDPOINT_CHARACTERISTIC_TYPE_PRIORITY;
    Characteristic.__bindgen_anon_1.Priority = Priority as UCX_CONTROLLER_ENDPOINT_CHARACTERISTIC_PRIORITY;

    // Checked non-NULL above, as the C does.
    let Some(SetCharacteristic) = (*Context).m_Callbacks.SetCharacteristic else {
        return;
    };
    SetCharacteristic(Endpoint, core::ptr::addr_of_mut!(Characteristic));
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxParentResetDuringResume(Context: PVOID) -> BOOLEAN {
    let Controller: *mut UcxController =
        (*UcxRootHub::FromHandle(Context as UCXROOTHUB)).m_Controller;

    return (InterlockedExchange(
        core::ptr::addr_of_mut!((*Controller).m_RootHubResetSeen),
        0,
    ) != 0) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxParentResetDuringResume(Context: PVOID) -> BOOLEAN {
    let Controller: *mut UcxController =
        (*UcxRootHub::FromHandle(Context as UCXROOTHUB)).m_Controller;

    return (InterlockedExchange(
        core::ptr::addr_of_mut!((*Controller).m_RootHubResetSeen),
        0,
    ) != 0) as BOOLEAN;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxParentWasProgrammingLost(Context: PVOID) -> BOOLEAN {
    let Controller: *mut UcxController = (*UcxRootHub::FromHandle(Context as UCXROOTHUB)).m_Controller;

    return (InterlockedExchange(core::ptr::addr_of_mut!((*Controller).m_DeviceContextsLost), 0) != 0) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxParentWasProgrammingLost(Context: PVOID) -> BOOLEAN {
    let Controller: *mut UcxController = (*UcxRootHub::FromHandle(Context as UCXROOTHUB)).m_Controller;

    return (InterlockedExchange(core::ptr::addr_of_mut!((*Controller).m_DeviceContextsLost), 0) != 0) as BOOLEAN;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxParentGetHubSymbolicName(Context: PVOID, SymbolicLinkName: PUNICODE_STRING) {
    let RootHub: *mut UcxRootHub = UcxRootHub::FromHandle(Context as UCXROOTHUB);

    RtlInitEmptyUnicodeString(SymbolicLinkName, core::ptr::null_mut(), 0);

    if (*RootHub).m_SymbolicName != core::ptr::null_mut() {
        WdfStringGetUnicodeString((*RootHub).m_SymbolicName, SymbolicLinkName);
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxParentGetHubSymbolicName(Context: PVOID, SymbolicLinkName: PUNICODE_STRING) {
    let RootHub: *mut UcxRootHub = UcxRootHub::FromHandle(Context as UCXROOTHUB);

    RtlInitEmptyUnicodeString(SymbolicLinkName, core::ptr::null_mut(), 0);

    if (*RootHub).m_SymbolicName != core::ptr::null_mut() {
        WdfStringGetUnicodeString((*RootHub).m_SymbolicName, SymbolicLinkName);
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxFillParentInterface__T0(Parent: *mut _UCXHUB_PARENT_INTERFACE, RootHub: *mut UcxRootHub) {
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*(*RootHub).m_Controller).m_Config.PciDeviceInfo) as *const UCX_CONTROLLER_PCI_INFORMATION;

    /* Wipes the hub's debug context too, harmlessly */
    core::ptr::write_bytes(Parent as *mut u8, 0, core::mem::size_of::<_UCXHUB_PARENT_INTERFACE>());

    (*Parent).Header.Size = core::mem::size_of::<_UCXHUB_PARENT_INTERFACE>() as _;
    (*Parent).Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
    (*Parent).Header.Context = (*RootHub).m_Handle as _;
    (*Parent).Header.InterfaceReference = Some(UcxInterfaceNoOp);
    (*Parent).Header.InterfaceDereference = Some(UcxInterfaceNoOp);

    (*Parent).HubDepth = 0;
    (*Parent).Hub = (*RootHub).m_Handle as UCXUSBDEVICE;

    /* UCX wakes the root hub itself on a port change */
    (*Parent).ParentCanWake = TRUE;

    (*Parent).ParentResetDuringResume = Some(UcxParentResetDuringResume);
    (*Parent).ParentLostStateDuringResume = Some(UcxParentWasProgrammingLost);
    (*Parent).QueryHubLinkName = Some(UcxParentGetHubSymbolicName);

    /* Taken from the PCI fields whatever the parent bus is */
    (*Parent).HubTopologyAddress.PciBusNumber = (*Pci).BusNumber;
    (*Parent).HubTopologyAddress.PciDeviceNumber = (*Pci).DeviceNumber;
    (*Parent).HubTopologyAddress.PciFunctionNumber = (*Pci).FunctionNumber;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxFillParentInterface__T0(Parent: *mut _UCXHUB_PARENT_INTERFACE, RootHub: *mut UcxRootHub) {
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*(*RootHub).m_Controller).m_Config.PciDeviceInfo) as *const UCX_CONTROLLER_PCI_INFORMATION;

    /* Wipes the hub's debug context too, harmlessly */
    core::ptr::write_bytes(Parent as *mut u8, 0, core::mem::size_of::<_UCXHUB_PARENT_INTERFACE>());

    (*Parent).Header.Size = core::mem::size_of::<_UCXHUB_PARENT_INTERFACE>() as _;
    (*Parent).Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
    (*Parent).Header.Context = (*RootHub).m_Handle as _;
    (*Parent).Header.InterfaceReference = Some(UcxInterfaceNoOp);
    (*Parent).Header.InterfaceDereference = Some(UcxInterfaceNoOp);

    (*Parent).HubDepth = 0;
    (*Parent).Hub = (*RootHub).m_Handle as UCXUSBDEVICE;

    /* UCX wakes the root hub itself on a port change */
    (*Parent).ParentCanWake = TRUE;

    (*Parent).ParentResetDuringResume = Some(UcxParentResetDuringResume);
    (*Parent).ParentLostStateDuringResume = Some(UcxParentWasProgrammingLost);
    (*Parent).QueryHubLinkName = Some(UcxParentGetHubSymbolicName);

    /* Taken from the PCI fields whatever the parent bus is */
    (*Parent).HubTopologyAddress.PciBusNumber = (*Pci).BusNumber;
    (*Parent).HubTopologyAddress.PciDeviceNumber = (*Pci).DeviceNumber;
    (*Parent).HubTopologyAddress.PciFunctionNumber = (*Pci).FunctionNumber;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxFillParentInterface__T1(Parent: *mut _UCXHUB_PARENT_INTERFACE_ORIGINAL, RootHub: *mut UcxRootHub) {
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*(*RootHub).m_Controller).m_Config.PciDeviceInfo);

    /* Wipes the hub's debug context too, harmlessly */
    RtlZeroMemory!(Parent as *mut core::ffi::c_void, core::mem::size_of::<_UCXHUB_PARENT_INTERFACE_ORIGINAL>());

    (*Parent).Header.Size = core::mem::size_of::<_UCXHUB_PARENT_INTERFACE_ORIGINAL>() as _;
    (*Parent).Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
    (*Parent).Header.Context = (*RootHub).m_Handle as _;
    (*Parent).Header.InterfaceReference = Some(UcxInterfaceNoOp);
    (*Parent).Header.InterfaceDereference = Some(UcxInterfaceNoOp);

    (*Parent).HubDepth = 0;
    (*Parent).Hub = (*RootHub).m_Handle as UCXUSBDEVICE;

    /* UCX wakes the root hub itself on a port change */
    (*Parent).ParentCanWake = TRUE;

    (*Parent).ParentResetDuringResume = Some(UcxParentResetDuringResume);
    (*Parent).ParentLostStateDuringResume = Some(UcxParentWasProgrammingLost);
    (*Parent).QueryHubLinkName = Some(UcxParentGetHubSymbolicName);

    /* Taken from the PCI fields whatever the parent bus is */
    (*Parent).HubTopologyAddress.PciBusNumber = (*Pci).BusNumber;
    (*Parent).HubTopologyAddress.PciDeviceNumber = (*Pci).DeviceNumber;
    (*Parent).HubTopologyAddress.PciFunctionNumber = (*Pci).FunctionNumber;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxFillParentInterface__T1(Parent: *mut _UCXHUB_PARENT_INTERFACE_ORIGINAL, RootHub: *mut UcxRootHub) {
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*(*RootHub).m_Controller).m_Config.PciDeviceInfo);

    /* Wipes the hub's debug context too, harmlessly */
    RtlZeroMemory!(Parent as *mut core::ffi::c_void, core::mem::size_of::<_UCXHUB_PARENT_INTERFACE_ORIGINAL>());

    (*Parent).Header.Size = core::mem::size_of::<_UCXHUB_PARENT_INTERFACE_ORIGINAL>() as _;
    (*Parent).Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
    (*Parent).Header.Context = (*RootHub).m_Handle as _;
    (*Parent).Header.InterfaceReference = Some(UcxInterfaceNoOp);
    (*Parent).Header.InterfaceDereference = Some(UcxInterfaceNoOp);

    (*Parent).HubDepth = 0;
    (*Parent).Hub = (*RootHub).m_Handle as UCXUSBDEVICE;

    /* UCX wakes the root hub itself on a port change */
    (*Parent).ParentCanWake = TRUE;

    (*Parent).ParentResetDuringResume = Some(UcxParentResetDuringResume);
    (*Parent).ParentLostStateDuringResume = Some(UcxParentWasProgrammingLost);
    (*Parent).QueryHubLinkName = Some(UcxParentGetHubSymbolicName);

    /* Taken from the PCI fields whatever the parent bus is */
    (*Parent).HubTopologyAddress.PciBusNumber = (*Pci).BusNumber;
    (*Parent).HubTopologyAddress.PciDeviceNumber = (*Pci).DeviceNumber;
    (*Parent).HubTopologyAddress.PciFunctionNumber = (*Pci).FunctionNumber;
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtQueryParentInterface(Device: WDFDEVICE, InterfaceType: LPGUID, ExposedInterface: PINTERFACE, ExposedInterfaceSpecificData: PVOID) -> NTSTATUS {
    let RootHub: *mut UcxRootHub = (*UcxGetRootHubPdoContext(Device)).RootHub;

    UNREFERENCED_PARAMETER!(InterfaceType);
    UNREFERENCED_PARAMETER!(ExposedInterfaceSpecificData);

    if ((*ExposedInterface).Size) as u32 != core::mem::size_of::<UCXHUB_PARENT_INTERFACE>() as ULONG
        && (*ExposedInterface).Size != (core::mem::size_of::<UCXHUB_PARENT_INTERFACE_ORIGINAL>()) as u16
    {
        DPRINT1!("Parent interface size %u not accepted\n", (*ExposedInterface).Size as core::ffi::c_uint);
        return STATUS_BUFFER_TOO_SMALL;
    }

    if (*ExposedInterface).Version != (UCXHUB_PARENT_INTERFACE_VERSION as u16) {
        DPRINT1!("Parent interface version %u not supported\n", (*ExposedInterface).Version as core::ffi::c_uint);
        return STATUS_NOT_SUPPORTED;
    }

    /* The current layout added the tunnel state, which is 0 for the root hub */
    if (*ExposedInterface).Size == (core::mem::size_of::<UCXHUB_PARENT_INTERFACE>()) as u16 {
        UcxFillParentInterface__T0(ExposedInterface as PUCXHUB_PARENT_INTERFACE, RootHub);
    } else {
        UcxFillParentInterface__T1(ExposedInterface as PUCXHUB_PARENT_INTERFACE_ORIGINAL, RootHub);
    }

    DPRINT!("Parent interface size %u handed to root hub %p's hub\n", (*ExposedInterface).Size, RootHub);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtQueryStackInterface(Device: WDFDEVICE, InterfaceType: LPGUID, ExposedInterface: PINTERFACE, ExposedInterfaceSpecificData: PVOID) -> NTSTATUS {
    let Stack: PUCXHUB_STACK_INTERFACE = ExposedInterface as PUCXHUB_STACK_INTERFACE;
    let mut Limit: ULONG = ((*ExposedInterface).Size) as ULONG;
    let Version: USHORT = (*ExposedInterface).Version;
    let mut Hub: *mut UcxUsbDevice = core::ptr::null_mut();
    let mut Filled: ULONG;

    UNREFERENCED_PARAMETER!(InterfaceType);
    UNREFERENCED_PARAMETER!(ExposedInterfaceSpecificData);

    if Version < (UCXHUB_STACK_INTERFACE_VERSION_1 as USHORT) {
        DPRINT1!("Stack interface version %u too old, left unfilled\n", Version as core::ffi::c_uint);
        return STATUS_SUCCESS;
    }

    Limit = min(Limit, core::mem::size_of::<UCXHUB_STACK_INTERFACE>() as ULONG);

    (*Stack).Header.Context = (Device).cast();
    (*Stack).Header.InterfaceReference = Some(UcxInterfaceNoOp);
    (*Stack).Header.InterfaceDereference = Some(UcxInterfaceNoOp);

    UCX_FILL_SLOT!(Stack, (Limit) as i32, DeviceCreate, Some(UcxHubDeviceCreate));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, DeviceDelete, Some(UcxHubDeviceDelete));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, DeviceDisconnect, Some(UcxHubDeviceDisconnect));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, DeviceSetPdo, Some(UcxHubDeviceSetPdo));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, CreateControlEndpoint, Some(UcxHubCreateControlEndpoint));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, Address0Release, Some(UcxHubAddress0Release));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, EndpointCreate, Some(UcxHubEndpointCreate));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, EndpointDelete, Some(UcxHubEndpointDelete));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, MarkEndpointClientOwned, Some(UcxHubEndpointExposed));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, EndpointGetPipeHandle, Some(UcxHubEndpointPipeHandle));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, EndpointGetMaxTransferSize, Some(UcxHubEndpointMaxTransfer));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, WorkItemAllocate, Some(UcxHubWorkItemAllocate));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, WorkItemDelete, Some(UcxHubWorkItemDelete));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, WorkItemEnqueue, Some(UcxHubWorkItemEnqueue));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, WorkItemFlush, Some(UcxHubWorkItemFlush));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, ClearTtBufferComplete, Some(UcxHubClearTtBufferComplete));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, IsDeviceDisconnected, Some(UcxHubIsDeviceDisconnected));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, StreamsSupported, Some(UcxHubStreamsSupported));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, BlockControllerIdle, Some(UcxHubBlockControllerIdle));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, AllowControllerIdle, Some(UcxHubAllowControllerIdle));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, QueryControllerBus, Some(UcxHubQueryControllerBus));
    UCX_FILL_SLOT!(Stack, (Limit) as i32, DeviceGetTimestamp, Some(UcxHubDeviceGetTimestamp));

    Filled = min(Limit, FIELD_OFFSET!(UCXHUB_STACK_INTERFACE, EndpointSetPriority) as ULONG);
    (*Stack).Header.Version = (UCXHUB_STACK_INTERFACE_VERSION_1 as u16);

    if Version >= (UCXHUB_STACK_INTERFACE_VERSION_2 as USHORT) {
        UCX_FILL_SLOT!(Stack, (Limit) as i32, EndpointSetPriority, Some(UcxHubEndpointSetPriority));
        Filled = min(Limit, FIELD_OFFSET!(UCXHUB_STACK_INTERFACE, EndpointCreateEx) as ULONG);
        (*Stack).Header.Version = (UCXHUB_STACK_INTERFACE_VERSION_2 as u16);
    }

    (*Stack).Header.Size = Filled as USHORT;

    /* The hub's own half of the interface goes into its device context */
    Hub = UcxUsbDevice::FromHandle((*Stack).Hub);
    NT_ASSERT!((*Hub).IsHub());
    (*Hub).m_HubContext = (*Stack).HubContext;
    (*Hub).m_HubClearTtBuffer = (*Stack).ClearTtBuffer;
    (*Hub).m_HubNoPingResponse = (*Stack).NoPingResponse;
    (*Hub).m_HubUsesGrownInterface = (((*ExposedInterface).Size) as i32 > UCXHUB_STACK_INTERFACE_SIZE_ORIGINAL) as BOOLEAN;

    DPRINT!("Stack interface for hub %p, size %lu version %u\n", Hub, Filled, (*Stack).Header.Version);
    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxGetLocationString(Context: PVOID, LocationStrings: *mut PZZWSTR) -> NTSTATUS {
    // C's `static const WCHAR Location[]`: an ARRAY, so sizeof is the string's bytes, NUL included.
    let Location: &[u16] = &CPP_COM_WSTR_1B4750F2463E;
    let mut Buffer: PWCHAR;

    UNREFERENCED_PARAMETER!(Context);

    *LocationStrings = core::ptr::null_mut();

    /* One extra NUL makes it a multi string; PnP frees it */
    Buffer = ExAllocatePoolZero(PagedPool, (core::mem::size_of_val(Location) + core::mem::size_of::<WCHAR>()) as _, UCX_POOL_TAG) as PWCHAR;
    if Buffer.is_null() {
        DPRINT1!("Root hub location string allocation failed\n");
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(Buffer as *mut core::ffi::c_void, Location.as_ptr() as *const core::ffi::c_void, core::mem::size_of_val(Location));
    *LocationStrings = Buffer;
    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxGetLocationString(Context: PVOID, LocationStrings: *mut PZZWSTR) -> NTSTATUS {
    // C's `static const WCHAR Location[]`: an ARRAY, so sizeof is the string's bytes, NUL included.
    let Location: &[u16] = &CPP_COM_WSTR_1B4750F2463E;
    let mut Buffer: PWCHAR;

    UNREFERENCED_PARAMETER!(Context);

    *LocationStrings = core::ptr::null_mut();

    /* One extra NUL makes it a multi string; PnP frees it */
    Buffer = ExAllocatePoolZero(PagedPool, (core::mem::size_of_val(Location) + core::mem::size_of::<WCHAR>()) as _, UCX_POOL_TAG) as PWCHAR;
    if Buffer.is_null() {
        DPRINT1!("Root hub location string allocation failed\n");
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlCopyMemory!(Buffer as *mut core::ffi::c_void, Location.as_ptr() as *const core::ffi::c_void, core::mem::size_of_val(Location));
    *LocationStrings = Buffer;
    return STATUS_SUCCESS;
}

impl UcxRootHub {
    pub unsafe fn AddQueryInterfaces(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Config: WDF_QUERY_INTERFACE_CONFIG = core::mem::zeroed();
        let mut ParentTemplate: UCXHUB_PARENT_INTERFACE_ORIGINAL = core::mem::zeroed();
        let mut StackTemplate: UCXHUB_STACK_INTERFACE = core::mem::zeroed();
        let mut ClientTemplate: USBD_CLIENT_INTERFACE = core::mem::zeroed();
        let mut Location: PNP_LOCATION_INTERFACE = core::mem::zeroed();
        let mut Status: NTSTATUS;

        /* Templates use the smallest accepted size; KMDF rejects anything below it */
        RtlZeroMemory!(
            core::ptr::addr_of_mut!(ParentTemplate) as *mut _,
            core::mem::size_of::<UCXHUB_PARENT_INTERFACE_ORIGINAL>(),
        );
        ParentTemplate.Header.Size = core::mem::size_of::<UCXHUB_PARENT_INTERFACE_ORIGINAL>() as _;
        ParentTemplate.Header.Version = (UCXHUB_PARENT_INTERFACE_VERSION as u16);
        WDF_QUERY_INTERFACE_CONFIG_INIT(
            core::ptr::addr_of_mut!(Config),
            core::ptr::addr_of_mut!(ParentTemplate) as PINTERFACE,
            core::ptr::addr_of!(GUID_UCXHUB_PARENT_INTERFACE) as _,
            Some(UcxEvtQueryParentInterface),
        );
        Config.ImportInterface = TRUE;
        Status = WdfDeviceAddQueryInterface((*this_).m_Pdo, core::ptr::addr_of_mut!(Config));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub PDO %p parent interface add failed 0x%lx\n\0".as_ptr() as *const i8,
                (*this_).m_Pdo,
                Status
            );
            return Status;
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(StackTemplate) as *mut _,
            core::mem::size_of::<UCXHUB_STACK_INTERFACE>(),
        );
        StackTemplate.Header.Size = (UCXHUB_STACK_INTERFACE_SIZE_ORIGINAL) as u16;
        StackTemplate.Header.Version = (UCXHUB_STACK_INTERFACE_VERSION_1 as u16);
        WDF_QUERY_INTERFACE_CONFIG_INIT(
            core::ptr::addr_of_mut!(Config),
            core::ptr::addr_of_mut!(StackTemplate) as PINTERFACE,
            core::ptr::addr_of!(GUID_UCXHUB_STACK_INTERFACE) as _,
            Some(UcxEvtQueryStackInterface),
        );
        Config.ImportInterface = TRUE;
        Status = WdfDeviceAddQueryInterface((*this_).m_Pdo, core::ptr::addr_of_mut!(Config));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub PDO %p stack interface add failed 0x%lx\n\0".as_ptr() as *const i8,
                (*this_).m_Pdo,
                Status
            );
            return Status;
        }

        WDF_QUERY_INTERFACE_CONFIG_INIT(
            core::ptr::addr_of_mut!(Config),
            core::ptr::null_mut(),
            core::ptr::addr_of!(USB_BUS_INTERFACE_USBDI_GUID) as _,
            Some(UcxEvtQueryUsbdiInterface),
        );
        Config.ImportInterface = TRUE;
        Status = WdfDeviceAddQueryInterface((*this_).m_Pdo, core::ptr::addr_of_mut!(Config));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub PDO %p USBDI interface add failed 0x%lx\n\0".as_ptr() as *const i8,
                (*this_).m_Pdo,
                Status
            );
            return Status;
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(ClientTemplate) as *mut _,
            core::mem::size_of::<USBD_CLIENT_INTERFACE>(),
        );
        ClientTemplate.Header.Size = core::mem::size_of::<USBD_CLIENT_INTERFACE>() as _;
        ClientTemplate.Header.Version = (USBD_CLIENT_INTERFACE_VERSION as u16);
        WDF_QUERY_INTERFACE_CONFIG_INIT(
            core::ptr::addr_of_mut!(Config),
            core::ptr::addr_of_mut!(ClientTemplate) as PINTERFACE,
            core::ptr::addr_of!(GUID_USBD_CLIENT_INTERFACE) as _,
            Some(UcxEvtQueryUsbdClientInterface),
        );
        Config.ImportInterface = TRUE;
        Status = WdfDeviceAddQueryInterface((*this_).m_Pdo, core::ptr::addr_of_mut!(Config));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub PDO %p USBD client interface add failed 0x%lx\n\0".as_ptr() as *const i8,
                (*this_).m_Pdo,
                Status
            );
            return Status;
        }

        RtlZeroMemory!(
            core::ptr::addr_of_mut!(Location) as *mut _,
            core::mem::size_of::<PNP_LOCATION_INTERFACE>(),
        );
        Location.Size = core::mem::size_of::<PNP_LOCATION_INTERFACE>() as _;
        Location.Version = (PNP_LOCATION_INTERFACE_VERSION as u16);
        Location.InterfaceReference = Some(UcxInterfaceNoOp);
        Location.InterfaceDereference = Some(UcxInterfaceNoOp);
        Location.GetLocationString = Some(UcxGetLocationString);
        WDF_QUERY_INTERFACE_CONFIG_INIT(
            core::ptr::addr_of_mut!(Config),
            core::ptr::addr_of_mut!(Location) as PINTERFACE,
            core::ptr::addr_of!(GUID_PNP_LOCATION_INTERFACE) as _,
            None,
        );
        Config.ImportInterface = FALSE;

        Status = WdfDeviceAddQueryInterface((*this_).m_Pdo, core::ptr::addr_of_mut!(Config));
        if !NT_SUCCESS!(Status) {
            DPRINT1!(
                b"Root hub PDO %p location interface add failed 0x%lx\n\0".as_ptr() as *const i8,
                (*this_).m_Pdo,
                Status
            );
        }

        return Status;
    }
}
