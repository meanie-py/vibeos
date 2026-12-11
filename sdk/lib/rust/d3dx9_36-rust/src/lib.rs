//! d3dx9_36 — Rust translation of dll/directx/wine/d3dx9_36.
//! staticlib → libd3dx9_36_rust.a, cohab-linked into the cmake-built d3dx9_36_shims
//! (usermode module type `None`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 19 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh d3dx9_36)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod d3dx9_36 {
    pub mod animation;
    pub mod core;
    pub mod d3dx_helpers;
    pub mod effect;
    pub mod font;
    pub mod line;
    pub mod main;
    pub mod math;
    pub mod mesh;
    pub mod preshader;
    pub mod render;
    pub mod shader;
    pub mod skin;
    pub mod sprite;
    pub mod surface;
    pub mod texture;
    pub mod util;
    pub mod volume;
    pub mod xfile;
    pub mod bcdec_h;
    pub mod d3dx9_private_h;
    pub mod d3dx_helpers_h;
    pub mod stb_dxt_h;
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
