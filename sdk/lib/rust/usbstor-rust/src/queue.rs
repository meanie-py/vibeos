use ntkrnl_sys::token::{with_token, AtMostDispatch};
use crate::types::*;
use crate::glue::*;
use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::driver_ddk::*;
use ntkrnl_sys::ke::*;
use ntkrnl_sys::ddk::{_KWAIT_REASON_Executive, IRP, IoAcquireCancelSpinLock, IoGetCurrentIrpStackLocation, IoMarkIrpPending, IoReleaseCancelSpinLock, IoSetCancelRoutine, IoStartNextPacket, IoStartPacket, KeInitializeEvent, KeInitializeSpinLock, KeWaitForSingleObject, RtlAssert, _EVENT_TYPE_NotificationEvent, PDEVICE_OBJECT, PDRIVER_CANCEL, PIO_STACK_LOCATION, PIRP};
use core::ffi::c_void;

extern "system" {
    fn KeGetCurrentIrql() -> KIRQL;
    fn BooleanFlagOn(Flags: ULONG, SingleFlag: ULONG) -> BOOLEAN;
}
unsafe extern "C" {
    pub fn USBSTOR_HandleExecuteSCSI(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) -> NTSTATUS;
}

// ASSERT_IRQL_EQUAL(x) == ASSERT(KeGetCurrentIrql() == (x)) per ReactOS <ntddk.h>.
// Faithful expansion: assert the running IRQL equals the expected level.
#[inline]
unsafe fn ASSERT_IRQL_EQUAL(Irql: KIRQL) {
    if KeGetCurrentIrql() != Irql {
        RtlAssert(
            b"KeGetCurrentIrql() == Irql\0".as_ptr() as *const ::core::ffi::c_char as PVOID,
            b"/home/curi/Projects/os-playground/vibeos-wt-filesystems/drivers/usb/usbstor/queue.c\0"
                .as_ptr() as *const ::core::ffi::c_char as PVOID,
            0 as ULONG,
            ::core::ptr::null_mut::<CHAR>(),
        );
    }
}

// ---- file-scope preamble (translated) ----
// #define NDEBUG

const USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE: u32 = 0x00000002;

use ntkrnl_sys::ddk::{
    IoAcquireRemoveLockEx, IoInitializeRemoveLockEx, IoReleaseRemoveLockAndWaitEx,
    IoReleaseRemoveLockEx, KeRemoveEntryDeviceQueue, IO_REMOVE_LOCK_COMMON_BLOCK, PIO_REMOVE_LOCK,
};

const SRB_STATUS_NO_DEVICE: UCHAR = 0x08;
const STATUS_DEVICE_DOES_NOT_EXIST: NTSTATUS = 0xC00000C0u32 as NTSTATUS;

/// What an FDO's device extension really holds: the C's structure, the remove lock that
/// the C lacks ("FIXME: wait for devices finished processing"), and `reason`'s state.
///
/// USBSTOR_QueueAddIrp takes a hold for each request. It is given back after the last use of
/// the FDO on the request's behalf, which comes AFTER the request is complete: starting the
/// next one, or the reset work item, which takes the hold over from the request that failed.
/// USBSTOR_FdoHandleRemoveDevice waits until there are none.
#[repr(C)]
pub struct FdoStorage {
    Extension: FDO_DEVICE_EXTENSION,
    RemoveLock: IO_REMOVE_LOCK_COMMON_BLOCK,
    Reason: crate::reason::Reason,
}

const REMOVE_LOCK_SIZE: ULONG = core::mem::size_of::<IO_REMOVE_LOCK_COMMON_BLOCK>() as ULONG;

unsafe fn remove_lock(Fdo: PDEVICE_OBJECT) -> PIO_REMOVE_LOCK {
    (&raw mut (*((*Fdo).DeviceExtension as *mut FdoStorage)).RemoveLock).cast()
}

/// For the completion of the running command.
pub unsafe fn reason_of<'a>(extension: PFDO_DEVICE_EXTENSION) -> &'a mut crate::reason::Reason {
    &mut (*extension.cast::<FdoStorage>()).Reason
}

pub unsafe fn hold_initialize(Fdo: PDEVICE_OBJECT) {
    IoInitializeRemoveLockEx(remove_lock(Fdo), 0, 0, 0, REMOVE_LOCK_SIZE);
}

/// False once the FDO is being removed.
unsafe fn hold_acquire(Fdo: PDEVICE_OBJECT) -> bool {
    IoAcquireRemoveLockEx(
        remove_lock(Fdo),
        core::ptr::null_mut(),
        c"".as_ptr(),
        0,
        REMOVE_LOCK_SIZE,
    ) >= 0
}

/// The FDO may be gone when this returns.
pub unsafe fn hold_release(Fdo: PDEVICE_OBJECT) {
    IoReleaseRemoveLockEx(remove_lock(Fdo), core::ptr::null_mut(), REMOVE_LOCK_SIZE);
}

/// Refuse new requests, and wait until every hold has been given back.
pub unsafe fn hold_wait(Fdo: PDEVICE_OBJECT) {
    if hold_acquire(Fdo) {
        IoReleaseRemoveLockAndWaitEx(remove_lock(Fdo), core::ptr::null_mut(), REMOVE_LOCK_SIZE);
    }
}

