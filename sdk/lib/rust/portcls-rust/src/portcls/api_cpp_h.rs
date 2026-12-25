use crate::prelude::*;
use crate::portcls::pool_cpp_h::AllocateItem;
use crate::portcls::pool_cpp_h::FreeItem;
use ntkrnl_sys::ddk::{DEVICE_DESCRIPTION, DEVICE_REGISTRY_PROPERTY, IoGetDeviceProperty, LARGE_INTEGER, PDEVICE_DESCRIPTION, PDEVICE_OBJECT, PIO_TIMER_ROUTINE};
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn PcGetDeviceProperty(
    DeviceObject: PVOID,
    DeviceProperty: DEVICE_REGISTRY_PROPERTY,
    BufferLength: ULONG,
    PropertyBuffer: PVOID,
    ResultLength: PULONG,
) -> NTSTATUS {
    let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION;

    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    DeviceExtension = (*(DeviceObject as PDEVICE_OBJECT)).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    return IoGetDeviceProperty((*DeviceExtension).PhysicalDeviceObject, DeviceProperty, BufferLength, PropertyBuffer, ResultLength);
}

// HAND-PORTED (api.cpp). The banked body expanded amd64's KeQuerySystemTime MACRO inline: a
// single 64-bit load of KUSER_SHARED_DATA.SystemTime -- torn against the clock tick (the
// header's macro retries until High1Time == High2Time), and a 64-bit address literal that
// does not fit i386's usize, where KeQuerySystemTime is an export. The prelude's
// KeQuerySystemTime is right on every arch; this is the C, call for call.
#[no_mangle]
pub unsafe extern "system" fn PcGetTimeInterval(Since: ULONGLONG) -> ULONGLONG {
    let mut CurrentTime: LARGE_INTEGER = core::mem::zeroed();

    KeQuerySystemTime(&mut CurrentTime);

    return (CurrentTime.QuadPart as ULONGLONG).wrapping_sub(Since);
}
#[no_mangle]
pub unsafe extern "system" fn PcIoTimerRoutine(DeviceObject: PDEVICE_OBJECT, Context: PVOID) {
    let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION;
    let mut OldIrql: KIRQL = core::mem::zeroed();
    let mut ListEntry: PLIST_ENTRY;
    let mut CurContext: PTIMER_CONTEXT;

    if DeviceObject.is_null() || (*DeviceObject).DeviceExtension.is_null() {
        return;
    }

    DeviceExtension = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    KeAcquireSpinLock(
        core::ptr::addr_of_mut!((*DeviceExtension).TimerListLock),
        core::ptr::addr_of_mut!(OldIrql),
    );

    ListEntry = (*DeviceExtension).TimerList.Flink;
    while ListEntry != core::ptr::addr_of_mut!((*DeviceExtension).TimerList) {
        CurContext = CONTAINING_RECORD!(ListEntry, TIMER_CONTEXT, Entry) as PTIMER_CONTEXT;

        (((*CurContext).pTimerRoutine).unwrap_unchecked())(DeviceObject, (*CurContext).Context);
        ListEntry = (*ListEntry).Flink;
    }

    KeReleaseSpinLock(
        core::ptr::addr_of_mut!((*DeviceExtension).TimerListLock),
        OldIrql,
    );
}

