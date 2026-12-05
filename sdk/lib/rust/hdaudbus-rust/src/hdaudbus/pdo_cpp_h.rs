use crate::hdaudbus::hdaudbus_cpp_h::AllocateItem;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_192875274563: [WCHAR; 36] = [0x0048, 0x0044, 0x0041, 0x0055, 0x0044, 0x0049, 0x004F, 0x005C, 0x0046, 0x0055, 0x004E, 0x0043, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0056, 0x0045, 0x004E, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0044, 0x0045, 0x0056, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0000];
pub static CPP_COM_WSTR_235A3CAEB75B: [WCHAR; 45] = [0x0048, 0x0044, 0x0041, 0x0055, 0x0044, 0x0049, 0x004F, 0x005C, 0x0046, 0x0055, 0x004E, 0x0043, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0056, 0x0045, 0x004E, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0044, 0x0045, 0x0056, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0052, 0x0045, 0x0056, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0000];
pub static CPP_COM_WSTR_359A9258C6B1: [WCHAR; 9] = [0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0000];
pub static CPP_COM_WSTR_68ACE559187B: [WCHAR; 42] = [0x0041, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0020, 0x006F, 0x006E, 0x0020, 0x0048, 0x0069, 0x0067, 0x0068, 0x0020, 0x0044, 0x0065, 0x0066, 0x0069, 0x006E, 0x0069, 0x0074, 0x0069, 0x006F, 0x006E, 0x0020, 0x0041, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0042, 0x0075, 0x0073, 0x0000];
pub static CPP_COM_WSTR_74A9A38879BB: [WCHAR; 27] = [0x0048, 0x0044, 0x0041, 0x0055, 0x0044, 0x0049, 0x004F, 0x005C, 0x0046, 0x0055, 0x004E, 0x0043, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0056, 0x0045, 0x004E, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0000];
pub static CPP_COM_WSTR_C029721D1F7B: [WCHAR; 18] = [0x0048, 0x0044, 0x0041, 0x0055, 0x0044, 0x0049, 0x004F, 0x005C, 0x0046, 0x0055, 0x004E, 0x0043, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0000];
pub static CPP_COM_WSTR_FB45A4493B98: [WCHAR; 48] = [0x0048, 0x0044, 0x0041, 0x0055, 0x0044, 0x0049, 0x004F, 0x005C, 0x0046, 0x0055, 0x004E, 0x0043, 0x005F, 0x0025, 0x0030, 0x0032, 0x0058, 0x0026, 0x0056, 0x0045, 0x004E, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0044, 0x0045, 0x0056, 0x005F, 0x0025, 0x0030, 0x0034, 0x0058, 0x0026, 0x0053, 0x0055, 0x0042, 0x0053, 0x0059, 0x0053, 0x005F, 0x0025, 0x0030, 0x0038, 0x0058, 0x0000];

