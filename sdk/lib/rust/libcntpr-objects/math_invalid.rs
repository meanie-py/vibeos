//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/math/__math_invalid.c (musl, arm64 only): a NaN that raises FE_INVALID.
//! `(x - x) / (x - x)` depends on the argument, so LLVM cannot fold it to a constant NaN
//! and drop the invalid-operation exception the callers (sqrt of a negative) rely on.
#![no_std]

#[no_mangle]
pub extern "C" fn __math_invalid(x: f64) -> f64 {
    (x - x) / (x - x)
}
