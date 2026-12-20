//! d3dcompiler_43 — Rust translation of dll/directx/wine/d3dcompiler_43.
//! staticlib → libd3dcompiler_43_rust.a, cohab-linked into the cmake-built d3dcompiler_43_shims
//! (usermode module type `None`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 7 TU(s)
//! the build actually compiles, plus `asmshader`: the bison/flex front end (asmshader.y /
//! asmshader.l), hand-ported as the asmshader-rust crate.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

// The island, the shared prelude, blob.c and utils.c live in d3dcompiler-common-rust (d3d10 links
// them too); re-exported here so every `crate::types` / `crate::d3dcompiler_43::utils` path holds.
#[macro_use]
extern crate d3dcompiler_common_rust;
pub use d3dcompiler_common_rust::types;
pub mod prelude; // the shared prelude + this module's INITGUID storage

#[allow(clippy::module_inception)]
pub mod d3dcompiler_43 {
    pub mod asmparser;
    pub mod asmshader; // asmshader.l + asmshader.y, over asmshader-rust
    pub use d3dcompiler_common_rust::d3dcompiler_43::blob; // d3dcompiler-common-rust
    pub mod bytecodewriter;
    pub mod compiler;
    pub mod linker;
    pub mod reflection;
    pub use d3dcompiler_common_rust::d3dcompiler_43::utils; // d3dcompiler-common-rust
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
