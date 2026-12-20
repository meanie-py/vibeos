//! d3dcompiler-common — what Wine compiles into more than one d3dcompiler-family DLL.
//!
//! - `types` + `prelude`: the bindgen island of d3dcompiler_private.h and its import surface
//!   (generated: `gen_driver_types.sh d3dcompiler_43`, `rustconv port resolve`).
//! - `d3dcompiler_43::{blob, utils}`: blob.c and utils.c. dll/directx/wine/d3dcompiler_43 builds
//!   them into every d3dcompiler_NN.dll (d3dcompiler_43-rust) and d3d10 builds them into
//!   d3d10.dll (d3d10-rust). Neither depends on D3D_COMPILER_VERSION.
//!
//! The module paths are the ones d3dcompiler_43-rust had, and it re-exports them, so its
//! `crate::prelude` and `crate::d3dcompiler_43::utils` paths are unchanged.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh d3dcompiler_43)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod d3dcompiler_43 {
    pub mod blob;
    pub mod utils;
}
