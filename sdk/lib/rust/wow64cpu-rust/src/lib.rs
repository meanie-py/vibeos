//! wow64cpu — Rust translation of dll/win32/wow64cpu.
//! staticlib → libwow64cpu_rust.a, cohab-linked into the cmake-built wow64cpu
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 1 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh wow64cpu)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

// wow64cpu.dll exists only on amd64 (dll/win32/wow64cpu/CMakeLists.txt: the heaven's-gate
// mode switch is x86-64-specific, and BTCpuResetToConsistentState reads amd64 CONTEXT).
#[cfg(target_arch = "x86_64")]
#[allow(clippy::module_inception)]
pub mod wow64cpu {
    pub mod wow64cpu;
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
