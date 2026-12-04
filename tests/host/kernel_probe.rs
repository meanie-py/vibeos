//! Exercises the shipping probe helpers. Linux supplies a fault-protected copy
//! through process_vm_readv; guest smoke tests exercise the NT implementation.
//! Run through tools/test_kernel_probe.py (no Windows bindgen host-ABI rewrite).
#![allow(dead_code, non_snake_case, non_camel_case_types)]

mod ddk {
    #[repr(C)]
    pub struct _LIST_ENTRY {
        pub Flink: *mut _LIST_ENTRY,
        pub Blink: *mut _LIST_ENTRY,
    }
    /// The NT raise has no handler here; a panic is what `should_panic` sees.
    pub unsafe fn ExRaiseAccessViolation() -> ! {
        panic!("ExRaiseAccessViolation");
    }
    pub type PMDL = *mut core::ffi::c_void;
    pub type _LOCK_OPERATION = u32;
}
#[path = "../../sdk/lib/rust/ntkrnl-sys/src/base.rs"]
mod base;
#[path = "../../sdk/lib/rust/ntkrnl-sys/src/probe.rs"]
mod probe;

use core::ffi::c_void;
use core::sync::atomic::{AtomicU32, Ordering};
use probe::*;

#[repr(C)]
struct IoVec {
    base: *mut c_void,
    len: usize,
}
extern "C" {
    fn getpid() -> i32;
    fn process_vm_readv(
        pid: i32,
        local: *const IoVec,
        local_count: usize,
        remote: *const IoVec,
        remote_count: usize,
        flags: usize,
    ) -> isize;
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: isize,
    ) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}

#[no_mangle]
static MmUserProbeAddress: usize = usize::MAX / 2;

#[no_mangle]
unsafe extern "C" fn KmProtectedCopyMemory(
    dst: *mut c_void,
    src: *const c_void,
    len: usize,
) -> i32 {
    let local = IoVec { base: dst, len };
    let remote = IoVec {
        base: src as *mut c_void,
        len,
    };
    (process_vm_readv(getpid(), &local, 1, &remote, 1, 0) == len as isize) as i32
}

static DEREFERENCES: AtomicU32 = AtomicU32::new(0);
#[no_mangle]
unsafe extern "system" fn ObfDereferenceObject(_: *mut c_void) -> u32 {
    DEREFERENCES.fetch_add(1, Ordering::SeqCst);
    0
}

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(p: *mut c_void);
}
#[no_mangle]
unsafe extern "system" fn ExAllocatePoolWithTag(_pool: i32, size: usize, _tag: u32) -> *mut c_void {
    malloc(size)
}
#[no_mangle]
unsafe extern "system" fn ExFreePoolWithTag(p: *mut c_void, _tag: u32) {
    free(p)
}

#[test]
fn write_back_stores_and_survives_a_bad_page() {
    unsafe {
        let mut value = 0u32;
        assert_eq!(write_back(&mut value, 7), Ok(()));
        assert_eq!(value, 7);
        assert_eq!(write_back(0x1000usize as *mut u32, 7), Err(STATUS_ACCESS_VIOLATION));
    }
}

#[test]
fn read_back_loads_and_survives_a_bad_page() {
    unsafe {
        let value = 0x1122_3344_5566_7788u64;
        assert_eq!(read_back(&value), Ok(value));
        // Unaligned is fine: the C's raw load under _SEH2_TRY had no alignment rule.
        let bytes = [0u8, 1, 2, 3, 4];
        assert_eq!(read_back(bytes.as_ptr().add(1) as *const u32), Ok(u32::from_le_bytes([1, 2, 3, 4])));
        assert_eq!(read_back(0x1000usize as *const u32), Err(STATUS_ACCESS_VIOLATION));
    }
}

#[test]
fn output_bounce_copies_in_rebases_and_copies_out() {
    unsafe {
        let mut user = [0u8; 64];
        user[60] = 0xAA;
        let user_ptr = user.as_mut_ptr();
        let bounce = OutputBounce::new(user_ptr.cast(), user.len(), 1).unwrap();
        let pool = bounce.buffer() as *mut u8;
        assert_ne!(pool, user_ptr);
        assert_eq!(bounce.mode(1), 0);
        // Copied in: bytes the query leaves alone come back unchanged.
        assert_eq!(*pool.add(60), 0xAA);
        // A pointer INTO the pool copy moves to the same offset in the caller's buffer;
        // a pointer elsewhere is left alone.
        let inside = pool as *mut *mut u8;
        inside.write_unaligned(pool.add(16));
        bounce.rebase(inside);
        let outside = pool.add(8) as *mut *mut u8;
        outside.write_unaligned(0x1234usize as *mut u8);
        bounce.rebase(outside);
        assert_eq!(bounce.finish(0), Ok(()));
        assert_eq!((user_ptr as *const *mut u8).read_unaligned(), user_ptr.add(16));
        assert_eq!((user_ptr.add(8) as *const usize).read_unaligned(), 0x1234);
        assert_eq!(user[60], 0xAA);
    }
}

#[test]
fn output_bounce_passes_kernel_callers_through() {
    unsafe {
        let mut buffer = [0u8; 16];
        let bounce = OutputBounce::new(buffer.as_mut_ptr().cast(), buffer.len(), 0).unwrap();
        assert_eq!(bounce.buffer(), buffer.as_mut_ptr().cast());
        assert_eq!(bounce.mode(0), 0);
        assert_eq!(bounce.finish(0), Ok(()));
    }
}

