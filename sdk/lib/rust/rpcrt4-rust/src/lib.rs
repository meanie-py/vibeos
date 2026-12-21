//! rpcrt4 — Rust translation of dll/win32/rpcrt4.
//! staticlib → librpcrt4_rust.a, cohab-linked into the cmake-built rpcrt4
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 23 TU(s)
//! the build actually compiles. Generated sources (epm_c.c, epm_guard.c, ndr_types_p.c, proxy.dlldata.c)
//! stay C and link alongside.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

pub mod types; // bindgen island, per arch (gen_driver_types.sh rpcrt4)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs
// The C-variadic entry points (va_entry! thunks over the `_v` twins).
mod va_entries;

#[allow(clippy::module_inception)]
pub mod rpcrt4 {
    pub mod cproxy;
    pub mod cpsf;
    pub mod ndr_clientserver;
    pub mod ndr_contexthandle;
    pub mod ndr_es;
    pub mod ndr_fullpointer;
    pub mod ndr_marshall;
    pub mod ndr_ole;
    pub mod ros_extra;
    pub mod rpc_assoc;
    pub mod rpc_async;
    pub mod rpc_binding;
    pub mod rpc_callattr;
    pub mod rpc_message;
    pub mod rpcrt4_main;
    pub mod rpc_transport;
    pub mod thunks;
    pub mod thunks_asm; // hand port of thunks.c/ndr_stubless.c __ASM_GLOBAL_FUNC blocks
    pub mod unix_func;
    pub mod cstub;
    pub mod ndr_stubless;
    pub mod rpc_server;
    pub mod rpc_epmap;
    pub mod ndr_typelib;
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
