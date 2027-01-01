//! A disk whose medium was changed. Every disk is looked at: a removable one isn't the only kind that the disk
//! driver flags.
//!
//! The disk driver finds out from the drive's answer to some request. It fails that request with
//! STATUS_VERIFY_REQUIRED and sets DO_VERIFY_VOLUME on the disk, and from then on refuses every read and
//! write that isn't part of a verify. But file systems are mounted on the partitions, and that is where they
//! look for the flag and clear it. So it is handed on here: first to every partition, before the failed
//! request reaches its file system, then it's taken off the disk.
//!
//! Not in the C, which hands nothing on.

use crate::types::*;
use core::mem::offset_of;
use core::sync::atomic::{AtomicU32, Ordering};
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{
    IoSetHardErrorOrVerifyDevice, _IO_STACK_LOCATION, KSPIN_LOCK, PDEVICE_OBJECT, PIRP,
};
use ntkrnl_sys::driver_ddk::*;
use ntkrnl_sys::inline::ke::KeInitializeSpinLock;
use ntkrnl_sys::inline::tier1::{
    IoGetCurrentIrpStackLocation, IoGetNextIrpStackLocation, IoMarkIrpPending,
    IoSetCompletionRoutine,
};
use ntkrnl_sys::ob::*;
use ntkrnl_sys::token::{with_token, AtMostDispatch, RunToken};

const DO_VERIFY_VOLUME: u32 = 2;
const SL_OVERRIDE_VERIFY_VOLUME: u8 = 2;
const STATUS_VERIFY_REQUIRED: NTSTATUS = 0x8000_0016_u32 as NTSTATUS;
const STATUS_DEVICE_DOES_NOT_EXIST: NTSTATUS = 0xC000_00C0_u32 as NTSTATUS;

/// What a disk's device extension really holds: the C's structure, and what is needed here.
#[repr(C)]
pub struct DiskStorage {
    extension: FDO_EXTENSION,
    state: State,
}

struct State {
    /// Guards this structure and the links of the partition list.
    lock: KSPIN_LOCK,
    /// Requests that were let through for a partition and may not have reached the disk driver's own check.
    /// Until there are none, the disk keeps its flag, which stops them there.
    passing: u32,
    /// The disk's flag has to be handed on once `passing` is 0.
    pending: bool,
}

unsafe fn state(disk: PFDO_EXTENSION) -> *mut State {
    &raw mut (*disk.cast::<DiskStorage>()).state
}

pub unsafe fn initialize(disk: PFDO_EXTENSION) {
    KeInitializeSpinLock((&raw mut (*state(disk)).lock).cast());
}

/// Every change to the links of the partition list goes through here; who only reads them has either this
/// lock or the layout lock.
pub unsafe fn with_list<R>(
    run: &mut RunToken<'_, AtMostDispatch>,
    disk: PFDO_EXTENSION,
    body: impl FnOnce() -> R,
) -> R {
    run.with_spin_lock((&raw mut (*state(disk)).lock).cast(), body)
}

unsafe fn flags<'a>(device: PDEVICE_OBJECT) -> &'a AtomicU32 {
    AtomicU32::from_ptr(&raw mut (*device).Flags)
}

/// Flags every partition, mounted or not: one that is being mounted at this moment may already have read
/// the old medium. A mount clears the flag when it starts.
unsafe fn flag_partitions(disk: PFDO_EXTENSION) {
    let mut entry = (*disk).PartitionList.Next;
    while !entry.is_null() {
        let partition = entry
            .byte_sub(offset_of!(PARTITION_EXTENSION, ListEntry))
            .cast::<PARTITION_EXTENSION>();
        flags((*partition).DeviceObject).fetch_or(DO_VERIFY_VOLUME, Ordering::SeqCst);
        entry = (*entry).Next;
    }
}

/// With the lock held, and nothing on its way between the two checks. The disk's flag goes first: if the
/// medium changes again in between, the disk driver sets it again and it stays.
unsafe fn hand_on(disk: PFDO_EXTENSION) {
    (*state(disk)).pending = false;
    flags((*disk).LowerDevice).fetch_and(!DO_VERIFY_VOLUME, Ordering::SeqCst);
    flag_partitions(disk);
}

/// Hands the disk's flag on, or has the last request on its way do it. With the lock held.
unsafe fn hand_on_soon(disk: PFDO_EXTENSION) {
    if (*state(disk)).passing == 0 {
        hand_on(disk);
    } else {
        flag_partitions(disk);
        (*state(disk)).pending = true;
    }
}

