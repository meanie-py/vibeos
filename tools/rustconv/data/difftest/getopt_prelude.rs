//! Host stand-in for getopt-rust's `crate::prelude`. The shipping one re-exports a Windows
//! bindgen island; getopt.rs reaches everything it calls through `use crate::prelude::*`, so
//! this is the one surface it sees on the host. Every extern resolves to getopt_env.c, which
//! the genuine C links too, or to host libc for the byte routines.
#![allow(dead_code, non_camel_case_types, non_snake_case)]

pub use core::ffi::{c_char, c_int, c_void};

pub type size_t = usize;

/// Opaque: getopt only passes `__iob_func() + 2` (stderr) along to fprintf/vfprintf.
#[repr(C)]
pub struct FILE {
    _opaque: [u8; 48],
}

/// getopt.h's `struct option` (same field order and C types as the island's).
#[repr(C)]
pub struct option {
    pub name: *const c_char,
    pub has_arg: c_int,
    pub flag: *mut c_int,
    pub val: c_int,
}

pub const NULL: *mut c_void = core::ptr::null_mut();
pub const BADCH: i32 = 0x3F; // getopt.c
pub const INORDER: i32 = 1; // getopt.c
// getopt.h:75-77 (the island spells them u32, as here)
pub const no_argument: u32 = 0;
pub const required_argument: u32 = 1;
pub const optional_argument: u32 = 2;

unsafe extern "C" {
    pub fn warnx(fmt: *const i8, ...);
    pub fn __iob_func() -> *mut FILE;
    pub fn __p___argv() -> *mut *mut *mut c_char;
    pub fn fprintf(stream: *mut FILE, format: *const c_char, ...) -> c_int;
    pub fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    pub fn strlen(s: *const c_char) -> size_t;
    pub fn strncmp(a: *const c_char, b: *const c_char, n: size_t) -> c_int;
    /// getopt_env.c's driver: the graded function on both sides (see its header).
    pub fn getopt_drive(case_id: u32, step: u32, mode: u32) -> u64;
}

#[macro_export]
macro_rules! _DIAGASSERT {
    ($($t:tt)*) => {};
}