use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVICE_CAPABILITIES, GUID, IoDeleteDevice, LPWSTR, PDEVICE_CAPABILITIES, PDEVICE_OBJECT, PIO_STACK_LOCATION, PIRP, PNP_BUS_INFORMATION, PPNP_BUS_INFORMATION};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn HDA_PDORemoveDevice(DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
    let DeviceExtension: PHDA_PDO_DEVICE_EXTENSION;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_PDO_DEVICE_EXTENSION;

    if (*DeviceExtension).ReportedMissing != 0 {
        if !(*DeviceExtension).AudioGroup.is_null() {
            (*(*DeviceExtension).AudioGroup).ChildPDO = core::ptr::null_mut();
        }
        IoDeleteDevice(DeviceObject);
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn HDA_PDOQueryBusInformation(Irp: PIRP) -> NTSTATUS {
    let mut BusInformation: PPNP_BUS_INFORMATION;

    /* allocate bus information */
    BusInformation = AllocateItem(PagedPool, (core::mem::size_of::<PNP_BUS_INFORMATION>()) as SIZE_T) as PPNP_BUS_INFORMATION;

    if BusInformation.is_null() {
        /* no memory */
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    /* return info */
    (*BusInformation).BusNumber = 0;
    (*BusInformation).LegacyBusType = PCIBus;
    core::ptr::copy(
        core::ptr::addr_of!(GUID_HDAUDIO_BUS_INTERFACE) as *const u8,
        core::ptr::addr_of_mut!((*BusInformation).BusTypeGuid) as *mut u8,
        core::mem::size_of::<GUID>(),
    );

    /* store result */
    (*Irp).IoStatus.Information = (BusInformation as usize) as _;

    /* done */
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn HDA_PDOQueryId(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DeviceName: [WCHAR; 200] = [0; 200];
    let mut DeviceExtension: PHDA_PDO_DEVICE_EXTENSION;
    let mut Length: ULONG;
    let mut Device: LPWSTR;
    let mut Status: NTSTATUS;

    /* get device extension */
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_PDO_DEVICE_EXTENSION;

    /* get current irp stack location */
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    if (*IoStack).Parameters.QueryId.IdType == BusQueryInstanceID {
        Status = RtlStringCbPrintfW!(
            DeviceName.as_mut_ptr(),
            core::mem::size_of::<[WCHAR; 200]>(),
            CPP_COM_WSTR_359A9258C6B1.as_ptr(),
            (*(*DeviceExtension).Codec).Addr as core::ffi::c_uint,
            (*(*DeviceExtension).AudioGroup).NodeId,
        );
        NT_ASSERT!(NT_SUCCESS!(Status));
        Length = (wcslen(DeviceName.as_ptr()) as ULONG) + 1;

        /* allocate result buffer*/
        Device = AllocateItem(PagedPool, ((Length as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
        if Device.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        Status = RtlStringCbCopyW(
            Device,
            (Length as usize) * core::mem::size_of::<WCHAR>(),
            DeviceName.as_ptr(),
        );
        NT_ASSERT!(NT_SUCCESS!(Status));

        DPRINT1!("ID: %S\n", Device);
        /* store result */
        (*Irp).IoStatus.Information = (Device as usize) as _;
        return STATUS_SUCCESS;
    } else if (*IoStack).Parameters.QueryId.IdType == BusQueryDeviceID
        || (*IoStack).Parameters.QueryId.IdType == BusQueryHardwareIDs
    {
        /* calculate size */
        _swprintf(
            DeviceName.as_mut_ptr(),
            CPP_COM_WSTR_FB45A4493B98.as_ptr(),
            (*(*DeviceExtension).AudioGroup).FunctionGroup,
            (*(*DeviceExtension).Codec).VendorId as core::ffi::c_uint,
            (*(*DeviceExtension).Codec).ProductId as core::ffi::c_uint,
            // C promotes the USHORTs to int before the shift; in u16 it shifted VendorId out.
            (((*(*DeviceExtension).Codec).VendorId as core::ffi::c_uint) << 16 | (*(*DeviceExtension).Codec).ProductId as core::ffi::c_uint),
        );
        Length = (wcslen(DeviceName.as_ptr()) as ULONG) + 20;

        /* allocate result buffer*/
        Device = AllocateItem(PagedPool, ((Length as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
        if Device.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        wcscpy(Device, DeviceName.as_ptr());

        DPRINT1!("ID: %S\n", Device);
        /* store result */
        (*Irp).IoStatus.Information = (Device as usize) as _;
        return STATUS_SUCCESS;
    } else if (*IoStack).Parameters.QueryId.IdType == BusQueryCompatibleIDs {
        RtlZeroMemory!(
            DeviceName.as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 200]>(),
        );
        Length = (_swprintf(
            DeviceName.as_mut_ptr(),
            CPP_COM_WSTR_235A3CAEB75B.as_ptr(),
            (*(*DeviceExtension).AudioGroup).FunctionGroup,
            (*(*DeviceExtension).Codec).VendorId as core::ffi::c_uint,
            (*(*DeviceExtension).Codec).ProductId as core::ffi::c_uint,
            // C promotes the UCHARs to int before the shifts.
            (((*(*DeviceExtension).Codec).Major as core::ffi::c_uint) << 12
                | ((*(*DeviceExtension).Codec).Minor as core::ffi::c_uint) << 8
                | (*(*DeviceExtension).Codec).Revision as core::ffi::c_uint),
        ) as ULONG) + 1;
        Length += (_swprintf(
            DeviceName.as_mut_ptr().add(Length as usize),
            CPP_COM_WSTR_192875274563.as_ptr(),
            (*(*DeviceExtension).AudioGroup).FunctionGroup,
            (*(*DeviceExtension).Codec).VendorId as core::ffi::c_uint,
            (*(*DeviceExtension).Codec).ProductId as core::ffi::c_uint,
        ) as ULONG) + 1;
        Length += (_swprintf(
            DeviceName.as_mut_ptr().add(Length as usize),
            CPP_COM_WSTR_74A9A38879BB.as_ptr(),
            (*(*DeviceExtension).AudioGroup).FunctionGroup,
            (*(*DeviceExtension).Codec).VendorId as core::ffi::c_uint,
        ) as ULONG) + 1;
        Length += (_swprintf(
            DeviceName.as_mut_ptr().add(Length as usize),
            CPP_COM_WSTR_C029721D1F7B.as_ptr(),
            (*(*DeviceExtension).AudioGroup).FunctionGroup,
        ) as ULONG) + 2;

        /* allocate result buffer*/
        Device = AllocateItem(PagedPool, ((Length as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
        if Device.is_null() {
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        RtlCopyMemory!(
            Device as *mut core::ffi::c_void,
            DeviceName.as_ptr() as *const core::ffi::c_void,
            (Length as usize) * core::mem::size_of::<WCHAR>(),
        );

        DPRINT1!("ID: %S\n", Device);
        /* store result */
        (*Irp).IoStatus.Information = (Device as usize) as _;
        return STATUS_SUCCESS;
    } else {
        DPRINT1!("QueryID Type %x not implemented\n", (*IoStack).Parameters.QueryId.IdType);
        return (*Irp).IoStatus.__bindgen_anon_1.Status;
    }
    return STATUS_NOT_IMPLEMENTED;
}
#[no_mangle]
pub unsafe extern "C" fn HDA_PDOHandleQueryDeviceText(Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut Buffer: LPWSTR;
    let DeviceText = CPP_COM_WSTR_68ACE559187B.as_ptr();

    IoStack = IoGetCurrentIrpStackLocation(Irp);
    if (*IoStack).Parameters.QueryDeviceText.DeviceTextType == DeviceTextDescription {
        DPRINT!("HDA_PdoHandleQueryDeviceText DeviceTextDescription\n");

        Buffer = AllocateItem(PagedPool, (core::mem::size_of_val(&CPP_COM_WSTR_68ACE559187B)) as SIZE_T) as LPWSTR;
        if Buffer.is_null() {
            (*Irp).IoStatus.Information = (0 as usize) as _;
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        wcscpy(Buffer, DeviceText);

        (*Irp).IoStatus.Information = (Buffer as usize) as _;
        return STATUS_SUCCESS;
    } else {
        DPRINT!("HDA_PdoHandleQueryDeviceText DeviceTextLocationInformation\n");

        Buffer = AllocateItem(PagedPool, (core::mem::size_of_val(&CPP_COM_WSTR_68ACE559187B)) as SIZE_T) as LPWSTR;
        if Buffer.is_null() {
            (*Irp).IoStatus.Information = (0 as usize) as _;
            return STATUS_INSUFFICIENT_RESOURCES;
        }

        wcscpy(Buffer, DeviceText);

        /* save result */
        (*Irp).IoStatus.Information = (Buffer as usize) as _;
        return STATUS_SUCCESS;
    }
}
#[no_mangle]
pub unsafe extern "C" fn HDA_PDOQueryBusDeviceCapabilities(Irp: PIRP) -> NTSTATUS {
    let mut Capabilities: PDEVICE_CAPABILITIES;
    let mut IoStack: PIO_STACK_LOCATION;

    /* get stack location */
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    /* get capabilities */
    Capabilities = (*IoStack).Parameters.DeviceCapabilities.Capabilities;

    RtlZeroMemory!(Capabilities as *mut core::ffi::c_void, core::mem::size_of::<DEVICE_CAPABILITIES>());

    /* setup capabilities */
    (*Capabilities).set_UniqueID((TRUE) as _);
    (*Capabilities).set_SilentInstall((TRUE) as _);
    (*Capabilities).set_SurpriseRemovalOK((TRUE) as _);
    (*Capabilities).Address = 0;
    (*Capabilities).UINumber = 0;
    (*Capabilities).SystemWake = PowerSystemWorking; /* FIXME common device extension */
    (*Capabilities).DeviceWake = PowerDeviceD0;

    /* done */
    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn HDA_PDOQueryBusDevicePnpState(Irp: PIRP) -> NTSTATUS {
    /* set device flags */
    (*Irp).IoStatus.Information = (PNP_DEVICE_DONT_DISPLAY_IN_UI | PNP_DEVICE_NOT_DISABLEABLE) as _;

    /* done */
    return STATUS_SUCCESS;
}