/// The disk driver asks for the partitions to be read again, as it does once it has noticed another medium. If one
/// of its own commands found out, no request has come back to tell. A file system answers much from what it
/// remembers, the volume's name for one, and would go on with the old medium until it next reads or writes.
pub unsafe fn medium_noticed(run: &mut RunToken<'_, AtMostDispatch>, disk: PFDO_EXTENSION) {
    with_list(run, disk, || {
        if flags((*disk).LowerDevice).load(Ordering::SeqCst) & DO_VERIFY_VOLUME != 0 {
            hand_on_soon(disk);
        }
    });
}

/// A request for a partition is about to go to the disk. Err: with this status it doesn't.
pub unsafe fn enter(
    run: &mut RunToken<'_, AtMostDispatch>,
    disk: PFDO_EXTENSION,
    partition: PPARTITION_EXTENSION,
    irp: PIRP,
) -> Result<(), NTSTATUS> {
    let verifying = (*IoGetCurrentIrpStackLocation(irp)).Flags & SL_OVERRIDE_VERIFY_VOLUME != 0;
    let device = (*partition).DeviceObject;
    let result = with_list(run, disk, || {
        if (*partition).Attached == 0 {
            // The table of the medium that's in the drive now doesn't have it.
            return Err(STATUS_DEVICE_DOES_NOT_EXIST);
        }
        if !verifying && flags(device).load(Ordering::SeqCst) & DO_VERIFY_VOLUME != 0 {
            return Err(STATUS_VERIFY_REQUIRED);
        }
        (*state(disk)).passing += 1;
        // The request may be complete, and the disk removed, before `leave`.
        ObReferenceObject((*disk).DeviceObject as PVOID);
        Ok(())
    });
    if result == Err(STATUS_VERIFY_REQUIRED) {
        name_device(irp, device);
    }
    result
}

/// The disk driver has returned from the request that `enter` let through.
pub unsafe fn leave(run: &mut RunToken<'_, AtMostDispatch>, disk: PFDO_EXTENSION) {
    let device = (*disk).DeviceObject;
    with_list(run, disk, || {
        let state = state(disk);
        (*state).passing -= 1;
        if (*state).passing == 0 && (*state).pending {
            hand_on(disk);
        }
    });
    ObDereferenceObject(device as PVOID);
}

/// The file systems ask the request's thread which device to verify.
unsafe fn name_device(irp: PIRP, device: PDEVICE_OBJECT) {
    if !(*irp).Tail.Overlay.Thread.is_null() {
        IoSetHardErrorOrVerifyDevice(irp, device);
    }
}

/// Sends a request on with a completion routine; the lower driver finds the same parameters.
pub unsafe fn send(
    lower: PDEVICE_OBJECT,
    irp: PIRP,
    routine: unsafe extern "system" fn(PDEVICE_OBJECT, PIRP, PVOID) -> NTSTATUS,
    context: PVOID,
) -> NTSTATUS {
    let (current, next) = (
        IoGetCurrentIrpStackLocation(irp),
        IoGetNextIrpStackLocation(irp),
    );
    core::ptr::copy_nonoverlapping(
        current.cast::<u8>(),
        next.cast::<u8>(),
        offset_of!(_IO_STACK_LOCATION, CompletionRoutine),
    );
    (*next).Control = 0;
    IoSetCompletionRoutine(irp, Some(routine), context, 1, 1, 1);
    IoCallDriver(lower, irp)
}

unsafe fn propagate_pending(irp: PIRP) {
    if (*irp).PendingReturned != 0 {
        IoMarkIrpPending(irp);
    }
}

/// Completion of a read or write of the whole disk, which every request for a partition becomes too.
pub unsafe extern "system" fn disk_done(
    _device: PDEVICE_OBJECT,
    irp: PIRP,
    context: PVOID,
) -> NTSTATUS {
    let disk = context as PFDO_EXTENSION;
    if (*irp).IoStatus.__bindgen_anon_1.Status == STATUS_VERIFY_REQUIRED {
        with_token::<AtMostDispatch, _>(|mut run| {
            with_list(&mut run, disk, || hand_on_soon(disk))
        });
    }
    propagate_pending(irp);
    STATUS_SUCCESS
}

/// Completion of a read or write of a partition, after `disk_done`.
pub unsafe extern "system" fn partition_done(
    _device: PDEVICE_OBJECT,
    irp: PIRP,
    context: PVOID,
) -> NTSTATUS {
    if (*irp).IoStatus.__bindgen_anon_1.Status == STATUS_VERIFY_REQUIRED {
        // The disk driver has put the disk there.
        name_device(irp, context as PDEVICE_OBJECT);
    }
    propagate_pending(irp);
    STATUS_SUCCESS
}
