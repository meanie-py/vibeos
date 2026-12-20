//! The archive over memcmp-op (see Cargo.toml): this crate only links it in and adds the panic
//! runtime. Nothing here may define memcmp, or it would share a member with the panic handler.
#![no_std]

extern crate memcmp_op;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
