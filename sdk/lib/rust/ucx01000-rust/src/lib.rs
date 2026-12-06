//! ucx01000 — Rust translation of drivers/usb/ucx01000.
//! staticlib → libucx01000_rust.a, cohab-linked into the cmake-built ucx01000
//! (kernel-mode module type `kmdfdriver`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 22 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh ucx01000)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod ucx01000 {
    pub mod wdf_contexts; // generated: WDF_DECLARE_CONTEXT_TYPE (wdf_contexts.py)
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod pipeio_cpp_h;
    pub mod ucxutil_h_h;
    pub mod smengine_h_h;
    pub mod crsm_cpp_h;
    pub mod crsm_h_h;
    pub mod hostreset_cpp_h;
    pub mod epsm_cpp_h;
    pub mod epsm_h_h;
    pub mod pipe_cpp_h;
    pub mod workitem_cpp_h;
    pub mod hostctl_h_h;
    pub mod hostctl_cpp_h;
    pub mod rhub_h_h;
    pub mod rhub_cpp_h;
    pub mod rhubpdo_cpp_h;
    pub mod hubinterface_cpp_h;
    pub mod pipe_h_h;
    pub mod devobj_h_h;
    pub mod devobj_cpp_h;
    pub mod devicemgmt_cpp_h;
    pub mod clientxrb_h_h;
    pub mod clientif_cpp_h;
    pub mod clientif_h_h;
    pub mod urbroute_cpp_h;
    pub mod userreq_cpp_h;
    pub mod classlib_cpp_h;
    pub mod driver_cpp_h;
    pub mod exports_cpp_h;
    pub mod urbroute_h_h;
    pub mod clientxrb_cpp_h;
    pub mod ucxutil_cpp_h;
    pub mod hostqueues_cpp_h;
    pub mod guid; // C data: `port data`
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
