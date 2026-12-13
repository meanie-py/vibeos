//! atl80 — Rust translation of dll/win32/atl80.
//! staticlib → libatl80_rust.a, cohab-linked into the cmake-built atl80
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 4 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh atl80)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod atl80 {
    // atl.c, atl_ax.c and registrar.c are atl.dll's own TUs (atl80 compiles them with
    // _ATL_VER_80): they stay C here (`port derive --keep-c`) until atl-rust lands and can
    // serve atl80 behind a feature, as xinput1_3-rust serves xinput1_4.
    pub mod atl80;
}

// staticlib needs a panic handler + eh personality (no_std cohab); std supplies them under test.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
