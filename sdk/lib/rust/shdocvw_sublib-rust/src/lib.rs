//! shdocvw_sublib — Rust translation of dll/win32/shdocvw.
//! staticlib → libshdocvw_sublib_rust.a, cohab-linked into the cmake-built shdocvw_sublib
//! (usermode module type `None`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 7 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh shdocvw_sublib)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod shdocvw_sublib {
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod atlwin_h_h;
    pub mod rosctrls_h_h;
    pub mod CNSCBand_h_h;
    pub mod CNSCBand_cpp_h;
    pub mod CFavBand_cpp_h;
    pub mod mrulist_cpp_h;
    pub mod utility_cpp_h;
    pub mod shdocvw_h_h;
    pub mod objects_cpp_h;
    pub mod winlist_cpp_h;
    pub mod CExplorerBand_cpp_h;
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
