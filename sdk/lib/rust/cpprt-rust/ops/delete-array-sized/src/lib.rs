//! `operator delete[](void*, size_t)` (C++14 sized), from sdk/lib/cpprt/arm64/cpprt.cpp. A crate of its own so it is an archive member
//! of its own: a module that defines `_ZdaPvy` itself never pulls this one (see ../../src/lib.rs).
#![no_std]

use core::ffi::c_void;

extern "C" {
    fn free(ptr: *mut c_void);
}

#[export_name = "_ZdaPvy"]
pub unsafe extern "C" fn delete_array_sized(ptr: *mut c_void, _size: usize) {
    free(ptr)
}
