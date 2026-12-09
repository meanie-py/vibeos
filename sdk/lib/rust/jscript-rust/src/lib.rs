//! jscript — Rust translation of dll/win32/jscript.
//! staticlib → libjscript_rust.a, cohab-linked into the cmake-built jscript
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 27 TU(s)
//! the build actually compiles. Generated sources (cc_parser.tab.c, parser.tab.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh jscript)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

// decode.c, translated before `port` existed; self-contained, already the live decode_source.
mod decode;

#[allow(clippy::module_inception)]
pub mod jscript {
    pub mod activex;
    pub mod array;
    pub mod arraybuf;
    pub mod bool;
    pub mod compile;
    pub mod date;
    pub mod dispex;
    pub mod engine;
    pub mod enumerator;
    pub mod error;
    pub mod function;
    pub mod global;
    pub mod jscript;
    pub mod jscript_main;
    pub mod json;
    pub mod jsregexp;
    pub mod jsstr;
    pub mod jsutils;
    pub mod lex;
    pub mod math;
    pub mod number;
    pub mod object;
    pub mod regexp;
    pub mod set;
    pub mod string;
    pub mod vbarray;
    pub mod guid;
    pub mod regexp_h;
    pub mod engine_h;
    pub mod parser_h;
    pub mod jscript_h;
    pub mod jsval_h;
    pub mod jsstr_h;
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
