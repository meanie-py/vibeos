//! windowscodecs — Rust translation of dll/win32/windowscodecs.
//! staticlib → libwindowscodecs_rust.a, cohab-linked into the cmake-built windowscodecs
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 34 TU(s)
//! the build actually compiles. Generated sources (proxy.dlldata.c, windowscodecs_wincodec_p.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh windowscodecs)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod windowscodecs {
    pub mod bmpdecode;
    pub mod bmpencode;
    pub mod clipper;
    pub mod clsfactory;
    pub mod colorcontext;
    pub mod colortransform;
    pub mod converter;
    pub mod ddsformat;
    pub mod decoder;
    pub mod encoder;
    pub mod fliprotate;
    pub mod gifformat;
    pub mod icoformat;
    pub mod imgfactory;
    pub mod info;
    pub mod libjpeg;
    pub mod libpng;
    pub mod libtiff;
    pub mod main;
    pub mod metadatahandler;
    pub mod metadataquery;
    pub mod palette;
    pub mod pngformat;
    pub mod propertybag;
    pub mod proxy;
    pub mod regsvr;
    pub mod scaler;
    pub mod setjmp_guard; // was rust_setjmp_shim.c
    pub mod stream;
    pub mod tgaformat;
    pub mod ungif;
    pub mod uuid;
    pub mod wincodecs_common;
    pub mod bitmap;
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
