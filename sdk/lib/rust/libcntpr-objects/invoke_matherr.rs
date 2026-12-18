//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/math/_invoke_matherr.c: the user `_matherr` hook (`__setusermatherr`) and
//! the call the math error paths make through it.
#![no_std]
#![allow(non_camel_case_types)]

#[repr(C)]
pub struct _exception {
    pub type_: i32,
    pub name: *mut u8,
    pub arg1: f64,
    pub arg2: f64,
    pub retval: f64,
}

type UserMathErrorFunctionPointer = Option<unsafe extern "C" fn(*mut _exception) -> i32>;

static mut USER_MATHERR: UserMathErrorFunctionPointer = None;

#[no_mangle]
pub unsafe extern "C" fn __setusermatherr(func: UserMathErrorFunctionPointer) {
    USER_MATHERR = func;
}

#[no_mangle]
pub unsafe extern "C" fn _invoke_matherr(
    type_: i32,
    name: *mut u8,
    arg1: f64,
    arg2: f64,
    retval: f64,
) -> i32 {
    match USER_MATHERR {
        Some(f) => {
            let mut excpt = _exception { type_, name, arg1, arg2, retval };
            f(&mut excpt)
        }
        None => 0,
    }
}