#[no_mangle]
pub unsafe extern "C" fn USBSTOR_QueueInitialize(mut FDODeviceExtension: PFDO_DEVICE_EXTENSION) {
    if (*FDODeviceExtension).Common.IsFDO == 0 {
        RtlAssert(
            b"FDODeviceExtension->Common.IsFDO\0" as *const u8 as *const ::core::ffi::c_char as PVOID,
            b"/home/curi/Projects/os-playground/vibeos-wt-filesystems/drivers/usb/usbstor/queue.c\0"
                as *const u8 as *const ::core::ffi::c_char as PVOID,
            20 as ULONG,
            ::core::ptr::null_mut::<CHAR>(),
        );
    } else {
    };
    KeInitializeSpinLock(core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock));
    InitializeListHead(core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListHead));
    KeInitializeEvent(
        core::ptr::addr_of_mut!((*FDODeviceExtension).NoPendingRequests),
        _EVENT_TYPE_NotificationEvent,
        1 as BOOLEAN,
    );
}

/// The FDO whose queue a request is in. IoCancelIrp hands a cancel routine the device object of
/// the request's current stack location, which is the disk's PDO; the queue, its count and the
/// hold are the FDO's. Diverges from the C, which takes the argument for the FDO.
unsafe fn fdo_of(Irp: PIRP) -> PDEVICE_OBJECT {
    let Pdo = (*IoGetCurrentIrpStackLocation(Irp)).DeviceObject;
    (*((*Pdo).DeviceExtension as PPDO_DEVICE_EXTENSION)).LowerDeviceObject
}

#[no_mangle]
pub unsafe extern "system" fn USBSTOR_CancelIo(_DeviceObject: PDEVICE_OBJECT, Irp: PIRP) {
    let DeviceObject = fdo_of(Irp);
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    if !(KeGetCurrentIrql() as i32 == 2 as i32) {
        RtlAssert(
            b"KeGetCurrentIrql()==(2)\0".as_ptr() as *const i8 as PVOID,
            b"/home/curi/Projects/os-playground/vibeos-wt-filesystems/drivers/usb/usbstor/queue.c\0"
                .as_ptr() as *const i8 as PVOID,
            35 as ULONG,
            core::ptr::null_mut::<CHAR>(),
        );
    } else {
    };
    if (*FDODeviceExtension).Common.IsFDO == 0 {
        RtlAssert(
            b"FDODeviceExtension->Common.IsFDO\0".as_ptr() as *const i8 as PVOID,
            b"/home/curi/Projects/os-playground/vibeos-wt-filesystems/drivers/usb/usbstor/queue.c\0"
                .as_ptr() as *const i8 as PVOID,
            36 as ULONG,
            core::ptr::null_mut::<CHAR>(),
        );
    } else {
    };

    // Diverges from the C, which completes the request whether or not it is in the device
    // queue, and leaves it there. If it isn't, it is on its way into or out of the queue, and
    // USBSTOR_StartIo, which looks at Irp->Cancel, completes it. The cancel lock is held for
    // every step in or out of that queue.
    let was_waiting = KeRemoveEntryDeviceQueue(
        &raw mut (*DeviceObject).DeviceQueue,
        &raw mut (*Irp).Tail.Overlay.__bindgen_anon_1.DeviceQueueEntry,
    ) != 0;
    IoReleaseCancelSpinLock((*Irp).CancelIrql);
    if !was_waiting {
        return;
    }
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;

    USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
    IoCompleteRequest(Irp, IO_NO_INCREMENT as CCHAR);

    // It was still waiting in the device queue: it never held the StartIo slot.
    queue_next_request(DeviceObject, false);
    hold_release(DeviceObject);
}

