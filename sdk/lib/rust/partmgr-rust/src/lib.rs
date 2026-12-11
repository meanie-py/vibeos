#![no_std]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(clippy::all)]

// UNREFERENCED_PARAMETER is a macro in the DDK headers; an out-of-line no-op fn is an
// optimization barrier that can uncloak an ABI mismatch.
#[allow(unused_macros)]
macro_rules! UNREFERENCED_PARAMETER {
    ($($p:expr),* $(,)?) => {{ $( let _ = $p; )* }};
}

// PAGED_CODE() is the DDK's "pageable code" IRQL assertion (xdk/kefuncs.h): NOP_FUNCTION in
// a free build, and a no-op here. It is a macro, never a fn -- an out-of-line no-op call is an
// optimization barrier, and an `extern` one resolved by whichever crate happened to export it.
macro_rules! PAGED_CODE {
    () => {};
}

// partmgr.sys — Rust translation of the partition manager driver
// (drivers/storage/partmgr). staticlib -> libpartmgr_rust.a, cohab-linked into the
// cmake partmgr.sys with the translated .c (partition.c/partmgr.c/utils.c) commented
// out. guid.c stays C (DEFINE_GUID data symbols, declared extern in guids.rs).

pub mod types;
pub mod guids;
pub mod glue;
pub mod inlines;
pub mod ddk_shims;

pub mod partition;
pub mod partmgr;
pub mod utils;
pub mod guid_data; // generated: tools/codegen guid-port partmgr-cargo

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
