//! One operation at a time, with one pre-existing APC disable of each
//! kind. Identity-only stand-ins never interpret foreign lock layouts.
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, Ordering::Relaxed};

pub type EX_PUSH_LOCK = usize;
pub type PEX_PUSH_LOCK = *mut usize;
pub type PERESOURCE = *mut usize;
pub type FAST_MUTEX = usize;
pub type PFAST_MUTEX = *mut usize;
pub type KGUARDED_MUTEX = usize;
pub type PKGUARDED_MUTEX = *mut KGUARDED_MUTEX;
pub type PKSPIN_LOCK = *mut usize;

pub const PUSH_SHARED: u8 = 1;
pub const PUSH_EXCLUSIVE: u8 = 2;
pub const RESOURCE_SHARED: u8 = 3;
pub const RESOURCE_EXCLUSIVE: u8 = 4;
pub const FAST: u8 = 5;
pub const GUARDED: u8 = 6;
pub const QUEUED: u8 = 7;

static NORMAL: AtomicU8 = AtomicU8::new(1);
static SPECIAL: AtomicU8 = AtomicU8::new(1);
static IRQL: AtomicU8 = AtomicU8::new(0);
static PRIOR: AtomicU8 = AtomicU8::new(0);
static ADDRESS: AtomicPtr<usize> = AtomicPtr::new(ptr::null_mut());
static KIND: AtomicU8 = AtomicU8::new(0);
static GRANT: AtomicBool = AtomicBool::new(false);
static WAIT: AtomicBool = AtomicBool::new(false);
static HELD: AtomicBool = AtomicBool::new(false);
static ATTEMPTS: AtomicU8 = AtomicU8::new(0);
static RELEASES: AtomicU8 = AtomicU8::new(0);

pub fn start(kind: u8, lock: *mut usize, level: u8, wait: bool, grant: bool) {
    super::ke::set_level(level);
    KIND.store(kind, Relaxed);
    ADDRESS.store(lock, Relaxed);
    PRIOR.store(level, Relaxed);
    IRQL.store(level, Relaxed);
    WAIT.store(wait, Relaxed);
    GRANT.store(grant, Relaxed);
    ATTEMPTS.store(0, Relaxed);
    RELEASES.store(0, Relaxed);
}

pub fn inside() {
    let kind = KIND.load(Relaxed);
    assert!(HELD.load(Relaxed));
    assert!(NORMAL.load(Relaxed) == 1 + u8::from(kind <= RESOURCE_EXCLUSIVE));
    assert!(SPECIAL.load(Relaxed) == 1 + u8::from(kind == GUARDED));
    let expected = match kind {
        FAST => 1,
        QUEUED => 2,
        _ => PRIOR.load(Relaxed),
    };
    assert!(IRQL.load(Relaxed) == expected);
}

pub fn after_resource_unlock() {
    assert!(!HELD.load(Relaxed));
    assert!(RELEASES.load(Relaxed) == 1);
    assert!(NORMAL.load(Relaxed) == 2 && SPECIAL.load(Relaxed) == 1);
    assert!(IRQL.load(Relaxed) == PRIOR.load(Relaxed));
}
pub fn finish() {
    assert!(!HELD.load(Relaxed));
    assert!(ATTEMPTS.load(Relaxed) == 1);
    assert!(RELEASES.load(Relaxed) == u8::from(GRANT.load(Relaxed)));
    assert!(IRQL.load(Relaxed) == PRIOR.load(Relaxed));
    assert!(NORMAL.load(Relaxed) == 1 && SPECIAL.load(Relaxed) == 1);
    assert!(NODE.load(Relaxed).is_null());
    ADDRESS.store(ptr::null_mut(), Relaxed);
}

pub fn KeEnterCriticalRegion() {
    assert!(NORMAL.fetch_add(1, Relaxed) == 1);
}

pub fn KeLeaveCriticalRegion() {
    assert!(!HELD.load(Relaxed));
    assert!(NORMAL.fetch_sub(1, Relaxed) == 2);
}

// A private lock has no raw accessor. Record its first address and
// require every subsequent operation in the same case to match it.
static DISCOVER: AtomicBool = AtomicBool::new(false);

pub fn start_private(kind: u8, level: u8, address: *mut usize) {
    start(kind, address, level, false, true);
    DISCOVER.store(address.is_null(), Relaxed);
}

pub fn address() -> *mut usize {
    let p = ADDRESS.load(Relaxed);
    assert!(!p.is_null());
    p
}

pub fn outside() {
    assert!(!HELD.load(Relaxed) && NORMAL.load(Relaxed) == 1);
}

