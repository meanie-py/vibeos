//! `operator new[](size_t)`, from sdk/lib/cpprt/arm64/cpprt.cpp. A crate of its own so it is an archive member
//! of its own: a module that defines `_Znay` itself never pulls this one (see ../../src/lib.rs).
#![no_std]

use core::ffi::c_void;

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
}

#[export_name = "_Znay"]
pub unsafe extern "C" fn new_array(size: usize) -> *mut c_void {
    malloc(size)
}
