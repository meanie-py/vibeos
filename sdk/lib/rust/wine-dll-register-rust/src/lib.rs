//! `dll_register.c` (LGPL, Copyright 2016 Alexandre Julliard): DllRegisterServer and
//! DllUnregisterServer for modules whose registration is all `WINE_REGISTRY` resources.

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_upper_case_globals)]

use core::ffi::c_void;

extern "C" {
    /// The linker's `IMAGE_DOS_HEADER __ImageBase`: the module this code is linked into.
    static __ImageBase: u8;
    // wine-rust (register.rs)
    fn __wine_register_resources(module: *mut c_void) -> i32;
    fn __wine_unregister_resources(module: *mut c_void) -> i32;
}

fn image_base() -> *mut c_void {
    // Only the address is taken, which is safe.
    core::ptr::addr_of!(__ImageBase) as *mut c_void
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> i32 {
    __wine_register_resources(image_base())
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> i32 {
    __wine_unregister_resources(image_base())
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
