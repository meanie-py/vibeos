use crate::hdaudbus::fdo_cpp_h::HDA_DpcForIsr;
use crate::hdaudbus::fdo_cpp_h::HDA_FDOQueryBusRelations;
use crate::hdaudbus::fdo_cpp_h::HDA_FDORemoveDevice;
use crate::hdaudbus::fdo_cpp_h::HDA_FDOStartDevice;
use crate::hdaudbus::pdo_cpp_h::HDA_PDOHandleQueryDeviceText;
use crate::hdaudbus::businterface_cpp_h::HDA_PDOHandleQueryInterface;
use crate::hdaudbus::pdo_cpp_h::HDA_PDOQueryBusDeviceCapabilities;
use crate::hdaudbus::pdo_cpp_h::HDA_PDOQueryBusDevicePnpState;
use crate::hdaudbus::pdo_cpp_h::HDA_PDOQueryBusInformation;
use crate::hdaudbus::pdo_cpp_h::HDA_PDOQueryId;
use crate::hdaudbus::pdo_cpp_h::HDA_PDORemoveDevice;
use crate::prelude::*;
use ntkrnl_sys::ddk::{DEVICE_RELATIONS, ExAllocatePoolZero, IoAttachDeviceToDeviceStack, IoCreateDevice, IoInitializeDpcRequest, PDEVICE_OBJECT, PDEVICE_RELATIONS, PDRIVER_OBJECT, PIO_STACK_LOCATION, PIRP, PUNICODE_STRING};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn AllocateItem(PoolType: POOL_TYPE, NumberOfBytes: SIZE_T) -> PVOID {
    return ExAllocatePoolZero(PoolType, NumberOfBytes, TAG_HDA);
}
#[no_mangle]
pub unsafe extern "C" fn FreeItem(Item: *mut core::ffi::c_void) {
    ExFreePoolWithTag(Item, TAG_HDA);
}
#[no_mangle]
pub unsafe extern "C" fn HDA_FdoPnp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut IoStack: PIO_STACK_LOCATION;
    let mut FDODeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut CodecIndex: ULONG;
    let mut AFGIndex: ULONG;
    let mut CodecEntry: PHDA_CODEC_ENTRY;
    let mut ChildDeviceExtension: PHDA_PDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    match (*IoStack).MinorFunction {
        IRP_MN_START_DEVICE => {
            Status = HDA_FDOStartDevice(DeviceObject, Irp);
            (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return Status;
        }
        IRP_MN_REMOVE_DEVICE => {
            return HDA_FDORemoveDevice(DeviceObject, Irp);
        }
        IRP_MN_SURPRISE_REMOVAL => {
            CodecIndex = 0;
            while CodecIndex < HDA_MAX_CODECS {
                CodecEntry = (*FDODeviceExtension).Codecs[CodecIndex as usize];

                AFGIndex = 0;
                while AFGIndex < (*CodecEntry).AudioGroupCount {
                    ChildDeviceExtension = (*(*(*CodecEntry).AudioGroups[AFGIndex as usize]).ChildPDO).DeviceExtension as PHDA_PDO_DEVICE_EXTENSION;
                    (*ChildDeviceExtension).ReportedMissing = TRUE;
                    AFGIndex += 1;
                }
                CodecIndex += 1;
            }
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        }
        IRP_MN_QUERY_REMOVE_DEVICE | IRP_MN_CANCEL_REMOVE_DEVICE => {
            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
        }
        IRP_MN_QUERY_DEVICE_RELATIONS => {
            /* handle bus device relations */
            if (*IoStack).Parameters.QueryDeviceRelations.Type == BusRelations {
                Status = HDA_FDOQueryBusRelations(DeviceObject, Irp);
                (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
                if !NT_SUCCESS!(Status) {
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return Status;
                }
            }
        }
        _ => {}
    }

    IoSkipCurrentIrpStackLocation(Irp);
    return IoCallDriver((*FDODeviceExtension).LowerDevice, Irp);
}
#[no_mangle]
pub unsafe extern "C" fn HDA_PdoPnp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DeviceRelation: PDEVICE_RELATIONS;

    IoStack = IoGetCurrentIrpStackLocation(Irp);

    match ((*IoStack).MinorFunction) as u32 {
        __c if __c == IRP_MN_START_DEVICE as _ => {
            /* no op for pdo */
            Status = STATUS_SUCCESS;
        }
        __c if __c == IRP_MN_REMOVE_DEVICE as _ => {
            Status = HDA_PDORemoveDevice(DeviceObject);
        }
        __c if __c == IRP_MN_QUERY_REMOVE_DEVICE as _ || __c == IRP_MN_CANCEL_REMOVE_DEVICE as _ => {
            Status = STATUS_SUCCESS;
        }
        IRP_MN_QUERY_BUS_INFORMATION => {
            /* query bus information */
            Status = HDA_PDOQueryBusInformation(Irp);
        }
        __c if __c == IRP_MN_QUERY_PNP_DEVICE_STATE as _ => {
            /* query pnp state */
            Status = HDA_PDOQueryBusDevicePnpState(Irp);
        }
        __c if __c == IRP_MN_QUERY_DEVICE_RELATIONS as _ => {
            if (*IoStack).Parameters.QueryDeviceRelations.Type == TargetDeviceRelation {
                /* handle target device relations */

                /* allocate device relation */
                DeviceRelation = AllocateItem(
                    PagedPool,
                    (core::mem::size_of::<DEVICE_RELATIONS>()) as SIZE_T,
                ) as PDEVICE_RELATIONS;
                if !DeviceRelation.is_null() {
                    (*DeviceRelation).Count = 1;
                    (*DeviceRelation).Objects[0 as usize] = DeviceObject;

                    /* reference self */
                    ObReferenceObject((DeviceObject).cast());

                    /* store result */
                    (*Irp).IoStatus.Information = (DeviceRelation as usize) as _;

                    /* done */
                    Status = STATUS_SUCCESS;
                } else {
                    /* no memory */
                    Status = STATUS_INSUFFICIENT_RESOURCES;
                }
            } else {
                Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
            }
        }
        __c if __c == IRP_MN_QUERY_CAPABILITIES as _ => {
            /* query capabilities */
            Status = HDA_PDOQueryBusDeviceCapabilities(Irp);
        }
        __c if __c == IRP_MN_QUERY_RESOURCE_REQUIREMENTS as _ => {
            /* no op */
            Status = STATUS_SUCCESS;
        }
        __c if __c == IRP_MN_QUERY_RESOURCES as _ => {
            /* no op */
            Status = STATUS_SUCCESS;
        }
        __c if __c == IRP_MN_QUERY_ID as _ => {
            Status = HDA_PDOQueryId(DeviceObject, Irp);
        }
        __c if __c == IRP_MN_QUERY_DEVICE_TEXT as _ => {
            Status = HDA_PDOHandleQueryDeviceText(Irp);
        }
        __c if __c == IRP_MN_QUERY_INTERFACE as _ => {
            Status = HDA_PDOHandleQueryInterface(DeviceObject, Irp);
        }
        _ => {
            /* get default status */
            Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
        }
    }

    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    Status
}
#[no_mangle]
pub unsafe extern "system" fn HDA_Pnp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut FDODeviceExtension: PHDA_FDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    if (*FDODeviceExtension).IsFDO != 0 {
        return HDA_FdoPnp(DeviceObject, Irp);
    } else {
        return HDA_PdoPnp(DeviceObject, Irp);
    }
}
#[no_mangle]
pub unsafe extern "system" fn HDA_SystemControl(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut FDODeviceExtension: PHDA_FDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    if (*FDODeviceExtension).IsFDO != 0 {
        IoSkipCurrentIrpStackLocation(Irp);
        return IoCallDriver((*FDODeviceExtension).LowerDevice, Irp);
    } else {
        Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return Status;
    }
}
#[no_mangle]
pub unsafe extern "system" fn HDA_Power(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let Status: NTSTATUS;
    let FDODeviceExtension: PHDA_FDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    if (*FDODeviceExtension).IsFDO != 0 {
        PoStartNextPowerIrp(Irp);
        IoSkipCurrentIrpStackLocation(Irp);
        return PoCallDriver((*FDODeviceExtension).LowerDevice, Irp);
    } else {
        Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
        PoStartNextPowerIrp(Irp);
        IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
        return Status;
    }
}

