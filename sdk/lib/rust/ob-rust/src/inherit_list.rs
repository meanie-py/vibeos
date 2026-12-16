//! PROC_THREAD_ATTRIBUTE_HANDLE_LIST: inherit only the listed handles.
//!
//! vibeos addition; ReactOS has no equivalent. Windows carries the list in
//! NtCreateUserProcess's attribute list. kernel32 here creates processes with
//! NtCreateProcessEx, which has no slot for one, so kernel32 stages the list on the creating
//! thread first (`ObVibeStageInheritList`, reached through a private NtSetInformationThread
//! class) and clears it afterwards. The staged buffer is the parent the new process will
//! inherit from (NtCurrentProcess, or the PROC_THREAD_ATTRIBUTE_PARENT_PROCESS handle), then
//! the listed handles. While a list is staged, ObInitProcess inherits from that parent only
//! the handle-table entries it names.
//!
//! Windows 11 measures as follows (tools/payloads/hostapps/inhlist.win11.txt, ppid.win11.txt):
//! only listed handles reach the child; a non-inheritable, repeated or `bInheritHandles=FALSE`
//! list fails CreateProcess with ERROR_INVALID_PARAMETER; and with a PARENT_PROCESS the list
//! is read in the PARENT's handle table (one of its inheritable handles is accepted and is
//! all the child gets; a value valid only in the caller fails with 87). So the entries are
//! resolved and validated here, in the parent's table; kernel32 checks only bInheritHandles.
//!
//! Entries are matched by handle-table entry address rather than handle value, because
//! ExDupHandleTable's callback is given entries, not handles.
use kernel_safety::SpinLock;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{
    ExMapHandleToPointer, ExUnlockHandleTableEntry, KeEnterCriticalRegion, KeLeaveCriticalRegion,
    HANDLE, KPROCESSOR_MODE, PEPROCESS, PETHREAD, PHANDLE_TABLE_ENTRY,
};
use ntkrnl_sys::ex::{ExAllocatePoolWithTag, ExFreePoolWithTag};
use ntkrnl_sys::ke::KeGetCurrentIrql;
use ntkrnl_sys::mm::NonPagedPool;
use ntkrnl_sys::token::{with_token, Apc, Passive, RunToken, Waitable};

use ntkrnl_sys::ddk::ObReferenceObjectByHandle;
use ntkrnl_sys::macros::PsProcessType;
use ntkrnl_sys::ob::ObDereferenceObject;

extern "system" {
    fn PsGetCurrentThread() -> PETHREAD;
}

/// Windows caps nothing visible here; this bounds a kernel allocation from a user length.
const INHERIT_LIST_MAX_HANDLES: usize = 4096;
const INHERIT_LIST_SLOTS: usize = 16;
const TAG_OB_INHERIT_LIST: u32 = u32::from_le_bytes(*b"ObIL");
const INHERIT_LIST_PROCESS_CREATE_PROCESS: ULONG = 0x0080;

struct Slot {
    thread: PETHREAD,
    /// The parent the list was resolved in; referenced while staged.
    process: PEPROCESS,
    entries: *mut PHANDLE_TABLE_ENTRY,
    count: usize,
    /// Set by ObInitProcess for the duration of its ExDupHandleTable call, so that a staged
    /// list filters that one inheritance and nothing else the thread does.
    active: bool,
}
// SAFETY: a slot owns the nonpaged array and one process reference. The
// thread and entry addresses are only identity keys. No thread-local
// borrow travels with a slot and only its creator removes it under lock.
unsafe impl Send for Slot {}

type Slots = [Option<Slot>; INHERIT_LIST_SLOTS];
static TABLE: SpinLock<Slots> = SpinLock::new([const { None }; INHERIT_LIST_SLOTS]);

/// Called in thread context at IRQL <= APC_LEVEL. Staging captures a user
/// buffer and duplication can wait on handle entries. Neither is a DPC.
/// The callback may only inspect resident data and move slots. In
/// particular, release the process reference after the guard drops.
#[inline]
unsafe fn with_slots<R>(body: impl FnOnce(&mut Slots) -> R) -> R {
    #[inline]
    unsafe fn locked<L: Waitable, R>(
        mut token: RunToken<'_, L>,
        body: impl FnOnce(&mut Slots) -> R,
    ) -> R {
        // SAFETY: the static lock and its payload are resident. Every
        // operation uses the same Ke spin lock via the native token guard.
        TABLE.with(&mut token, RunToken::acquire, body)
    }

    // Mint only for this synchronous region, at the actual entry level.
    // The <= APC precondition belongs to the unsafe caller. Never hand
    // a waitable token to a DISPATCH_LEVEL caller, even in release builds.
    let level = KeGetCurrentIrql();
    if level == PASSIVE_LEVEL {
        with_token::<Passive, _>(|token| locked(token, body))
    } else {
        assert!(level == APC_LEVEL);
        with_token::<Apc, _>(|token| locked(token, body))
    }
}

/// Resolve `handles` in `process`'s table into `entries`, refusing what CreateProcess refuses:
/// a value that is not a handle there, a kernel handle, a non-inheritable handle, or one
/// listed twice.
unsafe fn resolve(
    process: PEPROCESS,
    handles: *const HANDLE,
    entries: *mut PHANDLE_TABLE_ENTRY,
    count: usize,
) -> NTSTATUS {
    let table = crate::obhandle::ObReferenceProcessHandleTable(process);
    if table.is_null() {
        return STATUS_PROCESS_IS_TERMINATING;
    }
    let mut status = STATUS_SUCCESS;
    KeEnterCriticalRegion();
    for i in 0..count {
        let handle = *handles.add(i);
        // Negative values are kernel handles and pseudo-handles: never a user list's entry.
        if (handle as isize) < 0 {
            status = STATUS_INVALID_PARAMETER;
            break;
        }
        let entry = ExMapHandleToPointer(table, handle);
        if entry.is_null() {
            status = STATUS_INVALID_PARAMETER;
            break;
        }
        let inheritable =
            (*entry).__bindgen_anon_1.ObAttributes as usize & OBJ_INHERIT as usize != 0;
        ExUnlockHandleTableEntry(table, entry);
        if !inheritable || (0..i).any(|j| *entries.add(j) == entry) {
            status = STATUS_INVALID_PARAMETER;
            break;
        }
        *entries.add(i) = entry;
    }
    KeLeaveCriticalRegion();
    crate::obhandle::ObDereferenceProcessHandleTable(process);
    status
}

