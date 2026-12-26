//! As much of ntkrnl-sys as fsrtl-rust/src/largemcb.rs uses. The lists themselves are not used
//! with a mutex here: the tests call the functions behind the lock.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use core::ffi::c_void;

/// A pool that can run dry.
pub mod pool {
    use std::alloc::{alloc, dealloc, Layout};
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};
    use std::sync::{Mutex, MutexGuard};

    static DRY: AtomicBool = AtomicBool::new(false);
    static LIVE: AtomicIsize = AtomicIsize::new(0);
    static ALONE: Mutex<()> = Mutex::new(());

    /// The pool is one for all, so its tests take turns.
    pub fn alone() -> MutexGuard<'static, ()> {
        ALONE.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_dry(dry: bool) {
        DRY.store(dry, SeqCst);
    }

    /// Blocks not freed yet.
    pub fn live() -> isize {
        LIVE.load(SeqCst)
    }

    /// In front of every block.
    #[repr(C, align(16))]
    struct Before {
        bytes: usize,
        /// `HANDED_OUT` until the block is freed.
        mark: usize,
    }
    const HANDED_OUT: usize = 0x4D43_4221;

    fn layout(bytes: usize) -> Layout {
        Layout::new::<Before>()
            .extend(Layout::from_size_align(bytes, 16).unwrap())
            .unwrap()
            .0
    }

    pub(crate) unsafe fn get(bytes: usize) -> *mut core::ffi::c_void {
        if DRY.load(SeqCst) {
            return core::ptr::null_mut();
        }
        LIVE.fetch_add(1, SeqCst);
        let before = alloc(layout(bytes)).cast::<Before>();
        before.write(Before {
            bytes,
            mark: HANDED_OUT,
        });
        let block = before.add(1).cast::<u8>();
        // Whoever reads before writing gets no zeros.
        block.write_bytes(0xA5, bytes);
        block.cast()
    }

    pub(crate) unsafe fn put(block: *mut core::ffi::c_void) {
        LIVE.fetch_sub(1, SeqCst);
        let before = block.cast::<Before>().sub(1);
        assert_eq!((*before).mark, HANDED_OUT, "not a block of the pool");
        (*before).mark = 0;
        dealloc(before.cast(), layout((*before).bytes));
    }
}

pub fn opaque_ptr<T>(p: *mut T) -> *mut T {
    p
}

pub fn opaque_ptr_const<T>(p: *const T) -> *const T {
    p
}

pub mod base {
    pub type BOOLEAN = u8;
    pub type ULONG = u32;
    pub type USHORT = u16;
    pub type LONGLONG = i64;
    pub type ULONGLONG = u64;
    pub type NTSTATUS = i32;
    pub type PVOID = *mut super::c_void;
    pub type POOL_TYPE = u32;
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub union LARGE_INTEGER {
        pub QuadPart: i64,
    }
    pub const STATUS_INSUFFICIENT_RESOURCES: i32 = 0xC000009Au32 as i32;
}

pub mod constants {}
pub mod globals {}

pub mod token {
    pub struct BelowDispatch;
    pub struct RunToken<'a, L>(core::marker::PhantomData<&'a L>);
    pub unsafe fn with_token<L, R>(f: impl for<'a> FnOnce(RunToken<'a, L>) -> R) -> R {
        f(RunToken(core::marker::PhantomData))
    }
    impl<L> RunToken<'_, L> {
        pub unsafe fn with_guarded_mutex<R>(
            &mut self,
            _: crate::ddk::PKGUARDED_MUTEX,
            body: impl FnOnce() -> R,
        ) -> R {
            body()
        }
    }
}

pub mod seh {
    pub const EXCEPTION_EXECUTE_HANDLER: i32 = 1;
    pub unsafe fn try_except<C>(
        context: &mut C,
        body: impl FnOnce(&mut C),
        _: impl FnOnce(&mut C, usize) -> i32,
    ) -> Result<(), i32> {
        body(context);
        Ok(())
    }
}

pub mod ke {
    pub use crate::ddk::{KGUARDED_MUTEX, PKGUARDED_MUTEX};
    pub unsafe fn KeInitializeGuardedMutex(_: PKGUARDED_MUTEX) {}
}

pub mod mm {
    pub const PagedPool: u32 = 1;
    pub const POOL_RAISE_IF_ALLOCATION_FAILURE: u32 = 16;
}

pub mod ex {
    use super::base::*;
    pub unsafe fn ExAllocatePoolWithTag(_: u32, bytes: usize, _: u32) -> PVOID {
        crate::pool::get(bytes)
    }
    pub unsafe fn ExFreePoolWithTag(block: PVOID, _: u32) {
        crate::pool::put(block)
    }
    pub unsafe fn ExRaiseStatus(status: NTSTATUS) -> ! {
        panic!("raised {status:#x}")
    }
}

pub mod ddk {
    use super::base::*;
    pub type CLONG = u32;
    pub type PLONGLONG = *mut i64;
    pub type KGUARDED_MUTEX = [usize; 7];
    pub type PKGUARDED_MUTEX = *mut KGUARDED_MUTEX;