#[no_mangle]
pub unsafe extern "system" fn PcRegisterIoTimeout(pDeviceObject: PDEVICE_OBJECT, pTimerRoutine: PIO_TIMER_ROUTINE, pContext: PVOID) -> NTSTATUS {
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let mut TimerContext: PTIMER_CONTEXT;
    let mut CurContext: PTIMER_CONTEXT = core::ptr::null_mut();
    let mut OldIrql: KIRQL = 0;
    let mut ListEntry: PLIST_ENTRY;
    let mut bFound: BOOLEAN;
    let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION;

    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if pDeviceObject.is_null() || (*pDeviceObject).DeviceExtension.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    DeviceExtension = (*pDeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    TimerContext = AllocateItem(NonPagedPool, (core::mem::size_of::<TIMER_CONTEXT>()) as SIZE_T, TAG_PORTCLASS) as PTIMER_CONTEXT;
    if TimerContext.is_null() {
        DPRINT!("Failed to allocate memory\n");
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    KeAcquireSpinLock(core::ptr::addr_of_mut!((*DeviceExtension).TimerListLock), &mut OldIrql);

    ListEntry = (*DeviceExtension).TimerList.Flink;
    bFound = FALSE;
    while ListEntry != core::ptr::addr_of_mut!((*DeviceExtension).TimerList) as PLIST_ENTRY {
        CurContext = CONTAINING_RECORD!(ListEntry, TIMER_CONTEXT, Entry) as PTIMER_CONTEXT;

        if (*CurContext).Context == pContext && (*CurContext).pTimerRoutine == pTimerRoutine {
            bFound = TRUE;
            Status = STATUS_UNSUCCESSFUL;
            FreeItem((TimerContext).cast(), TAG_PORTCLASS);
            break;
        }
        ListEntry = (*ListEntry).Flink;
    }

    if bFound == 0 {
        (*TimerContext).Context = pContext;
        (*TimerContext).pTimerRoutine = pTimerRoutine;
        InsertTailList(core::ptr::addr_of_mut!((*DeviceExtension).TimerList), core::ptr::addr_of_mut!((*TimerContext).Entry));
    }

    KeReleaseSpinLock(core::ptr::addr_of_mut!((*DeviceExtension).TimerListLock), OldIrql);

    return Status;
}

#[no_mangle]
pub unsafe extern "system" fn PcUnregisterIoTimeout(pDeviceObject: PDEVICE_OBJECT, pTimerRoutine: PIO_TIMER_ROUTINE, pContext: PVOID) -> NTSTATUS {
    let mut CurContext: PTIMER_CONTEXT = core::ptr::null_mut();
    let mut OldIrql: KIRQL = 0;
    let mut ListEntry: PLIST_ENTRY = core::ptr::null_mut();
    let mut bFound: BOOLEAN = 0;
    let mut DeviceExtension: PPCLASS_DEVICE_EXTENSION = core::ptr::null_mut();

    PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

    if pDeviceObject.is_null() || (*pDeviceObject).DeviceExtension.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    DeviceExtension = (*pDeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;

    KeAcquireSpinLock(core::ptr::addr_of_mut!((*DeviceExtension).TimerListLock), core::ptr::addr_of_mut!(OldIrql));

    ListEntry = (*DeviceExtension).TimerList.Flink;
    bFound = FALSE;

    while ListEntry != core::ptr::addr_of_mut!((*DeviceExtension).TimerList) {
        CurContext = CONTAINING_RECORD!(ListEntry, TIMER_CONTEXT, Entry) as PTIMER_CONTEXT;

        if (*CurContext).Context == pContext && (*CurContext).pTimerRoutine == pTimerRoutine {
            bFound = TRUE;
            RemoveEntryList(core::ptr::addr_of_mut!((*CurContext).Entry));
            FreeItem(CurContext as PVOID, TAG_PORTCLASS);
            break;
        }
        ListEntry = (*ListEntry).Flink;
    }

    KeReleaseSpinLock(core::ptr::addr_of_mut!((*DeviceExtension).TimerListLock), OldIrql);

    if bFound != 0 {
        return STATUS_SUCCESS;
    } else {
        return STATUS_NOT_FOUND;
    }
}

#[no_mangle]
pub unsafe extern "system" fn PcCompletePendingPropertyRequest(
    PropertyRequest: PPCPROPERTY_REQUEST,
    NtStatus: NTSTATUS,
) -> NTSTATUS {
    // sanity checks
    PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

    if PropertyRequest.is_null() || (*PropertyRequest).Irp.is_null() || NtStatus == STATUS_PENDING {
        return STATUS_INVALID_PARAMETER;
    }

    // set the final status code
    (*(*PropertyRequest).Irp).IoStatus.__bindgen_anon_1.Status = NtStatus;

    // complete the irp
    IoCompleteRequest((*PropertyRequest).Irp, (IO_SOUND_INCREMENT as i8));

    // free the property request
    FreeItem(PropertyRequest as *mut core::ffi::c_void, TAG_PORTCLASS);

    // return success
    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PcDmaMasterDescription(
    ResourceList: PRESOURCELIST,
    ScatterGather: BOOLEAN,
    Dma32BitAddresses: BOOLEAN,
    IgnoreCount: BOOLEAN,
    Dma64BitAddresses: BOOLEAN,
    DmaWidth: DMA_WIDTH,
    DmaSpeed: DMA_SPEED,
    MaximumLength: ULONG,
    DmaPort: ULONG,
    DeviceDescription: PDEVICE_DESCRIPTION,
) -> NTSTATUS {
    RtlZeroMemory!(
        DeviceDescription as *mut core::ffi::c_void,
        core::mem::size_of::<DEVICE_DESCRIPTION>(),
    );

    (*DeviceDescription).Master = TRUE;
    (*DeviceDescription).Version = DEVICE_DESCRIPTION_VERSION1;
    (*DeviceDescription).ScatterGather = ScatterGather;
    (*DeviceDescription).Dma32BitAddresses = Dma32BitAddresses;
    (*DeviceDescription).IgnoreCount = IgnoreCount;
    (*DeviceDescription).Dma64BitAddresses = Dma64BitAddresses;
    (*DeviceDescription).DmaWidth = DmaWidth;
    (*DeviceDescription).DmaSpeed = DmaSpeed;
    (*DeviceDescription).MaximumLength = MaximumLength;
    (*DeviceDescription).DmaPort = DmaPort;

    return STATUS_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn PcDmaSlaveDescription(
    ResourceList: PRESOURCELIST,
    DmaIndex: ULONG,
    DemandMode: BOOLEAN,
    AutoInitialize: BOOLEAN,
    DmaSpeed: DMA_SPEED,
    MaximumLength: ULONG,
    DmaPort: ULONG,
    DeviceDescription: PDEVICE_DESCRIPTION,
) -> NTSTATUS {
    RtlZeroMemory!(
        DeviceDescription as *mut core::ffi::c_void,
        core::mem::size_of::<DEVICE_DESCRIPTION>() as usize,
    );

    (*DeviceDescription).Version = DEVICE_DESCRIPTION_VERSION1;
    (*DeviceDescription).DemandMode = DemandMode;
    (*DeviceDescription).AutoInitialize = AutoInitialize;
    (*DeviceDescription).DmaSpeed = DmaSpeed;
    (*DeviceDescription).MaximumLength = MaximumLength;
    (*DeviceDescription).DmaPort = DmaPort;

    return STATUS_SUCCESS;
}
