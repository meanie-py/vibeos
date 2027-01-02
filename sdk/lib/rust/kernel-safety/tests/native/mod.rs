//! Single-thread KE model. Compile the shipping token and guard against
//! these callbacks so the tests exercise the actual saved-IRQL/drop path.
#![allow(dead_code, non_snake_case, non_camel_case_types)]

// The imported modules follow ntkrnl-sys's unsafe-op lint policy.
#[allow(unsafe_op_in_unsafe_fn)]
#[path = "../../../ntkrnl-sys/src/guards.rs"]
pub(crate) mod guards;
#[allow(unsafe_op_in_unsafe_fn)]
#[path = "../../../ntkrnl-sys/src/token.rs"]
pub(crate) mod token;

pub(crate) mod ddk;
// The stand-ins that only compare lock identities have no unsafe operations.
// Keep the shipping module's unsafe blocks around the real native calls.
#[allow(unused_unsafe)]
#[path = "../../../ntkrnl-sys/src/locks.rs"]
pub(crate) mod locks;

pub(crate) mod base {
    pub type PVOID = *mut core::ffi::c_void;
    pub type KIRQL = u8;
    pub const APC_LEVEL: KIRQL = 1;
    pub const DISPATCH_LEVEL: KIRQL = 2;
}

pub(crate) mod ke {
    use super::base::*;
    use core::ptr;
    use core::sync::atomic::{AtomicPtr, AtomicU8, Ordering::Relaxed};

    pub use super::ddk::{KeAcquireGuardedMutex, KeReleaseGuardedMutex, PKGUARDED_MUTEX};
    pub type PKSPIN_LOCK = *mut usize;
    static HELD: AtomicPtr<usize> = AtomicPtr::new(ptr::null_mut());
    static IRQL: AtomicU8 = AtomicU8::new(0);
    static RELEASES: AtomicU8 = AtomicU8::new(0);

    #[cfg(not(kani))]
    extern crate std;
    #[cfg(not(kani))]
    std::thread_local! {
        static CURRENT: core::cell::Cell<KIRQL> = const { core::cell::Cell::new(0) };
    }
    #[cfg(kani)]
    static CURRENT: AtomicU8 = AtomicU8::new(0);
    pub fn set_level(level: KIRQL) {
        #[cfg(not(kani))]
        CURRENT.set(level);
        #[cfg(kani)]
        CURRENT.store(level, Relaxed);
    }
    pub fn KeGetCurrentIrql() -> KIRQL {
        #[cfg(not(kani))]
        return CURRENT.get();
        #[cfg(kani)]
        return CURRENT.load(Relaxed);
    }
    pub fn enter(level: KIRQL) {
        set_level(level);
        assert!(HELD.load(Relaxed).is_null());
        IRQL.store(level, Relaxed);
        RELEASES.store(0, Relaxed);
    }

    pub fn check(level: KIRQL, held: bool, releases: u8) {
        assert!(IRQL.load(Relaxed) == level);
        assert!(HELD.load(Relaxed).is_null() != held);
        assert!(RELEASES.load(Relaxed) == releases);
    }

    pub unsafe fn KeAcquireSpinLock(word: PKSPIN_LOCK, saved: *mut KIRQL) {
        let old = IRQL.swap(DISPATCH_LEVEL, Relaxed);
        assert!(old <= DISPATCH_LEVEL);
        assert!(HELD.swap(word, Relaxed).is_null());
        // SAFETY: the guard passes a writable saved level and the lock's
        // resident word. Only this sequential model accesses either.
        unsafe {
            assert!(*word == 0);
            set_level(DISPATCH_LEVEL);
            *word = 1;
            *saved = old;
        }
    }

    pub unsafe fn KeReleaseSpinLock(word: PKSPIN_LOCK, saved: KIRQL) {
        assert!(HELD.swap(ptr::null_mut(), Relaxed) == word);
        // SAFETY: the live guard kept this same word locked until now.
        unsafe {
            assert!(*word == 1);
            *word = 0;
        }
        assert!(IRQL.swap(saved, Relaxed) == DISPATCH_LEVEL);
        set_level(saved);
        RELEASES.fetch_add(1, Relaxed);
    }

    // cpu::pinned_prcb's unpinned path. The kernel stops there, so the model does too.
    pub fn KeBugCheckEx(code: u32, p1: usize, p2: usize, p3: usize, p4: usize) -> ! {
        panic!("bugcheck {code:#x} ({p1:#x}, {p2:#x}, {p3:#x}, {p4:#x})")
    }

    // These other guard paths have no host implementation. Linking a
    // test that uses one should fail until its contract is modeled.
    unsafe extern "system" {
        pub fn KeAcquireSpinLockAtDpcLevel(word: PKSPIN_LOCK);
        pub fn KeReleaseSpinLockFromDpcLevel(word: PKSPIN_LOCK);
    }
}

pub(crate) mod bugcodes {
    pub const IRQL_NOT_GREATER_OR_EQUAL: u32 = 0x9;
}

