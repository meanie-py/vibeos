//! vbscript — Rust translation of dll/win32/vbscript.
//! staticlib → libvbscript_rust.a, cohab-linked into the cmake-built vbscript_shims
//! (usermode module type `None`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 10 TU(s)
//! the build actually compiles. Generated sources (parser.tab.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh vbscript)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod vbscript {
    pub mod compile;
    pub mod global;
    pub mod interp;
    pub mod lex;
    pub mod regexp;
    pub mod utils;
    pub mod vbdisp;
    pub mod vbregexp;
    pub mod vbscript;
    pub mod vbscript_main;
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
