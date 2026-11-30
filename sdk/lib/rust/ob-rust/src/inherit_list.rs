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
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ex::{ExAllocatePoolWithTag, ExFreePoolWithTag};
use ntkrnl_sys::ke::{KeAcquireSpinLock, KeReleaseSpinLock, KSPIN_LOCK};
use ntkrnl_sys::mm::PagedPool;
use ntkrnl_sys::ddk::{
    ExMapHandleToPointer, ExUnlockHandleTableEntry, KeEnterCriticalRegion, KeLeaveCriticalRegion,
    KPROCESSOR_MODE, HANDLE, PEPROCESS, PETHREAD, PHANDLE_TABLE_ENTRY,
};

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

#[derive(Clone, Copy)]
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
const EMPTY: Slot = Slot {
    thread: core::ptr::null_mut(),
    process: core::ptr::null_mut(),
    entries: core::ptr::null_mut(),
    count: 0,
    active: false,
};

static mut LOCK: KSPIN_LOCK = 0;
static mut TABLE: [Slot; INHERIT_LIST_SLOTS] = [EMPTY; INHERIT_LIST_SLOTS];

unsafe fn take_slot(thread: PETHREAD) -> Option<Slot> {
    let mut irql = 0;
    KeAcquireSpinLock(core::ptr::addr_of_mut!(LOCK), &mut irql);
    let table = &mut *core::ptr::addr_of_mut!(TABLE);
    let found = table.iter_mut().find(|s| s.thread == thread).map(|s| core::mem::replace(s, EMPTY));
    KeReleaseSpinLock(core::ptr::addr_of_mut!(LOCK), irql);
    found
}

unsafe fn free_slot(slot: Slot) {
    if !slot.entries.is_null() {
        ExFreePoolWithTag(slot.entries as PVOID, TAG_OB_INHERIT_LIST);
    }
    if !slot.process.is_null() {
        ObDereferenceObject(slot.process as PVOID);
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
        let inheritable = (*entry).__bindgen_anon_1.ObAttributes as usize & OBJ_INHERIT as usize != 0;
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
    let thread = PsGetCurrentThread();
    if let Some(old) = take_slot(thread) {
        free_slot(old);
    }
    let length = length as usize;
    if length == 0 {
        return STATUS_SUCCESS;
    }
    let width = core::mem::size_of::<HANDLE>();
    if length % width != 0 || length / width < 2 || length / width - 1 > INHERIT_LIST_MAX_HANDLES {
        return STATUS_INVALID_PARAMETER;
    }
    let captured = ExAllocatePoolWithTag(PagedPool, length, TAG_OB_INHERIT_LIST) as *mut HANDLE;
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

    let mut irql = 0;
    KeAcquireSpinLock(core::ptr::addr_of_mut!(LOCK), &mut irql);
    let table = &mut *core::ptr::addr_of_mut!(TABLE);
    let free = table.iter_mut().find(|s| s.thread.is_null());
    let status = match free {
        Some(s) => {
            *s = Slot { thread, process, entries, count, active: false };
            STATUS_SUCCESS
        }
        None => STATUS_INSUFFICIENT_RESOURCES,
    };
    KeReleaseSpinLock(core::ptr::addr_of_mut!(LOCK), irql);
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
    let mut irql = 0;
    KeAcquireSpinLock(core::ptr::addr_of_mut!(LOCK), &mut irql);
    let table = &mut *core::ptr::addr_of_mut!(TABLE);
    let staged = match table
        .iter_mut()
        .find(|s| s.thread == thread && s.process as usize == parent as usize)
    {
        Some(s) => {
            s.active = true;
            true
        }
        None => false,
    };
    KeReleaseSpinLock(core::ptr::addr_of_mut!(LOCK), irql);
    staged
}

/// ObInitProcess, after the inheritance `begin` filtered: discard the list, which applies to
/// one process creation.
pub(crate) unsafe fn end() {
    if let Some(old) = take_slot(PsGetCurrentThread()) {
        free_slot(old);
    }
}

/// ObpDuplicateHandleCallback: `None` when no list is filtering this thread's inheritance,
/// otherwise whether the parent's `entry` is on the list.
pub(crate) unsafe fn allows(entry: PHANDLE_TABLE_ENTRY) -> Option<bool> {
    let thread = PsGetCurrentThread();
    let mut irql = 0;
    KeAcquireSpinLock(core::ptr::addr_of_mut!(LOCK), &mut irql);
    let table = &*core::ptr::addr_of!(TABLE);
    let verdict = table
        .iter()
        .find(|s| s.thread == thread && s.active)
        .map(|s| (0..s.count).any(|i| *s.entries.add(i) == entry));
    KeReleaseSpinLock(core::ptr::addr_of_mut!(LOCK), irql);
    verdict
}
