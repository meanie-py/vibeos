//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/misc/fltused.c: the marker MSVC-style objects that use floating point
//! reference, with the value MSVC's CRT gives it. Writable, as the C `int` is.
#![no_std]
#![allow(non_upper_case_globals)]

#[no_mangle]
pub static mut _fltused: i32 = 0x9875;