/// Stage (or, with `length` 0, clear) the current thread's handle list. `buffer` is `length`
/// bytes in the caller's address space: the parent process handle, then the listed handles.
#[no_mangle]
pub unsafe extern "system" fn ObVibeStageInheritList(
    buffer: *const HANDLE,
    length: ULONG,
    mode: KPROCESSOR_MODE,
) -> NTSTATUS {
    end();
    let length = length as usize;
    if length == 0 {
        return STATUS_SUCCESS;
    }
    let width = core::mem::size_of::<HANDLE>();
    if length % width != 0 || length / width < 2 || length / width - 1 > INHERIT_LIST_MAX_HANDLES {
        return STATUS_INVALID_PARAMETER;
    }
    // This same allocation becomes the entry array. allows() reads it at
    // DISPATCH_LEVEL, so even a successfully captured paged buffer is wrong.
    let captured = ExAllocatePoolWithTag(NonPagedPool, length, TAG_OB_INHERIT_LIST) as *mut HANDLE;
    if captured.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }
    if let Err(status) = ntkrnl_sys::probe::safe_copy_from_user(
        captured as *mut core::ffi::c_void,
        buffer as *const core::ffi::c_void,
        length,
        width,
        mode,
    ) {
        ExFreePoolWithTag(captured as PVOID, TAG_OB_INHERIT_LIST);
        return status;
    }

    // The same access NtCreateProcessEx demands of its parent, so a list staged against a
    // handle the creation would refuse fails the same way (ERROR_ACCESS_DENIED).
    let mut process: PVOID = core::ptr::null_mut();
    let status = ObReferenceObjectByHandle(
        *captured,
        INHERIT_LIST_PROCESS_CREATE_PROCESS,
        PsProcessType,
        mode,
        &mut process as *mut PVOID,
        core::ptr::null_mut(),
    );
    if status < 0 {
        ExFreePoolWithTag(captured as PVOID, TAG_OB_INHERIT_LIST);
        return status;
    }
    let process = process as PEPROCESS;

    // Resolve in place, shifted down over the parent handle: a HANDLE and a
    // PHANDLE_TABLE_ENTRY are both pointer-sized, and entry i is written only after handle
    // i + 1 has been read.
    let count = length / width - 1;
    let entries = captured as *mut PHANDLE_TABLE_ENTRY;
    let status = resolve(process, captured.add(1), entries, count);
    if status < 0 {
        ObDereferenceObject(process as PVOID);
        ExFreePoolWithTag(captured as PVOID, TAG_OB_INHERIT_LIST);
        return status;
    }

    let thread = PsGetCurrentThread();
    let status = with_slots(|table| {
        let Some(free) = table.iter_mut().find(|s| s.is_none()) else {
            return STATUS_INSUFFICIENT_RESOURCES;
        };
        *free = Some(Slot {
            thread,
            process,
            entries,
            count,
            active: false,
        });
        STATUS_SUCCESS
    });
    if status != STATUS_SUCCESS {
        ObDereferenceObject(process as PVOID);
        ExFreePoolWithTag(captured as PVOID, TAG_OB_INHERIT_LIST);
    }
    status
}

/// ObInitProcess, before inheriting from `parent`: start filtering if this thread staged a
/// list resolved in `parent`'s table. Returns whether it did.
pub(crate) unsafe fn begin(parent: PEPROCESS) -> bool {
    let thread = PsGetCurrentThread();
    with_slots(|table| {
        let Some(slot) = table
            .iter_mut()
            .flatten()
            .find(|s| s.thread == thread && s.process == parent)
        else {
            return false;
        };
        slot.active = true;
        true
    })
}

/// Discard the current thread's list before restaging or after duplication.
/// Only fully initialized slots are published. Take ownership under the
/// lock, then release both resources after restoring the entry IRQL.
pub(crate) unsafe fn end() {
    let thread = PsGetCurrentThread();
    let old = with_slots(|table| {
        table
            .iter_mut()
            .find(|s| s.as_ref().is_some_and(|slot| slot.thread == thread))
            .and_then(Option::take)
    });
    if let Some(slot) = old {
        ExFreePoolWithTag(slot.entries as PVOID, TAG_OB_INHERIT_LIST);
        ObDereferenceObject(slot.process as PVOID);
    }
}

/// ObpDuplicateHandleCallback: `None` when no list is filtering this thread's inheritance,
/// otherwise whether the parent's `entry` is on the list.
pub(crate) unsafe fn allows(entry: PHANDLE_TABLE_ENTRY) -> Option<bool> {
    let thread = PsGetCurrentThread();
    with_slots(|table| {
        let slot = table
            .iter()
            .flatten()
            .find(|s| s.thread == thread && s.active)?;
        // SAFETY: resolve initialized count entries in one bounded, nonpaged
        // allocation. A published slot is immutable until removed under this
        // same lock. We compare addresses without dereferencing the entries.
        let entries = core::slice::from_raw_parts(slot.entries, slot.count);
        Some(entries.contains(&entry))
    })
}
