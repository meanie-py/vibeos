//! aclui — Rust translation of dll/win32/aclui.
//! staticlib → libaclui_rust.a, cohab-linked into the cmake-built aclui
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 5 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh aclui)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
pub mod guid_data; // generated: tools/codegen guid-port aclui-cargo

#[allow(clippy::module_inception)]
pub mod aclui {
    pub mod aclui;
    pub mod checklist;
    pub mod misc;
    pub mod sidcache;
    // guid.c is absent on purpose and stays compiled as C: it is `#include <initguid.h>` plus
    // headers and says so itself — "NO CODE HERE, THIS IS JUST REQUIRED FOR THE GUID
    // DEFINITIONS". Macro-generated data, nothing for `rustconv translate` to buy.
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

// The C-variadic entry point (a va_entry! thunk over its `_v` twin).
mod va_entries;
