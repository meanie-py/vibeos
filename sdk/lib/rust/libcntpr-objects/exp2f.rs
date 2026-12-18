//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/math/exp2f.c: `powf(2, x)`. The base is read through a volatile load so
//! LLVM cannot fold `powf(2, x)` back into a call to this very function (the C shipped as
//! a one-instruction branch-to-self on arm64 once, before its `volatile`). `no_builtins`
//! keeps LLVM from recognising the libcall at all.
#![no_std]
#![no_builtins]

extern "C" {
    fn powf(x: f32, y: f32) -> f32;
}

static TWO: f32 = 2.0;

#[no_mangle]
pub unsafe extern "C" fn exp2f(x: f32) -> f32 {
    powf(core::ptr::read_volatile(&TWO), x)
}