#[no_mangle]
pub unsafe extern "system" fn USBSTOR_Cancel(_DeviceObject: PDEVICE_OBJECT, Irp: PIRP) {
    let DeviceObject = fdo_of(Irp);
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    ASSERT_IRQL_EQUAL(DISPATCH_LEVEL as KIRQL);
    // ASSERT(FDODeviceExtension->Common.IsFDO);

    KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock) as PKSPIN_LOCK);
    RemoveEntryList(core::ptr::addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry));
    KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock) as PKSPIN_LOCK);

    IoReleaseCancelSpinLock((*Irp).CancelIrql);
    (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;

    USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
    IoCompleteRequest(Irp, IO_NO_INCREMENT as i8);

    // This request was waiting on the IrpList, never in the StartIo slot.
    queue_next_request(DeviceObject, false);
    hold_release(DeviceObject);
}
/// Nonzero: the caller has nothing left to do (the request waits on the list, or is already
/// complete). Zero: the caller starts it.
#[no_mangle]
pub unsafe extern "C" fn USBSTOR_QueueAddIrp(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) -> BOOLEAN {
    let mut OldDriverCancel: PDRIVER_CANCEL;
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;
    let IrpListFreeze: BOOLEAN;
    let SrbProcessing: BOOLEAN;
    let IoStack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Request: PSCSI_REQUEST_BLOCK =
        (*IoStack).Parameters.Others.Argument1 as PSCSI_REQUEST_BLOCK;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    // ASSERT(FDODeviceExtension->Common.IsFDO);

    IoMarkIrpPending(Irp);

    if !hold_acquire(DeviceObject) {
        (*Request).SrbStatus = SRB_STATUS_NO_DEVICE;
        (*Request).DataTransferLength = 0;
        (*Irp).IoStatus.Information = 0;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_DEVICE_DOES_NOT_EXIST;
        IoCompleteRequest(Irp, IO_NO_INCREMENT as CCHAR);
        return 1;
    }

    // Diverges from the C, which links the IRP onto IrpListHead, drops IrpListLock, and only
    // THEN takes the cancel lock and sets USBSTOR_Cancel. On SMP the active SRB can complete on
    // another CPU inside that gap: USBSTOR_QueueNextRequest pops this IRP, starts it, and it
    // completes and is freed, so the IoSetCancelRoutine below swapped USBSTOR_Cancel into freed
    // pool at IRP+0x68. Caught on amd64-bios -smp 2 as BUGCHECK 0x19/3 on a NonPagedPool free
    // list whose first entry's Blink was USBSTOR_Cancel: the freed IRP's memory had been
    // re-split so a free block's LIST_ENTRY sat at IRP+0x60. Here the cancel routine is set,
    // and ActiveSrb claimed, BEFORE the IRP is visible to anyone, under both locks, in the
    // order USBSTOR_Cancel takes them (cancel lock, then IrpListLock).
    // USBSTOR_CancelIo asks whether the request is in the device queue. Not yet.
    (*Irp)
        .Tail
        .Overlay
        .__bindgen_anon_1
        .DeviceQueueEntry
        .Inserted = 0;

    IoAcquireCancelSpinLock(core::ptr::addr_of_mut!((*Irp).CancelIrql));
    KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock) as PKSPIN_LOCK);

    SrbProcessing = ((*FDODeviceExtension).IrpPendingCount != 0) as BOOLEAN;

    if SrbProcessing != 0 {
        // ASSERT(FDODeviceExtension->ActiveSrb != NULL);
        OldDriverCancel = IoSetCancelRoutine(Irp, core::mem::transmute::<unsafe extern "system" fn(PDEVICE_OBJECT, PIRP), PDRIVER_CANCEL>(USBSTOR_Cancel));

        // add irp to queue
        InsertTailList(
            core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListHead),
            core::ptr::addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry),
        );
    } else {
        // ASSERT(FDODeviceExtension->ActiveSrb == NULL);
        (*FDODeviceExtension).ActiveSrb = Request;
        OldDriverCancel = IoSetCancelRoutine(Irp, core::mem::transmute::<unsafe extern "system" fn(PDEVICE_OBJECT, PIRP), PDRIVER_CANCEL>(USBSTOR_CancelIo));
    }

    (*FDODeviceExtension).IrpPendingCount =
        (*FDODeviceExtension).IrpPendingCount.wrapping_add(1);
    KeClearEvent(core::ptr::addr_of_mut!((*FDODeviceExtension).NoPendingRequests) as PVOID);

    // check if queue is freezed
    const USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE: u32 = 0x2;
    IrpListFreeze =
        (((*FDODeviceExtension).Flags as u32 & USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE) != 0) as BOOLEAN;

    KeReleaseSpinLockFromDpcLevel(core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock) as PKSPIN_LOCK);

    // check if the irp has already been cancelled (the routine takes IrpListLock itself and
    // releases the cancel lock we still hold)
    if SrbProcessing != 0 && (*Irp).Cancel != 0 && OldDriverCancel.is_none() {
        // cancel irp. Diverges from the C, which returns FALSE here, and the caller then
        // starts the request that the cancel routine has completed. A request that is not on
        // the list is started, and USBSTOR_StartIo completes it.
        IoSetCancelRoutine(Irp, None);
        USBSTOR_Cancel(DeviceObject, Irp);
        return 1;
    }

    IoReleaseCancelSpinLock((*Irp).CancelIrql);

    // if list is freezed, dont start this packet
    // DPRINT("IrpListFreeze: %lu IrpPendingCount %lu\n", ...);

    (IrpListFreeze as i32 != 0 || SrbProcessing as i32 != 0) as BOOLEAN
}
#[no_mangle]
pub unsafe extern "C" fn USBSTOR_RemoveIrp(DeviceObject: PDEVICE_OBJECT) -> PIRP {
    let FDODeviceExtension: PFDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;

    with_queue_locked(FDODeviceExtension, || pop_first(FDODeviceExtension))
}

/// Run `f` under the cancel lock and IrpListLock, in the order USBSTOR_Cancel takes them.
unsafe fn with_queue_locked<R>(
    FDODeviceExtension: PFDO_DEVICE_EXTENSION,
    f: impl FnOnce() -> R,
) -> R {
    let mut OldLevel: KIRQL = 0;
    IoAcquireCancelSpinLock(&raw mut OldLevel);
    KeAcquireSpinLockAtDpcLevel(
        core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock) as PKSPIN_LOCK
    );
    let result = f();
    KeReleaseSpinLockFromDpcLevel(
        core::ptr::addr_of_mut!((*FDODeviceExtension).IrpListLock) as PKSPIN_LOCK
    );
    IoReleaseCancelSpinLock(OldLevel);
    result
}

/// Take the first request off the list, or null.
/// Diverges from the C, which leaves USBSTOR_Cancel set on a request that is no longer on the
/// list; that routine unlinks it. IoStartPacket sets the next cancel routine, and
/// USBSTOR_StartIo looks at Irp->Cancel for a cancel that comes in between.
unsafe fn pop_first(FDODeviceExtension: PFDO_DEVICE_EXTENSION) -> PIRP {
    // nolint: unlocked-list-pop IrpListHead: both callers run it inside with_queue_locked
    let head = &raw mut (*FDODeviceExtension).IrpListHead;
    if IsListEmpty(head) {
        return core::ptr::null_mut();
    }
    let entry = RemoveHeadList(head);
    let Irp = entry
        .wrapping_byte_sub(core::mem::offset_of!(
            IRP,
            Tail.Overlay.__bindgen_anon_2.ListEntry
        ))
        .cast::<IRP>();
    IoSetCancelRoutine(Irp, None);
    Irp
}

