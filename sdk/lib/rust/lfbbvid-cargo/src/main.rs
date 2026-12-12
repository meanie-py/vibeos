//! Empty bin shell: lfbbvid.dll has no entry point (like bootvid.dll, whose body
//! it shares); the 11 bootvid.spec `Vid*` exports come from libbootvid_rust.a.
//! Cargo needs a `main.rs` to drive the link; nothing here runs.

#![no_std]
#![no_main]
#![allow(internal_features)]

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
