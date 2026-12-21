//! riched20 — Rust translation of dll/win32/riched20.
//! staticlib → libriched20_rust.a, cohab-linked into the cmake-built riched20
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 19 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh riched20)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
// The C-variadic entry points (va_entry! thunks over the `_v` twins).
mod va_entries;

#[allow(clippy::module_inception)]
pub mod riched20 {
    pub mod caret;
    pub mod clipboard;
    pub mod context;
    pub mod editor;
    pub mod list;
    pub mod paint;
    pub mod para;
    pub mod reader;
    pub mod richole;
    pub mod row;
    pub mod run;
    pub mod string;
    pub mod style;
    pub mod table;
    pub mod txthost;
    pub mod txtsrv;
    pub mod undo;
    pub mod wrap;
    pub mod writer;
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
