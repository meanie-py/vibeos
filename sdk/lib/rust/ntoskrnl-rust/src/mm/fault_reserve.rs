//! Free pages for faults that must not fail.
//!
//! A program whose fault finds no free page ends, and its pages come free. That is no answer
//! for kernel code that touches a program's memory (win32k draws from a program's bitmap
//! without an exception handler) or for a critical process (csrss, winlogon): the system
//! stops with them. Such a fault takes a page from the reserve here, and waits only when the
//! reserve is empty.
//!
//! The reserve matters because the thread may hold win32k's global lock. The threads of an
//! exiting window program need that lock before the process gives its memory back, so a
//! thread that waits with it blocks them. The balancer, and programs without a window, free
//! pages without it.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use ntkrnl_sys::base::*;
use ntkrnl_sys::ddk::{
    KeAreAllApcsDisabled, KeDelayExecutionThread, KPROCESSOR_MODE, _EPROCESS, _EXCEPTION_RECORD,
};
use ntkrnl_sys::inline::ke::KeQueryInterruptTime;
use ntkrnl_sys::mm::*;
use ntkrnl_sys::ps::PsGetCurrentProcess;

use crate::mm::balance::MmRebalanceMemoryConsumers;
use crate::mm::freelist::MmAvailablePages;
use crate::ARM3::mminit::{MmLowMemoryThreshold, MmPlentyFreePages};
use crate::ARM3::pfnlist::{MiInsertPageInFreeList, MiRemoveAnyPage};

const RESERVE: usize = 64;
/// How long a fault waits for a free page once the reserve is empty: 30 seconds, in 100 ns
/// units.
const WAIT: i64 = 30 * 10_000_000;

const STATUS_NO_MEMORY: NTSTATUS = 0xC000_0017_u32 as NTSTATUS;
const STATUS_IN_PAGE_ERROR: NTSTATUS = 0xC000_0006_u32 as NTSTATUS;

/// The pages set aside, taken off the free lists. Guarded by the PFN lock.
static mut PAGES: [PFN_NUMBER; RESERVE] = [0; RESERVE];
static mut HELD: usize = 0;

/// Vital faults that found no free page, and the longest one of them waited, in 100 ns units.
static FAULTS: AtomicU32 = AtomicU32::new(0);
static LONGEST: AtomicU64 = AtomicU64::new(0);

/// Counts a vital fault that got its page. Prints at the 1st, 2nd, 4th, 8th ... and at each
/// new longest wait of a tenth of a second or more.
fn note(waited: u64) {
    let faults = FAULTS.fetch_add(1, Ordering::Relaxed) + 1;
    let before = LONGEST.fetch_max(waited, Ordering::Relaxed);
    if faults.is_power_of_two() || (waited > before && waited >= 1_000_000) {
        crate::dbg_print!(
            b"[MM] vital faults without a free page: %u, this one waited %u ms, the longest %u ms\n\0",
            faults,
            (waited / 10_000) as u32,
            (waited.max(before) / 10_000) as u32,
        );
    }
}

/// Fills the reserve while there is plenty free. The balancer calls this on every pass.
pub unsafe fn refill() {
    let old_irql = MiAcquirePfnLock();
    let floor = core::cmp::max(MmLowMemoryThreshold, MmPlentyFreePages) + RESERVE;
    while HELD < RESERVE && MmAvailablePages > floor {
        let page = MiRemoveAnyPage(MI_GET_NEXT_COLOR());
        if page == 0 {
            break;
        }
        PAGES[HELD] = page;
        HELD += 1;
    }
    MiReleasePfnLock(old_irql);
}

/// Frees one page of the reserve. False if there is none.
unsafe fn release() -> bool {
    let old_irql = MiAcquirePfnLock();
    let any = HELD != 0;
    if any {
        HELD -= 1;
        MiInsertPageInFreeList(PAGES[HELD]);
    }
    MiReleasePfnLock(old_irql);
    any
}

/// Whether the system stops if this fault on a program's address fails.
pub unsafe fn is_vital(mode: KPROCESSOR_MODE) -> bool {
    let process = PsGetCurrentProcess() as *mut _EPROCESS;
    mode == 0
        || (*process)
            .__bindgen_anon_2
            .__bindgen_anon_1
            .BreakOnTermination()
            != 0
}

/// Finds a free page for a vital fault. True: retry the fault, which may lose the page to
/// another thread and come back here. The caller holds no working-set lock.
pub unsafe fn wait_for_page(address: PVOID, pc: ULONG_PTR) -> bool {
    if release() {
        note(0);
        return true;
    }
    // The memory manager's own locks are taken at raised IRQL or with all APCs disabled. A
    // thread with one of them does not wait: whoever frees pages may need it.
    if KeAreAllApcsDisabled() == 0 {
        // Two clock ticks: a relative wait under one tick has stalled amd64 for seconds.
        let tick = 2 * i64::from(crate::ke::clock::KeMaximumIncrement);
        let mut interval: LARGE_INTEGER = core::mem::zeroed();
        interval.QuadPart = -tick;
        let start = KeQueryInterruptTime();
        let mut left = WAIT;
        while left > 0 {
            MmRebalanceMemoryConsumers();
            KeDelayExecutionThread(0, 0, core::ptr::addr_of_mut!(interval).cast());
            if MmAvailablePages != 0 || release() {
                note(KeQueryInterruptTime() - start);
                return true;
            }
            left -= tick;
        }
    }
    crate::dbg_print!(
        b"[MM] no free page for a vital fault: address %p, code at %p\n\0",
        address,
        pc,
    );
    false
}

/// Stops the system for lack of memory if that is why this unhandled kernel exception was
/// raised, so that the bugcheck does not read like a fault in the code that touched the page.
pub unsafe fn bugcheck_if_no_page(record: *const _EXCEPTION_RECORD) {
    let r = &*record;
    if r.ExceptionCode == STATUS_IN_PAGE_ERROR
        && r.NumberParameters >= 3
        && r.ExceptionInformation[2] as u32 == STATUS_NO_MEMORY as u32
    {
        crate::ke::bug::KeBugCheckEx(
            ntkrnl_sys::bugcodes::KERNEL_DATA_INPAGE_ERROR,
            r.ExceptionAddress as ULONG_PTR,
            STATUS_NO_MEMORY as ULONG_PTR,
            PsGetCurrentProcess() as ULONG_PTR,
            r.ExceptionInformation[1] as ULONG_PTR,
        );
    }
}
