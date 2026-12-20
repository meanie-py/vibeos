//! d3d10 — Rust translation of dll/directx/wine/d3d10.
//! staticlib → libd3d10_rust.a, cohab-linked into the cmake-built d3d10
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 7 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh d3d10)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

// blob.c and utils.c of dll/directx/wine/d3dcompiler_43, which d3d10.dll compiles in as Wine
// does (D3DCreateBlob, D3DGetInputSignatureBlob, ...): linked from the shared crate.
use d3dcompiler_common_rust as _;

#[allow(clippy::module_inception)]
pub mod d3d10 {
    pub mod d3d10_main;
    pub mod effect;
    pub mod reflection; // d3dcompiler_43/reflection.c, its D3D_COMPILER_VERSION 0 arm
    pub mod shader;
    pub mod stateblock;
    pub mod utils_h;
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
