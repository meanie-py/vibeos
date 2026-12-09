//! d2d1 — Rust translation of dll/directx/wine/d2d1.
//! staticlib → libd2d1_rust.a, cohab-linked into the cmake-built d2d1
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 15 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh d2d1)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod d2d1 {
    pub mod bitmap_render_target;
    pub mod bitmap;
    pub mod brush;
    pub mod command_list;
    pub mod dc_render_target;
    pub mod device;
    pub mod effect;
    pub mod factory;
    pub mod geometry;
    pub mod hwnd_render_target;
    pub mod layer;
    pub mod mesh;
    pub mod state_block;
    pub mod stroke;
    pub mod wic_render_target;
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
