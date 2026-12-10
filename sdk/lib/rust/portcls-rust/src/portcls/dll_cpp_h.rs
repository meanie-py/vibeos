use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllInitialize(Unknown: ULONG) -> ULONG {
    0
}

#[no_mangle]
pub unsafe extern "system" fn DllUnload() -> ULONG {
    0
}
