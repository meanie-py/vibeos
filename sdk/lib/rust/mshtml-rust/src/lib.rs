//! Wine MSHTML, translated module by module (rustconv, Haiku). Substrate: com-sys.
#![no_std]

pub mod prelude;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
