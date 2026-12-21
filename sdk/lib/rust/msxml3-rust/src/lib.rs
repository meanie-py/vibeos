//! msxml3 — Rust translation of dll/win32/msxml3.
//! staticlib → libmsxml3_rust.a, cohab-linked into the cmake-built msxml3
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 33 TU(s)
//! the build actually compiles. Generated sources (xslpattern.yy.c, xslpattern.tab.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh msxml3)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
// The C-variadic entry points (va_entry! thunks over the `_v` twins).
mod va_entries;

#[allow(clippy::module_inception)]
pub mod msxml3 {
    pub mod attribute;
    pub mod bsc;
    pub mod cdata;
    pub mod comment;
    pub mod dispex;
    pub mod docfrag;
    pub mod doctype;
    pub mod domdoc;
    pub mod domimpl;
    pub mod element;
    pub mod entityref;
    pub mod httprequest;
    pub mod main;
    pub mod mxnamespace;
    pub mod mxwriter;
    pub mod node;
    pub mod nodelist;
    pub mod nodemap;
    pub mod parseerror;
    pub mod pi;
    pub mod reactos;
    pub mod saxreader;
    pub mod schema;
    pub mod selection;
    pub mod stylesheet;
    pub mod text;
    pub mod xdr;
    pub mod xmldoc;
    pub mod xmlparser;
    pub mod xmlview;
    pub mod factory;
    pub mod uuid;
    pub mod entity;
    pub mod xmlregexp;
    pub mod xpath;
    pub mod notation;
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
