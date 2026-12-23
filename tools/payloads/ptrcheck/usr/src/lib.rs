#![no_std]

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

/// Panics if `n` is not 0. The process ends with status 0xE0525354.
#[no_mangle]
pub extern "C" fn ptrcheck_panic(n: u32) {
    assert!(n == 0, "deliberate user-mode panic, n = {n}");
}
