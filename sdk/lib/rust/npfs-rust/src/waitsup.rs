//! waitsup.rs — waitsup.c: Pipes Waiting Support (the FSCTL_PIPE_WAIT wait queue).
//!
//! WaitLock protects membership and the IRP backpointer. The cancel slot
//! decides who completes. Only successful timer cancellation can transfer
//! the packet out of the DPC path.
#![allow(non_snake_case, non_camel_case_types)]

use crate::glue::*;
use crate::types::*;
use core::mem::transmute;
use core::ptr::{addr_of, addr_of_mut, null_mut};
use kernel_safety::{Callback, Retired, TaggedPool};
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::ex::{ExAllocatePoolWithTag, ExFreePoolWithTag};
use ntkrnl_sys::inline::common::RtlInitEmptyUnicodeString;
use ntkrnl_sys::inline::tier1::IoGetCurrentIrpStackLocation;
use ntkrnl_sys::ob::{ObDereferenceObject, ObReferenceObject};
use ntkrnl_sys::token::{with_token, AtMostDispatch, Dispatch};

type DpcFn = unsafe extern "system" fn(PKDPC, PVOID, PVOID, PVOID);
// NpCancelWaitQueueIrp is a DRIVER_CANCEL (NTAPI); transmute to PDRIVER_CANCEL for
// IoSetCancelRoutine.
type CancelFn = unsafe extern "system" fn(PDEVICE_OBJECT, PIRP);

// POOL_QUOTA_FAIL_INSTEAD_OF_RAISE — not in glue.rs / bindgen.
// sdk/include/xdk/iotypes.h:17: #define POOL_QUOTA_FAIL_INSTEAD_OF_RAISE 0x8
const POOL_QUOTA_FAIL_INSTEAD_OF_RAISE: ntkrnl_sys::ddk::POOL_TYPE = 0x8;

// The DPC or the successful canceller drops one reference and frees
// the entry. Both operations happen after releasing the queue spin lock.
struct WaitFile(PFILE_OBJECT);

// SAFETY: the reference may be released on any CPU at up to DISPATCH.
// It grants no access to the file's fields.
unsafe impl Send for WaitFile {}

impl Drop for WaitFile {
    fn drop(&mut self) {
        // SAFETY: NpAddWaiter takes this count before constructing WaitFile.
        unsafe {
            ObDereferenceObject(self.0.cast());
        }
    }
}

type Waiter = Callback<NP_WAIT_QUEUE_ENTRY, WaitFile>;

// Bindgen spells SIZE_T as a fixed-width integer on each target.
unsafe extern "system" fn allocate_wait(kind: u32, bytes: usize, tag: u32) -> PVOID {
    ExAllocatePoolWithQuotaTag(kind as _, bytes as _, tag)
}

// SAFETY: the native entry reserves Irp for the queue. Only the
// queue reads or changes the backpointer while the entry is live.
unsafe impl ntkrnl_sys::irp::CancelContext for NP_WAIT_QUEUE_ENTRY {
    unsafe fn request_slot(entry: *mut Self) -> *mut PIRP {
        &raw mut (*entry).Irp
    }
}

// Both attachment slots are already clear. A losing canceller leaves
// only the packet to the DPC, with no access to the detached IRP.
unsafe fn cancel_timer(entry: PNP_WAIT_QUEUE_ENTRY) -> Option<Waiter> {
    Waiter::cancel(entry, |p| KeCancelTimer(&raw mut (*p).Timer) != 0)
}

// The timer has been removed. Its DPC cannot run and the queue pointer
// in the terminal packet is now available as an intrusive stack link.
unsafe fn retired_link(entry: PNP_WAIT_QUEUE_ENTRY) -> *mut PNP_WAIT_QUEUE_ENTRY {
    (&raw mut (*entry).WaitQueue).cast()
}