fn acquire(lock: *mut usize, kind: u8) -> u8 {
    if DISCOVER.swap(false, Relaxed) {
        assert!(!lock.is_null());
        assert!(ADDRESS.swap(lock, Relaxed).is_null());
    }
    assert!(KIND.load(Relaxed) == kind);
    assert!(ADDRESS.load(Relaxed) == lock);
    assert!(ATTEMPTS.fetch_add(1, Relaxed) == 0);
    assert!(NORMAL.load(Relaxed) == 1 + u8::from(kind <= RESOURCE_EXCLUSIVE));
    let grant = GRANT.load(Relaxed);
    assert!(!HELD.swap(grant, Relaxed));
    u8::from(grant)
}

fn release(lock: *mut usize, kind: u8) {
    inside();
    assert!(KIND.load(Relaxed) == kind);
    assert!(ADDRESS.load(Relaxed) == lock);
    HELD.store(false, Relaxed);
    RELEASES.fetch_add(1, Relaxed);
}

pub fn ExAcquirePushLockShared(p: PEX_PUSH_LOCK) {
    acquire(p, PUSH_SHARED);
}
pub fn ExReleasePushLockShared(p: PEX_PUSH_LOCK) {
    release(p, PUSH_SHARED);
}
pub fn ExAcquirePushLockExclusive(p: PEX_PUSH_LOCK) {
    acquire(p, PUSH_EXCLUSIVE);
}
pub fn ExReleasePushLockExclusive(p: PEX_PUSH_LOCK) {
    release(p, PUSH_EXCLUSIVE);
}

pub fn ExEnterCriticalRegionAndAcquireResourceExclusive(p: PERESOURCE) -> *mut () {
    KeEnterCriticalRegion();
    assert!(ExAcquireResourceExclusiveLite(p, 1) != 0);
    core::ptr::null_mut()
}
pub fn ExReleaseResourceAndLeaveCriticalRegion(p: PERESOURCE) {
    ExReleaseResourceLite(p);
    KeLeaveCriticalRegion();
}
pub fn ExAcquireResourceSharedLite(p: PERESOURCE, wait: u8) -> u8 {
    assert!(wait == u8::from(WAIT.load(Relaxed)));
    acquire(p, RESOURCE_SHARED)
}
pub fn ExAcquireResourceExclusiveLite(p: PERESOURCE, wait: u8) -> u8 {
    assert!(wait == u8::from(WAIT.load(Relaxed)));
    acquire(p, RESOURCE_EXCLUSIVE)
}
pub fn ExReleaseResourceLite(p: PERESOURCE) {
    let kind = KIND.load(Relaxed);
    assert!(kind == RESOURCE_SHARED || kind == RESOURCE_EXCLUSIVE);
    release(p, kind);
}

pub fn ExInitializeFastMutex(p: PFAST_MUTEX) {
    assert!(!p.is_null());
    start(FAST, p, 0, false, true);
}
pub fn ExAcquireFastMutex(p: PFAST_MUTEX) {
    acquire(p, FAST);
    super::ke::set_level(1);
    IRQL.store(1, Relaxed);
}
pub fn ExReleaseFastMutex(p: PFAST_MUTEX) {
    release(p, FAST);
    super::ke::set_level(PRIOR.load(Relaxed));
    IRQL.store(PRIOR.load(Relaxed), Relaxed);
}
pub fn KeInitializeGuardedMutex(p: PKGUARDED_MUTEX) {
    assert!(!p.is_null());
    start(GUARDED, p, 0, false, true);
}
pub fn KeAcquireGuardedMutex(p: PKGUARDED_MUTEX) {
    acquire(p, GUARDED);
    SPECIAL.fetch_add(1, Relaxed);
}
pub fn KeReleaseGuardedMutex(p: PKGUARDED_MUTEX) {
    release(p, GUARDED);
    SPECIAL.fetch_sub(1, Relaxed);
}

pub struct KLOCK_QUEUE_HANDLE {
    lock: *mut usize,
    saved: u8,
}
static NODE: AtomicPtr<KLOCK_QUEUE_HANDLE> = AtomicPtr::new(ptr::null_mut());

pub unsafe fn KeAcquireInStackQueuedSpinLock(p: PKSPIN_LOCK, handle: *mut KLOCK_QUEUE_HANDLE) {
    acquire(p, QUEUED);
    assert!(NODE.swap(handle, Relaxed).is_null());
    super::ke::set_level(2);
    let saved = IRQL.swap(2, Relaxed);
    // SAFETY: the adapter supplies writable stack space until release.
    unsafe { handle.write(KLOCK_QUEUE_HANDLE { lock: p, saved }) };
}

