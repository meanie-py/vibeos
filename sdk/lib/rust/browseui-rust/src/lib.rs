//! browseui — Rust translation of dll/win32/browseui.
//! staticlib → libbrowseui_rust.a, cohab-linked into the cmake-built browseui_shims
//! (usermode module type `None`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 27 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh browseui)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod browseui {
    pub mod ACLCustomMRU;
    pub mod aclhistory;
    pub mod aclistisf;
    pub mod aclmulti;
    pub mod addressband;
    pub mod addresseditbox;
    pub mod bandproxy;
    pub mod basebarsite;
    pub mod brandband;
    pub mod browseui;
    pub mod browseuiord;
    pub mod CAutoComplete;
    pub mod CShellTaskScheduler;
    pub mod CTaskbarList;
    pub mod commonbrowser;
    pub mod desktopipc;
    pub mod globalfoldersettings;
    pub mod internettoolbar;
    pub mod parsecmdline;
    pub mod regtreeoptions;
    pub mod settings;
    pub mod shellbrowser;
    pub mod toolsband;
    pub mod travellog;
    pub mod CProgressDialog;
    pub mod CUserAssist;
    pub mod dllinstall;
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
