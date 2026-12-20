//! Empty bin shell: tzres.dll has no entry point and no code, so nothing here runs.

#![no_std]
#![no_main]
#![allow(internal_features)]

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_lean::panic_lean(b"tzres-cargo\0", info)
}