pub unsafe fn KeReleaseInStackQueuedSpinLock(handle: *mut KLOCK_QUEUE_HANDLE) {
    assert!(NODE.swap(ptr::null_mut(), Relaxed) == handle);
    // SAFETY: the same live queue node initialized by acquire.
    let node = unsafe { handle.read() };
    release(node.lock, QUEUED);
    super::ke::set_level(node.saved);
    IRQL.store(node.saved, Relaxed);
}

// Only the fields read by the shipping CPU adapter. The actual layouts
// and architecture-specific field selection are compiled by the OS builds.
pub struct _KPRCB {
    pub DpcTime: u32,
    pub MmPageFaultCount: i32,
    pub InterruptCount: u32,
    pub KeSystemCalls: u32,
    pub KeExceptionDispatchCount: u32,
    pub InterruptTime: u32,
    pub MHz: u32,
    pub DpcRoutineActive: u8,
    pub DpcStack: *mut core::ffi::c_void,
    pub IdleThread: *mut Idle,
    pub KernelTime: u32,
    pub UserTime: u32,
    pub Number: u8,
}
pub struct Idle {
    #[cfg(target_arch = "x86")]
    pub __bindgen_anon_9: Overlay,
    #[cfg(not(target_arch = "x86"))]
    pub __bindgen_anon_7: Overlay,
}
pub struct Overlay {
    pub __bindgen_anon_3: Ticks,
}
pub struct Ticks {
    pub KernelTime: u32,
}

// A deliberately small dispatcher. The event's initialized address is
// recorded separately so moving it between initialization and wait fails.
pub type _KEVENT = AtomicBool;
pub type PKEVENT = *mut _KEVENT;
pub type PKMUTANT = *mut usize;
pub type PKSEMAPHORE = *mut usize;
#[allow(non_upper_case_globals)]
pub const _EVENT_TYPE_NotificationEvent: u32 = 0;
pub static EVENT: AtomicPtr<_KEVENT> = AtomicPtr::new(ptr::null_mut());
pub static WAITING: AtomicBool = AtomicBool::new(false);
pub static RETURNS: AtomicU8 = AtomicU8::new(0);
pub static ABANDONED: AtomicBool = AtomicBool::new(false);

pub unsafe fn KeInitializeEvent(p: PKEVENT, kind: u32, initial: u8) {
    assert!(kind == 0 && initial == 0);
    // SAFETY: fresh storage supplied by the model.
    unsafe { p.write(AtomicBool::new(false)) };
    EVENT.store(p, Relaxed);
}
pub unsafe fn KeSetEvent(p: PKEVENT, boost: i32, wait: u8) -> i32 {
    assert!(boost == 0 && wait == 0 && EVENT.load(Relaxed) == p);
    // SAFETY: only the last live report can signal the initialized event.
    assert!(!unsafe { (*p).swap(true, core::sync::atomic::Ordering::Release) });
    0
}
pub unsafe fn KeWaitForSingleObject(
    p: *mut core::ffi::c_void,
    reason: u32,
    mode: i8,
    alert: u8,
    timeout: *mut i64,
) -> i32 {
    assert!(reason == 0 && mode == 0 && alert == 0 && timeout.is_null());
    if EVENT.load(Relaxed) == p.cast() {
        WAITING.store(true, core::sync::atomic::Ordering::Release);
        // SAFETY: only the pinned mock event enters this arm.
        while !unsafe { (*p.cast::<_KEVENT>()).load(core::sync::atomic::Ordering::Acquire) } {
            #[cfg(not(kani))]
            {
                extern crate std;
                std::thread::yield_now();
            }
        }
    }
    if ABANDONED.swap(false, Relaxed) {
        0x80
    } else {
        0
    }
}
pub fn KeReleaseMutex(_: PKMUTANT, wait: u8) -> i32 {
    assert!(wait == 0);
    RETURNS.fetch_add(1, Relaxed);
    0
}
pub fn KeReleaseSemaphore(_: PKSEMAPHORE, boost: i32, adjustment: i32, wait: u8) -> i32 {
    assert!(boost == 0 && adjustment == 1 && wait == 0);
    RETURNS.fetch_add(2, Relaxed);
    0
}

