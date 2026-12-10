// usage.c -> Rust (Haiku 5.5, 2026-12-07 buy; integrated 2026-12-09).
// DeviceUsageTypeHibernation was missing from the generated import, so its `match` arm was a
// BINDING that caught every non-paging type: DumpFile and Boot unreachable. Imported.
use crate::types::*;
use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::driver_ddk::*;
use ntkrnl_sys::inline::tier1::*;
use ntkrnl_sys::interlocked::*;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::ddk::{
    _DEVICE_USAGE_NOTIFICATION_TYPE_DeviceUsageTypeBoot as DeviceUsageTypeBoot,
    _DEVICE_USAGE_NOTIFICATION_TYPE_DeviceUsageTypeDumpFile as DeviceUsageTypeDumpFile,
    _DEVICE_USAGE_NOTIFICATION_TYPE_DeviceUsageTypeHibernation as DeviceUsageTypeHibernation,
    _DEVICE_USAGE_NOTIFICATION_TYPE_DeviceUsageTypePaging as DeviceUsageTypePaging,
};
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, _IO_STATUS_BLOCK, IoBuildSynchronousFsdRequest, IoGetAttachedDeviceReference, KEVENT, KeInitializeEvent, KeWaitForSingleObject, PDEVICE_OBJECT, PIO_STACK_LOCATION, PIRP, _EVENT_TYPE_SynchronizationEvent};
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn PciUpdateDeviceUsage(
    PowerState: PPCI_POWER_STATE,
    IoStackLocation: PIO_STACK_LOCATION,
) -> NTSTATUS {
    let mut Count: PLONG;

    PAGED_CODE!();

    match (*IoStackLocation).Parameters.UsageNotification.Type {
        DeviceUsageTypePaging => {
            Count = &raw mut (*PowerState).Paging;
        }
        DeviceUsageTypeHibernation => {
            Count = &raw mut (*PowerState).Hibernate;
        }
        DeviceUsageTypeDumpFile => {
            Count = &raw mut (*PowerState).CrashDump;
        }
        DeviceUsageTypeBoot => {
            return STATUS_SUCCESS;
        }
        _ => {
            return STATUS_NOT_SUPPORTED;
        }
    }

    if (*IoStackLocation).Parameters.UsageNotification.InPath != 0 {
        InterlockedIncrement(Count as *mut LONG);
    } else {
        ntkrnl_sys::ASSERT!(*Count > 0);
        InterlockedDecrement(Count as *mut LONG);
    }

    return STATUS_SUCCESS;
}
#[no_mangle]
pub unsafe extern "system" fn PciSendDeviceUsageToParent(
    ParentFdoExtension: PPCI_FDO_EXTENSION,
    IoStackLocation: PIO_STACK_LOCATION,
) -> NTSTATUS {
    let mut TopDevice: PDEVICE_OBJECT = core::ptr::null_mut();
    let mut NextStack: PIO_STACK_LOCATION = core::ptr::null_mut();
    let mut IoStatus: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut Event: KEVENT = core::mem::zeroed();
    let mut Status: NTSTATUS;
    let mut Irp: PIRP;

    PAGED_CODE!();

    TopDevice = IoGetAttachedDeviceReference((*ParentFdoExtension).PhysicalDeviceObject);

    KeInitializeEvent(&raw mut Event, _EVENT_TYPE_SynchronizationEvent, FALSE);
    Irp = IoBuildSynchronousFsdRequest(
        IRP_MJ_PNP as ULONG,
        TopDevice,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        &raw mut Event,
        &raw mut IoStatus,
    );
    if Irp.is_null() {
        ObDereferenceObject(TopDevice as PVOID);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    /* A PnP IRP nobody handles must come back as not supported */
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_NOT_SUPPORTED;
    (*Irp).IoStatus.Information = 0;

    NextStack = IoGetNextIrpStackLocation(Irp);
    (*NextStack).MinorFunction = IRP_MN_DEVICE_USAGE_NOTIFICATION as UCHAR;
    (*NextStack).Parameters.UsageNotification = (*IoStackLocation).Parameters.UsageNotification;

    Status = IoCallDriver(TopDevice, Irp);
    if Status == STATUS_PENDING {
        KeWaitForSingleObject(
            &raw mut Event as PVOID,
            _KWAIT_REASON_Executive,
            ntkrnl_sys::ddk::_MODE_KernelMode as ntkrnl_sys::ddk::KPROCESSOR_MODE,
            FALSE,
            core::ptr::null_mut(),
        );
        Status = IoStatus.__bindgen_anon_1.Status;
    }

    ObDereferenceObject(TopDevice as PVOID);
    return Status;
}