#[test]
fn output_bounce_reports_a_bad_page_instead_of_faulting() {
    unsafe {
        // An unreadable (or NULL) user buffer gets a zeroed pool copy rather than an
        // up-front fault; the fault is reported from finish(status): always when the
        // query SUCCEEDED (it wrote its output, even an all-zero one such as
        // ProcessDebugPort = 0), and on failure only if a nonzero byte was written.
        const FAILED: i32 = 0xC0000004u32 as i32; // STATUS_INFO_LENGTH_MISMATCH
        for user in [0x1000usize as *mut c_void, core::ptr::null_mut()] {
            let untouched = OutputBounce::new(user, 64, 1).unwrap();
            assert_ne!(untouched.buffer(), user);
            assert_eq!(untouched.finish(FAILED), Ok(()));
            let zero_success = OutputBounce::new(user, 64, 1).unwrap();
            assert_eq!(zero_success.finish(0), Err(STATUS_ACCESS_VIOLATION));
            let written = OutputBounce::new(user, 64, 1).unwrap();
            (written.buffer() as *mut u8).add(8).write(0x5A);
            assert_eq!(written.finish(FAILED), Err(STATUS_ACCESS_VIOLATION));
        }
        // PROT_READ: the copy in succeeds, the copy out is the fault.
        let page = mmap(core::ptr::null_mut(), 4096, 1, 2 | 0x20, -1, 0);
        assert_ne!(page as usize, usize::MAX);
        let bounce = OutputBounce::new(page, 64, 1).unwrap();
        assert_eq!(bounce.finish(0), Err(STATUS_ACCESS_VIOLATION));
        assert_eq!(munmap(page, 4096), 0);
    }
}

#[test]
fn valid_values_are_really_copied() {
    unsafe {
        let mut value = 17u32;
        assert_eq!(probe_read_user(&value, 1), Ok(17));
        assert_eq!(probe_write_user(&mut value, 42, 1), Ok(()));
        assert_eq!(value, 42);
        assert_eq!(probe_write_ulong(&mut value, 1), Ok(()));
        assert_eq!(value, 42);
    }
}

#[test]
fn inaccessible_user_addresses_return_errors() {
    unsafe {
        let invalid = 0x1000usize as *mut u32;
        assert_eq!(probe_read_user(invalid, 1), Err(STATUS_ACCESS_VIOLATION));
        assert_eq!(
            probe_write_user(invalid, 42, 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
        assert_eq!(probe_write_ulong(invalid, 1), Err(STATUS_ACCESS_VIOLATION));
        assert_eq!(
            probe_write_boolean(invalid.cast(), 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
        assert_eq!(
            probe_write_size_t(invalid.cast(), 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
        assert!(matches!(
            probe_capture_unicode_string_header(invalid.cast(), 1),
            Err(STATUS_ACCESS_VIOLATION)
        ));
        // KernelMode skips the range probe, not fault recovery.
        assert_eq!(probe_read_user(invalid, 0), Err(STATUS_ACCESS_VIOLATION));
        assert_eq!(
            probe_write_user(invalid, 42, 0),
            Err(STATUS_ACCESS_VIOLATION)
        );
    }
}

#[test]
fn readonly_page_rejects_writes_but_allows_reads() {
    unsafe {
        // PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS. Mapping starts zero-filled.
        let page = mmap(core::ptr::null_mut(), 4096, 1, 2 | 0x20, -1, 0);
        assert_ne!(page as usize, usize::MAX);
        assert_eq!(probe_read_user::<u32>(page.cast(), 1), Ok(0));
        assert_eq!(
            probe_write_user::<u32>(page.cast(), 42, 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
        assert_eq!(
            probe_write_ulong(page.cast(), 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
        assert_eq!(munmap(page, 4096), 0);
    }
}

#[test]
fn alignment_range_and_overflow_remain_checked() {
    unsafe {
        assert_eq!(
            probe_read_user::<u32>(0x1001 as _, 1),
            Err(STATUS_DATATYPE_MISALIGNMENT)
        );
        assert_eq!(
            probe_write_user::<u32>(0x1001 as _, 0, 1),
            Err(STATUS_DATATYPE_MISALIGNMENT)
        );
        assert_eq!(
            probe_read_user::<u64>((usize::MAX - 7) as _, 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
        assert_eq!(
            probe_write_user::<u64>((usize::MAX - 7) as _, 0, 1),
            Err(STATUS_ACCESS_VIOLATION)
        );
    }
}

#[test]
fn object_reference_is_released_after_capture_failure() {
    unsafe fn capture_then_return() -> Result<u32, i32> {
        let _guard = ObjRefGuard::new(0x2000 as _);
        probe_read_user(0x1000 as *const u32, 1)
    }
    assert_eq!(
        unsafe { capture_then_return() },
        Err(STATUS_ACCESS_VIOLATION)
    );
    assert_eq!(DEREFERENCES.load(Ordering::SeqCst), 1);
}

// probe_user_range: probe.h's typed-macro range check, which the Rust Probe*
// helpers once skipped (a user pointer at or above MmUserProbeAddress went
// straight through to the kernel's read or write).
#[test]
fn user_range_accepts_a_user_address() {
    let value = 0u64;
    unsafe { probe_user_range(&value) };
}

#[test]
#[should_panic(expected = "ExRaiseAccessViolation")]
fn user_range_rejects_a_kernel_address() {
    unsafe { probe_user_range((usize::MAX / 2) as *const u32) };
}

#[test]
#[should_panic(expected = "ExRaiseAccessViolation")]
fn user_range_rejects_a_value_straddling_the_boundary() {
    unsafe { probe_user_range((usize::MAX / 2 - 3) as *const u64) };
}

#[test]
#[should_panic(expected = "ExRaiseAccessViolation")]
fn user_range_rejects_wraparound() {
    unsafe { probe_user_range((usize::MAX - 1) as *const u32) };
}
