//! `operator delete(void*)`, from sdk/lib/cpprt/arm64/cpprt.cpp. A crate of its own so it is an archive member
//! of its own: a module that defines `_ZdlPv` itself never pulls this one (see ../../src/lib.rs).
#![no_std]

use core::ffi::c_void;

extern "C" {
    fn free(ptr: *mut c_void);
}

#[export_name = "_ZdlPv"]
pub unsafe extern "C" fn delete(ptr: *mut c_void) {
    free(ptr)
}
