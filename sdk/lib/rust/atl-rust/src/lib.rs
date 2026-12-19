//! atl — Rust translation of dll/win32/atl.
//! staticlib → libatl_rust.a, cohab-linked into the cmake-built atl
//! (usermode module type `win32dll`).
//!
//! Module map mirrors the CMakeLists source list exactly — the 4 TU(s)
//! the build actually compiles. Generated sources (none)
//! stay C and link alongside.
//!
//! One crate, three DLLs, as xinput1_3-rust serves xinput1_4: atl.c, atl_ax.c and
//! registrar.c are compiled by atl, atl80 and atl100 with different `_ATL_VER`s, which
//! change struct layouts (wine/atlbase.h, atlcom.h) and add or remove whole exports.
//! The cargo feature picks the version (`prelude::ATL_VER`):
//!   (none)   atl.dll    _ATL_VER_30   + atl30.c
//!   `atl80`  atl80.dll  _ATL_VER_80   + dll/win32/atl80/atl80.c
//!   `atl100` atl100.dll _ATL_VER_100
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

#[cfg(all(feature = "atl80", feature = "atl100"))]
compile_error!("atl-rust: `atl80` and `atl100` select different _ATL_VERs; enable at most one");

pub mod types; // bindgen island, per arch (gen_driver_types.sh atl)
#[macro_use]
pub mod prelude; // the ONE import surface: types glob + debug macros + CRT externs

#[allow(clippy::module_inception)]
pub mod atl {
    pub mod atl;
    // atl30.c (the ATL 3.0 _ATL_MODULEW API) is in atl.dll's source list only.
    #[cfg(not(any(feature = "atl80", feature = "atl100")))]
    pub mod atl30;
    pub mod atl_ax;
    pub mod registrar;
}

// atl80.dll's own TU: dll/win32/atl80/atl80.c (AtlComModuleRegisterServer).
#[cfg(feature = "atl80")]
#[allow(clippy::module_inception)]
pub mod atl80 {
    pub mod atl80;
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
