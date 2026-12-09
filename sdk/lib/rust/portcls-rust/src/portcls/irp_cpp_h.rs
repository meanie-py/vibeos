use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, KEVENT, KeInitializeEvent, KeWaitForSingleObject, _EVENT_TYPE_NotificationEvent, PDEVICE_OBJECT, PIO_STACK_LOCATION, PIO_STATUS_BLOCK, PIRP, PKEVENT, POWER_STATE};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct QUERY_POWER_CONTEXT {
    pub Irp: PIRP,
    pub DeviceObject: PDEVICE_OBJECT,
}

pub type PQUERY_POWER_CONTEXT = *mut QUERY_POWER_CONTEXT;

#[no_mangle]
pub unsafe extern "system" fn PortClsCreate(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> NTSTATUS {
    // DPRINT("PortClsCreate called\n");
    KsDispatchIrp(DeviceObject, Irp)
}

#[no_mangle]
pub unsafe extern "system" fn PortClsPnp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut Status: NTSTATUS = 0;
    let mut DeviceExt: PPCLASS_DEVICE_EXTENSION;
    let mut IoStack: PIO_STACK_LOCATION;
    let mut PowerState: POWER_STATE = core::mem::zeroed();
    let mut resource_list: *mut IResourceList = core::ptr::null_mut();
    //ULONG Index;
    //PCM_PARTIAL_RESOURCE_DESCRIPTOR PartialDescriptor, UnPartialDescriptor;

    DeviceExt = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    DPRINT!("PortClsPnp called %u\n", (*IoStack).MinorFunction);

    //PC_ASSERT(DeviceExt);

    match ((*IoStack).MinorFunction) as u32 {
        __c if __c == IRP_MN_START_DEVICE as _ => {
            DPRINT!("IRP_MN_START_DEVICE\n");

            // Create the resource list
            Status = PcNewResourceList(
                core::ptr::addr_of_mut!(resource_list),
                core::ptr::null_mut(),
                PagedPool,
                (*IoStack).Parameters.StartDevice.AllocatedResourcesTranslated,
                (*IoStack).Parameters.StartDevice.AllocatedResources,
            );
            if !NT_SUCCESS!(Status) {
                DPRINT!("PcNewResourceList failed [0x%8x]\n", Status);
                (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
                IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                return Status;
            }

            // forward irp to lower device object
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);

            if !NT_SUCCESS!(Status) {
                // lower device object failed to start
                (*resource_list).Release();
                // complete the request
                IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                // return result
                return Status;
            }

            // sanity check
            //PC_ASSERT(DeviceExt->StartDevice);
            // Call the StartDevice routine
            DPRINT!("Calling StartDevice at 0x%8p\n", (*DeviceExt).StartDevice);
            Status = (((*DeviceExt).StartDevice).unwrap_unchecked())(DeviceObject, Irp, resource_list);
            if !NT_SUCCESS!(Status) {
                DPRINT!("StartDevice returned a failure code [0x%8x]\n", Status);
                (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
                IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                return Status;
            }

            // Assign the resource list to our extension
            (*DeviceExt).resources = resource_list;

            // store device power state
            (*DeviceExt).DevicePowerState = PowerDeviceD0;
            (*DeviceExt).SystemPowerState = PowerSystemWorking;

            // notify power manager of current state
            PowerState.DeviceState = (*DeviceExt).DevicePowerState;
            PoSetPowerState(DeviceObject, DevicePowerState, PowerState);

            (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
            return Status;
        }

        __c if __c == IRP_MN_REMOVE_DEVICE as _ => {
            // Clean up
            DPRINT!("IRP_MN_REMOVE_DEVICE\n");

            // sanity check
            PC_ASSERT!(DeviceExt);

            // FIXME more cleanup */
            if !(*DeviceExt).resources.is_null() {
                // free resource list */
                (*(*DeviceExt).resources).Release();

                // set to null
                (*DeviceExt).resources = core::ptr::null_mut();
            }

            // Forward request
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);

            return PcCompleteIrp(DeviceObject, Irp, Status);
        }

        __c if __c == IRP_MN_QUERY_INTERFACE as _ => {
            DPRINT!("IRP_MN_QUERY_INTERFACE\n");
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);
            return PcCompleteIrp(DeviceObject, Irp, Status);
        }
        __c if __c == IRP_MN_QUERY_DEVICE_RELATIONS as _ => {
            DPRINT!("IRP_MN_QUERY_DEVICE_RELATIONS\n");
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);
            return PcCompleteIrp(DeviceObject, Irp, Status);
        }
        IRP_MN_FILTER_RESOURCE_REQUIREMENTS => {
            DPRINT!("IRP_MN_FILTER_RESOURCE_REQUIREMENTS\n");
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);
            return PcCompleteIrp(DeviceObject, Irp, Status);
        }
        __c if __c == IRP_MN_QUERY_RESOURCE_REQUIREMENTS as _ => {
            DPRINT!("IRP_MN_QUERY_RESOURCE_REQUIREMENTS\n");
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);
            return PcCompleteIrp(DeviceObject, Irp, Status);
        }
        IRP_MN_READ_CONFIG => {
            DPRINT!("IRP_MN_READ_CONFIG\n");
            Status = PcForwardIrpSynchronous(DeviceObject, Irp);
            return PcCompleteIrp(DeviceObject, Irp, Status);
        }
        _ => {}
    }

    DPRINT!("unhandled function %u\n", (*IoStack).MinorFunction);
    Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn PwrCompletionFunction(
    DeviceObject: PDEVICE_OBJECT,
    MinorFunction: u8,
    PowerState: POWER_STATE,
    Context: *mut core::ffi::c_void,
    IoStatus: PIO_STATUS_BLOCK,
) {
    let Status: NTSTATUS;
    let PwrContext: PQUERY_POWER_CONTEXT = Context as PQUERY_POWER_CONTEXT;

    if NT_SUCCESS!((*IoStatus).__bindgen_anon_1.Status) {
        // forward request to lower device object
        Status = PcForwardIrpSynchronous((*PwrContext).DeviceObject, (*PwrContext).Irp);
    } else {
        // failed
        Status = (*IoStatus).__bindgen_anon_1.Status;
    }

    // start next power irp
    PoStartNextPowerIrp((*PwrContext).Irp);

    // complete request
    (*(*PwrContext).Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest((*PwrContext).Irp, (IO_NO_INCREMENT as i8));

    // free context
    FreeItem(PwrContext as *mut core::ffi::c_void, TAG_PORTCLASS);
}

#[no_mangle]
pub unsafe extern "system" fn PortClsPower(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;
    let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION;
    let mut PwrContext: PQUERY_POWER_CONTEXT;
    let mut PowerState: POWER_STATE;
    let mut Status: NTSTATUS = STATUS_SUCCESS;

    DPRINT!("PortClsPower called\n");

    // get currrent stack location
    IoStack = IoGetCurrentIrpStackLocation(Irp);

    // get device extension
    DeviceExtension = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    if (*IoStack).MinorFunction != IRP_MN_SET_POWER && (*IoStack).MinorFunction != IRP_MN_QUERY_POWER
    {
        // forward unknown requests down the stack and forget
        PoStartNextPowerIrp(Irp);
        IoSkipCurrentIrpStackLocation(Irp);
        return PoCallDriver((*DeviceExtension).PrevDeviceObject, Irp);
    }

    // get current request type
    if (*IoStack).Parameters.Power.Type == DevicePowerState
    {
        // request for device power state
        if (*DeviceExtension).DevicePowerState == (*IoStack).Parameters.Power.State.DeviceState
        {
            // nothing has changed
            if (*IoStack).MinorFunction == IRP_MN_QUERY_POWER
            {
                // only forward query requests; we can forget about them
                PoStartNextPowerIrp(Irp);
                IoSkipCurrentIrpStackLocation(Irp);
                return PoCallDriver((*DeviceExtension).PrevDeviceObject, Irp);
            }

            // start next power irp
            PoStartNextPowerIrp(Irp);

            // complete request
            (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

            // done
            return Status;
        }

        if (*IoStack).MinorFunction == IRP_MN_QUERY_POWER
        {
            // check if there is a registered adapter power management
            if !(*DeviceExtension).AdapterPowerManagement.is_null()
            {
                // it is query if the change can be changed
                PowerState = (*IoStack).Parameters.Power.State;
                Status = (*(*DeviceExtension).AdapterPowerManagement).QueryPowerChangeState(PowerState);

                if !NT_SUCCESS!(Status)
                {
                    // fail the IRP if the adapter power manager failed
                    PoStartNextPowerIrp(Irp);
                    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
                    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));
                    return Status;
                }
            }

            // only forward query requests
            PoStartNextPowerIrp(Irp);
            IoSkipCurrentIrpStackLocation(Irp);
            return PoCallDriver((*DeviceExtension).PrevDeviceObject, Irp);
        }
        else
        {
            // set power state
            PowerState = (*IoStack).Parameters.Power.State;
            PoSetPowerState(DeviceObject, DevicePowerState, PowerState);

            // check if there is a registered adapter power management
            if !(*DeviceExtension).AdapterPowerManagement.is_null()
            {
                // notify of a power change state
                (*(*DeviceExtension).AdapterPowerManagement).PowerChangeState(PowerState);
            }

            // FIXME call all registered IPowerNotify interfaces via ISubdevice interface

            // store new power state
            (*DeviceExtension).DevicePowerState = (*IoStack).Parameters.Power.State.DeviceState;

            // complete request
            (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
            IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

            // done
            return Status;
        }
    }
    else
    {
        // sanity check
        PC_ASSERT!((*IoStack).Parameters.Power.Type == SystemPowerState);

        if (*IoStack).MinorFunction == IRP_MN_QUERY_POWER
        {
            // mark irp as pending
            IoMarkIrpPending(Irp);

            // allocate power completion context
            PwrContext = AllocateItem(NonPagedPool, (core::mem::size_of::<QUERY_POWER_CONTEXT>()) as SIZE_T, TAG_PORTCLASS) as PQUERY_POWER_CONTEXT;

            if PwrContext.is_null()
            {
                // no memory
                PoStartNextPowerIrp(Irp);

                // complete and forget
                (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_INSUFFICIENT_RESOURCES;
                IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

                // done
                return STATUS_PENDING;
            }

            // setup power context
            (*PwrContext).Irp = Irp;
            (*PwrContext).DeviceObject = DeviceObject;

            // pass the irp down
            PowerState = (*IoStack).Parameters.Power.State;
            Status = PoRequestPowerIrp((*DeviceExtension).PhysicalDeviceObject, (*IoStack).MinorFunction, PowerState, Some(PwrCompletionFunction), PwrContext as PVOID, core::ptr::null_mut());

            // check for success
            if !NT_SUCCESS!(Status)
            {
                // failed
                (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
                IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

                // done
                return STATUS_PENDING;
            }

            // done
            return STATUS_PENDING;
        }
        else
        {
            // set power request
            (*DeviceExtension).SystemPowerState = (*IoStack).Parameters.Power.State.SystemState;

            // only forward query requests
            PoStartNextPowerIrp(Irp);
            IoSkipCurrentIrpStackLocation(Irp);
            return PoCallDriver((*DeviceExtension).PrevDeviceObject, Irp);
        }
    }
}
#[no_mangle]
pub unsafe extern "system" fn PortClsSysControl(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    DPRINT!("PortClsSysControl called\n");

    // TODO

    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PortClsShutdown(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS {
    let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION;
    DPRINT!("PortClsShutdown called\n");

    // get device extension
    DeviceExtension = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    if !(*DeviceExtension).AdapterPowerManagement.is_null() {
        // release adapter power management
        DPRINT!("Power {}\n", (*(*DeviceExtension).AdapterPowerManagement).Release());
    }

    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PcDispatchIrp(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> NTSTATUS {
    let mut IoStack: PIO_STACK_LOCATION;

    IoStack = IoGetCurrentIrpStackLocation(Irp);

    DPRINT!("PcDispatchIrp called - handling IRP in PortCls MajorFunction %x MinorFunction %x\n", (*IoStack).MajorFunction, (*IoStack).MinorFunction);

    match ((*IoStack).MajorFunction) as u32 {
        // PortCls
        IRP_MJ_CREATE => {
            return PortClsCreate(DeviceObject, Irp);
        }

        IRP_MJ_PNP => {
            return PortClsPnp(DeviceObject, Irp);
        }

        IRP_MJ_POWER => {
            return PortClsPower(DeviceObject, Irp);
        }

        IRP_MJ_DEVICE_CONTROL => {
            return KsDispatchIrp(DeviceObject, Irp);
        }

        IRP_MJ_CLOSE => {
            return KsDispatchIrp(DeviceObject, Irp);
        }

        IRP_MJ_SYSTEM_CONTROL => {
            return PortClsSysControl(DeviceObject, Irp);
        }

        IRP_MJ_SHUTDOWN => {
            return PortClsShutdown(DeviceObject, Irp);
        }

        _ => {
            DPRINT!("Unhandled function %x\n", (*IoStack).MajorFunction);
        }
    }

    // If we reach here, we just complete the IRP
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_SUCCESS;
    (*Irp).IoStatus.Information = 0;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PcCompleteIrp(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Status: NTSTATUS) -> NTSTATUS {
    (*Irp).IoStatus.__bindgen_anon_1.Status = Status;
    IoCompleteRequest(Irp, (IO_NO_INCREMENT as i8));

    return Status;
}
#[no_mangle]
pub unsafe extern "system" fn CompletionRoutine(DeviceObject: PDEVICE_OBJECT, Irp: PIRP, Context: PVOID) -> NTSTATUS {
    if (*Irp).PendingReturned != FALSE {
        KeSetEvent(Context as PKEVENT, (IO_NO_INCREMENT) as KPRIORITY, FALSE);
    }
    return STATUS_MORE_PROCESSING_REQUIRED;
}

#[no_mangle]
pub unsafe extern "system" fn PcForwardIrpSynchronous(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> NTSTATUS {
    let mut Event: KEVENT = core::mem::zeroed();
    let mut DeviceExt: PPCLASS_DEVICE_EXTENSION;
    let mut Status: NTSTATUS;

    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    DeviceExt = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    // initialize the notification event
    KeInitializeEvent(
        (core::ptr::addr_of_mut!(Event) as *mut core::ffi::c_void).cast(),
        _EVENT_TYPE_NotificationEvent,
        FALSE,
    );

    // are there enough irp stack locations
    if (*Irp).CurrentLocation < (*Irp).StackCount + 1 {
        IoCopyCurrentIrpStackLocationToNext(Irp);
    }

    IoSetCompletionRoutine(
        Irp,
        Some(CompletionRoutine),
        core::ptr::addr_of_mut!(Event) as *mut core::ffi::c_void,
        TRUE,
        TRUE,
        TRUE,
    );

    // now call the driver
    Status = IoCallDriver((*DeviceExt).PrevDeviceObject, Irp);
    // did the request complete yet
    if Status == STATUS_PENDING {
        // not yet, lets wait a bit
        KeWaitForSingleObject(
            core::ptr::addr_of_mut!(Event) as *mut core::ffi::c_void,
            _KWAIT_REASON_Executive,
            (0i32) as KPROCESSOR_MODE,
            FALSE,
            core::ptr::null_mut(),
        );
        Status = (*Irp).IoStatus.__bindgen_anon_1.Status;
    }
    return Status;
}
