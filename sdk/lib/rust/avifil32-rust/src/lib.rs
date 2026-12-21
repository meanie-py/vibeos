//! avifil32 — Rust translation of dll/win32/avifil32.
//! staticlib → libavifil32_rust.a, cohab-linked into the cmake-built avifil32
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 11 TU(s)
//! the build actually compiles. Generated sources (avifil32_p.c, proxy.dlldata.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh avifil32)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
// The C-variadic entry points (va_entry! thunks over the `_v` twins).
mod va_entries;

#[allow(clippy::module_inception)]
pub mod hand_types {
    pub mod acmstream;
    pub mod api;
    pub mod avifile;
    pub mod editstream;
    pub mod extrachunk;
    pub mod factory;
    pub mod getframe;
    pub mod guid;
    pub mod icmstream;
    pub mod tmpfile;
    pub mod wavfile;
}

#[allow(clippy::module_inception)]
pub mod avifil32 {
    pub mod acmstream;
    pub mod api;
    pub mod avifile;
    pub mod editstream;
    pub mod extrachunk;
    pub mod factory;
    pub mod getframe;
    pub mod icmstream;
    pub mod tmpfile;
    pub mod wavfile;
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