/// Ends the running request, whose answer is that the drive's medium was changed or that the drive was reset.
/// The drive says so once, and would carry out the reads and writes that are waiting behind this one. They were
/// meant for what was there before, so they get the same answer, `sense`.
///
/// The running request is completed here, and its slot is free only at the end: until the class driver has seen the
/// answer it lets more requests through, and nobody may start one of them. Not in the C.
pub unsafe fn answer_all(Fdo: PDEVICE_OBJECT, running: PIRP, sense: &[u8]) {
    let extension = (*Fdo).DeviceExtension as PFDO_DEVICE_EXTENSION;
    // Nobody's request, so that the place is taken also when the request's memory is used again.
    let nobody: PSCSI_REQUEST_BLOCK = &raw mut (*extension).CurrentIrpContext.SenseSrb;

    let mut waiting = core::mem::zeroed::<LIST_ENTRY>();
    InitializeListHead(&raw mut waiting);
    with_queue_locked(extension, || {
        take_transfers(extension, &raw mut waiting);
        (*extension).ActiveSrb = nobody;
    });
    IoCompleteRequest(running, IO_NO_INCREMENT as CCHAR);
    answer(Fdo, &raw mut waiting, sense);

    // Those that came in meanwhile, and no more than once. What was sent again in answer to the first ones is among
    // them; it's meant for the new medium, and costs one more verify.
    with_queue_locked(extension, || take_transfers(extension, &raw mut waiting));
    answer(Fdo, &raw mut waiting, sense);

    // What USBSTOR_QueueTerminateRequest does for a request that still exists.
    with_queue_locked(extension, || {
        (*extension).ActiveSrb = core::ptr::null_mut();
        (*extension).IrpPendingCount -= 1;
        if (*extension).IrpPendingCount == 0 {
            KeSetEvent(
                (&raw mut (*extension).NoPendingRequests) as PVOID,
                IO_NO_INCREMENT as KPRIORITY,
                0,
            );
        }
    });
}

unsafe fn irp_of(entry: PLIST_ENTRY) -> PIRP {
    entry
        .wrapping_byte_sub(core::mem::offset_of!(
            IRP,
            Tail.Overlay.__bindgen_anon_2.ListEntry
        ))
        .cast::<IRP>()
}

/// Moves every waiting read and write to the list `to`. Inside with_queue_locked.
unsafe fn take_transfers(extension: PFDO_DEVICE_EXTENSION, to: PLIST_ENTRY) {
    const READ_6_10_12_16: [u8; 4] = [0x08, 0x28, 0xA8, 0x88];
    let head = &raw mut (*extension).IrpListHead;
    let mut entry = (*head).Flink;
    while entry != head {
        let following = (*entry).Flink;
        let irp = irp_of(entry);
        // A write's code is the read's and 2.
        let code = *(&raw const (*request_of(irp)).Cdb).cast::<u8>() & !2;
        if READ_6_10_12_16.contains(&code) {
            RemoveEntryList(entry);
            IoSetCancelRoutine(irp, None);
            InsertTailList(to, entry);
        }
        entry = following;
    }
}

/// Completes the requests of a list that is only ours, and empties it.
unsafe fn answer(Fdo: PDEVICE_OBJECT, list: PLIST_ENTRY, sense: &[u8]) {
    const SRB_STATUS_ERROR: UCHAR = 0x04;
    const SRB_STATUS_AUTOSENSE_VALID: UCHAR = 0x80;
    const CHECK_CONDITION: UCHAR = 2;
    const STATUS_IO_DEVICE_ERROR: NTSTATUS = 0xC000_0185_u32 as NTSTATUS;
    while !IsListEmpty(list) {
        let irp = irp_of(RemoveHeadList(list));
        let request = request_of(irp);
        let length = sense.len().min((*request).SenseInfoBufferLength as usize);
        (*request).SrbStatus = SRB_STATUS_ERROR;
        if length != 0 && !(*request).SenseInfoBuffer.is_null() {
            core::ptr::copy_nonoverlapping(
                sense.as_ptr(),
                (*request).SenseInfoBuffer.cast::<u8>(),
                length,
            );
            (*request).SenseInfoBufferLength = length as UCHAR;
            (*request).SrbStatus |= SRB_STATUS_AUTOSENSE_VALID;
        } else {
            (*request).SenseInfoBufferLength = 0;
        }
        (*request).ScsiStatus = CHECK_CONDITION;
        (*request).DataTransferLength = 0;
        (*irp).IoStatus.Information = 0;
        (*irp).IoStatus.__bindgen_anon_1.Status = STATUS_IO_DEVICE_ERROR;
        USBSTOR_QueueTerminateRequest(Fdo, irp);
        IoCompleteRequest(irp, IO_NO_INCREMENT as CCHAR);
        hold_release(Fdo);
    }
}

