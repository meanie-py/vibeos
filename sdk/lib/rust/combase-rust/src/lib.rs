//! combase — Rust translation of dll/win32/combase.
//! staticlib → libcombase_rust.a, cohab-linked into the cmake-built combase
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 11 TU(s)
//! the build actually compiles. Generated sources (combase_stubs.c, irpcss_c.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

// TWO islands. combase's own dcom.h (main group) and Wine's generated irpcss.h (rpc.c) both
// define OBJREF, ORPCTHIS, DUALSTRINGARRAY & co., and no TU includes both, so there is no
// legal merged island (§9.108). The prelude globs `types`; rpc.rs imports its irpcss.h
// types from `types_1` explicitly.
pub mod types; // bindgen island, per arch (gen_driver_types.sh combase)
pub mod types_1; // rpc.c's island (TYPES_STEM=types_1 gen_driver_types.sh combase-types_1)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod combase {
    pub mod apartment;
    pub mod combase;
    pub mod errorinfo;
    pub mod hglobalstream;
    pub mod malloc;
    pub mod marshal;
    pub mod roapi;
    pub mod rpc;
    pub mod string;
    pub mod stubmanager;
    pub mod usrmarshal;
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
