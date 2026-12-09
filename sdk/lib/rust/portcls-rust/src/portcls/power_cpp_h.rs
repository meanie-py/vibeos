use crate::prelude::*;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, KEVENT, KeInitializeEvent, KeWaitForSingleObject, PDEVICE_OBJECT, PIO_STATUS_BLOCK, POWER_STATE, PRKEVENT, _EVENT_TYPE_SynchronizationEvent};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn PcRegisterAdapterPowerManagement(pUnknown: PUNKNOWN, pvContext: PVOID) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut pDeviceObject: PDEVICE_OBJECT;
    let mut DeviceExt: PPCLASS_DEVICE_EXTENSION;
    let mut pPower: *mut IAdapterPowerManagement = core::ptr::null_mut();

    DPRINT!("PcRegisterAdapterPowerManagement pUnknown %p pvContext %p\n", pUnknown, pvContext);
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if pUnknown.is_null() || pvContext.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    pDeviceObject = pvContext as PDEVICE_OBJECT;
    DeviceExt = (*pDeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    Status = (*pUnknown).QueryInterface(&IID_IAdapterPowerManagement, core::ptr::addr_of_mut!(pPower) as *mut PVOID);
    if !NT_SUCCESS!(Status) {
        DPRINT1!("PcRegisterAdapterPowerManagement no IAdapterPowerManagement interface %x\n", Status);
        (*DeviceExt).AdapterPowerManagement = core::ptr::null_mut();
        return STATUS_SUCCESS;
    }

    (*DeviceExt).AdapterPowerManagement = pPower;
    DPRINT!("PcRegisterAdapterPowerManagement success %x\n", Status);
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PcUnregisterAdapterPowerManagement(
    DeviceObject: PDEVICE_OBJECT,
) -> NTSTATUS {
    let mut DeviceExt: PPCLASS_DEVICE_EXTENSION;

    DPRINT!("PcUnregisterAdapterPowerManagement pUnknown %p pvContext %p\n", DeviceObject);
    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if DeviceObject.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    DeviceExt = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    if !(*DeviceExt).AdapterPowerManagement.is_null() {
        (((*(*(*DeviceExt).AdapterPowerManagement).lpVtbl).Release).unwrap_unchecked())((*DeviceExt).AdapterPowerManagement);
    }
    (*DeviceExt).AdapterPowerManagement = core::ptr::null_mut();
    return STATUS_SUCCESS;
}

unsafe extern "system" fn PwrCompletionCallback(DeviceObject: PDEVICE_OBJECT, MinorFunction: u8, PowerState: POWER_STATE, Context: *mut core::ffi::c_void, IoStatus: PIO_STATUS_BLOCK) {
    KeSetEvent(Context as PRKEVENT, (IO_NO_INCREMENT) as KPRIORITY, FALSE);
}

#[no_mangle]
pub unsafe extern "system" fn PcRequestNewPowerState(DeviceObject: PDEVICE_OBJECT, RequestedNewState: DEVICE_POWER_STATE) -> NTSTATUS {
    let mut Event: KEVENT = core::mem::zeroed();
    let mut Status: NTSTATUS;
    let mut PowerState: POWER_STATE = core::mem::zeroed();
    let mut DeviceExt: PPCLASS_DEVICE_EXTENSION;

    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if DeviceObject.is_null() || RequestedNewState == 0 {
        return STATUS_INVALID_PARAMETER;
    }

    DeviceExt = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;
    KeInitializeEvent(core::ptr::addr_of_mut!(Event), _EVENT_TYPE_SynchronizationEvent, FALSE);

    PowerState.DeviceState = RequestedNewState;
    PowerState.SystemState = PowerSystemUnspecified;

    Status = PoRequestPowerIrp((*DeviceExt).PhysicalDeviceObject, IRP_MN_SET_POWER, PowerState, Some(PwrCompletionCallback), core::ptr::addr_of_mut!(Event) as PVOID, core::ptr::null_mut());
    if NT_SUCCESS!(Status) {
        KeWaitForSingleObject(core::ptr::addr_of_mut!(Event) as PVOID, _KWAIT_REASON_Executive, (0i32) as KPROCESSOR_MODE, FALSE, core::ptr::null_mut());
    }

    return Status;
}
