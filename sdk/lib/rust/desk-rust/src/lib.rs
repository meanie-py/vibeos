//! desk — Rust translation of dll/cpl/desk.
//! staticlib → libdesk_rust.a, cohab-linked into the cmake-built desk
//! (usermode module type `cpl`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 20 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh desk)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
pub mod guid_data; // generated: tools/codegen guid-port desk-cargo

#[allow(clippy::module_inception)]
pub mod desk {
    pub mod advmon;
    pub mod appearance;
    pub mod background;
    pub mod classinst;
    pub mod desk;
    pub mod desktop;
    pub mod devsett;
    pub mod dibitmap;
    pub mod misc;
    pub mod preview;
    pub mod screensaver;
    pub mod advappdlg;
    pub mod effappdlg;
    pub mod settings;
    pub mod monslctl;
    pub mod general;
    pub mod draw;
    pub mod theme;
    pub mod muireg;
    // NO `pub mod guid;` — guid.c is an `initguid.h` TU whose whole job is EMITTING the
    // CLSIDs as data. It declares zero functions, so there is nothing to translate and it
    // stays C in the CMake source list (same call as ole32 and aclui). It was declared here
    // against a file that never existed, which is invisible to every gate: a parked crate is
    // not compiled, and no scanner opens a path that is absent. `scan_orphan_modules` now
    // reports exactly this, as [PHANTOM].

    // Not TUs of the CMake source list: `static __inline` bodies out of headers desk includes,
    // which therefore have no object file anywhere in the tree once the .c that inlined them
    // is flipped. Same placement as syssetup's src/syssetup/strsafe.rs.
    pub mod deskcplx;
    pub mod strsafe;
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
