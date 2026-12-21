//! ORPHAN-BY-DESIGN: a crate root by `[lib] path` (seh2-volatile), and a standalone object:
//! add_rust_object (sdk/cmake/gcc.cmake) compiles this file alone into cmake's pseh
//! (sdk/lib/pseh/CMakeLists.txt), so it is no module of any crate.
//!
//! sdk/lib/pseh/dummy.c: the two globals pseh2's macros read through a volatile access
//! (sdk/include/reactos/libs/pseh/pseh2.h) when the compiler does no SEH of its own
//! (USE_DUMMY_PSEH, native SEH): `_SEH2_Volatile0` is the dead-code guard and
//! `_SEH2_VolatileExceptionCode` what `_SEH2_GetExceptionCode()` returns. One definition for
//! three consumers: cmake's libpseh, the cells' engine:pseh (reactos-link compiles this file
//! alone too) and pseh-rt (the kernel's pseh-rust, the CRT DLLs), so none can drift. It is an
//! OBJECT in the first two, never a staticlib: a staticlib carries its own `core`, and an
//! engine:pseh ahead of a kernel body then lent the body half its core symbols (duplicate
//! definitions against the body's own core, 2026-12-20).
#![no_std]
#![allow(non_upper_case_globals)]

// `static mut` so they land in writable .data exactly like the C `int x = ...;` (pseh2.h only
// reads them, through a volatile access). `#[used]` keeps them even in an object pulled for
// nothing else.
#[used]
#[no_mangle]
pub static mut _SEH2_Volatile0: i32 = 0;
#[used]
#[no_mangle]
pub static mut _SEH2_VolatileExceptionCode: i32 = 0xC000_0005_u32 as i32;
