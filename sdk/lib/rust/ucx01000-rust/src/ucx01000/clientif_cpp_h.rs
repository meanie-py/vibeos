use crate::ucx01000::ucxutil_h_h::UcxClearListEntry;
use crate::ucx01000::hubinterface_cpp_h::UcxInterfaceNoOp;
use crate::ucx01000::clientxrb_h_h::UcxUrbFromXrb;
use crate::prelude::*;
use ntkrnl_sys::ddk::{LPGUID, PINTERFACE};
use core::ffi::c_void;




#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxIsLowOrFullSpeed(Device: *mut UcxUsbDevice) -> BOOLEAN {
    return ((*Device).Speed() == UsbLowSpeed || (*Device).Speed() == UsbFullSpeed) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxIsLowOrFullSpeed(Device: *mut UcxUsbDevice) -> BOOLEAN {
    return ((*Device).Speed() == UsbLowSpeed || (*Device).Speed() == UsbFullSpeed) as BOOLEAN;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusGetUsbdiVersion(Context: PVOID, VersionInformation: PUSBD_VERSION_INFORMATION, HcdCapabilities: PULONG) {
    let Slow: BOOLEAN = UcxIsLowOrFullSpeed(UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE));

    if !HcdCapabilities.is_null() {
        *HcdCapabilities = 0;
    }

    if !VersionInformation.is_null() {
        (*VersionInformation).USBDI_Version = UCX_USBDI_VERSION;
        (*VersionInformation).Supported_USB_Version = if Slow != 0 { 0x0110 } else { 0x0200 };
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusGetUsbdiVersion(Context: PVOID, VersionInformation: PUSBD_VERSION_INFORMATION, HcdCapabilities: PULONG) {
    let Slow: BOOLEAN = UcxIsLowOrFullSpeed(UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE));

    if !HcdCapabilities.is_null() {
        *HcdCapabilities = 0;
    }

    if !VersionInformation.is_null() {
        (*VersionInformation).USBDI_Version = UCX_USBDI_VERSION;
        (*VersionInformation).Supported_USB_Version = if Slow != 0 { 0x0110 } else { 0x0200 };
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusQueryBusTime(Context: PVOID, CurrentFrame: PULONG) -> NTSTATUS {
    if CurrentFrame.is_null() {
        DPRINT1!("QueryBusTime called without a frame pointer\n");
        return STATUS_INVALID_PARAMETER;
    }

    return (*(*UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)).m_Controller).GetCurrentFrameNumber(CurrentFrame);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusQueryBusTime(Context: PVOID, CurrentFrame: PULONG) -> NTSTATUS {
    if CurrentFrame.is_null() {
        DPRINT1!("QueryBusTime called without a frame pointer\n");
        return STATUS_INVALID_PARAMETER;
    }

    return (*(*UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)).m_Controller).GetCurrentFrameNumber(CurrentFrame);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusSubmitIsoOutUrb(Context: PVOID, Urb: PURB) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Context);

    DPRINT1!("SubmitIsoOutUrb is not supported, URB %p\n", Urb);
    NT_ASSERT!(FALSE);
    return STATUS_NOT_SUPPORTED;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusSubmitIsoOutUrb(Context: PVOID, Urb: PURB) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Context);

    DPRINT1!("SubmitIsoOutUrb is not supported, URB %p\n", Urb);
    NT_ASSERT!(FALSE);
    return STATUS_NOT_SUPPORTED;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusQueryBusInformation(Context: PVOID, Level: ULONG, Buffer: PVOID, BufferLength: PULONG, ActualLength: PULONG) -> NTSTATUS {
    let Controller: *mut UcxController = (*UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)).m_Controller;
    let mut Level1: PUSB_BUS_INFORMATION_LEVEL_1 = core::ptr::null_mut();
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Needed: ULONG = 0;

    /* An HCD that tracks bandwidth itself is not second guessed */
    if (*Controller).HcdGetBandwidthInformation().is_some() {
        DPRINT1!("Bus information query with HCD bandwidth tracking is not supported\n");
        return STATUS_NOT_SUPPORTED;
    }

    if Level == 0 {
        if !ActualLength.is_null() {
            *ActualLength = (core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_0>()) as _;
        }

        if *BufferLength < (core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_0>()) as _ {
            DPRINT!("Bus information level 0 buffer too small, %lu bytes\n", *BufferLength);
            return STATUS_BUFFER_TOO_SMALL;
        }

        *BufferLength = (core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_0>()) as _;
        (*(Buffer as PUSB_BUS_INFORMATION_LEVEL_0)).TotalBandwidth = UCX_FAKE_TOTAL_BANDWIDTH;
        (*(Buffer as PUSB_BUS_INFORMATION_LEVEL_0)).ConsumedBandwidth = 0;
        return STATUS_SUCCESS;
    }

    if Level != 1 {
        DPRINT1!("Bus information level %lu is not supported\n", Level);
        return STATUS_NOT_SUPPORTED;
    }

    WdfStringGetUnicodeString((*Controller).m_HostControllerInterfaceName, core::ptr::addr_of_mut!(Name));

    /* The WCHAR already inside the structure is not subtracted */
    Needed = core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_1>() as ULONG + Name.Length as ULONG;
    if !ActualLength.is_null() {
        *ActualLength = Needed;
    }

    if *BufferLength < Needed {
        DPRINT!("Bus information level 1 needs %lu bytes, got %lu\n", Needed, *BufferLength);
        return STATUS_BUFFER_TOO_SMALL;
    }

    *BufferLength = Needed;
    Level1 = Buffer as PUSB_BUS_INFORMATION_LEVEL_1;
    (*Level1).TotalBandwidth = UCX_FAKE_TOTAL_BANDWIDTH;
    (*Level1).ConsumedBandwidth = 0;
    (*Level1).ControllerNameLength = (Name.Length) as _;
    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Level1).ControllerNameUnicodeString) as *mut core::ffi::c_void,
        Name.Buffer as *const core::ffi::c_void,
        Name.Length as usize,
    );

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusQueryBusInformation(Context: PVOID, Level: ULONG, Buffer: PVOID, BufferLength: PULONG, ActualLength: PULONG) -> NTSTATUS {
    let Controller: *mut UcxController = (*UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)).m_Controller;
    let mut Level1: PUSB_BUS_INFORMATION_LEVEL_1 = core::ptr::null_mut();
    let mut Name: _UNICODE_STRING = core::mem::zeroed();
    let mut Needed: ULONG = 0;

    /* An HCD that tracks bandwidth itself is not second guessed */
    if (*Controller).HcdGetBandwidthInformation().is_some() {
        DPRINT1!("Bus information query with HCD bandwidth tracking is not supported\n");
        return STATUS_NOT_SUPPORTED;
    }

    if Level == 0 {
        if !ActualLength.is_null() {
            *ActualLength = (core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_0>()) as u32;
        }

        if *BufferLength < (core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_0>()) as u32 {
            DPRINT!("Bus information level 0 buffer too small, %lu bytes\n", *BufferLength);
            return STATUS_BUFFER_TOO_SMALL;
        }

        *BufferLength = (core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_0>()) as u32;
        (*(Buffer as PUSB_BUS_INFORMATION_LEVEL_0)).TotalBandwidth = UCX_FAKE_TOTAL_BANDWIDTH;
        (*(Buffer as PUSB_BUS_INFORMATION_LEVEL_0)).ConsumedBandwidth = 0;
        return STATUS_SUCCESS;
    }

    if Level != 1 {
        DPRINT1!("Bus information level %lu is not supported\n", Level);
        return STATUS_NOT_SUPPORTED;
    }

    WdfStringGetUnicodeString((*Controller).m_HostControllerInterfaceName, core::ptr::addr_of_mut!(Name));

    /* The WCHAR already inside the structure is not subtracted */
    Needed = core::mem::size_of::<USB_BUS_INFORMATION_LEVEL_1>() as ULONG + Name.Length as ULONG;
    if !ActualLength.is_null() {
        *ActualLength = Needed;
    }

    if *BufferLength < Needed {
        DPRINT!("Bus information level 1 needs %lu bytes, got %lu\n", Needed, *BufferLength);
        return STATUS_BUFFER_TOO_SMALL;
    }

    *BufferLength = Needed;
    Level1 = Buffer as PUSB_BUS_INFORMATION_LEVEL_1;
    (*Level1).TotalBandwidth = UCX_FAKE_TOTAL_BANDWIDTH;
    (*Level1).ConsumedBandwidth = 0;
    (*Level1).ControllerNameLength = (Name.Length) as _;
    RtlCopyMemory!(
        core::ptr::addr_of_mut!((*Level1).ControllerNameUnicodeString) as *mut core::ffi::c_void,
        Name.Buffer as *const core::ffi::c_void,
        Name.Length as usize,
    );

    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusIsDeviceHighSpeed(Context: PVOID) -> BOOLEAN {
    if Context.is_null() {
        return FALSE;
    }

    return (UcxIsLowOrFullSpeed(UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)) == 0) as BOOLEAN;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusIsDeviceHighSpeed(Context: PVOID) -> BOOLEAN {
    if Context.is_null() {
        return FALSE;
    }

    return (UcxIsLowOrFullSpeed(UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)) == 0) as BOOLEAN;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusEnumLogEntry(
    Context: PVOID,
    DriverTag: ULONG,
    EnumTag: ULONG,
    P1: ULONG,
    P2: ULONG,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Context);
    UNREFERENCED_PARAMETER!(DriverTag);
    UNREFERENCED_PARAMETER!(EnumTag);
    UNREFERENCED_PARAMETER!(P1);
    UNREFERENCED_PARAMETER!(P2);

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusEnumLogEntry(
    Context: PVOID,
    DriverTag: ULONG,
    EnumTag: ULONG,
    P1: ULONG,
    P2: ULONG,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(Context);
    UNREFERENCED_PARAMETER!(DriverTag);
    UNREFERENCED_PARAMETER!(EnumTag);
    UNREFERENCED_PARAMETER!(P1);
    UNREFERENCED_PARAMETER!(P2);

    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusQueryBusTimeEx(Context: PVOID, CurrentMicroFrame: PULONG) -> NTSTATUS {
    if CurrentMicroFrame.is_null() {
        DPRINT1!("QueryBusTimeEx called without a microframe pointer\n");
        return STATUS_INVALID_PARAMETER;
    }

    if UcxIsLowOrFullSpeed(UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)) != 0 {
        DPRINT!("QueryBusTimeEx is not supported for low or full speed device %p\n", Context);
        return STATUS_NOT_SUPPORTED;
    }

    *CurrentMicroFrame = 0;
    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusQueryBusTimeEx(Context: PVOID, CurrentMicroFrame: PULONG) -> NTSTATUS {
    if CurrentMicroFrame.is_null() {
        DPRINT1!("QueryBusTimeEx called without a microframe pointer\n");
        return STATUS_INVALID_PARAMETER;
    }

    if UcxIsLowOrFullSpeed(UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE)) != 0 {
        DPRINT!("QueryBusTimeEx is not supported for low or full speed device %p\n", Context);
        return STATUS_NOT_SUPPORTED;
    }

    *CurrentMicroFrame = 0;
    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxBusQueryControllerType(
    Context: PVOID,
    HcdiOptionFlags: PULONG,
    PciVendorId: PUSHORT,
    PciDeviceId: PUSHORT,
    PciClass: PUCHAR,
    PciSubClass: PUCHAR,
    PciRevisionId: PUCHAR,
    PciProgIf: PUCHAR,
) -> NTSTATUS {
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE);
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*(*Device).m_Controller).m_Config.PciDeviceInfo);
    let Slow: BOOLEAN = UcxIsLowOrFullSpeed(Device);

    if !HcdiOptionFlags.is_null() {
        *HcdiOptionFlags = if Slow != 0 { UCX_UHCI_OPTION_FLAGS } else { UCX_EHCI_OPTION_FLAGS };
    }
    if !PciVendorId.is_null() {
        *PciVendorId = (*Pci).VendorId as USHORT;
    }
    if !PciDeviceId.is_null() {
        *PciDeviceId = (*Pci).DeviceId as USHORT;
    }
    if !PciClass.is_null() {
        *PciClass = (PCI_CLASS_SERIAL_BUS_CTLR as u8);
    }
    if !PciSubClass.is_null() {
        *PciSubClass = (PCI_SUBCLASS_SB_USB as u8);
    }
    if !PciRevisionId.is_null() {
        *PciRevisionId = (*Pci).RevisionId as UCHAR;
    }
    if !PciProgIf.is_null() {
        *PciProgIf = if Slow != 0 { 0x00 } else { 0x20 };
    }

    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxBusQueryControllerType(
    Context: PVOID,
    HcdiOptionFlags: PULONG,
    PciVendorId: PUSHORT,
    PciDeviceId: PUSHORT,
    PciClass: PUCHAR,
    PciSubClass: PUCHAR,
    PciRevisionId: PUCHAR,
    PciProgIf: PUCHAR,
) -> NTSTATUS {
    let Device: *mut UcxUsbDevice = UcxUsbDevice::FromHandle(Context as UCXUSBDEVICE);
    let Pci: *const UCX_CONTROLLER_PCI_INFORMATION = core::ptr::addr_of!((*(*Device).m_Controller).m_Config.PciDeviceInfo);
    let Slow: BOOLEAN = UcxIsLowOrFullSpeed(Device);

    if !HcdiOptionFlags.is_null() {
        *HcdiOptionFlags = if Slow != 0 { UCX_UHCI_OPTION_FLAGS } else { UCX_EHCI_OPTION_FLAGS };
    }
    if !PciVendorId.is_null() {
        *PciVendorId = (*Pci).VendorId as USHORT;
    }
    if !PciDeviceId.is_null() {
        *PciDeviceId = (*Pci).DeviceId as USHORT;
    }
    if !PciClass.is_null() {
        *PciClass = (PCI_CLASS_SERIAL_BUS_CTLR as u8);
    }
    if !PciSubClass.is_null() {
        *PciSubClass = (PCI_SUBCLASS_SB_USB as u8);
    }
    if !PciRevisionId.is_null() {
        *PciRevisionId = (*Pci).RevisionId as UCHAR;
    }
    if !PciProgIf.is_null() {
        *PciProgIf = if Slow != 0 { 0x00 } else { 0x20 };
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn UcxEvtQueryUsbdiInterface(
    Device: WDFDEVICE,
    InterfaceType: LPGUID,
    ExposedInterface: PINTERFACE,
    ExposedInterfaceSpecificData: PVOID,
) -> NTSTATUS {
    let Bus: PUSB_BUS_INTERFACE_USBDI_V3 = ExposedInterface as PUSB_BUS_INTERFACE_USBDI_V3;
    let RequestedSize: USHORT = (*ExposedInterface).Size;
    let RequestedVersion: USHORT = (*ExposedInterface).Version;
    let mut FilledSize: USHORT = 0;
    let mut FilledVersion: USHORT = 0;
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let BusContext: UCXUSBDEVICE;

    UNREFERENCED_PARAMETER!(InterfaceType);

    /* A query without one is for the root hub itself */
    BusContext = if !(ExposedInterfaceSpecificData).is_null() {
        ExposedInterfaceSpecificData as UCXUSBDEVICE
    } else {
        (*(*UcxGetRootHubPdoContext(Device)).RootHub).m_Handle as UCXUSBDEVICE
    };

    if (RequestedSize as usize) < core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V0>() {
        Status = STATUS_BUFFER_TOO_SMALL;
    } else {
        (*Bus).BusContext = (BusContext).cast();
        (*Bus).InterfaceReference = Some(UcxInterfaceNoOp);
        (*Bus).InterfaceDereference = Some(UcxInterfaceNoOp);
        (*Bus).GetUSBDIVersion = Some(UcxBusGetUsbdiVersion);
        (*Bus).QueryBusTime = Some(UcxBusQueryBusTime);
        (*Bus).SubmitIsoOutUrb = Some(UcxBusSubmitIsoOutUrb);
        (*Bus).QueryBusInformation = Some(UcxBusQueryBusInformation);
        FilledSize = core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V0>() as USHORT;
        FilledVersion = (USB_BUSIF_USBDI_VERSION_0) as USHORT;

        if RequestedVersion >= (USB_BUSIF_USBDI_VERSION_1 as USHORT) {
            if (RequestedSize as usize) < core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V1>() {
                Status = STATUS_BUFFER_OVERFLOW;
            } else {
                (*Bus).IsDeviceHighSpeed = Some(UcxBusIsDeviceHighSpeed);
                FilledSize = core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V1>() as USHORT;
                FilledVersion = (USB_BUSIF_USBDI_VERSION_1) as USHORT;
            }
        }

        if NT_SUCCESS!(Status) && RequestedVersion >= (USB_BUSIF_USBDI_VERSION_2 as USHORT) {
            if (RequestedSize as usize) < core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V2>() {
                Status = STATUS_BUFFER_OVERFLOW;
            } else {
                (*Bus).EnumLogEntry = Some(UcxBusEnumLogEntry);
                FilledSize = core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V2>() as USHORT;
                FilledVersion = (USB_BUSIF_USBDI_VERSION_2) as USHORT;
            }
        }

        /* Anything newer is served as version 3 */
        if NT_SUCCESS!(Status) && RequestedVersion >= (USB_BUSIF_USBDI_VERSION_3 as USHORT) {
            if (RequestedSize as usize) < core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V3>() {
                Status = STATUS_BUFFER_OVERFLOW;
            } else {
                (*Bus).QueryBusTimeEx = Some(UcxBusQueryBusTimeEx);
                (*Bus).QueryControllerType = Some(UcxBusQueryControllerType);
                FilledSize = core::mem::size_of::<USB_BUS_INTERFACE_USBDI_V3>() as USHORT;
                FilledVersion = (USB_BUSIF_USBDI_VERSION_3) as USHORT;
            }
        }
    }

    if !NT_SUCCESS!(Status) {
        DPRINT1!(
            "USBDI interface query size %u version %u failed 0x%lx, served version %u\n",
            RequestedSize as core::ffi::c_uint,
            RequestedVersion as core::ffi::c_uint,
            Status,
            FilledVersion as core::ffi::c_uint
        );
    }

    (*ExposedInterface).Size = FilledSize;
    (*ExposedInterface).Version = FilledVersion;
    return Status;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientOffloadSelectXrbAllocate(
    ClientHandle: USBD_CLIENT_HANDLE,
    ConfigurationHandle: USBD_CONFIGURATION_HANDLE,
    InterfaceEntry: PUSBD_INTERFACE_LIST_ENTRY,
    OffloadedEndpoints: ULONG,
    Urb: *mut PURB,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(ClientHandle);
    UNREFERENCED_PARAMETER!(ConfigurationHandle);
    UNREFERENCED_PARAMETER!(InterfaceEntry);
    UNREFERENCED_PARAMETER!(OffloadedEndpoints);

    /* No controller here offers endpoint offload */
    *Urb = core::ptr::null_mut();
    return STATUS_NOT_SUPPORTED;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientOffloadSelectXrbAllocate(
    ClientHandle: USBD_CLIENT_HANDLE,
    ConfigurationHandle: USBD_CONFIGURATION_HANDLE,
    InterfaceEntry: PUSBD_INTERFACE_LIST_ENTRY,
    OffloadedEndpoints: ULONG,
    Urb: *mut PURB,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(ClientHandle);
    UNREFERENCED_PARAMETER!(ConfigurationHandle);
    UNREFERENCED_PARAMETER!(InterfaceEntry);
    UNREFERENCED_PARAMETER!(OffloadedEndpoints);

    /* No controller here offers endpoint offload */
    *Urb = core::ptr::null_mut();
    return STATUS_NOT_SUPPORTED;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientOffloadNotifyXrbAllocate(
    ClientHandle: USBD_CLIENT_HANDLE,
    PipeHandle: USBD_PIPE_HANDLE,
    Flags: ULONG,
    Urb: *mut PURB,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(ClientHandle);
    UNREFERENCED_PARAMETER!(PipeHandle);
    UNREFERENCED_PARAMETER!(Flags);

    *Urb = core::ptr::null_mut();
    return STATUS_NOT_SUPPORTED;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientOffloadNotifyXrbAllocate(
    ClientHandle: USBD_CLIENT_HANDLE,
    PipeHandle: USBD_PIPE_HANDLE,
    Flags: ULONG,
    Urb: *mut PURB,
) -> NTSTATUS {
    UNREFERENCED_PARAMETER!(ClientHandle);
    UNREFERENCED_PARAMETER!(PipeHandle);
    UNREFERENCED_PARAMETER!(Flags);

    *Urb = core::ptr::null_mut();
    return STATUS_NOT_SUPPORTED;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxFillClientInterface603(Handle: *mut UcxUsbdHandle, Interface: PUSBD_CLIENT_INTERFACE) {
    let Extended: PUSBD_CLIENT_INTERFACE_603 = Interface as PUSBD_CLIENT_INTERFACE_603;
    let mut Size: USHORT = core::mem::size_of::<USBD_CLIENT_INTERFACE>() as USHORT;
    let mut Version: USHORT = (USBD_CLIENT_INTERFACE_VERSION) as USHORT;

    if (*Interface).Header.Version >= (USBD_CLIENT_INTERFACE_VERSION_603 as USHORT) &&
        ((*Interface).Header.Size) as i32 >= USBD_CLIENT_INTERFACE_603_SIZE_SECURE
    {
        (*Extended).SecureIsochXrbAllocate = Some(UcxClientAllocIsochUrb);
        if (*Handle).m_VerifierEnabled != 0 {
            (*Handle).m_VerifierFailSecureTransfer = (*Extended).VerifierFailSecureTransferSupport;
        }

        Size = (USBD_CLIENT_INTERFACE_603_SIZE_SECURE) as USHORT;
        Version = (USBD_CLIENT_INTERFACE_VERSION_603) as USHORT;

        if (*Interface).Header.Size as usize >= core::mem::size_of::<USBD_CLIENT_INTERFACE_603>() {
            (*Extended).OffloadSelectInterfaceXrbAllocate = Some(UcxClientOffloadSelectXrbAllocate);
            (*Extended).OffloadNotificationXrbAllocate = Some(UcxClientOffloadNotifyXrbAllocate);
            if (*Handle).m_VerifierEnabled != 0 {
                (*Handle).m_VerifierFailEndpointOffload = (*Extended).VerifierFailEndpointOffload;
            }

            Size = core::mem::size_of::<USBD_CLIENT_INTERFACE_603>() as USHORT;
        }
    }

    (*Interface).Header.Size = Size;
    (*Interface).Header.Version = Version;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxFillClientInterface603(Handle: *mut UcxUsbdHandle, Interface: PUSBD_CLIENT_INTERFACE) {
    let Extended: PUSBD_CLIENT_INTERFACE_603 = Interface as PUSBD_CLIENT_INTERFACE_603;
    let mut Size: USHORT = core::mem::size_of::<USBD_CLIENT_INTERFACE>() as USHORT;
    let mut Version: USHORT = (USBD_CLIENT_INTERFACE_VERSION) as USHORT;

    if (*Interface).Header.Version >= (USBD_CLIENT_INTERFACE_VERSION_603 as USHORT) &&
        ((*Interface).Header.Size) as i32 >= USBD_CLIENT_INTERFACE_603_SIZE_SECURE
    {
        (*Extended).SecureIsochXrbAllocate = Some(UcxClientAllocIsochUrb);
        if (*Handle).m_VerifierEnabled != 0 {
            (*Handle).m_VerifierFailSecureTransfer = (*Extended).VerifierFailSecureTransferSupport;
        }

        Size = (USBD_CLIENT_INTERFACE_603_SIZE_SECURE) as USHORT;
        Version = (USBD_CLIENT_INTERFACE_VERSION_603) as USHORT;

        if (*Interface).Header.Size as usize >= core::mem::size_of::<USBD_CLIENT_INTERFACE_603>() {
            (*Extended).OffloadSelectInterfaceXrbAllocate = Some(UcxClientOffloadSelectXrbAllocate);
            (*Extended).OffloadNotificationXrbAllocate = Some(UcxClientOffloadNotifyXrbAllocate);
            if (*Handle).m_VerifierEnabled != 0 {
                (*Handle).m_VerifierFailEndpointOffload = (*Extended).VerifierFailEndpointOffload;
            }

            Size = core::mem::size_of::<USBD_CLIENT_INTERFACE_603>() as USHORT;
        }
    }

    (*Interface).Header.Size = Size;
    (*Interface).Header.Version = Version;
}

#[no_mangle]
pub unsafe extern "system" fn UcxEvtQueryUsbdClientInterface(
    Device: WDFDEVICE,
    InterfaceType: LPGUID,
    ExposedInterface: PINTERFACE,
    ExposedInterfaceSpecificData: PVOID,
) -> NTSTATUS {
    let mut RootHub: *mut UcxRootHub = (*UcxGetRootHubPdoContext(Device)).RootHub;
    let mut UsbDevice: *mut UcxUsbDevice = core::ptr::null_mut();

    UNREFERENCED_PARAMETER!(InterfaceType);

    let mut UsbDevice: *mut UcxUsbDevice = if ExposedInterfaceSpecificData != core::ptr::null_mut() {
        UcxUsbDevice::FromHandle(ExposedInterfaceSpecificData as UCXUSBDEVICE)
    } else {
        (*RootHub).Device()
    };
    UsbDevice = UsbDevice;

    let UsbDevice: *mut UcxUsbDevice = UsbDevice;
    return UcxUsbdHandle::CreateFromQuery(RootHub, UsbDevice, ExposedInterface as PUSBD_CLIENT_INTERFACE);
}
#[no_mangle]
pub unsafe extern "system" fn UcxDropLeakedUsbdHandles(Device: *mut UcxUsbDevice) {
    let Verifying: BOOLEAN = (*(*Device).m_Controller).m_DriverVerifierEnabled;
    let mut Handle: *mut UcxUsbdHandle;
    let mut Entry: PLIST_ENTRY;

    let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_UsbdHandleLock));

    Entry = (*Device).m_UsbdHandleList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_UsbdHandleList) {
        Handle = CONTAINING_RECORD!(Entry, UcxUsbdHandle, m_DeviceLink) as *mut UcxUsbdHandle;

        DPRINT1!("USBD handle %p of client %p leaked on device %p\n", Handle, (*Handle).m_ClientDeviceObject, Device);

        if Verifying != 0 || (*Handle).m_VerifierEnabled != 0 {
            KeBugCheckEx(UCX_BUGCHECK_USB3,
                         (UCX_USB3_HANDLE_LEAKED) as ULONG_PTR,
                         Handle as ULONG_PTR,
                         (*Handle).m_ClientDeviceObject as ULONG_PTR,
                         0);
        }

        ObDereferenceObject(((*Handle).m_ClientDeviceObject).cast());
        (*Handle).m_Orphaned = TRUE;

        Entry = (*Entry).Flink;
    }
}
#[no_mangle]
pub unsafe extern "system" fn UcxAnyUsbdHandleHasVerifier(Device: *mut UcxUsbDevice) -> BOOLEAN {
    let mut Entry: PLIST_ENTRY;

    Entry = (*Device).m_UsbdHandleList.Flink;
    while Entry != core::ptr::addr_of_mut!((*Device).m_UsbdHandleList) {
        if (*((Entry as *mut u8).sub(core::mem::offset_of!(UcxUsbdHandle, m_DeviceLink)) as *mut UcxUsbdHandle)).m_VerifierEnabled != 0 {
            return TRUE;
        }
        Entry = (*Entry).Flink;
    }

    return FALSE;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxDeleteXrbMemory(Xrb: *mut UcxXrbPreamble) {
    let Memory: WDFMEMORY = (*Xrb).Memory;
    let Handle: *mut UcxUsbdHandle = (*Xrb).Handle;
    let HandleMemory: WDFMEMORY = (*Handle).m_Memory;

    /* After unregister KMDF already deleted it along with the handle storage */
    if (*Handle).m_Unregistered == 0 {
        WdfObjectDelete((Memory).cast());
    }

    WdfObjectDereference((Memory).cast());
    WdfObjectDereference((HandleMemory).cast());
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxDeleteXrbMemory(Xrb: *mut UcxXrbPreamble) {
    let Memory: WDFMEMORY = (*Xrb).Memory;
    let Handle: *mut UcxUsbdHandle = (*Xrb).Handle;
    let HandleMemory: WDFMEMORY = (*Handle).m_Memory;

    /* After unregister KMDF already deleted it along with the handle storage */
    if (*Handle).m_Unregistered == 0 {
        WdfObjectDelete((Memory).cast());
    }

    WdfObjectDereference((Memory).cast());
    WdfObjectDereference((HandleMemory).cast());
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientAllocUrb(ClientHandle: USBD_CLIENT_HANDLE, Urb: *mut PURB) -> NTSTATUS {
    let mut Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let mut RequestAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    *Urb = core::ptr::null_mut();

    Status = (*Handle).AllocateXrb(
        core::mem::size_of::<UcxXrbPreamble>() as ULONG + core::mem::size_of::<URB>() as ULONG,
        UCX_XRB_KIND_PLAIN as ULONG,
        core::ptr::addr_of_mut!(Xrb),
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    /* Carries the HCD's request context like every other request it gets */
    RequestAttributes = (*(*Handle).m_RootHub).m_Config.WdfRequestAttributes;
    RequestAttributes.ParentObject = ((*Handle).m_RootHubPdo).cast();

    Status = WdfRequestCreate(
        core::ptr::addr_of_mut!(RequestAttributes),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*Xrb).Request),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("XRB request creation for handle %p failed 0x%lx\n", Handle, Status);
        UcxDeleteXrbMemory(Xrb);
        return Status;
    }

    (*Handle).TrackXrb(Xrb);
    *Urb = UcxUrbFromXrb(Xrb);
    return STATUS_SUCCESS as NTSTATUS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientAllocUrb(ClientHandle: USBD_CLIENT_HANDLE, Urb: *mut PURB) -> NTSTATUS {
    let mut Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let mut RequestAttributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    *Urb = core::ptr::null_mut();

    Status = (*Handle).AllocateXrb(
        core::mem::size_of::<UcxXrbPreamble>() as ULONG + core::mem::size_of::<URB>() as ULONG,
        UCX_XRB_KIND_PLAIN as ULONG,
        core::ptr::addr_of_mut!(Xrb),
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    /* Carries the HCD's request context like every other request it gets */
    RequestAttributes = (*(*Handle).m_RootHub).m_Config.WdfRequestAttributes;
    RequestAttributes.ParentObject = ((*Handle).m_RootHubPdo).cast();

    Status = WdfRequestCreate(
        core::ptr::addr_of_mut!(RequestAttributes),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*Xrb).Request),
    );
    if !NT_SUCCESS!(Status) {
        DPRINT1!("XRB request creation for handle %p failed 0x%lx\n", Handle, Status);
        UcxDeleteXrbMemory(Xrb);
        return Status;
    }

    (*Handle).TrackXrb(Xrb);
    *Urb = UcxUrbFromXrb(Xrb);
    return STATUS_SUCCESS as NTSTATUS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientAllocIsochUrb(
    ClientHandle: USBD_CLIENT_HANDLE,
    NumberOfIsochPackets: ULONG,
    Urb: *mut PURB,
) -> NTSTATUS {
    let Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    *Urb = core::ptr::null_mut();

    Status = (*Handle).AllocateXrb(
        core::mem::size_of::<UcxXrbPreamble>() as ULONG + (GET_ISO_URB_SIZE!((NumberOfIsochPackets))) as u32,
        UCX_XRB_KIND_ISO_PACKETS,
        core::ptr::addr_of_mut!(Xrb),
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    (*Handle).TrackXrb(Xrb);
    *Urb = UcxUrbFromXrb(Xrb);
    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientAllocIsochUrb(
    ClientHandle: USBD_CLIENT_HANDLE,
    NumberOfIsochPackets: ULONG,
    Urb: *mut PURB,
) -> NTSTATUS {
    let Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    *Urb = core::ptr::null_mut();

    Status = (*Handle).AllocateXrb(
        core::mem::size_of::<UcxXrbPreamble>() as ULONG + (GET_ISO_URB_SIZE!((NumberOfIsochPackets))) as u32,
        UCX_XRB_KIND_ISO_PACKETS,
        core::ptr::addr_of_mut!(Xrb),
    );
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    (*Handle).TrackXrb(Xrb);
    *Urb = UcxUrbFromXrb(Xrb);
    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "stdcall" fn UcxFillInterfaceInformation(Info: PUSBD_INTERFACE_INFORMATION, Descriptor: PUSB_INTERFACE_DESCRIPTOR, Pipes: ULONG) {
    let mut Index: ULONG;

    (*Info).InterfaceNumber = (*Descriptor).bInterfaceNumber;
    (*Info).AlternateSetting = (*Descriptor).bAlternateSetting;
    (*Info).NumberOfPipes = Pipes;
    (*Info).Length = GET_USBD_INTERFACE_SIZE!((Pipes)) as USHORT;

    Index = 0;
    while Index < Pipes {
        let PipeInfo = core::ptr::addr_of_mut!((*Info).Pipes).cast::<USBD_PIPE_INFORMATION>().add(Index as usize);
        (*PipeInfo).MaximumTransferSize = MAXULONG;
        (*PipeInfo).PipeFlags = 0;
        Index += 1;
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn UcxFillInterfaceInformation(Info: PUSBD_INTERFACE_INFORMATION, Descriptor: PUSB_INTERFACE_DESCRIPTOR, Pipes: ULONG) {
    let mut Index: ULONG;

    (*Info).InterfaceNumber = (*Descriptor).bInterfaceNumber;
    (*Info).AlternateSetting = (*Descriptor).bAlternateSetting;
    (*Info).NumberOfPipes = Pipes;
    (*Info).Length = GET_USBD_INTERFACE_SIZE!((Pipes)) as USHORT;

    Index = 0;
    while Index < Pipes {
        let PipeInfo = core::ptr::addr_of_mut!((*Info).Pipes).cast::<USBD_PIPE_INFORMATION>().add(Index as usize);
        (*PipeInfo).MaximumTransferSize = MAXULONG;
        (*PipeInfo).PipeFlags = 0;
        Index += 1;
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientSelectConfigXrbBuild(
    ClientHandle: USBD_CLIENT_HANDLE,
    ConfigurationDescriptor: PUSB_CONFIGURATION_DESCRIPTOR,
    InterfaceList: PUSBD_INTERFACE_LIST_ENTRY,
    UrbOut: *mut PURB,
) -> NTSTATUS {
    let mut Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let Strict: BOOLEAN = (((*Handle).m_ContractVersion >= USBD_CLIENT_CONTRACT_VERSION_602) as u8) as BOOLEAN;
    let mut Entry: PUSBD_INTERFACE_LIST_ENTRY = core::ptr::null_mut();
    let mut Info: PUSBD_INTERFACE_INFORMATION = core::ptr::null_mut();
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut End: PUCHAR = core::ptr::null_mut();
    let mut Interfaces: ULONG = 0;
    let mut Pipes: ULONG = 0;
    let mut Size: USHORT = 0;
    let mut Urb: PURB = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    *UrbOut = core::ptr::null_mut();

    /* Sizes add up in 16 bits, as the structure lengths are 16 bit */
    Size = (core::mem::size_of::<UcxXrbPreamble>()
        + core::mem::size_of::<_URB_SELECT_CONFIGURATION>()
        - core::mem::size_of::<USBD_INTERFACE_INFORMATION>()) as USHORT;

    Entry = InterfaceList;
    while !(*Entry).InterfaceDescriptor.is_null() {
        Pipes = Pipes.wrapping_add((*(*Entry).InterfaceDescriptor).bNumEndpoints as ULONG);
        if Pipes > UCX_MAX_SELECT_PIPES {
            DPRINT1!("Select config for handle %p has too many pipes\n", Handle);
            return STATUS_INVALID_PARAMETER;
        }

        if Strict != 0 && !(*Entry).Interface.is_null() {
            DPRINT1!("Select config entry %p for handle %p already has an interface\n", Entry, Handle);
            return STATUS_INVALID_PARAMETER;
        }

        Size = Size.wrapping_add(GET_USBD_INTERFACE_SIZE!(((*(*Entry).InterfaceDescriptor).bNumEndpoints)) as USHORT);

        let InterfacesOld: ULONG = Interfaces;
        Interfaces = Interfaces.wrapping_add(1);
        if InterfacesOld > UCX_MAX_SELECT_INTERFACES {
            DPRINT1!("Select config for handle %p has too many interfaces\n", Handle);
            return STATUS_INVALID_PARAMETER;
        }
        Entry = Entry.add(1);
    }

    if Strict != 0 && !(*Entry).Interface.is_null() {
        DPRINT1!("Select config list end %p for handle %p has an interface\n", Entry, Handle);
        return STATUS_INVALID_PARAMETER;
    }

    Status = (*Handle).AllocateXrb((Size) as ULONG, UCX_XRB_KIND_CONFIG, core::ptr::addr_of_mut!(Xrb));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Urb = UcxUrbFromXrb(Xrb);
    End = (Xrb as PUCHAR).add(Size as usize);
    Info = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectConfiguration.Interface);

    Entry = InterfaceList;
    while !(*Entry).InterfaceDescriptor.is_null() {
        /* The descriptor may have changed since it was sized */
        let EntryPipes: ULONG = (*(*Entry).InterfaceDescriptor).bNumEndpoints as ULONG;

        if (Info as PUCHAR).add(GET_USBD_INTERFACE_SIZE!((EntryPipes)) as usize) > End {
            DPRINT1!("Interface descriptor %p grew while building select config\n", (*Entry).InterfaceDescriptor);
            UcxDeleteXrbMemory(Xrb);
            return STATUS_INVALID_PARAMETER;
        }

        UcxFillInterfaceInformation(Info, (*Entry).InterfaceDescriptor, EntryPipes);
        (*Entry).Interface = Info;
        Info = (((Info as PUCHAR).add((*Info).Length as usize)) as PUSBD_INTERFACE_INFORMATION);
        Entry = Entry.add(1);
    }

    (*Urb).__bindgen_anon_1.UrbHeader.Length = ((Size as usize).wrapping_sub(core::mem::size_of::<UcxXrbPreamble>())) as USHORT;
    (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_SELECT_CONFIGURATION as u16);
    (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationDescriptor = ConfigurationDescriptor;

    (*Handle).TrackXrb(Xrb);
    *UrbOut = Urb;
    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientSelectConfigXrbBuild(
    ClientHandle: USBD_CLIENT_HANDLE,
    ConfigurationDescriptor: PUSB_CONFIGURATION_DESCRIPTOR,
    InterfaceList: PUSBD_INTERFACE_LIST_ENTRY,
    UrbOut: *mut PURB,
) -> NTSTATUS {
    let mut Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let Strict: BOOLEAN = (((*Handle).m_ContractVersion >= USBD_CLIENT_CONTRACT_VERSION_602) as u8) as BOOLEAN;
    let mut Entry: PUSBD_INTERFACE_LIST_ENTRY = core::ptr::null_mut();
    let mut Info: PUSBD_INTERFACE_INFORMATION = core::ptr::null_mut();
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut End: PUCHAR = core::ptr::null_mut();
    let mut Interfaces: ULONG = 0;
    let mut Pipes: ULONG = 0;
    let mut Size: USHORT = 0;
    let mut Urb: PURB = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    *UrbOut = core::ptr::null_mut();

    /* Sizes add up in 16 bits, as the structure lengths are 16 bit */
    Size = (core::mem::size_of::<UcxXrbPreamble>()
        + core::mem::size_of::<_URB_SELECT_CONFIGURATION>()
        - core::mem::size_of::<USBD_INTERFACE_INFORMATION>()) as USHORT;

    Entry = InterfaceList;
    while !(*Entry).InterfaceDescriptor.is_null() {
        Pipes = Pipes.wrapping_add((*(*Entry).InterfaceDescriptor).bNumEndpoints as ULONG);
        if Pipes > UCX_MAX_SELECT_PIPES {
            DPRINT1!("Select config for handle %p has too many pipes\n", Handle);
            return STATUS_INVALID_PARAMETER;
        }

        if Strict != 0 && !(*Entry).Interface.is_null() {
            DPRINT1!("Select config entry %p for handle %p already has an interface\n", Entry, Handle);
            return STATUS_INVALID_PARAMETER;
        }

        Size = Size.wrapping_add(GET_USBD_INTERFACE_SIZE!(((*(*Entry).InterfaceDescriptor).bNumEndpoints)) as USHORT);

        let InterfacesOld: ULONG = Interfaces;
        Interfaces = Interfaces.wrapping_add(1);
        if InterfacesOld > UCX_MAX_SELECT_INTERFACES {
            DPRINT1!("Select config for handle %p has too many interfaces\n", Handle);
            return STATUS_INVALID_PARAMETER;
        }
        Entry = Entry.add(1);
    }

    if Strict != 0 && !(*Entry).Interface.is_null() {
        DPRINT1!("Select config list end %p for handle %p has an interface\n", Entry, Handle);
        return STATUS_INVALID_PARAMETER;
    }

    Status = (*Handle).AllocateXrb((Size) as ULONG, UCX_XRB_KIND_CONFIG, core::ptr::addr_of_mut!(Xrb));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Urb = UcxUrbFromXrb(Xrb);
    End = (Xrb as PUCHAR).add(Size as usize);
    Info = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectConfiguration.Interface);

    Entry = InterfaceList;
    while !(*Entry).InterfaceDescriptor.is_null() {
        /* The descriptor may have changed since it was sized */
        let EntryPipes: ULONG = (*(*Entry).InterfaceDescriptor).bNumEndpoints as ULONG;

        if (Info as PUCHAR).add(GET_USBD_INTERFACE_SIZE!((EntryPipes)) as usize) > End {
            DPRINT1!("Interface descriptor %p grew while building select config\n", (*Entry).InterfaceDescriptor);
            UcxDeleteXrbMemory(Xrb);
            return STATUS_INVALID_PARAMETER;
        }

        UcxFillInterfaceInformation(Info, (*Entry).InterfaceDescriptor, EntryPipes);
        (*Entry).Interface = Info;
        Info = (((Info as PUCHAR).add((*Info).Length as usize)) as PUSBD_INTERFACE_INFORMATION);
        Entry = Entry.add(1);
    }

    (*Urb).__bindgen_anon_1.UrbHeader.Length = ((Size as usize).wrapping_sub(core::mem::size_of::<UcxXrbPreamble>())) as USHORT;
    (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_SELECT_CONFIGURATION as u16);
    (*Urb).__bindgen_anon_1.UrbSelectConfiguration.ConfigurationDescriptor = ConfigurationDescriptor;

    (*Handle).TrackXrb(Xrb);
    *UrbOut = Urb;
    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientSelectInterfaceXrbBuild(ClientHandle: USBD_CLIENT_HANDLE, ConfigurationHandle: USBD_CONFIGURATION_HANDLE, InterfaceEntry: PUSBD_INTERFACE_LIST_ENTRY, UrbOut: *mut PURB) -> NTSTATUS {
    let mut Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let mut Info: PUSBD_INTERFACE_INFORMATION;
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut Pipes: ULONG;
    let mut Size: USHORT;
    let mut Urb: PURB;
    let mut Status: NTSTATUS;

    *UrbOut = core::ptr::null_mut();

    if (*InterfaceEntry).InterfaceDescriptor.is_null() || !(*InterfaceEntry).Interface.is_null() {
        DPRINT1!("Select interface entry %p for handle %p is malformed\n", InterfaceEntry, Handle);
        return STATUS_INVALID_PARAMETER;
    }

    Pipes = (*(*InterfaceEntry).InterfaceDescriptor).bNumEndpoints as ULONG;
    if Pipes > UCX_MAX_SELECT_PIPES {
        DPRINT1!("Select interface for handle %p has %lu pipes\n", Handle, Pipes);
        return STATUS_INVALID_PARAMETER;
    }

    /* With no pipes this is shorter than the URB structure, like the public macro */
    Size = (core::mem::size_of::<UcxXrbPreamble>() as ULONG + (GET_SELECT_INTERFACE_REQUEST_SIZE!(Pipes)) as u32) as USHORT;

    Status = (*Handle).AllocateXrb((Size) as ULONG, UCX_XRB_KIND_ALT_SETTING, core::ptr::addr_of_mut!(Xrb));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Urb = UcxUrbFromXrb(Xrb);
    Info = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectInterface.Interface);
    UcxFillInterfaceInformation(Info, (*InterfaceEntry).InterfaceDescriptor, Pipes);
    (*InterfaceEntry).Interface = Info;

    (*Urb).__bindgen_anon_1.UrbHeader.Length = (Size as usize - core::mem::size_of::<UcxXrbPreamble>()) as USHORT;
    (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_SELECT_INTERFACE as u16);
    (*Urb).__bindgen_anon_1.UrbSelectInterface.ConfigurationHandle = ConfigurationHandle;

    (*Handle).TrackXrb(Xrb);
    *UrbOut = Urb;
    return STATUS_SUCCESS;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientSelectInterfaceXrbBuild(ClientHandle: USBD_CLIENT_HANDLE, ConfigurationHandle: USBD_CONFIGURATION_HANDLE, InterfaceEntry: PUSBD_INTERFACE_LIST_ENTRY, UrbOut: *mut PURB) -> NTSTATUS {
    let mut Handle: *mut UcxUsbdHandle = UcxUsbdHandle::FromClientHandle(ClientHandle);
    let mut Info: PUSBD_INTERFACE_INFORMATION;
    let mut Xrb: *mut UcxXrbPreamble = core::ptr::null_mut();
    let mut Pipes: ULONG;
    let mut Size: USHORT;
    let mut Urb: PURB;
    let mut Status: NTSTATUS;

    *UrbOut = core::ptr::null_mut();

    if (*InterfaceEntry).InterfaceDescriptor.is_null() || !(*InterfaceEntry).Interface.is_null() {
        DPRINT1!("Select interface entry %p for handle %p is malformed\n", InterfaceEntry, Handle);
        return STATUS_INVALID_PARAMETER;
    }

    Pipes = (*(*InterfaceEntry).InterfaceDescriptor).bNumEndpoints as ULONG;
    if Pipes > UCX_MAX_SELECT_PIPES {
        DPRINT1!("Select interface for handle %p has %lu pipes\n", Handle, Pipes);
        return STATUS_INVALID_PARAMETER;
    }

    /* With no pipes this is shorter than the URB structure, like the public macro */
    Size = (core::mem::size_of::<UcxXrbPreamble>() as ULONG + (GET_SELECT_INTERFACE_REQUEST_SIZE!(Pipes)) as u32) as USHORT;

    Status = (*Handle).AllocateXrb((Size) as ULONG, UCX_XRB_KIND_ALT_SETTING, core::ptr::addr_of_mut!(Xrb));
    if !NT_SUCCESS!(Status) {
        return Status;
    }

    Urb = UcxUrbFromXrb(Xrb);
    Info = core::ptr::addr_of_mut!((*Urb).__bindgen_anon_1.UrbSelectInterface.Interface);
    UcxFillInterfaceInformation(Info, (*InterfaceEntry).InterfaceDescriptor, Pipes);
    (*InterfaceEntry).Interface = Info;

    (*Urb).__bindgen_anon_1.UrbHeader.Length = (Size as usize - core::mem::size_of::<UcxXrbPreamble>()) as USHORT;
    (*Urb).__bindgen_anon_1.UrbHeader.Function = (URB_FUNCTION_SELECT_INTERFACE as u16);
    (*Urb).__bindgen_anon_1.UrbSelectInterface.ConfigurationHandle = ConfigurationHandle;

    (*Handle).TrackXrb(Xrb);
    *UrbOut = Urb;
    return STATUS_SUCCESS;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientReleaseUrb(Urb: PURB) {
    let Xrb: *mut UcxXrbPreamble = UcxXrbFromUrb(Urb);
    let Handle: *mut UcxUsbdHandle = (*Xrb).Handle;

    if (*Xrb).Signature != UCX_XRB_SIGNATURE {
        DPRINT1!("Freeing corrupted XRB for URB %p\n", Urb);
        KeBugCheckEx(
            UCX_BUGCHECK_USB3,
            UCX_USB3_XRB_CORRUPTED,
            0,
            (Urb) as ULONG_PTR,
            ((*Handle).m_ClientDeviceObject) as ULONG_PTR,
        );
    }

    if (*Xrb).State != UCX_XRB_IDLE {
        DPRINT1!("Freeing URB %p while it is still active\n", Urb);
        KeBugCheckEx(
            UCX_BUGCHECK_USB3,
            UCX_USB3_ACTIVE_URB_REUSED,
            0,
            (Urb) as ULONG_PTR,
            ((*Handle).m_ClientDeviceObject) as ULONG_PTR,
        );
    }

    if (*Handle).m_TrackXrbs != 0 {
        let Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Handle).m_XrbLock));

        RemoveEntryList(core::ptr::addr_of_mut!((*Xrb).TrackingLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*Xrb).TrackingLink));
    }

    if (*Xrb).Request != core::ptr::null_mut() {
        WdfObjectDelete(((*Xrb).Request).cast());
        (*Xrb).Request = core::ptr::null_mut();
    }

    UcxDeleteXrbMemory(Xrb);
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientReleaseUrb(Urb: PURB) {
    let Xrb: *mut UcxXrbPreamble = UcxXrbFromUrb(Urb);
    let Handle: *mut UcxUsbdHandle = (*Xrb).Handle;

    if (*Xrb).Signature != UCX_XRB_SIGNATURE {
        DPRINT1!("Freeing corrupted XRB for URB %p\n", Urb);
        KeBugCheckEx(
            UCX_BUGCHECK_USB3,
            (UCX_USB3_XRB_CORRUPTED) as ULONG_PTR,
            0,
            (Urb) as ULONG_PTR,
            ((*Handle).m_ClientDeviceObject) as ULONG_PTR,
        );
    }

    if (*Xrb).State != UCX_XRB_IDLE {
        DPRINT1!("Freeing URB %p while it is still active\n", Urb);
        KeBugCheckEx(
            UCX_BUGCHECK_USB3,
            (UCX_USB3_ACTIVE_URB_REUSED) as ULONG_PTR,
            0,
            (Urb) as ULONG_PTR,
            ((*Handle).m_ClientDeviceObject) as ULONG_PTR,
        );
    }

    if (*Handle).m_TrackXrbs != 0 {
        let Guard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Handle).m_XrbLock));

        RemoveEntryList(core::ptr::addr_of_mut!((*Xrb).TrackingLink));
        UcxClearListEntry(core::ptr::addr_of_mut!((*Xrb).TrackingLink));
    }

    if (*Xrb).Request != core::ptr::null_mut() {
        WdfObjectDelete(((*Xrb).Request).cast());
        (*Xrb).Request = core::ptr::null_mut();
    }

    UcxDeleteXrbMemory(Xrb);
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn UcxClientUnregister(ClientHandle: USBD_CLIENT_HANDLE) {
    (*UcxUsbdHandle::FromClientHandle(ClientHandle)).Unregister();
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn UcxClientUnregister(ClientHandle: USBD_CLIENT_HANDLE) {
    (*UcxUsbdHandle::FromClientHandle(ClientHandle)).Unregister();
}

impl UcxUsbdHandle {
    pub unsafe fn CreateFromQuery(RootHub: *mut UcxRootHub, Device: *mut UcxUsbDevice, Interface: PUSBD_CLIENT_INTERFACE) -> NTSTATUS {
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Handle: *mut UcxUsbdHandle = core::ptr::null_mut();
        let mut Memory: WDFMEMORY = core::mem::zeroed();
        let mut Buffer: PVOID = core::ptr::null_mut();
        let mut Status: NTSTATUS = 0;

        PAGED_CODE!();

        if (((*Interface).Header.Size) as u32) < core::mem::size_of::<USBD_CLIENT_INTERFACE>() as ULONG {
            DPRINT1!("USBD client interface size %u, expected at least %u\n",
                    (*Interface).Header.Size as core::ffi::c_uint, core::mem::size_of::<USBD_CLIENT_INTERFACE>() as ULONG);
            return STATUS_BUFFER_TOO_SMALL;
        }

        if (*Interface).Header.Version < (USBD_CLIENT_INTERFACE_VERSION as USHORT) {
            DPRINT1!("USBD client interface version %u is not supported\n", (*Interface).Header.Version as core::ffi::c_uint);
            return STATUS_NOT_SUPPORTED;
        }

        if (*Interface).DeviceObject.is_null() || (*Interface).PoolTag == 0 {
            DPRINT1!("USBD client registration with device object %p, tag 0x%lx\n",
                    (*Interface).DeviceObject, (*Interface).PoolTag);
            return STATUS_INVALID_PARAMETER;
        }

        WDF_OBJECT_ATTRIBUTES_INIT(core::ptr::addr_of_mut!(Attributes));
        Attributes.ParentObject = ((*Device).m_Handle).cast();

        Status = WdfMemoryCreate(core::ptr::addr_of_mut!(Attributes), NonPagedPool, (*Interface).PoolTag, (core::mem::size_of::<UcxUsbdHandle>() as SIZE_T) as _, core::ptr::addr_of_mut!(Memory), core::ptr::addr_of_mut!(Buffer));
        if !NT_SUCCESS!(Status) {
            DPRINT1!("USBD handle allocation for device %p failed 0x%lx\n", Device, Status);
            return Status;
        }

        /* The handle has to outlive the USB device it was registered against */
        WdfObjectReference((Memory).cast());

        RtlZeroMemory!(Buffer, core::mem::size_of::<UcxUsbdHandle>() as SIZE_T);
        Handle = UcxUsbdHandle__new_in_0(Buffer as *mut UcxUsbdHandle);
        (*Handle).m_ClientDeviceObject = (*Interface).DeviceObject;
        (*Handle).m_PoolTag = (*Interface).PoolTag;
        (*Handle).m_ContractVersion = (*Interface).ClientContractVersion;
        (*Handle).m_ClientContext = (*Interface).ClientContext;
        (*Handle).m_Device = Device;
        (*Handle).m_Controller = (*Device).m_Controller;
        (*Handle).m_Memory = Memory;
        (*Handle).m_RootHub = RootHub;
        (*Handle).m_RootHubPdo = (*RootHub).Pdo();
        KeInitializeSpinLock(core::ptr::addr_of_mut!((*Handle).m_XrbLock));
        InitializeListHead(core::ptr::addr_of_mut!((*Handle).m_XrbList));

        if (*Interface).VerifierEnabled != 0 {
            (*Handle).m_VerifierEnabled = TRUE;
            (*Handle).m_VerifierFailRegistration = (*Interface).VerifierFailRegistration;
            (*Handle).m_VerifierFailChainedMdl = (*Interface).VerifierFailChainedMdlSupport;
            (*Handle).m_VerifierFailStaticStreamSupport = (*Interface).VerifierFailStaticStreamSupport;
            (*Handle).m_VerifierStaticStreamCountOverride = (*Interface).VerifierStaticStreamCountOverride;
            (*Handle).m_VerifierFailEnableStaticStreams = (*Interface).VerifierFailEnableStaticStreams;
        }

        (*Handle).m_TrackXrbs = (((*Handle).m_VerifierEnabled != 0) || ((*(*Device).m_Controller).m_DriverVerifierEnabled != 0)) as BOOLEAN;

        /* Not undone when the registration then fails */
        if (*Handle).m_VerifierEnabled != 0 {
            (*Device).TrackStaleHandles();
        }

        if UcxVerifierWantsFailure((*Handle).m_VerifierFailRegistration) != 0 {
            DPRINT1!("Verifier failed USBD client registration for device %p\n", Device);
            WdfObjectDelete((Memory).cast());
            WdfObjectDereference((Memory).cast());
            return UcxRandomErrorStatus();
        }

        (*Interface).Header.Context = core::ptr::null_mut();
        (*Interface).Header.InterfaceReference = Some(UcxInterfaceNoOp);
        (*Interface).Header.InterfaceDereference = Some(UcxInterfaceNoOp);
        (*Interface).Handle = Handle as USBD_CLIENT_HANDLE;
        (*Interface).Unregister = Some(UcxClientUnregister);
        (*Interface).AllocUrb = Some(UcxClientAllocUrb);
        (*Interface).AllocIsochUrb = Some(UcxClientAllocIsochUrb);
        (*Interface).AllocSelectConfigUrb = Some(UcxClientSelectConfigXrbBuild);
        (*Interface).AllocSelectInterfaceUrb = Some(UcxClientSelectInterfaceXrbBuild);
        (*Interface).ReleaseUrb = Some(UcxClientReleaseUrb);

        UcxFillClientInterface603(Handle, Interface);

        ObReferenceObject(((*Handle).m_ClientDeviceObject).cast());

        {
            let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*Device).m_UsbdHandleLock));

            InsertTailList(core::ptr::addr_of_mut!((*Device).m_UsbdHandleList), core::ptr::addr_of_mut!((*Handle).m_DeviceLink));
        }

        InterlockedIncrement(core::ptr::addr_of_mut!((*(*Device).m_Controller).m_UsbdInterfaceCount));
        DPRINT!("USBD client %p registered handle %p on device %p\n", (*Interface).DeviceObject, Handle, Device);
        return STATUS_SUCCESS;
    }
    pub unsafe fn Unregister(&mut self) {
        let this_: *mut Self = self;
        let Memory: WDFMEMORY = (*this_).m_Memory;

        if (*this_).m_Orphaned == 0 {
            {
                let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*(*this_).m_Device).m_UsbdHandleLock));

                RemoveEntryList(core::ptr::addr_of_mut!((*this_).m_DeviceLink));
                UcxClearListEntry(core::ptr::addr_of_mut!((*this_).m_DeviceLink));
            }

            ObDereferenceObject(((*this_).m_ClientDeviceObject).cast());
        }

        InterlockedDecrement(core::ptr::addr_of_mut!((*(*this_).m_Controller).m_UsbdInterfaceCount));

        /* Deleting the storage deletes every XRB still allocated under it */
        (*this_).m_Unregistered = TRUE;
        WdfObjectDelete((Memory).cast());
        WdfObjectDereference((Memory).cast());
    }
    pub unsafe fn AllocateXrb(&mut self, Size: ULONG, Type: ULONG, XrbOut: *mut *mut UcxXrbPreamble) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Attributes: WDF_OBJECT_ATTRIBUTES = core::mem::zeroed();
        let mut Xrb: *mut UcxXrbPreamble;
        let mut Memory: WDFMEMORY = core::mem::zeroed();
        let mut Buffer: PVOID = core::mem::zeroed();
        let mut Status: NTSTATUS;

        *XrbOut = core::ptr::null_mut();

        WDF_OBJECT_ATTRIBUTES_INIT(&mut Attributes);
        Attributes.ParentObject = ((*this_).m_Memory).cast();

        Status = WdfMemoryCreate(&mut Attributes, NonPagedPool, (*this_).m_PoolTag, (Size) as _, &mut Memory, &mut Buffer);
        if !NT_SUCCESS!(Status) {
            DPRINT1!("XRB allocation of %lu bytes for handle %p failed 0x%lx\n", Size, this_, Status);
            return Status;
        }

        /* Both released by the free call, which may come after unregister */
        WdfObjectReference((Memory).cast());
        WdfObjectReference(((*this_).m_Memory).cast());
        RtlZeroMemory!(Buffer, Size);

        Xrb = Buffer as *mut UcxXrbPreamble;
        (*Xrb).Signature = UCX_XRB_SIGNATURE;
        (*Xrb).TotalSize = Size;
        (*Xrb).ContractVersion = (*this_).m_ContractVersion;
        (*Xrb).Handle = this_;
        (*Xrb).State = UCX_XRB_IDLE;
        (*Xrb).Type = Type;
        (*Xrb).Memory = Memory;

        *XrbOut = Xrb;
        return STATUS_SUCCESS;
    }
    pub unsafe fn TrackXrb(&mut self, Xrb: *mut UcxXrbPreamble) {
        let this_: *mut Self = self;
        if (*this_).m_TrackXrbs == 0 {
            return;
        }

        let mut Guard: SpinLockGuard = SpinLockGuard__make_0(core::ptr::addr_of_mut!((*this_).m_XrbLock));
        InsertTailList(core::ptr::addr_of_mut!((*this_).m_XrbList), core::ptr::addr_of_mut!((*Xrb).TrackingLink));
    }
}
