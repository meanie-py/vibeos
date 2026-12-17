//! actxprxy — Rust translation of dll/win32/actxprxy.
//! staticlib → libactxprxy_rust.a, cohab-linked into the cmake-built actxprxy
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 1 TU(s)
//! the build actually compiles. Generated sources (actxprxy_activscp_p.c, actxprxy_comcat_p.c, actxprxy_docobj_p.c, actxprxy_hlink_p.c, actxprxy_htiface_p.c, actxprxy_htiframe_p.c, actxprxy_objsafe_p.c, actxprxy_ocmm_p.c, actxprxy_servprov_p.c, actxprxy_shldisp_p.c, actxprxy_shobjidl_p.c, actxprxy_urlhist_p.c, proxy.dlldata.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh actxprxy)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod actxprxy {
    pub mod usrmarshal;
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
