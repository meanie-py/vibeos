//! msi — Rust translation of dll/win32/msi.
//! staticlib → libmsi_rust.a, cohab-linked into the cmake-built msi
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 39 TU(s)
//! the build actually compiles. Generated sources (cond.tab.c, sql.tab.c, msiserver_i.c, winemsi_c.c, winemsi_s.c, winemsi_guard.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh msi)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
// The C-variadic entry points (va_entry! thunks over the `_v` twins).
mod va_entries;

#[allow(clippy::module_inception)]
pub mod msi {
    pub mod action;
    pub mod alter;
    pub mod appsearch;
    pub mod assembly;
    pub mod automation;
    pub mod classes;
    pub mod create;
    pub mod database;
    pub mod delete;
    pub mod dialog;
    pub mod distinct;
    pub mod drop;
    pub mod files;
    pub mod font;
    pub mod format;
    pub mod handle;
    pub mod insert;
    pub mod install;
    pub mod media;
    pub mod msi;
    pub mod msi_main;
    pub mod msiquery;
    pub mod package;
    pub mod patch;
    pub mod record;
    pub mod registry;
    pub mod script;
    pub mod select;
    pub mod source;
    pub mod storages;
    pub mod streams;
    pub mod string;
    pub mod table;
    pub mod tokenize;
    pub mod update;
    pub mod upgrade;
    pub mod r#where;
    pub mod custom;
    pub mod suminfo;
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
