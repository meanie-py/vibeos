//! zlib for the modules that are still C: libz-rs-sys under zlib's own names, and nothing else.
//! `zlib-difftest` grades the crate against vendor/zlib.
//!
//! One difference for callers: inflate stores its own count of the whole stream in `total_out`,
//! where the C adds to what is there. A caller that sets `total_out` to 0 between two calls gets
//! the whole count back, not this call's. Take a call's lengths from `avail_in` and `avail_out`.
#![cfg_attr(not(test), no_std)]

pub use libz_rs_sys::*;
#[cfg(windows)]
extern crate process_heap_rust as _; // the global allocator `alloc` wants

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
