//! zlib for the modules that are still C: libz-rs-sys under zlib's own names, and nothing else.
//! `zlib-difftest` grades the crate against vendor/zlib.
#![cfg_attr(not(test), no_std)]

pub use libz_rs_sys::*;
#[cfg(windows)]
extern crate process_heap_rust as _; // the global allocator `alloc` wants

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
