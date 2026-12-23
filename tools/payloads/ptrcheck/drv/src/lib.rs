//! ptrcheck.sys: a failed Rust pointer check inside a `try_except` reaches its handler.
//!
//! Every test runs in DriverEntry, in a driver built with the settings of a shipping one (fastfat).
//! The load fails if a test does, and ptrcheck.exe reports that. The i386 kernel is built without
//! the pointer checks, so there only the good pointer is tested.
#![no_std]

#[cfg(not(target_arch = "x86_64"))]
extern crate memcmp_op;

#[cfg(not(feature = "cell"))]
mod tests;

/// The name in the report. The harness expects these reports from ptrcheck-drv only.
const NAME: &str = if cfg!(feature = "unexpected") { "ptrcheck-unexpected" } else { env!("CARGO_PKG_NAME") };

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(NAME, info)
}
