//! `__cxa_guard_acquire`: 1 if the guarded static still needs initializing, else 0. Single-threaded, as the C is, from sdk/lib/cpprt/arm64/cpprt.cpp. A crate of its own so it is an archive member
//! of its own: a module that defines `__cxa_guard_acquire` itself never pulls this one (see ../../src/lib.rs).
#![no_std]

#[export_name = "__cxa_guard_acquire"]
pub unsafe extern "C" fn guard_acquire(guard: *mut u8) -> i32 {
    if *guard != 0 { 0 } else { 1 }
}
