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

use crate::ddk_shims::FsRtlAddLargeMcbEntry;
use crate::externs::{DbgPrint, FatBytesPerFat, FatReservedBytes};
use crate::fsctrl::{FatAddMcbEntry, FatLookupMcbEntry, FatRemoveMcbEntry};
use crate::types::VCB;
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering::SeqCst};
use ntkrnl_sys::base::STATUS_INSUFFICIENT_RESOURCES;
use ntkrnl_sys::ddk::CcSetDirtyPinnedData;
use ntkrnl_sys::ddk::{
    ExAcquireFastMutex, ExReleaseFastMutex, KeInitializeEvent, KeSetEvent, KeWaitForSingleObject,
    _EVENT_TYPE_NotificationEvent, _KWAIT_REASON_Executive, FAST_MUTEX, KEVENT, NTSTATUS,
};
use ntkrnl_sys::inline::ex::ExInitializeFastMutex;

/// Guards the two lists and the step from `DirtyFatMcb` to a write. Never held over I/O.
static mut LOCK: FAST_MUTEX = unsafe { core::mem::zeroed() };
static mut WRITES: *mut FatWrite = core::ptr::null_mut();
static mut WAITS: *mut FatWait = core::ptr::null_mut();
/// There was no memory to put a sector on some volume's list. From then until the next start a
/// write of a FAT page writes all of its FAT sectors, on every volume: slower, but nothing is
/// missed, and remembering it takes no memory.
static LIST_INCOMPLETE: AtomicBool = AtomicBool::new(false);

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

/// The FAT sectors that hold the bytes `first..=last` of the volume file have been changed. `bcbs`
/// are their pages, still pinned, up to the first null.
///
/// The callers put the sectors on the list and mark the pages dirty before they change them, as
/// the C does. A write that began in between carried the old contents and took both marks along.
pub(crate) unsafe fn changed(vcb: *mut VCB, first: u32, last: u32, bcbs: &[[*mut c_void; 2]]) {
    let sector = 1u32 << (*vcb).AllocationSupport.LogOfBytesPerSector;
    let start = first & !(sector - 1);
    let length = (last & !(sector - 1)) + sector - start;
    // On this list it doesn't raise (add_to_list): a change that is made can't be taken back.
    FatAddMcbEntry(
        vcb,
        &raw mut (*vcb).DirtyFatMcb,
        start,
        start.into(),
        length,
    );
    // The list first: a write of a dirty page that finds nothing on it cleans the page.
    for bcb in bcbs.iter().map(|b| b[0]).take_while(|b| !b.is_null()) {
        CcSetDirtyPinnedData(bcb, core::ptr::null_mut());
    }
}

/// Which of the `count` (up to 128) sectors from the byte `start` on wait to be written or are being written, a
/// bit each. Only these may differ from the medium. All of them if that isn't known.
pub(crate) unsafe fn unwritten(vcb: *mut VCB, start: u32, count: u32) -> u128 {
    let sector = 1u32 << (*vcb).AllocationSupport.LogOfBytesPerSector;
    let mut result = 0;
    let p_result = &raw mut result;
    locked(|| {
        if LIST_INCOMPLETE.load(SeqCst) {
            *p_result = u128::MAX;
            return;
        }
        for i in 0..count {
            let at = start + i * sector;
            let mut write = WRITES;
            while !write.is_null()
                && ((*write).vcb != vcb
                    || at < (*write).start
                    || at - (*write).start >= (*write).length)
            {
                write = (*write).next;
            }
            if !write.is_null() || listed(vcb, at, sector) {
                *p_result |= 1 << i;
            }
        }
    });
    result
}

/// The list is about to be emptied although pages that it names may still be in memory, changed.
pub(crate) fn list_lost() {
    LIST_INCOMPLETE.store(true, SeqCst);
    unsafe {
        DbgPrint(c"[FASTFAT] changed FAT pages have stayed in memory; whole FAT pages are written from now on\n".as_ptr());
    }
}

fn list_incomplete() {
    if !LIST_INCOMPLETE.swap(true, SeqCst) {
        unsafe {
            DbgPrint(c"[FASTFAT] no memory to note a changed FAT sector; whole FAT pages are written from now on\n".as_ptr());
        }
    }
}

