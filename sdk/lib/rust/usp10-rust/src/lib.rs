//! usp10 — Rust translation of dll/win32/usp10.
//! staticlib → libusp10_rust.a, cohab-linked into the cmake-built usp10
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 12 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh usp10)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod usp10 {
    pub mod bidi;
    pub mod bracket;
    pub mod breaking;
    pub mod direction;
    pub mod indic;
    pub mod indicsyllable;
    pub mod linebreak;
    pub mod mirror;
    pub mod opentype;
    pub mod shape;
    pub mod shaping;
    pub mod usp10;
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