pub unsafe extern "system" fn NpCancelWaitQueueIrp(_DeviceObject: PDEVICE_OBJECT, Irp: PIRP) {
    let (completion, owner) = NP_WAIT_QUEUE::cancelled(Irp, |entry| cancel_timer(entry));
    drop(owner);
    completion.complete(STATUS_CANCELLED, IO_NAMED_PIPE_INCREMENT);
}

pub unsafe extern "system" fn NpTimerDispatch(
    _Dpc: PKDPC,
    Context: PVOID,
    _Argument1: PVOID,
    _Argument2: PVOID,
) {
    let entry = Context as PNP_WAIT_QUEUE_ENTRY;
    // Expiry owns the private packet. A cancellation loser can only
    // detach its IRP under the same queue lock.
    let queue = (*entry).WaitQueue;
    let (owner, completion) = with_token::<Dispatch, _>(|mut token| {
        NP_WAIT_QUEUE::with(queue, &mut token, |locked| {
            let owner = Waiter::reclaim(entry);
            let completion = locked.expire(entry);
            (owner, completion)
        })
    });
    if let Some(right) = completion {
        right.complete(STATUS_IO_TIMEOUT, IO_NAMED_PIPE_INCREMENT);
    }
    drop(owner);
}

pub unsafe extern "system" fn NpInitializeWaitQueue(WaitQueue: PNP_WAIT_QUEUE) {
    NP_WAIT_QUEUE::initialize(WaitQueue);
}

unsafe fn NpEqualUnicodeString(
    String1: *const UNICODE_STRING,
    String2: *const UNICODE_STRING,
) -> BOOLEAN {
    let EqualLength: SIZE_T;

    if (*String1).Length != (*String2).Length {
        return FALSE;
    }

    EqualLength = RtlCompareMemory(
        (*String1).Buffer as *const _,
        (*String2).Buffer as *const _,
        (*String1).Length as _,
    );
    (EqualLength == (*String1).Length as _) as BOOLEAN
}

pub unsafe extern "system" fn NpCancelWaiter(
    WaitQueue: PNP_WAIT_QUEUE,
    PipePath: *mut UNICODE_STRING,
    Status: NTSTATUS,
    List: *mut LIST_ENTRY,
) -> NTSTATUS {
    let mut PipePathUpper: UNICODE_STRING = core::mem::zeroed();
    let Buffer: *mut u16;
    Buffer = ExAllocatePoolWithTag(NonPagedPool, (*PipePath).Length as _, NPFS_WAIT_BLOCK_TAG)
        as *mut u16;
    if Buffer.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlInitEmptyUnicodeString(addr_of_mut!(PipePathUpper), Buffer, (*PipePath).Length);
    RtlUpcaseUnicodeString(addr_of_mut!(PipePathUpper), PipePath as *const _, FALSE);

    // The stack outlives the spin scope. No release or pool free in the
    // scan, even if several matching timers were cancelled successfully.
    let mut retired = Retired::<NP_WAIT_QUEUE_ENTRY, WaitFile>::new(retired_link);
    with_token::<AtMostDispatch, _>(|mut token| {
        NP_WAIT_QUEUE::with(WaitQueue, &mut token, |locked| {
            locked.extract_if(
                |entry, buffer| {
                    if (*entry).AliasName.Length != 0 {
                        return NpEqualUnicodeString(
                            &raw const (*entry).AliasName,
                            &raw const PipePathUpper,
                        ) != FALSE;
                    }
                    // NpWaitForNamedPipe checked the buffered request length.
                    // The flexible array has no leading path separator.
                    let wait = buffer as PFILE_PIPE_WAIT_FOR_BUFFER;
                    let len = (*wait).NameLength as USHORT;
                    let name = UNICODE_STRING {
                        Buffer: (&raw mut (*wait).Name).cast(),
                        Length: len,
                        MaximumLength: len,
                    };
                    let Some(length) = PipePathUpper.Length.checked_sub(2) else {
                        return false;
                    };
                    let pipe = UNICODE_STRING {
                        Buffer: PipePathUpper.Buffer.add(1),
                        Length: length,
                        MaximumLength: length,
                    };
                    NpEqualUnicodeString(&name, &pipe) != FALSE
                },
                |entry, completion| {
                    if let Some(owner) = cancel_timer(entry) {
                        retired.push(owner);
                    }
                    if let Some(right) = completion {
                        right.defer(List, Status);
                    }
                },
            );
        });
    });
    ExFreePoolWithTag(Buffer as PVOID, NPFS_WAIT_BLOCK_TAG);
    drop(retired);
    STATUS_SUCCESS
}

