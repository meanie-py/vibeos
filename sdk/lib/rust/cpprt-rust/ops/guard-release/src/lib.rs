//! `__cxa_guard_release`: the guarded static is initialized, from sdk/lib/cpprt/arm64/cpprt.cpp. A crate of its own so it is an archive member
//! of its own: a module that defines `__cxa_guard_release` itself never pulls this one (see ../../src/lib.rs).
#![no_std]

#[export_name = "__cxa_guard_release"]
pub unsafe extern "C" fn guard_release(guard: *mut u8) {
    *guard = 1;
}
