//! The archive over the ops/ crates (see Cargo.toml): this crate only links them in and adds
//! the panic runtime. Nothing here may define a cpprt symbol, or it would share a member with
//! the panic handler and lose the per-symbol laziness.
#![no_std]

extern crate cpprt_pure_virtual;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_delete;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_delete_array;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_delete_array_sized;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_delete_sized;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_guard_abort;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_guard_acquire;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_guard_release;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_new;
#[cfg(target_arch = "aarch64")]
extern crate cpprt_new_array;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

/// core's i386 `.eh_frame` names a personality routine; nothing here unwinds, so it is
/// never called.
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
