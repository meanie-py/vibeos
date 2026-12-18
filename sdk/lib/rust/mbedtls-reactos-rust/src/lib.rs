//! mbedtls-reactos-rust — `sdk/lib/mbedtls_reactos`: what the vendored mbedTLS needs from
//! ReactOS that it cannot take from the platform. One module per C file.

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

pub mod entropy_hardware_poll;
pub mod strsafe_wrapper;

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
