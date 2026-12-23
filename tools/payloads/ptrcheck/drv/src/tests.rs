use core::{ffi::c_void, hint::black_box};

use ntkrnl_sys::seh;

#[cfg(target_pointer_width = "64")]
const STATUS_ACCESS_VIOLATION: i32 = 0xC000_0005_u32 as i32;
#[cfg(target_pointer_width = "64")]
const STATUS_DATATYPE_MISALIGNMENT: i32 = 0x8000_0002_u32 as i32;
const STATUS_UNSUCCESSFUL: i32 = 0xC000_0001_u32 as i32;

extern "C" {
    fn DbgPrint(fmt: *const u8, ...) -> u32;
}

/// Not inlined, so the unwinder has a Rust frame to cross between the check and the handler.
#[inline(never)]
unsafe fn load(p: *const u32) -> u32 {
    black_box(*black_box(p))
}

unsafe fn check(failed: &mut u32, name: &[u8], ok: bool) {
    let verdict: &[u8] = if ok { b"ok\0" } else { b"FAILED\0" };
    DbgPrint(b"[PTRCHECK] %s: %s\n\0".as_ptr(), name.as_ptr(), verdict.as_ptr());
    *failed += u32::from(!ok);
}

#[cfg(target_pointer_width = "64")]
unsafe fn bad_pointers(failed: &mut u32) {
    let words = [0x1111_1111u32, 0x2222_2222];
    let odd: *const u32 = words.as_ptr().cast::<u8>().wrapping_add(1).cast();

    // Twice: the first must leave no "already panicking" state behind.
    check(failed, b"null\0", seh::try_except_all(|| load(core::ptr::null())) == Err(STATUS_ACCESS_VIOLATION));
    check(failed, b"null again\0", seh::try_except_all(|| load(core::ptr::null())) == Err(STATUS_ACCESS_VIOLATION));
    check(failed, b"misaligned\0", seh::try_except_all(|| load(odd)) == Err(STATUS_DATATYPE_MISALIGNMENT));

    // (times the finally ran, abnormal, code after the body)
    let mut seen = (0u32, false, false);
    let caught = seh::try_except(
        &mut seen,
        |s| {
            seh::try_finally(s, |s| { load(core::ptr::null()); s.2 = true; }, |s, abnormal| { s.0 += 1; s.1 = abnormal; });
            s.2 = true;
        },
        |_, _| seh::EXCEPTION_EXECUTE_HANDLER,
    );
    check(failed, b"through try_finally\0", caught == Err(STATUS_ACCESS_VIOLATION) && seen == (1, true, false));

    // The inner filter declines, once; the outer handler takes it.
    let mut asked = 0u32;
    let caught = seh::try_except(
        &mut asked,
        |n| { let _ = seh::try_except(n, |_| { load(core::ptr::null()); }, |n, _| { *n += 1; seh::EXCEPTION_CONTINUE_SEARCH }); },
        |_, _| seh::EXCEPTION_EXECUTE_HANDLER,
    );
    check(failed, b"inner filter declines\0", caught == Err(STATUS_ACCESS_VIOLATION) && asked == 1);
}

/// A check that fails while a spin lock is held. The handler must not get it: a fault at
/// DISPATCH_LEVEL bugchecks whatever covers it. If the handler does, the driver says so.
#[cfg(all(feature = "dispatch", target_pointer_width = "64"))]
unsafe fn at_dispatch_level(failed: &mut u32) {
    extern "system" {
        fn KeAcquireSpinLockRaiseToDpc(lock: *mut usize) -> u8;
    }
    let mut lock = 0usize;
    let _ = seh::try_except_all(|| {
        KeAcquireSpinLockRaiseToDpc(&mut lock);
        DbgPrint(b"[PTRCHECK] at DISPATCH_LEVEL\n\0".as_ptr());
        load(core::ptr::null())
    });
    check(failed, b"no handler at DISPATCH_LEVEL\0", false);
}

#[no_mangle]
pub unsafe extern "system" fn DriverEntry(_driver: *mut c_void, _path: *mut c_void) -> i32 {
    let mut failed = 0;
    let words = [0x1111_1111u32, 0x2222_2222];

    check(&mut failed, b"good pointer\0", seh::try_except_all(|| load(words.as_ptr())) == Ok(0x1111_1111));
    #[cfg(target_pointer_width = "64")]
    bad_pointers(&mut failed);

    #[cfg(all(feature = "dispatch", target_pointer_width = "64"))]
    at_dispatch_level(&mut failed);
    #[cfg(feature = "unhandled")]
    load(core::ptr::null());

    if failed == 0 { 0 } else { STATUS_UNSUCCESSFUL }
}
