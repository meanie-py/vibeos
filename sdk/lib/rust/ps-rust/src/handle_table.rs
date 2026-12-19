//! NtQueryInformationProcess(ProcessHandleTable): the values of every handle open in a
//! process, as a ULONG array.
//!
//! Not in the C: ReactOS's info-class table stops before class 58, which Windows added in
//! 8.1. Chrome's sandbox needs it. Before a sandboxed child drops its token,
//! `HandleCloserAgent::CloseHandles` lists its own handles this way, then closes the ones its
//! policy names. When the query fails, the child terminates itself with
//! SBOX_FATAL_CLOSEHANDLES (7010), leaving no crash report and no log line. Every renderer
//! died like that (sandbox step 13).
//!
//! Windows' contract: the access needed is PROCESS_QUERY_INFORMATION; ReturnLength is the
//! byte size of the whole list; a buffer too small for it gets STATUS_INFO_LENGTH_MISMATCH,
//! with that size still reported.

use ntkrnl_sys::base::{STATUS_INSUFFICIENT_RESOURCES, STATUS_SUCCESS};
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::mm::PagedPool;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::probe::*;

extern "C" {
    static PsProcessType: POBJECT_TYPE;
}

pub const PROCESS_HANDLE_TABLE_CLASS: u32 = 58; // ProcessHandleTable

const TAG_HANDLE_LIST: ULONG = u32::from_le_bytes(*b"PsHt");
/// The pool copy is the caller's buffer size, capped here. A process with more than a million
/// handles open gets STATUS_INSUFFICIENT_RESOURCES rather than an unbounded allocation.
const MAX_ENTRIES: usize = 1 << 20;

struct Collect {
    entries: *mut ULONG,
    capacity: usize,
    count: usize,
}

unsafe extern "system" fn collect(_entry: PHANDLE_TABLE_ENTRY, handle: HANDLE, context: PVOID) -> BOOLEAN {
    let c = &mut *(context as *mut Collect);
    if c.count < c.capacity {
        *c.entries.add(c.count) = handle as usize as ULONG;
    }
    c.count += 1;
    0 // keep enumerating
}

pub unsafe fn query_process_handle_table(
    handle: HANDLE,
    buffer: PVOID,
    length: ULONG,
    ret: PULONG,
    mode: KPROCESSOR_MODE,
) -> NTSTATUS {
    let mut process: PVOID = core::ptr::null_mut();
    let status = ObReferenceObjectByHandle(handle, PROCESS_QUERY_INFORMATION, PsProcessType, mode, &mut process,
                                           core::ptr::null_mut());
    if status < 0 {
        return status;
    }

    // SAFETY: the successful handle lookup transferred one reference.
    let Some(process) = crate::HANDLE_REFS.adopt(process) else {
        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
    };
    let capacity = (length as usize / core::mem::size_of::<ULONG>()).min(MAX_ENTRIES);
    let entries = if capacity == 0 {
        core::ptr::null_mut()
    } else {
        ExAllocatePoolWithTag(PagedPool, (capacity * core::mem::size_of::<ULONG>()) as SIZE_T, TAG_HANDLE_LIST) as *mut ULONG
    };
    if capacity != 0 && entries.is_null() {
        drop(process);
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    let mut c = Collect { entries, capacity, count: 0 };
    let table = ObReferenceProcessHandleTable(process.as_ptr() as PEPROCESS);
    let mut status = if table.is_null() {
        STATUS_PROCESS_IS_TERMINATING
    } else {
        ExEnumHandleTable(table, Some(collect), &mut c as *mut Collect as PVOID, core::ptr::null_mut());
        ObDereferenceProcessHandleTable(process.as_ptr() as PEPROCESS);
        STATUS_SUCCESS
    };
    drop(process);

    let needed = c.count * core::mem::size_of::<ULONG>();
    if status >= 0 {
        if c.count > capacity {
            status = if capacity == MAX_ENTRIES { STATUS_INSUFFICIENT_RESOURCES } else { STATUS_INFO_LENGTH_MISMATCH };
        } else if let Err(s) = safe_copy_to_user(buffer, entries as *const core::ffi::c_void, needed,
                                                 core::mem::align_of::<ULONG>(), mode) {
            status = s;
        }
    }
    if !entries.is_null() {
        ExFreePoolWithTag(entries as PVOID, TAG_HANDLE_LIST);
    }
    if (status >= 0 || status == STATUS_INFO_LENGTH_MISMATCH) && !ret.is_null() {
        if let Err(s) = probe_write_user::<ULONG>(ret, needed as ULONG, mode) {
            return s;
        }
    }
    status
}
