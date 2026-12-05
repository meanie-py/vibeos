//! dbghelp — Rust translation of dll/win32/dbghelp.
//! staticlib → libdbghelp_rust.a, cohab-linked into the cmake-built dbghelp
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 22 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh dbghelp)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod dbghelp {
    pub mod coff;
    pub mod cpu_arm;
    pub mod cpu_arm64;
    pub mod cpu_i386;
    pub mod cpu_x86_64;
    pub mod dbghelp;
    pub mod dwarf;
    pub mod image;
    pub mod inflate;
    pub mod minidump;
    pub mod module;
    pub mod msc;
    pub mod path;
    pub mod pe_module;
    pub mod rosstubs;
    pub mod rsym;
    pub mod source;
    pub mod stabs;
    pub mod stack;
    pub mod storage;
    pub mod symbol;
    pub mod r#type;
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
