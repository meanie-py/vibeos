//! gcc-compat-rust — `sdk/lib/gcc-compat` in Rust: the runtime names llvm-mingw's libc++ and
//! libc++abi reference that ReactOS's msvcrt does not provide. One module per C file.
//!
//! A `va_list` is a plain `char *` on all three of our Windows targets (i386, amd64, arm64),
//! so a function that RECEIVES one and hands it on takes it as a pointer; only DEFINING a
//! C-variadic (`...`) function needs C, and none of these do.

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod guard_check_icall;
pub mod mingw_vsprintf;
#[cfg(feature = "rand_s")]
pub mod rand_s;
pub mod string_cch_copy_na;
pub mod ucrt_compat;

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