    #[repr(C)]
    pub struct BASE_MCB {
        pub MaximumPairCount: u32,
        pub PairCount: u32,
        pub PoolType: u16,
        pub Flags: u16,
        pub Mapping: PVOID,
    }
    pub type PBASE_MCB = *mut BASE_MCB;
    #[repr(C)]
    pub struct LARGE_MCB {
        pub GuardedMutex: PKGUARDED_MUTEX,
        pub BaseMcb: BASE_MCB,
    }
    pub type PLARGE_MCB = *mut LARGE_MCB;

    pub type RTL_GENERIC_COMPARE_RESULTS = i32;
    pub const _RTL_GENERIC_COMPARE_RESULTS_GenericLessThan: i32 = 0;
    pub const _RTL_GENERIC_COMPARE_RESULTS_GenericGreaterThan: i32 = 1;
    pub const _RTL_GENERIC_COMPARE_RESULTS_GenericEqual: i32 = 2;
    type Compare = unsafe extern "system" fn(PRTL_GENERIC_TABLE, PVOID, PVOID) -> i32;
    type Allocate = unsafe extern "system" fn(PRTL_GENERIC_TABLE, CLONG) -> PVOID;
    type Free = unsafe extern "system" fn(PRTL_GENERIC_TABLE, PVOID);
    #[repr(C)]
    pub struct RTL_GENERIC_TABLE {
        pub TableRoot: PVOID,
        pub InsertOrderList: [PVOID; 2],
        pub OrderedPointer: PVOID,
        pub WhichOrderedElement: u32,
        pub NumberGenericTableElements: u32,
        pub CompareRoutine: Option<Compare>,
        pub AllocateRoutine: Option<Allocate>,
        pub FreeRoutine: Option<Free>,
        pub TableContext: PVOID,
    }
    pub type PRTL_GENERIC_TABLE = *mut RTL_GENERIC_TABLE;

    // The shipping ones, from the crate generictable.
    extern "system" {
        pub fn RtlInitializeGenericTable(
            Table: PRTL_GENERIC_TABLE,
            Compare: Option<Compare>,
            Allocate: Option<Allocate>,
            Free: Option<Free>,
            Context: PVOID,
        );
        pub fn RtlInsertElementGenericTable(
            Table: PRTL_GENERIC_TABLE,
            Buffer: PVOID,
            Size: CLONG,
            New: *mut BOOLEAN,
        ) -> PVOID;
        pub fn RtlLookupElementGenericTable(Table: PRTL_GENERIC_TABLE, Buffer: PVOID) -> PVOID;
        pub fn RtlDeleteElementGenericTable(Table: PRTL_GENERIC_TABLE, Buffer: PVOID) -> BOOLEAN;
        pub fn RtlEnumerateGenericTable(Table: PRTL_GENERIC_TABLE, Restart: BOOLEAN) -> PVOID;
        pub fn RtlGetElementGenericTable(Table: PRTL_GENERIC_TABLE, Index: ULONG) -> PVOID;
        pub fn RtlNumberGenericTableElements(Table: PRTL_GENERIC_TABLE) -> ULONG;
    }

    #[repr(C)]
    pub struct _PAGED_LOOKASIDE_LIST(usize);
    pub type _NPAGED_LOOKASIDE_LIST = _PAGED_LOOKASIDE_LIST;
    pub type NPAGED_LOOKASIDE_LIST = _PAGED_LOOKASIDE_LIST;

    pub unsafe fn ExInitializePagedLookasideList(
        list: *mut _PAGED_LOOKASIDE_LIST,
        _: Option<fn()>,
        _: Option<fn()>,
        _: u32,
        bytes: usize,
        _: u32,
        _: u16,
    ) {
        (*list).0 = bytes;
    }
    pub unsafe fn ExInitializeNPagedLookasideList(
        list: *mut _PAGED_LOOKASIDE_LIST,
        _: Option<fn()>,
        _: Option<fn()>,
        _: u32,
        bytes: usize,
        _: u32,
        _: u16,
    ) {
        (*list).0 = bytes;
    }

    #[no_mangle]
    unsafe extern "system" fn ExAllocateFromPagedLookasideList(
        list: *mut _PAGED_LOOKASIDE_LIST,
    ) -> PVOID {
        crate::pool::get((*list).0)
    }
    #[no_mangle]
    unsafe extern "system" fn ExFreeToPagedLookasideList(
        _: *mut _PAGED_LOOKASIDE_LIST,
        block: PVOID,
    ) {
        crate::pool::put(block)
    }
    #[no_mangle]
    unsafe extern "C" fn ExAllocateFromNPagedLookasideList(
        list: *mut _PAGED_LOOKASIDE_LIST,
    ) -> PVOID {
        crate::pool::get((*list).0)
    }
    #[no_mangle]
    unsafe extern "C" fn ExFreeToNPagedLookasideList(_: *mut _PAGED_LOOKASIDE_LIST, block: PVOID) {
        crate::pool::put(block)
    }
}