pub struct _IO_STATUS_BLOCK {
    pub __bindgen_anon_1: IoResult,
    pub Information: u64,
}
pub struct IoResult {
    pub Status: i32,
}
pub type PIO_STATUS_BLOCK = *mut _IO_STATUS_BLOCK;
pub struct Mdl {
    pub ByteCount: u32,
    pub MdlFlags: i16,
    pub MappedSystemVa: *mut core::ffi::c_void,
}
pub type PMDL = *mut Mdl;
#[allow(non_upper_case_globals)]
pub const _MEMORY_CACHING_TYPE_MmCached: u32 = 1;
#[allow(non_upper_case_globals)]
pub const _MM_PAGE_PRIORITY_HighPagePriority: u32 = 32;
pub static MAPPING: AtomicU8 = AtomicU8::new(0);
pub fn MmMapLockedPagesSpecifyCache(
    mdl: PMDL,
    mode: i8,
    cache: u32,
    address: *mut core::ffi::c_void,
    mandatory: u32,
    priority: u32,
) -> *mut core::ffi::c_void {
    assert!(mode == 0 && cache == 1 && address.is_null() && mandatory == 1 && priority == 32);
    assert!(MAPPING.swap(1, Relaxed) == 0);
    mdl.cast()
}
pub fn MmUnmapLockedPages(address: *mut core::ffi::c_void, mdl: PMDL) {
    assert!(address == mdl.cast());
    assert!(MAPPING.fetch_or(4, Relaxed) & 4 == 0);
}

pub use super::driver::*;
static CANCEL_HELD: AtomicBool = AtomicBool::new(false);
pub unsafe fn IoAcquireCancelSpinLock(saved: *mut u8) {
    assert!(!CANCEL_HELD.swap(true, Relaxed));
    // SAFETY: the lock saves the current level in a caller local.
    unsafe { saved.write(super::ke::KeGetCurrentIrql()) };
}
pub fn IoReleaseCancelSpinLock(_: u8) {
    assert!(CANCEL_HELD.swap(false, Relaxed));
}
pub unsafe fn IoSetCancelRoutine(irp: PIRP, new: PDRIVER_CANCEL) -> PDRIVER_CANCEL {
    if new.is_some() {
        assert!(CANCEL_HELD.load(Relaxed));
    }
    // SAFETY: single-threaded model. Loom supplies a synchronized exchange.
    unsafe { (&raw mut (*irp).CancelRoutine).replace(new) }
}
pub unsafe fn IoCompleteRequest(irp: PIRP, _: i8) {
    assert!(!CANCEL_HELD.load(Relaxed));
    assert!(super::ke::KeGetCurrentIrql() <= 2);
    // SAFETY: record a single completion on a live model packet.
    unsafe {
        assert!(!(*irp).completed && (*irp).CancelRoutine.is_none());
        (*irp).completed = true;
    }
}

#[allow(non_upper_case_globals)]
pub const _WORK_QUEUE_TYPE_DelayedWorkQueue: u32 = 1;
pub struct _WORK_QUEUE_ITEM {
    pub WorkerRoutine: Option<unsafe extern "system" fn(*mut core::ffi::c_void)>,
    pub Parameter: *mut core::ffi::c_void,
}

#[cfg(not(kani))]
pub mod queue {
    extern crate std;
    use super::*;
    use std::thread;
    pub static LATE: AtomicBool = AtomicBool::new(false);
    pub static WORKER: std::sync::Mutex<Option<thread::JoinHandle<()>>> =
        std::sync::Mutex::new(None);

    // SAFETY: model only the one-shot delivery of a Send task whose issuer
    // keeps the storage live through the notification.
    unsafe impl Send for _WORK_QUEUE_ITEM {}
    impl _WORK_QUEUE_ITEM {
        pub unsafe fn run(self) {
            super::super::ke::set_level(0);
            unsafe { self.WorkerRoutine.unwrap()(self.Parameter) }
        }
    }
    pub unsafe fn enqueue(item: _WORK_QUEUE_ITEM) {
        if LATE.load(Relaxed) {
            *WORKER.lock().unwrap() = Some(thread::spawn(move || {
                while !WAITING.load(core::sync::atomic::Ordering::Acquire) {
                    thread::yield_now();
                }
                unsafe { item.run() }
            }));
        } else {
            unsafe { item.run() }
        }
    }
}

pub unsafe fn ExQueueWorkItem(p: *mut _WORK_QUEUE_ITEM, kind: u32) {
    assert!(kind == _WORK_QUEUE_TYPE_DelayedWorkQueue);
    #[cfg(not(kani))]
    unsafe {
        queue::enqueue(p.read())
    }
    #[cfg(kani)]
    unsafe {
        (*p).WorkerRoutine.unwrap()((*p).Parameter)
    }
}
