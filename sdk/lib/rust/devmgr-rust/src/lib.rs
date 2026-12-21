//! devmgr — Rust translation of dll/win32/devmgr.
//! staticlib → libdevmgr_rust.a, cohab-linked into the cmake-built devmgr
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 14 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh devmgr)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
// The C-variadic entry points (va_entry! thunks over the `_v` twins).
mod va_entries;

#[allow(clippy::module_inception)]
pub mod devmgr {
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod Node_cpp_h;
    pub mod Node_h_h;
    pub mod DeviceNode_cpp_h;
    pub mod DeviceNode_h_h;
    pub mod ClassNode_cpp_h;
    pub mod RootNode_cpp_h;
    pub mod RootNode_h_h;
    pub mod restypes_h_h;
    pub mod ResourceNode_cpp_h;
    pub mod ResourceTypeNode_cpp_h;
    pub mod DeviceView_cpp_h;
    pub mod DeviceView_h_h;
    pub mod MainWindow_h_h;
    pub mod MainWindow_cpp_h;
    pub mod properties_h_h;
    pub mod advprop_cpp_h;
    pub mod hwpage_cpp_h;
    pub mod hwresource_cpp_h;
    pub mod api_cpp_h;
    pub mod devprblm_cpp_h;
    pub mod misc_cpp_h;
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
