//! mpr — Rust translation of dll/win32/mpr.
//! staticlib → libmpr_rust.a, cohab-linked into the cmake-built mpr
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 6 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

// TWO islands. netspi.h (Wine's Win9x network-provider SPI, included by nps.c and the
// main group) and the PSDK's npapi.h (included by wnet.c) both define NOTIFYINFO, and no
// TU includes both, so there is no legal merged island (§9.108). The prelude globs
// `types`; wnet.rs imports its npapi.h types from `types_1` explicitly.
pub mod types; // bindgen island, per arch (gen_driver_types.sh mpr)
pub mod types_1; // wnet.c's island (TYPES_STEM=types_1 gen_driver_types.sh mpr-types_1)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod mpr {
    pub mod auth;
    pub mod mpr_main;
    pub mod multinet;
    pub mod nps;
    pub mod pwcache;
    pub mod wnet;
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