/// Changes the list, and does without it if there is no memory for that.
unsafe fn change_list(change: impl FnOnce()) {
    if crate::seh::try_except(
        &mut (),
        |_| change(),
        |_, pointers| {
            if crate::seh::exception_code(pointers) as i32 == STATUS_INSUFFICIENT_RESOURCES {
                crate::seh::EXCEPTION_EXECUTE_HANDLER
            } else {
                crate::seh::EXCEPTION_CONTINUE_SEARCH
            }
        },
    )
    .is_err()
    {
        list_incomplete();
    }
}

/// Whether all of `start..start + length` is on the list.
unsafe fn listed(vcb: *mut VCB, start: u32, length: u32) -> bool {
    let mut lbo = 0;
    let mut run = 0;
    let list = &raw mut (*vcb).DirtyFatMcb;
    FatLookupMcbEntry(vcb, list, start, &mut lbo, &mut run, core::ptr::null_mut()) != 0
        && lbo != 0
        && run >= length
}

/// `FsRtlAddLargeMcbEntry` on the list, for FatAddMcbEntry. Without memory it raises, or in other
/// kernels reports success and has lost the neighbours it wanted to join with the entry. So look, and
/// under the lock, or a write could take the sectors before the look.
///
/// It is no failure for the caller, which may be backing out of a change: every sector counts as
/// dirty then.
pub(crate) unsafe fn add_to_list(vcb: *mut VCB, sector: u32, count: u32) -> u8 {
    let mut result = 1;
    let p_result = &raw mut result;
    let shift = (*vcb).AllocationSupport.LogOfBytesPerSector;
    locked(|| {
        change_list(|| {
            *p_result = FsRtlAddLargeMcbEntry(
                &raw mut (*vcb).DirtyFatMcb,
                sector.into(),
                sector.into(),
                count.into(),
            );
        });
        if !listed(vcb, sector << shift, count << shift) {
            list_incomplete();
        }
    });
    result
}

/// Under the lock.
unsafe fn under_way(write: *mut FatWrite, vcb: *mut VCB, start: u32, end: u32) {
    *write = FatWrite {
        next: WRITES,
        vcb,
        number: NEXT_NUMBER,
        start,
        length: end - start,
    };
    NEXT_NUMBER += 1;
    WRITES = write;
}

/// Takes the dirty FAT sectors in `start..start + count` off the list. `write` then holds the
/// range from the first to the last of them and is under way until `finish`. False, and nothing
/// to finish, if no sector there is dirty.
pub(crate) unsafe fn begin(write: *mut FatWrite, vcb: *mut VCB, start: u32, count: u32) -> bool {
    let end = start + count;
    let mut found = false;
    let p_found = &raw mut found;
    locked(|| {
        if LIST_INCOMPLETE.load(SeqCst) {
            // Not what lies before or behind the FAT: the write goes to each copy of the FAT.
            let fat = FatReservedBytes((&raw const (*vcb).Bpb).cast());
            let fat_end = fat + FatBytesPerFat((&raw const (*vcb).Bpb).cast());
            let (first, last_end) = (start.max(fat), end.min(fat_end));
            if first < last_end {
                under_way(write, vcb, first, last_end);
                *p_found = true;
            }
            return;
        }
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
            // A run that goes on behind the range is split, and its rest needs memory. Without it the
            // sectors stay on the list, and whole FAT pages are written from then on.
            let sector = 1u32 << (*vcb).AllocationSupport.LogOfBytesPerSector;
            let goes_on = listed(vcb, last_end, sector);
            change_list(|| {
                FatRemoveMcbEntry(vcb, &raw mut (*vcb).DirtyFatMcb, first, last_end - first)
            });
            if goes_on && !listed(vcb, last_end, sector) {
                list_incomplete();
            }
            under_way(write, vcb, first, last_end);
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
        let (start, length) = ((*write).start, (*write).length);
        FatAddMcbEntry(
            vcb,
            &raw mut (*vcb).DirtyFatMcb,
            start,
            start.into(),
            length,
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
