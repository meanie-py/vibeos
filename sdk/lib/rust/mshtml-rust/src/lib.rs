//! mshtml — Rust translation of dll/win32/mshtml.
//! staticlib → libmshtml_rust.a, cohab-linked into the cmake-built mshtml
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 73 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh mshtml)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod mshtml {
    pub mod conpoint;
    pub mod dispex;
    pub mod editor;
    pub mod hlink;
    pub mod htmlanchor;
    pub mod htmlarea;
    pub mod htmlattr;
    pub mod htmlbody;
    pub mod htmlcomment;
    pub mod htmlcurstyle;
    pub mod htmldoc;
    pub mod htmlelem;
    pub mod htmlelemcol;
    pub mod htmlembed;
    pub mod htmlevent;
    pub mod htmlform;
    pub mod htmlframe;
    pub mod htmlframebase;
    pub mod htmlgeneric;
    pub mod htmlhead;
    pub mod htmliframe;
    pub mod htmlimg;
    pub mod htmlinput;
    pub mod htmllink;
    pub mod htmllocation;
    pub mod htmlmeta;
    pub mod htmlnode;
    pub mod htmlobject;
    pub mod htmloption;
    pub mod htmlscreen;
    pub mod htmlscript;
    pub mod htmlselect;
    pub mod htmlstorage;
    pub mod htmlstyle;
    pub mod htmlstyle2;
    pub mod htmlstyle3;
    pub mod htmlstyleelem;
    pub mod htmlstylesheet;
    pub mod htmltable;
    pub mod htmltablecell;
    pub mod htmltablerow;
    pub mod htmltextarea;
    pub mod htmltextcont;
    pub mod htmltextnode;
    pub mod htmlwindow;
    pub mod ifacewrap;
    pub mod ipwindow;
    pub mod loadopts;
    pub mod main;
    pub mod mutation;
    pub mod navigate;
    pub mod npplugin;
    pub mod nsembed;
    pub mod nsevents;
    pub mod nsio;
    pub mod nsservice;
    pub mod olecmd;
    pub mod oleobj;
    pub mod olewnd;
    pub mod omnavigator;
    pub mod persist;
    pub mod pluginhost;
    pub mod propbag;
    pub mod protocol;
    pub mod script;
    pub mod secmgr;
    pub mod selection;
    pub mod service;
    pub mod task;
    pub mod txtrange;
    pub mod view;
    pub mod xmlhttprequest;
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
