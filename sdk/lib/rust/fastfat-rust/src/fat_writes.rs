//! FAT writes under way: which sectors a write takes off the list of dirty ones, and how a flush
//! waits for the writes that began before it.
//!
//! No file of the C. There a write takes its sectors off `DirtyFatMcb` when it is done, and the
//! note of an entry that changed meanwhile goes with them; the page's next write finds nothing to
//! do. Here they leave the list first. A flush that finds nothing on it therefore still has to
//! wait for the writes that took something, and to hear of it if one of them failed.
//!
//! Only a flush waits. A write never does: the memory manager may need it to get pages. Between
//! `begin` and `finish` it takes no resource either, so a flush may wait whatever it holds, the
//! volume included.

use crate::fsctrl::{FatAddMcbEntry, FatLookupMcbEntry, FatRemoveMcbEntry};
use crate::types::VCB;
use ntkrnl_sys::ddk::{
    ExAcquireFastMutex, ExReleaseFastMutex, KeInitializeEvent, KeSetEvent, KeWaitForSingleObject,
    _EVENT_TYPE_NotificationEvent, _KWAIT_REASON_Executive, FAST_MUTEX, KEVENT, NTSTATUS,
};
use ntkrnl_sys::inline::ex::ExInitializeFastMutex;

/// Guards the two lists and the step from `DirtyFatMcb` to a write. Never held over I/O.
static mut LOCK: FAST_MUTEX = unsafe { core::mem::zeroed() };
static mut WRITES: *mut FatWrite = core::ptr::null_mut();
static mut WAITS: *mut FatWait = core::ptr::null_mut();

/// A FAT write between `begin` and `finish`, on the stack of its thread.
pub(crate) struct FatWrite {
    next: *mut FatWrite,
    vcb: *mut VCB,
    /// In the order they began.
    number: u64,
    pub start: u32,
    pub length: u32,
}

impl FatWrite {
    pub const fn new() -> Self {
        Self {
            next: core::ptr::null_mut(),
            vcb: core::ptr::null_mut(),
            number: 0,
            start: 0,
            length: 0,
        }
    }
}

/// A flush waiting for writes, on the stack of its thread.
struct FatWait {
    next: *mut FatWait,
    vcb: *mut VCB,
    /// Writes with a smaller number had begun before the wait.
    before: u64,
    pending: u32,
    /// The first failure of one of them.
    status: NTSTATUS,
    done: KEVENT,
}

static mut NEXT_NUMBER: u64 = 0;

/// Called once, by DriverEntry.
pub(crate) unsafe fn initialize() {
    ExInitializeFastMutex(&raw mut LOCK);
}

unsafe fn locked(f: impl FnOnce()) {
    ExAcquireFastMutex(&raw mut LOCK);
    crate::seh::try_finally(&mut (), |_| f(), |_, _| ExReleaseFastMutex(&raw mut LOCK));
}

/// Takes the dirty FAT sectors in `start..start + count` off the list. `write` then holds the
/// range from the first to the last of them and is under way until `finish`. False, and nothing
/// to finish, if no sector there is dirty.
pub(crate) unsafe fn begin(write: *mut FatWrite, vcb: *mut VCB, start: u32, count: u32) -> bool {
    let end = start + count;
    let mut found = false;
    let p_found = &raw mut found;
    locked(|| {
        let mut first = None;
        let mut last_end = start;
        let mut at = start;
        while at < end {
            let mut lbo = 0;
            let mut run = 0;
            // No run holds `at`: nothing is dirty from here on.
            if FatLookupMcbEntry(
                vcb,
                &raw mut (*vcb).DirtyFatMcb,
                at,
                &mut lbo,
                &mut run,
                core::ptr::null_mut(),
            ) == 0
                || run == 0
            {
                break;
            }
            let run_end = at.saturating_add(run).min(end);
            // A hole has the Lbo 0, which no FAT sector has: that is the boot sector.
            if lbo != 0 {
                first = first.or(Some(at));
                last_end = run_end;
            }
            at = run_end;
        }
        if let Some(first) = first {
            // This can raise; the write is on the list of writes only after it.
            FatRemoveMcbEntry(vcb, &raw mut (*vcb).DirtyFatMcb, first, last_end - first);
            *write = FatWrite {
                next: WRITES,
                vcb,
                number: NEXT_NUMBER,
                start: first,
                length: last_end - first,
            };
            NEXT_NUMBER += 1;
            WRITES = write;
            *p_found = true;
        }
    });
    found
}

/// The write is over. If it failed, its sectors are dirty as before, and the flushes that wait
/// for it hear of it.
pub(crate) unsafe fn finish(write: *mut FatWrite, status: NTSTATUS) {
    let vcb = (*write).vcb;
    if status < 0 {
        // A raise for want of memory must not keep the write under way for ever. The note is lost
        // then; the error itself still goes to the writer and to the flushes.
        let _ = crate::seh::try_except(
            &mut (),
            |_| {
                FatAddMcbEntry(
                    vcb,
                    &raw mut (*vcb).DirtyFatMcb,
                    (*write).start,
                    (*write).start as i64,
                    (*write).length,
                );
            },
            |_, _| crate::seh::EXCEPTION_EXECUTE_HANDLER,
        );
    }
    locked(|| {
        let mut link = &raw mut WRITES;
        while *link != write {
            link = &raw mut (**link).next;
        }
        *link = (*write).next;

        let mut wait = WAITS;
        while !wait.is_null() {
            // The waiter's stack stays until it has taken itself off the list, under the lock.
            let next = (*wait).next;
            if (*wait).vcb == vcb && (*write).number < (*wait).before {
                if status < 0 && (*wait).status >= 0 {
                    (*wait).status = status;
                }
                (*wait).pending -= 1;
                if (*wait).pending == 0 {
                    KeSetEvent(&raw mut (*wait).done, 0, 0);
                }
            }
            wait = next;
        }
    });
}

/// Waits until the FAT writes of this volume that are under way now are over, and returns the
/// first failure among them. Later writes don't count, so it ends however many follow.
pub(crate) unsafe fn wait_for_earlier(vcb: *mut VCB) -> NTSTATUS {
    let mut wait: FatWait = core::mem::zeroed();
    let p = &raw mut wait;
    locked(|| {
        let mut write = WRITES;
        while !write.is_null() {
            if (*write).vcb == vcb {
                (*p).pending += 1;
            }
            write = (*write).next;
        }
        if (*p).pending != 0 {
            (*p).vcb = vcb;
            (*p).before = NEXT_NUMBER;
            KeInitializeEvent(&raw mut (*p).done, _EVENT_TYPE_NotificationEvent, 0);
            (*p).next = WAITS;
            WAITS = p;
        }
    });
    if (*p).vcb.is_null() {
        return 0;
    }
    KeWaitForSingleObject(
        (&raw mut (*p).done).cast(),
        _KWAIT_REASON_Executive,
        0,
        0,
        core::ptr::null_mut(),
    );
    locked(|| {
        let mut link = &raw mut WAITS;
        while *link != p {
            link = &raw mut (**link).next;
        }
        *link = (*p).next;
    });
    (*p).status
}
