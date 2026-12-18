//! rshell — Rust translation of base/shell/rshell.
//! staticlib → librshell_rust.a, cohab-linked into the cmake-built rshell
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 2 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh rshell)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod rshell {
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod atlwin_h_h;
    pub mod CQuickLaunchBand_cpp_h;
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

// rshell.dll's module lock, exported for the crates linked into it whose objects hold it too:
// shellbars-rust (atl_rust's `guest-module-lock`). One count per DLL, as C++'s gModule.
atl_rust::export_module_lock!();
