//! wbemprox — Rust translation of dll/win32/wbemprox.
//! staticlib → libwbemprox_rust.a, cohab-linked into the cmake-built wbemprox
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 14 TU(s)
//! the build actually compiles. Generated sources (wql.tab.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh wbemprox)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod wbemprox {
    pub mod builtin;
    pub mod class;
    pub mod main;
    pub mod process;
    pub mod qualifier;
    pub mod query;
    pub mod reg;
    pub mod security;
    pub mod service;
    pub mod services;
    pub mod sysrestore;
    pub mod table;
    pub mod wbemlocator;
    pub mod guid;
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
