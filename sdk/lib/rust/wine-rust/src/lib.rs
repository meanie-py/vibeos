//! wine-rust — `sdk/lib/libwine` in Rust. One module per C file:
//!
//! | C               | Rust          |
//! |-----------------|---------------|
//! | config.c        | `config`      |
//! | debug_ros.c + debug.c | `debug` |
//! | loader.c        | `loader`      |
//! | path.c          | `path`        |
//! | register.c      | `register` (+ `guids`, the IIDs its ATL_INITGUID include defines) |
//!
//! isnan.c, isinf.c and isfinite.c compile to nothing here (msvcrt has all three) and
//! string.c is not in the build, so they have no Rust counterpart.
//!
//! C-variadic entry points (`wine_dbg_printf`, `wine_dbg_sprintf`, `wine_dbg_log`,
//! `ros_dbg_log`) cannot be DEFINED with `...` in stable Rust: each is a varargs-rust
//! `va_entry!` thunk (`va_entries`; sdk/lib/libwine/rust_varargs_shim.c until 2026-12-21)
//! making one call into the `libwine_*` va_list twins in `debug`. A `va_list`
//! is a plain `char *` on all three of our Windows targets, so it crosses as a pointer.

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod config;
pub mod debug;
pub mod guids;
pub mod loader;
pub mod path;
pub mod register;
pub mod win;
// The four C-variadic entry points (va_entry! thunks over debug.rs's libwine_dbg_v* bodies).
mod va_entries;

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