#[allow(unused_unsafe)]
#[path = "../../../ntkrnl-sys/src/cpu.rs"]
pub(crate) mod cpu;

pub(crate) mod inline {
    pub(crate) mod tier1 {
        pub use super::super::ddk::{
            irp_current_stack_location_slot, IoGetCurrentIrpStackLocation, IoMarkIrpPending,
            IoSetCancelRoutine, IoSkipCurrentIrpStackLocation,
        };
    }
    pub(crate) mod ke {
        pub use super::super::ddk::KeInitializeSpinLock;
        use super::super::ddk::_KPRCB;
        use core::ptr;
        use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, Ordering::Relaxed};

        static LOCAL: AtomicPtr<_KPRCB> = AtomicPtr::new(ptr::null_mut());
        static ENABLED: AtomicBool = AtomicBool::new(false);
        static PHASE: AtomicU8 = AtomicU8::new(0);

        pub fn KeSweepICache(address: *mut core::ffi::c_void, length: usize) {
            assert!(!address.is_null() && length == 4096);
            assert!(super::super::ddk::MAPPING.fetch_or(2, Relaxed) < 2);
        }
        pub fn start(local: *mut _KPRCB, enabled: bool) {
            assert!(LOCAL.swap(local, Relaxed).is_null());
            ENABLED.store(enabled, Relaxed);
            PHASE.store(0, Relaxed);
        }
        pub fn KeDisableInterrupts() -> u8 {
            assert!(PHASE.swap(1, Relaxed) == 0);
            u8::from(ENABLED.swap(false, Relaxed))
        }
        pub fn KeGetCurrentPrcb() -> *mut _KPRCB {
            assert!(PHASE.swap(2, Relaxed) == 1);
            assert!(!ENABLED.load(Relaxed));
            LOCAL.load(Relaxed)
        }
        pub fn KeRestoreInterrupts(saved: u8) {
            assert!(PHASE.swap(3, Relaxed) == 2);
            assert!(!ENABLED.swap(saved != 0, Relaxed));
        }
        pub fn check(enabled: bool) {
            assert!(PHASE.load(Relaxed) == 3);
            assert!(ENABLED.load(Relaxed) == enabled);
            LOCAL.store(ptr::null_mut(), Relaxed);
        }
    }
}

#[allow(unused_unsafe)]
#[path = "../../../ntkrnl-sys/src/dispatcher.rs"]
pub(crate) mod dispatcher;

#[allow(unused_unsafe)]
#[path = "../../../ntkrnl-sys/src/paging.rs"]
pub(crate) mod paging;

#[path = "../../../ntkrnl-sys/src/pte.rs"]
pub(crate) mod pte;

#[path = "../../../freeldr-rust/src/sector.rs"]
pub(crate) mod sector;
#[path = "../../../cport-rust/src/uart.rs"]
pub(crate) mod uart;
#[allow(unused_unsafe)]
#[path = "../../../ntkrnl-sys/src/user.rs"]
pub(crate) mod user;

pub(crate) mod probe {
    use core::{
        ffi::c_void,
        sync::atomic::{AtomicUsize, Ordering::Relaxed},
    };
    pub const STATUS_DATATYPE_MISALIGNMENT: i32 = 0x80000002u32 as i32;
    pub static COPY_LIMIT: AtomicUsize = AtomicUsize::new(usize::MAX);
    pub fn probe_user_buffer_write(
        p: *const c_void,
        n: usize,
        align: usize,
        mode: i8,
    ) -> Result<(), i32> {
        if n == 0 || mode == 0 {
            return Ok(());
        }
        if p.is_null() {
            return Err(-1);
        }
        if p.addr() % align != 0 {
            return Err(STATUS_DATATYPE_MISALIGNMENT);
        }
        Ok(())
    }
    pub unsafe fn safe_copy_raw(dst: *mut c_void, src: *const c_void, n: usize) -> Result<(), i32> {
        if n == 0 {
            return Ok(());
        }
        let copied = n.min(COPY_LIMIT.load(Relaxed));
        // SAFETY: tests supply disjoint live arrays and inject a fault
        // after a chosen prefix, without actually dereferencing bad memory.
        unsafe { core::ptr::copy_nonoverlapping(src.cast::<u8>(), dst.cast::<u8>(), copied) };
        if copied == n {
            Ok(())
        } else {
            Err(-1)
        }
    }
    pub unsafe fn safe_copy_from_user(
        dst: *mut c_void,
        src: *const c_void,
        n: usize,
        align: usize,
        mode: i8,
    ) -> Result<(), i32> {
        probe_user_buffer_write(src, n, align, mode)?;
        // SAFETY: same live test storage.
        unsafe { safe_copy_raw(dst, src, n) }
    }
}

