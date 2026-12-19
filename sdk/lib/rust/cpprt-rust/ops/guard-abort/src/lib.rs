//! `__cxa_guard_abort`: initialization threw; let the next pass retry, from sdk/lib/cpprt/arm64/cpprt.cpp. A crate of its own so it is an archive member
//! of its own: a module that defines `__cxa_guard_abort` itself never pulls this one (see ../../src/lib.rs).
#![no_std]

#[export_name = "__cxa_guard_abort"]
pub unsafe extern "C" fn guard_abort(guard: *mut u8) {
    *guard = 0;
}
