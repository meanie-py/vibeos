//! The standalone staticlib over `delayimp-rt` (the code; see its Cargo.toml): `delayimp-rt`'s
//! `#[no_mangle]` exports plus this crate's panic runtime. A CRT DLL takes `delayimp-rt` into its
//! own Rust graph instead, which already has one.
#![no_std]

extern crate delayimp_rt;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
