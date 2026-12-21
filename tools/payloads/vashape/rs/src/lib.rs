//! va_entry! exports in the shapes the live `...` shims have (sdk/lib/rust/varargs-rust): 1-6 and
//! 9 fixed arguments, every one pointer- or int-sized (the scan of all 61 live entry points found
//! no fixed double, float or 64-bit integer). Each body formats its fixed ints and then its
//! variadic tail into `out`, so the C harness can compare with an ordinary C `va_start`.
//! `ve6` goes the way the converted modules will: `&mut a.va(n)` into a `_v(.., ap: *mut c_void)`
//! that pulls with `VaArgs` (the Rust `vibeos_va_arg_*` of the rust-pullers feature).
#![no_std]
#![allow(clippy::missing_safety_doc)]

use core::ffi::{c_char, c_void};
use varargs_rust::{va_entry, VaArgs};

extern "C" {
    fn _vsnprintf(buf: *mut c_char, n: usize, fmt: *const c_char, va: *mut c_void) -> i32;
    fn _snprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ...) -> i32;
    fn strlen(s: *const c_char) -> usize;
}

const CAP: usize = 512;

/// Append "x," for each fixed int, then the variadic tail.
unsafe fn emit(out: *mut c_char, ints: &[i32], fmt: *const c_char, va: *mut c_void) -> i32 {
    *out = 0;
    for &x in ints {
        let len = strlen(out);
        _snprintf(out.add(len), CAP - len, c"%d,".as_ptr(), x);
    }
    let len = strlen(out);
    _vsnprintf(out.add(len), CAP - 1 - len, fmt, va)
}

static mut GLOBAL_OUT: [c_char; CAP] = [0; CAP];

/// The one-fixed shape (`DbgPrint(fmt, ...)`): no room for an out pointer, so a global.
#[no_mangle]
pub unsafe extern "C" fn ve_global() -> *const c_char {
    core::ptr::addr_of!(GLOBAL_OUT) as *const c_char
}

// int ve1(const char *fmt, ...)
va_entry!(ve1 => |a| -> i32 { emit(core::ptr::addr_of_mut!(GLOBAL_OUT) as _, &[], a.get(0) as _, a.va(1)) });
// int ve2(char *out, const char *fmt, ...)
va_entry!(ve2 => |a| -> i32 { emit(a.get(0) as _, &[], a.get(1) as _, a.va(2)) });
// int ve3(char *out, int x1, const char *fmt, ...)
va_entry!(ve3 => |a| -> i32 { emit(a.get(0) as _, &[a.get(1) as i32], a.get(2) as _, a.va(3)) });
// int ve4(char *out, int x1, int x2, const char *fmt, ...)
va_entry!(ve4 => |a| -> i32 { emit(a.get(0) as _, &[a.get(1) as i32, a.get(2) as i32], a.get(3) as _, a.va(4)) });
// int ve5(char *out, int x1, int x2, int x3, const char *fmt, ...)
va_entry!(ve5 => |a| -> i32 {
    emit(a.get(0) as _, &[a.get(1) as i32, a.get(2) as i32, a.get(3) as i32], a.get(4) as _, a.va(5))
});
// int ve9(char *out, int x1..x7, const char *fmt, ...): fixed args spill past x0-x7 / rcx-r9.
va_entry!(ve9 => |a| -> i32 {
    let xs = [a.get(1) as i32, a.get(2) as i32, a.get(3) as i32, a.get(4) as i32,
              a.get(5) as i32, a.get(6) as i32, a.get(7) as i32];
    emit(a.get(0) as _, &xs, a.get(8) as _, a.va(9))
});

/// The generated-shim shape: `_v(fixed.., ap)` where `ap` points AT the va_list.
/// Pulls (i32, i64, f64-as-bits, *const c_char) in that order and prints them.
#[no_mangle]
pub unsafe extern "C" fn ve6_v(out: *mut c_char, x1: i32, x2: i32, x3: i32, x4: i32, ap: *mut c_void) -> i32 {
    let mut v = VaArgs::from_ptr(ap);
    let i: i32 = v.arg();
    let q: i64 = v.arg();
    let s: *const c_char = v.arg();
    let u: u32 = v.arg();
    _snprintf(out, CAP, c"%d,%d,%d,%d,|%d %I64d %s %u".as_ptr(), x1, x2, x3, x4, i, q, s, u)
}
// int ve6(char *out, int x1, int x2, int x3, int x4, int count, ...)
va_entry!(ve6 => |a| -> i32 {
    let mut va = a.va(6);
    ve6_v(a.get(0) as _, a.get(1) as i32, a.get(2) as i32, a.get(3) as i32, a.get(4) as i32,
          &mut va as *mut _ as *mut c_void)
});

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
