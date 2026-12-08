//! quartz — Rust translation of dll/directx/wine/quartz.
//! staticlib → libquartz_rust.a, cohab-linked into the cmake-built quartz
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 17 TU(s)
//! the build actually compiles. Generated sources (proxy.dlldata.c, quartz_strmif_p.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh quartz)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod quartz {
    pub mod acmwrapper;
    pub mod avidec;
    pub mod decoder;
    pub mod dsoundrender;
    pub mod filesource;
    pub mod filtergraph;
    pub mod filtermapper;
    pub mod main;
    pub mod memallocator;
    pub mod parser;
    pub mod passthrough;
    pub mod systemclock;
    pub mod videorenderer;
    pub mod vmr7;
    pub mod vmr7_presenter;
    pub mod vmr9;
    pub mod window;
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
