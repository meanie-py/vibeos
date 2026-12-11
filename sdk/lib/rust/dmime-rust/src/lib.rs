//! dmime — Rust translation of dll/directx/wine/dmime.
//! staticlib → libdmime_rust.a, cohab-linked into the cmake-built dmime
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 16 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh dmime)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod dmime {
    pub mod audiopath;
    pub mod dmime_main;
    pub mod graph;
    pub mod lyricstrack;
    pub mod markertrack;
    pub mod midi;
    pub mod paramcontroltrack;
    pub mod performance;
    pub mod segment;
    pub mod segmentstate;
    pub mod segtriggertrack;
    pub mod seqtrack;
    pub mod sysextrack;
    pub mod tempotrack;
    pub mod timesigtrack;
    pub mod wavetrack;
    pub mod dmobject_h;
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
