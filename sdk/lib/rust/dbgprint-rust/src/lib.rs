//! dbgprint-rust: the kernel's Rust-native debug-print infrastructure, hoisted
//! out of ntoskrnl-rust (crate-split Phase 1b). Holds the format-and-emit macros
//! plus the `dbgprint` runtime module. See Cargo.toml for the rationale.
//!
//! The macros are `#[macro_export]`, so `$crate` inside them resolves to THIS
//! crate — hence the runtime lives under `pub mod dbgprint` here, matching the
//! `$crate::dbgprint::…` paths the macros expand to. ntoskrnl-rust re-exports
//! both the macros and the module at its crate root (`pub use dbgprint_rust::…`)
//! so its ~530 `crate::dbg_print!(…)` / `crate::dbgprint::rust_*` call sites keep
//! working unchanged.

#![no_std]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

#[macro_use]
mod macros;
pub mod dbgprint;
