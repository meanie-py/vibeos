use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn __cxa_pure_virtual() {
    DbgBreakPoint();
}
