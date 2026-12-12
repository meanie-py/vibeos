//! Empty bin shell: drmk.sys has no code of its own beyond the seven drmk.spec exports,
//! which come from libdrmk_rust.a. Cargo needs a `main.rs` to drive the link.

#![no_std]
#![no_main]
#![allow(internal_features)]

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
