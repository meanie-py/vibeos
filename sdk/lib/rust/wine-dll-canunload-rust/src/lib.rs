//! `dll_canunload.c` (LGPL, Copyright 2016 Alexandre Julliard): a module that keeps no
//! unloadable state never lets COM unload it.

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

const S_FALSE: i32 = 1;

#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> i32 {
    S_FALSE
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
