//! d3dcompiler_43-rust's import surface: the shared d3dcompiler prelude (d3dcompiler-common-rust:
//! the bindgen island of d3dcompiler_private.h, debug macros, CRT externs), plus this module's
//! own INITGUID storage, which `rustconv port resolve` regenerates between the markers below.
pub use d3dcompiler_common_rust::prelude::*;

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_ID3D10Blob: GUID = GUID { Data1: 0x8ba5fb08, Data2: 0x5195, Data3: 0x40e2, Data4: [0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02] };
#[no_mangle]
pub static IID_ID3D11FunctionLinkingGraph: GUID = GUID { Data1: 0x54133220, Data2: 0x1ce8, Data3: 0x43d3, Data4: [0x82, 0x36, 0x98, 0x55, 0xc5, 0xce, 0xec, 0xff] };
#[no_mangle]
pub static IID_ID3D11Linker: GUID = GUID { Data1: 0x59a6cd0e, Data2: 0xe10d, Data3: 0x4c1f, Data4: [0x88, 0xc0, 0x63, 0xab, 0xa1, 0xda, 0xf3, 0x0e] };
// ==== end INITGUID storage ====
