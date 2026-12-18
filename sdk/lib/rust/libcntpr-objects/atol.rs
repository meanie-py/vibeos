//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/string/atol.c for libcntpr: `atol` over `_atoi64` (cnt-rust's), and the
//! `_atoldbl` stub (the C's body is `#if 0`; it stores nothing and returns 0).
#![no_std]
#![allow(non_snake_case)]

extern "C" {
    fn _atoi64(s: *const u8) -> i64;
}

/// `long` is 32 bits on Windows; the C narrows `_atoi64`'s result with a cast.
#[no_mangle]
pub unsafe extern "C" fn atol(s: *const u8) -> i32 {
    _atoi64(s) as i32
}

#[no_mangle]
pub extern "C" fn _atoldbl(_value: *mut u8, _s: *mut u8) -> i32 {
    0
}