pub(crate) mod driver;
#[cfg(any(test, kani))]
pub(crate) mod logon;
pub(crate) use driver::constants;
pub(crate) mod driver_ddk {
    pub use super::ddk::{IoCallDriver, IoCompleteRequest};
}
#[path = "../../../ntkrnl-sys/src/intrusive.rs"]
pub(crate) mod intrusive;
#[path = "../../../ntkrnl-sys/src/irp.rs"]
pub(crate) mod irp;
#[path = "../../../ntkrnl-sys/src/forward.rs"]
pub(crate) mod forward;
#[path = "../../../iomgr-rust/src/iotimer/queue.rs"]
pub(crate) mod timer_queue;

#[path = "../../../ntoskrnl-rust/src/pnpmgr/pnpprop/saved.rs"]
pub(crate) mod saved;

extern crate std;
use core::alloc::Layout;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
pub(crate) static FAIL_SAVED: AtomicBool = AtomicBool::new(false);
// Like the real pool, remember the original layout independently of the
// stored property. A duplicate or foreign free has no matching record.
static SAVED_BLOCKS: std::sync::Mutex<std::vec::Vec<(usize, Layout)>> =
    std::sync::Mutex::new(std::vec::Vec::new());

pub(crate) fn live_saved() -> usize {
    SAVED_BLOCKS.lock().unwrap().len()
}

unsafe fn allocate_saved(layout: Layout) -> *mut u8 {
    ddk::outside();
    if FAIL_SAVED.swap(false, Relaxed) {
        return core::ptr::null_mut();
    }
    // SAFETY: the saved-property header guarantees a nonempty layout.
    let p = unsafe { self::std::alloc::alloc(layout) };
    assert!(!p.is_null());
    SAVED_BLOCKS.lock().unwrap().push((p.addr(), layout));
    p
}

unsafe fn free_saved(value: *mut u8) {
    ddk::outside();
    let mut blocks = SAVED_BLOCKS.lock().unwrap();
    let i = blocks.iter().position(|(p, _)| *p == value.addr()).unwrap();
    let (_, layout) = blocks.swap_remove(i);
    // SAFETY: the pool ledger supplies the original layout for this base.
    unsafe { self::std::alloc::dealloc(value, layout) };
}

#[path = "../../../win32k-rust/src/scoped.rs"]
pub(crate) mod gui;

#[path = "../../../cc-rust/src/bcb.rs"]
pub(crate) mod bcb;

#[path = "../../../cdfs-rust/src/fast_query.rs"]
pub(crate) mod fast_query;

#[path = "../../../ndis-rust/src/ndis/list_owner.rs"]
pub(crate) mod list_owner;

#[path = "../../../ndis-rust/src/ndis/partial_mdl.rs"]
pub(crate) mod partial_mdl;

#[path = "../../../scsiport-rust/src/sense_request.rs"]
pub(crate) mod sense_request;

#[path = "../../../usbport-rust/src/urb_mdl.rs"]
pub(crate) mod urb_mdl;

#[path = "../../../lpc-rust/src/capture.rs"]
pub(crate) mod port_capture;

#[path = "../../../ntdll-rust/src/ldr/resources.rs"]
pub(crate) mod loader_resources;

#[path = "../../../wow64-rust/src/wow64/entry_return.rs"]
pub(crate) mod entry_return;
#[path = "../../../wow64-rust/src/wow64/environment32.rs"]
pub(crate) mod environment32;
#[path = "../../../wow64-rust/src/wow64/fs_redirect.rs"]
pub(crate) mod fs_redirect;
#[path = "../../../wow64-rust/src/wow64/next_hook.rs"]
pub(crate) mod next_hook;
#[path = "../../../wow64-rust/src/wow64/raw_input.rs"]
pub(crate) mod raw_input;
#[path = "../../../wow64-rust/src/wow64/runtime_data.rs"]
pub(crate) mod runtime_data;
#[path = "../../../wow64-rust/src/wow64/token_info.rs"]
pub(crate) mod token_info;
#[path = "../../../wow64-rust/src/wow64/wait_handles.rs"]
pub(crate) mod wait_handles;
#[allow(
    dead_code,
    non_camel_case_types,
    non_upper_case_globals,
    non_snake_case
)]
#[path = "../../../wow64-rust/src/wow64/wow64_cb_automarshal.rs"]
pub(crate) mod wow64_cb_automarshal;
#[allow(dead_code, non_upper_case_globals)]
#[path = "../../../wow64-rust/src/wow64/wow64_hookcb.rs"]
pub(crate) mod wow64_hookcb;

#[path = "../../../hal-rust/src/x86/interrupt.rs"]
pub(crate) mod hal_interrupt;

#[path = "../../../hal-rust/src/arm64/common_buffer.rs"]
pub(crate) mod dma_common_buffer;

pub(crate) mod vad;

#[path = "../../../ntoskrnl-rust/src/ARM3/vad_access.rs"]
pub(crate) mod vad_access;

pub(crate) mod ws_backend;
#[path = "../../../ntoskrnl-rust/src/mm/working_set.rs"]
pub(crate) mod working_set;

#[path = "../../../ntoskrnl-rust/src/mm/pfn_view.rs"]
pub(crate) mod pfn_view;
#[cfg(any(test, kani))]
mod pfn_cases;