pub unsafe extern "system" fn NpAddWaiter(
    WaitQueue: PNP_WAIT_QUEUE,
    WaitTime: LARGE_INTEGER,
    Irp: PIRP,
    AliasName: *mut UNICODE_STRING,
) -> NTSTATUS {
    let IoStack: PIO_STACK_LOCATION;
    let WaitEntry: PNP_WAIT_QUEUE_ENTRY;
    let WaitBuffer: PFILE_PIPE_WAIT_FOR_BUFFER;
    let DueTime: LARGE_INTEGER;
    let mut i: ULONG;

    IoStack = IoGetCurrentIrpStackLocation(Irp);

    let pool = TaggedPool {
        kind: (NonPagedPool | POOL_QUOTA_FAIL_INSTEAD_OF_RAISE) as u32,
        tag: NPFS_WRITE_BLOCK_TAG,
        allocate: allocate_wait,
        free: ExFreePoolWithTag,
    };
    let file = (*IoStack).FileObject;
    ObReferenceObject(file.cast());
    let Some(owner) = Waiter::new(&pool, WaitFile(file)) else {
        return STATUS_INSUFFICIENT_RESOURCES;
    };
    WaitEntry = owner.header();

    KeInitializeDpc(
        addr_of_mut!((*WaitEntry).Dpc),
        transmute::<DpcFn, PKDEFERRED_ROUTINE>(NpTimerDispatch),
        WaitEntry as PVOID,
    );
    KeInitializeTimer(addr_of_mut!((*WaitEntry).Timer));

    if !AliasName.is_null() {
        (*WaitEntry).AliasName = *AliasName;
    } else {
        (*WaitEntry).AliasName.Length = 0;
        (*WaitEntry).AliasName.Buffer = null_mut();
    }

    (*WaitEntry).WaitQueue = WaitQueue;

    WaitBuffer = (*Irp).AssociatedIrp.SystemBuffer as PFILE_PIPE_WAIT_FOR_BUFFER;
    if (*WaitBuffer).TimeoutSpecified != FALSE {
        DueTime = (*WaitBuffer).Timeout;
    } else {
        DueTime = WaitTime;
    }

    i = 0;
    // (*WaitBuffer).Name is a [WCHAR; 1] flexible-array member; the real buffer extends past
    // it in the allocation. Use raw pointer arithmetic to avoid a Rust bounds-check panic.
    let NamePtr = (&raw mut (*WaitBuffer).Name).cast::<u16>();
    while i < (*WaitBuffer).NameLength / core::mem::size_of::<u16>() as ULONG {
        let p = NamePtr.add(i as usize);
        *p = RtlUpcaseUnicodeChar(*p);
        i += 1;
    }

    (*WaitEntry).FileObject = file;
    let cancel = transmute::<CancelFn, PDRIVER_CANCEL>(NpCancelWaitQueueIrp);
    // Keep the owner outside the lock on refusal. On success the callback
    // owns the packet before the lock can admit cancellation or expiry.
    let result = with_token::<AtMostDispatch, _>(|mut token| {
        NP_WAIT_QUEUE::with(WaitQueue, &mut token, |locked| {
            if let Err(status) = locked.enqueue(Irp, WaitEntry, cancel) {
                return Err((status, owner));
            }
            owner.publish(|p| {
                KeSetTimer(&raw mut (*p).Timer, DueTime, &raw mut (*p).Dpc);
            });
            Ok(())
        })
    });
    match result {
        Ok(()) => STATUS_PENDING,
        Err((status, owner)) => {
            drop(owner);
            status
        }
    }
}

/* EOF */