unsafe fn request_of(Irp: PIRP) -> PSCSI_REQUEST_BLOCK {
    (*IoGetCurrentIrpStackLocation(Irp))
        .Parameters
        .Others
        .Argument1 as PSCSI_REQUEST_BLOCK
}
#[no_mangle]
pub unsafe extern "C" fn USBSTOR_QueueWaitForPendingRequests(DeviceObject: PDEVICE_OBJECT) {
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;

    KeWaitForSingleObject(
        core::ptr::addr_of_mut!((*FDODeviceExtension).NoPendingRequests) as PVOID,
        _KWAIT_REASON_Executive,
        0i32 as KPROCESSOR_MODE,
        0 as BOOLEAN,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "C" fn USBSTOR_QueueTerminateRequest(
    FDODeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
) {
    let FDODeviceExtension: PFDO_DEVICE_EXTENSION;
    let IoStack: PIO_STACK_LOCATION = IoGetCurrentIrpStackLocation(Irp);
    let Request: PSCSI_REQUEST_BLOCK =
        (*IoStack).Parameters.Others.Argument1 as PSCSI_REQUEST_BLOCK;

    FDODeviceExtension = (*FDODeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    // ASSERT(FDODeviceExtension->Common.IsFDO);

    with_token::<AtMostDispatch, _>(|mut run| {
        run.with_spin_lock((&raw mut (*FDODeviceExtension).IrpListLock).cast(), || {
            (*FDODeviceExtension).IrpPendingCount =
                (*FDODeviceExtension).IrpPendingCount.wrapping_sub(1);

            // check if this was our current active SRB
            if (*FDODeviceExtension).ActiveSrb == Request {
                // indicate processing is completed
                (*FDODeviceExtension).ActiveSrb = core::ptr::null_mut();
            }

            // Set the event if nothing else is pending
            if (*FDODeviceExtension).IrpPendingCount == 0
                && (*FDODeviceExtension).ActiveSrb.is_null()
            {
                KeSetEvent(
                    core::ptr::addr_of_mut!((*FDODeviceExtension).NoPendingRequests) as PVOID,
                    IO_NO_INCREMENT as KPRIORITY,
                    0 as BOOLEAN,
                );
            }
        })
    });
}
/// Called by every path that has just retired the request holding the StartIo slot
/// (DeviceObject->CurrentIrp): the CSW completion, StartIo's cancelled/resetting
/// exits and the reset work item. The two cancel routines retire requests that never
/// held it and use `queue_next_request(.., false)`.
#[no_mangle]
pub unsafe extern "C" fn USBSTOR_QueueNextRequest(DeviceObject: PDEVICE_OBJECT) {
    queue_next_request(DeviceObject, true)
}

unsafe fn queue_next_request(DeviceObject: PDEVICE_OBJECT, retired_slot_owner: bool) {
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    // ASSERT(FDODeviceExtension->Common.IsFDO);

    if BooleanFlagOn((*FDODeviceExtension).Flags, USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE) != 0 {
        // no work to do yet
        return;
    }

    // Diverges from the C, which returns here without releasing the StartIo slot.
    // On SMP a request arriving on another CPU between our caller's
    // USBSTOR_QueueTerminateRequest (IrpPendingCount 1 -> 0, ActiveSrb cleared) and
    // this check sees an idle queue in USBSTOR_QueueAddIrp, claims ActiveSrb and
    // IoStartPacket()s -- behind the slot the retired request still holds. The C then
    // never calls IoStartNextPacket, so that request waits in the device queue forever
    // and every later one piles up behind it: all USB storage I/O stops, silently.
    // Caught live on amd64 -smp 2: CurrentIrp a freed IRP, device queue Busy holding
    // the IRP whose SRB is ActiveSrb, IrpPendingCount = 1 + the IrpList. Releasing the
    // slot starts the claimant if it is already queued; if it has not reached
    // IoStartPacket yet, that call now finds the queue idle and starts it itself.
    //
    // The look at ActiveSrb and the claim are one step under the lock; the C takes the lock
    // for the list alone, and two callers can each find ActiveSrb free and start a request.
    let next = with_queue_locked(FDODeviceExtension, || {
        if !(*FDODeviceExtension).ActiveSrb.is_null() {
            return None;
        }
        let Irp = pop_first(FDODeviceExtension);
        if !Irp.is_null() {
            (*FDODeviceExtension).ActiveSrb = request_of(Irp);
        }
        Some(Irp)
    });

    let Some(Irp) = next else {
        // A cancel routine retires a request that never held the slot, and ActiveSrb
        // may be RUNNING in it: releasing the slot there would start a second command.
        if retired_slot_owner {
            IoStartNextPacket(DeviceObject, TRUE as BOOLEAN);
        }
        return;
    };

    // is there an irp pending
    if Irp.is_null() {
        // no work to do
        if retired_slot_owner {
            IoStartNextPacket(DeviceObject, TRUE as BOOLEAN);
        }
        return;
    }

    let Request = request_of(Irp);
    // ASSERT(Request);

    // start next packet
    IoStartPacket(
        DeviceObject,
        Irp,
        (*Request).__bindgen_anon_1.QueueSortKey.as_mut() as *mut ULONG,
        core::mem::transmute::<unsafe extern "system" fn(PDEVICE_OBJECT, PIRP), PDRIVER_CANCEL>(USBSTOR_CancelIo),
    );
    // Otherwise the slot is somebody else's, who releases it, or was free, and the request
    // above has it now.
    if retired_slot_owner {
        IoStartNextPacket(DeviceObject, TRUE as BOOLEAN);
    }
}
#[no_mangle]
pub unsafe extern "C" fn USBSTOR_QueueRelease(DeviceObject: PDEVICE_OBJECT) {
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    if (*FDODeviceExtension).Common.IsFDO == 0 {
        RtlAssert(
            b"FDODeviceExtension->Common.IsFDO\0".as_ptr() as *const i8 as PVOID,
            b"/home/curi/Projects/os-playground/vibeos-wt-filesystems/drivers/usb/usbstor/queue.c\0".as_ptr() as *const i8 as PVOID,
            272 as ULONG,
            core::ptr::null_mut::<CHAR>(),
        );
    } else {
    }

    with_token::<AtMostDispatch, _>(|mut run| {
        run.with_spin_lock((&raw mut (*FDODeviceExtension).IrpListLock).cast(), || {
            // Thaw before removing the next IRP, which takes the same lock.
            (*FDODeviceExtension).Flags &= !USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE as core::ffi::c_ulong;
        })
    });

    // Diverges from the C, which starts the first waiting request here without making it
    // ActiveSrb, even while another one runs.
    queue_next_request(DeviceObject, false);
}

#[no_mangle]
pub unsafe extern "system" fn USBSTOR_StartIo(DeviceObject: PDEVICE_OBJECT, Irp: PIRP) {
    const USBSTOR_FDO_FLAGS_DEVICE_RESETTING: ULONG = 0x1;

    let mut IoStack: PIO_STACK_LOCATION;
    let mut Request: PSCSI_REQUEST_BLOCK;
    let mut FDODeviceExtension: PFDO_DEVICE_EXTENSION;
    let mut PDODeviceExtension: PPDO_DEVICE_EXTENSION;
    let mut OldLevel: KIRQL = 0;

    FDODeviceExtension = (*DeviceObject).DeviceExtension as PFDO_DEVICE_EXTENSION;
    // ASSERT(FDODeviceExtension->Common.IsFDO);

    IoAcquireCancelSpinLock(core::ptr::addr_of_mut!(OldLevel));

    IoSetCancelRoutine(Irp, None);

    // check if the irp has been cancelled
    if (*Irp).Cancel != 0 {
        IoReleaseCancelSpinLock(OldLevel);

        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_CANCELLED;
        (*Irp).IoStatus.Information = 0 as _;

        USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
        IoCompleteRequest(Irp, IO_NO_INCREMENT as CCHAR);
        USBSTOR_QueueNextRequest(DeviceObject);
        hold_release(DeviceObject);
        return;
    }

    IoReleaseCancelSpinLock(OldLevel);

    let ResetInProgress = with_token::<AtMostDispatch, _>(|mut run| {
        run.with_spin_lock((&raw mut (*FDODeviceExtension).CommonLock).cast(), || {
            BooleanFlagOn(
                (*FDODeviceExtension).Flags,
                USBSTOR_FDO_FLAGS_DEVICE_RESETTING,
            )
        })
    });

    IoStack = IoGetCurrentIrpStackLocation(Irp);

    PDODeviceExtension =
        (*(*IoStack).DeviceObject).DeviceExtension as PPDO_DEVICE_EXTENSION;
    Request = (*IoStack).Parameters.Scsi.Srb as PSCSI_REQUEST_BLOCK;
    // ASSERT(PDODeviceExtension->Common.IsFDO == FALSE);
    let _ = PDODeviceExtension;

    if ResetInProgress != 0 {
        // hard reset is in progress
        (*Request).SrbStatus = SRB_STATUS_NO_DEVICE;
        (*Request).DataTransferLength = 0 as ULONG;
        (*Irp).IoStatus.Information = 0 as _;
        (*Irp).IoStatus.__bindgen_anon_1.Status = STATUS_DEVICE_DOES_NOT_EXIST;
        USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
        IoCompleteRequest(Irp, IO_NO_INCREMENT as CCHAR);
        USBSTOR_QueueNextRequest(DeviceObject);
        hold_release(DeviceObject);
        return;
    }

    USBSTOR_HandleExecuteSCSI((*IoStack).DeviceObject, Irp);

    // FIXME: handle error
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:     ReactOS Universal Serial Bus Bulk Storage Driver
//  * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
//  * PURPOSE:     USB block storage device driver.
//  * COPYRIGHT:   2005-2006 James Tabor
//  *              2011-2012 Michael Martin (michael.martin@reactos.org)
//  *              2011-2013 Johannes Anderwald (johannes.anderwald@reactos.org)
//  */
//
// #include "usbstor.h"
//
// #define NDEBUG
// #include <debug.h>
//
//
// VOID
// USBSTOR_QueueInitialize(
//     PFDO_DEVICE_EXTENSION FDODeviceExtension)
// {
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//     KeInitializeSpinLock(&FDODeviceExtension->IrpListLock);
//     InitializeListHead(&FDODeviceExtension->IrpListHead);
//     KeInitializeEvent(&FDODeviceExtension->NoPendingRequests, NotificationEvent, TRUE);
// }
//
// VOID
// NTAPI
// USBSTOR_CancelIo(
//     IN  PDEVICE_OBJECT DeviceObject,
//     IN  PIRP Irp)
// {
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT_IRQL_EQUAL(DISPATCH_LEVEL);
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     // this IRP isn't in our list here
//     // now release the cancel lock
//     IoReleaseCancelSpinLock(Irp->CancelIrql);
//     Irp->IoStatus.Status = STATUS_CANCELLED;
//
//     USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
//     IoCompleteRequest(Irp, IO_NO_INCREMENT);
//
//     USBSTOR_QueueNextRequest(DeviceObject);
// }
//
// VOID
// NTAPI
// USBSTOR_Cancel(
//     IN  PDEVICE_OBJECT DeviceObject,
//     IN  PIRP Irp)
// {
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT_IRQL_EQUAL(DISPATCH_LEVEL);
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     KeAcquireSpinLockAtDpcLevel(&FDODeviceExtension->IrpListLock);
//     RemoveEntryList(&Irp->Tail.Overlay.ListEntry);
//     KeReleaseSpinLockFromDpcLevel(&FDODeviceExtension->IrpListLock);
//
//     IoReleaseCancelSpinLock(Irp->CancelIrql);
//     Irp->IoStatus.Status = STATUS_CANCELLED;
//
//     USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
//     IoCompleteRequest(Irp, IO_NO_INCREMENT);
//
//     USBSTOR_QueueNextRequest(DeviceObject);
// }
//
// BOOLEAN
// USBSTOR_QueueAddIrp(
//     IN PDEVICE_OBJECT DeviceObject,
//     IN PIRP Irp)
// {
//     PDRIVER_CANCEL OldDriverCancel;
//     KIRQL OldLevel;
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//     BOOLEAN IrpListFreeze;
//     BOOLEAN SrbProcessing;
//     PIO_STACK_LOCATION IoStack = IoGetCurrentIrpStackLocation(Irp);
//     PSCSI_REQUEST_BLOCK Request = (PSCSI_REQUEST_BLOCK)IoStack->Parameters.Others.Argument1;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     IoMarkIrpPending(Irp);
//
//     KeAcquireSpinLock(&FDODeviceExtension->IrpListLock, &OldLevel);
//
//     SrbProcessing = FDODeviceExtension->IrpPendingCount != 0;
//
//     if (SrbProcessing)
//     {
//         // add irp to queue
//         InsertTailList(&FDODeviceExtension->IrpListHead, &Irp->Tail.Overlay.ListEntry);
//     }
//
//     FDODeviceExtension->IrpPendingCount++;
//     KeClearEvent(&FDODeviceExtension->NoPendingRequests);
//
//     // check if queue is freezed
//     IrpListFreeze = BooleanFlagOn(FDODeviceExtension->Flags, USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE);
//
//     KeReleaseSpinLock(&FDODeviceExtension->IrpListLock, OldLevel);
//
//     // synchronize with cancellations by holding the cancel lock
//     IoAcquireCancelSpinLock(&Irp->CancelIrql);
//
//     if (SrbProcessing)
//     {
//         ASSERT(FDODeviceExtension->ActiveSrb != NULL);
//
//         OldDriverCancel = IoSetCancelRoutine(Irp, USBSTOR_Cancel);
//     }
//     else
//     {
//         ASSERT(FDODeviceExtension->ActiveSrb == NULL);
//
//         FDODeviceExtension->ActiveSrb = Request;
//         OldDriverCancel = IoSetCancelRoutine(Irp, USBSTOR_CancelIo);
//     }
//
//     // check if the irp has already been cancelled
//     if (Irp->Cancel && OldDriverCancel == NULL)
//     {
//         // cancel irp
//         Irp->CancelRoutine(DeviceObject, Irp);
//         return FALSE;
//     }
//
//     IoReleaseCancelSpinLock(Irp->CancelIrql);
//
//     // if list is freezed, dont start this packet
//     DPRINT("IrpListFreeze: %lu IrpPendingCount %lu\n", IrpListFreeze, FDODeviceExtension->IrpPendingCount);
//
//     return (IrpListFreeze || SrbProcessing);
// }
//
// PIRP
// USBSTOR_RemoveIrp(
//     IN PDEVICE_OBJECT DeviceObject)
// {
//     KIRQL OldLevel;
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//     PLIST_ENTRY Entry;
//     PIRP Irp = NULL;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     KeAcquireSpinLock(&FDODeviceExtension->IrpListLock, &OldLevel);
//
//     if (!IsListEmpty(&FDODeviceExtension->IrpListHead))
//     {
//         Entry = RemoveHeadList(&FDODeviceExtension->IrpListHead);
//
//         // get offset to start of irp
//         Irp = (PIRP)CONTAINING_RECORD(Entry, IRP, Tail.Overlay.ListEntry);
//     }
//
//     KeReleaseSpinLock(&FDODeviceExtension->IrpListLock, OldLevel);
//
//     return Irp;
// }
//
// VOID
// USBSTOR_QueueWaitForPendingRequests(
//     IN PDEVICE_OBJECT DeviceObject)
// {
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//
//     KeWaitForSingleObject(&FDODeviceExtension->NoPendingRequests,
//                           Executive,
//                           KernelMode,
//                           FALSE,
//                           NULL);
// }
//
// VOID
// USBSTOR_QueueTerminateRequest(
//     IN PDEVICE_OBJECT FDODeviceObject,
//     IN PIRP Irp)
// {
//     KIRQL OldLevel;
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//     PIO_STACK_LOCATION IoStack = IoGetCurrentIrpStackLocation(Irp);
//     PSCSI_REQUEST_BLOCK Request = (PSCSI_REQUEST_BLOCK)IoStack->Parameters.Others.Argument1;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)FDODeviceObject->DeviceExtension;
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     KeAcquireSpinLock(&FDODeviceExtension->IrpListLock, &OldLevel);
//
//     FDODeviceExtension->IrpPendingCount--;
//
//     // check if this was our current active SRB
//     if (FDODeviceExtension->ActiveSrb == Request)
//     {
//         // indicate processing is completed
//         FDODeviceExtension->ActiveSrb = NULL;
//     }
//
//     // Set the event if nothing else is pending
//     if (FDODeviceExtension->IrpPendingCount == 0 &&
//         FDODeviceExtension->ActiveSrb == NULL)
//     {
//         KeSetEvent(&FDODeviceExtension->NoPendingRequests, IO_NO_INCREMENT, FALSE);
//     }
//
//     KeReleaseSpinLock(&FDODeviceExtension->IrpListLock, OldLevel);
// }
//
// VOID
// USBSTOR_QueueNextRequest(
//     IN PDEVICE_OBJECT DeviceObject)
// {
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//     PIRP Irp;
//     PIO_STACK_LOCATION IoStack;
//     PSCSI_REQUEST_BLOCK Request;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     // check first if there's already a request pending or the queue is frozen
//     if (FDODeviceExtension->ActiveSrb != NULL ||
//         BooleanFlagOn(FDODeviceExtension->Flags, USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE))
//     {
//         // no work to do yet
//         return;
//     }
//
//     // remove first irp from list
//     Irp = USBSTOR_RemoveIrp(DeviceObject);
//
//     // is there an irp pending
//     if (!Irp)
//     {
//         // no work to do
//         IoStartNextPacket(DeviceObject, TRUE);
//         return;
//     }
//
//     IoStack = IoGetCurrentIrpStackLocation(Irp);
//     Request = (PSCSI_REQUEST_BLOCK)IoStack->Parameters.Others.Argument1;
//     ASSERT(Request);
//
//     FDODeviceExtension->ActiveSrb = Request;
//
//     // start next packet
//     IoStartPacket(DeviceObject, Irp, &Request->QueueSortKey, USBSTOR_CancelIo);
//     IoStartNextPacket(DeviceObject, TRUE);
// }
//
// VOID
// USBSTOR_QueueRelease(
//     IN PDEVICE_OBJECT DeviceObject)
// {
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//     PIRP Irp;
//     KIRQL OldLevel;
//     PIO_STACK_LOCATION IoStack;
//     PSCSI_REQUEST_BLOCK Request;
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     KeAcquireSpinLock(&FDODeviceExtension->IrpListLock, &OldLevel);
//
//     // clear freezed status
//     FDODeviceExtension->Flags &= ~USBSTOR_FDO_FLAGS_IRP_LIST_FREEZE;
//
//     KeReleaseSpinLock(&FDODeviceExtension->IrpListLock, OldLevel);
//
//     // grab newest irp
//     Irp = USBSTOR_RemoveIrp(DeviceObject);
//
//     if (!Irp)
//     {
//         return;
//     }
//
//     IoStack = IoGetCurrentIrpStackLocation(Irp);
//     Request = (PSCSI_REQUEST_BLOCK)IoStack->Parameters.Others.Argument1;
//
//     IoStartPacket(DeviceObject,
//                   Irp,
//                   &Request->QueueSortKey,
//                   USBSTOR_CancelIo);
// }
//
// VOID
// NTAPI
// USBSTOR_StartIo(
//     PDEVICE_OBJECT DeviceObject,
//     PIRP Irp)
// {
//     PIO_STACK_LOCATION IoStack;
//     PSCSI_REQUEST_BLOCK Request;
//     PFDO_DEVICE_EXTENSION FDODeviceExtension;
//     PPDO_DEVICE_EXTENSION PDODeviceExtension;
//     KIRQL OldLevel;
//     BOOLEAN ResetInProgress;
//
//     DPRINT("USBSTOR_StartIo\n");
//
//     FDODeviceExtension = (PFDO_DEVICE_EXTENSION)DeviceObject->DeviceExtension;
//     ASSERT(FDODeviceExtension->Common.IsFDO);
//
//     IoAcquireCancelSpinLock(&OldLevel);
//
//     IoSetCancelRoutine(Irp, NULL);
//
//     // check if the irp has been cancelled
//     if (Irp->Cancel)
//     {
//         IoReleaseCancelSpinLock(OldLevel);
//
//         Irp->IoStatus.Status = STATUS_CANCELLED;
//         Irp->IoStatus.Information = 0;
//
//         USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
//         IoCompleteRequest(Irp, IO_NO_INCREMENT);
//         USBSTOR_QueueNextRequest(DeviceObject);
//         return;
//     }
//
//     IoReleaseCancelSpinLock(OldLevel);
//
//     KeAcquireSpinLock(&FDODeviceExtension->CommonLock, &OldLevel);
//     ResetInProgress = BooleanFlagOn(FDODeviceExtension->Flags, USBSTOR_FDO_FLAGS_DEVICE_RESETTING);
//     KeReleaseSpinLock(&FDODeviceExtension->CommonLock, OldLevel);
//
//     IoStack = IoGetCurrentIrpStackLocation(Irp);
//
//     PDODeviceExtension = (PPDO_DEVICE_EXTENSION)IoStack->DeviceObject->DeviceExtension;
//     Request = IoStack->Parameters.Scsi.Srb;
//     ASSERT(PDODeviceExtension->Common.IsFDO == FALSE);
//
//     if (ResetInProgress)
//     {
//         // hard reset is in progress
//         Request->SrbStatus = SRB_STATUS_NO_DEVICE;
//         Request->DataTransferLength = 0;
//         Irp->IoStatus.Information = 0;
//         Irp->IoStatus.Status = STATUS_DEVICE_DOES_NOT_EXIST;
//         USBSTOR_QueueTerminateRequest(DeviceObject, Irp);
//         IoCompleteRequest(Irp, IO_NO_INCREMENT);
//         USBSTOR_QueueNextRequest(DeviceObject);
//         return;
//     }
//
//     USBSTOR_HandleExecuteSCSI(IoStack->DeviceObject, Irp);
//
//     // FIXME: handle error
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
