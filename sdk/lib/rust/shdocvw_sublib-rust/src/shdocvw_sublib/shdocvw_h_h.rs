use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// shdocvw.h DECLARES these (`extern LONG SHDOCVW_refCount;`, `EXTERN_C HINSTANCE instance;`);
// shdocvw_main.c defines them, and its port (shdocvw-rust) is the module's other body crate.
// A second definition here was a duplicate symbol that --allow-multiple-definition would
// have settled silently by link order.
extern "C" {
    pub static mut SHDOCVW_refCount: LONG;
    pub static mut instance: HINSTANCE;
}

pub unsafe extern "C" fn SHDOCVW_LockModule() {
    InterlockedIncrement(core::ptr::addr_of_mut!(SHDOCVW_refCount));
}

pub unsafe extern "C" fn SHDOCVW_UnlockModule() {
    InterlockedDecrement(core::ptr::addr_of_mut!(SHDOCVW_refCount));
}
