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
    pub mod cpp_classes; // generated: rustconv port cppapp
    pub mod dllinstall_c;
    pub mod atlbase_h_h;
    pub mod atlwin_h_h;
    pub mod shellutils_h_h;
    pub mod settings_cpp_h;
    pub mod settings_h_h;
    pub mod ACLCustomMRU_cpp_h;
    pub mod aclhistory_cpp_h;
    pub mod aclistisf_cpp_h;
    pub mod aclmulti_cpp_h;
    pub mod aclmulti_h_h;
    pub mod addressband_cpp_h;
    pub mod addresseditbox_cpp_h;
    pub mod atltypes_h_h;
    pub mod rosctrls_h_h;
    pub mod CAutoComplete_h_h;
    pub mod CAutoComplete_cpp_h;
    pub mod bandproxy_cpp_h;
    pub mod brandband_cpp_h;
    pub mod internettoolbar_cpp_h;
    pub mod internettoolbar_h_h;
    pub mod commonbrowser_cpp_h;
    pub mod globalfoldersettings_h_h;
    pub mod globalfoldersettings_cpp_h;
    pub mod regtreeoptions_cpp_h;
    pub mod CShellTaskScheduler_cpp_h;
    pub mod CTaskbarList_cpp_h;
    pub mod CProgressDialog_cpp_h;
    pub mod CProgressDialog_h_h;
    pub mod CUserAssist_cpp_h;
    pub mod basebarsite_cpp_h;
    pub mod desktopipc_cpp_h;
    pub mod newatlinterfaces_h_h;
    pub mod shellbrowser_cpp_h;
    pub mod toolsband_cpp_h;
    pub mod travellog_cpp_h;
    pub mod browseui_cpp_h;
    pub mod browseuiord_cpp_h;
    pub mod parsecmdline_cpp_h;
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