#[no_mangle]
pub unsafe extern "system" fn HDA_AddDevice(
    DriverObject: PDRIVER_OBJECT,
    PhysicalDeviceObject: PDEVICE_OBJECT,
) -> NTSTATUS {
    let mut DeviceObject: PDEVICE_OBJECT = core::ptr::null_mut();
    let mut DeviceExtension: PHDA_FDO_DEVICE_EXTENSION;
    let mut Status: NTSTATUS;

    /* create device object */
    Status = IoCreateDevice(
        DriverObject,
        (core::mem::size_of::<HDA_FDO_DEVICE_EXTENSION>()) as ULONG,
        core::ptr::null_mut(),
        FILE_DEVICE_BUS_EXTENDER,
        0,
        FALSE,
        core::ptr::addr_of_mut!(DeviceObject),
    );
    if !NT_SUCCESS!(Status) {
        /* failed */
        return Status;
    }

    /* get device extension*/
    DeviceExtension = (*DeviceObject).DeviceExtension as PHDA_FDO_DEVICE_EXTENSION;

    /* init device extension*/
    (*DeviceExtension).IsFDO = TRUE;
    (*DeviceExtension).LowerDevice =
        IoAttachDeviceToDeviceStack(DeviceObject, PhysicalDeviceObject);
    IoInitializeDpcRequest(DeviceObject, Some(HDA_DpcForIsr));
    RtlZeroMemory!(
        core::ptr::addr_of_mut!((*DeviceExtension).Codecs) as *mut core::ffi::c_void,
        core::mem::size_of::<PHDA_CODEC_ENTRY>()
            * ((HDA_MAX_CODECS + 1)) as usize,
    );

    /* set device flags */
    (*DeviceObject).Flags |= DO_POWER_PAGABLE;

    return Status;
}

#[no_mangle]
pub unsafe extern "system" fn HDA_Unload(DriverObject: PDRIVER_OBJECT) {}

#[no_mangle]
pub unsafe extern "system" fn DriverEntry(
    DriverObject: PDRIVER_OBJECT,
    RegistryPathName: PUNICODE_STRING,
) -> NTSTATUS {
    (*DriverObject).DriverUnload = Some(HDA_Unload);
    (*(*DriverObject).DriverExtension).AddDevice = Some(HDA_AddDevice);
    (*DriverObject).MajorFunction[IRP_MJ_POWER as usize] = Some(HDA_Power);
    (*DriverObject).MajorFunction[IRP_MJ_SYSTEM_CONTROL as usize] = Some(HDA_SystemControl);
    (*DriverObject).MajorFunction[IRP_MJ_PNP as usize] = Some(HDA_Pnp);

    return STATUS_SUCCESS;
}
