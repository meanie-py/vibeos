//! `rust_eh_personality`, defined once for every Rust image.
//!
//! No Rust frame unwinds here (`panic = "abort"`), but the precompiled `core` names this function
//! as the exception handler of some of its own, `panic_nounwind_fmt` among them. The NT exception
//! dispatcher therefore calls it for every exception that passes through one, and uses what it
//! returns. Each crate used to define it with an empty body: the return register held garbage,
//! and the dispatcher raised STATUS_INVALID_DISPOSITION, again through the same frame.
//!
//! `scan_own_eh_personality` rejects any other definition.
//!
//! Host tests link Linux's std, which has its own, so there this crate is empty.
#![cfg(not(target_os = "linux"))]
#![no_std]

/// `EXCEPTION_DISPOSITION::ExceptionContinueSearch`, for a search and for an unwind alike: these
/// frames handle nothing and have nothing to clean up.
const DISPOSITION_CONTINUE_SEARCH: i32 = 1;

#[no_mangle]
pub extern "C" fn rust_eh_personality() -> i32 {
    DISPOSITION_CONTINUE_SEARCH
}
