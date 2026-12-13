use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[no_mangle]
pub static mut SHDOCVW_refCount: i32 = 0;
#[no_mangle]
pub static mut instance: HINSTANCE = core::ptr::null_mut();

pub unsafe extern "C" fn SHDOCVW_LockModule() {
    InterlockedIncrement(core::ptr::addr_of_mut!(SHDOCVW_refCount));
}

pub unsafe extern "C" fn SHDOCVW_UnlockModule() {
    InterlockedDecrement(core::ptr::addr_of_mut!(SHDOCVW_refCount));
}
