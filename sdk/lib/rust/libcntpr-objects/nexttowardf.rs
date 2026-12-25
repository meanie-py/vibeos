//! ORPHAN-BY-DESIGN: a standalone object, not a crate module: add_rust_object (sdk/cmake/gcc.cmake)
//! compiles this file alone into libcntpr (sdk/lib/rust/libcntpr-objects/README.md).
//! sdk/lib/crt/math/nexttowardf.c (musl), i386 only: amd64/arm64 take cnt-rust's, which the
//! no-SSE i386 kernel cell cannot build (an f32 return). `long double` is a double here:
//! gcc.cmake passes -mlong-double-64, and MSVC's is 64-bit too.
#![no_std]

use core::hint::black_box;

#[no_mangle]
pub extern "C" fn nexttowardf(x: f32, y: f64) -> f32 {
    let mut ux = x.to_bits();
    if x.is_nan() || y.is_nan() {
        return (x as f64 + y) as f32;
    }
    if x as f64 == y {
        return y as f32;
    }
    if x == 0.0 {
        ux = 1;
        if y.is_sign_negative() {
            ux |= 0x8000_0000;
        }
    } else if (x as f64) < y {
        ux = if x.is_sign_negative() { ux - 1 } else { ux + 1 };
    } else {
        ux = if x.is_sign_negative() { ux + 1 } else { ux - 1 };
    }
    let e = ux & 0x7f80_0000;
    // FORCE_EVAL: the arithmetic exists only to raise the IEEE flags.
    if e == 0x7f80_0000 {
        // overflow: ux is infinite and x is finite
        black_box(x + x);
    }
    if e == 0 {
        // underflow: ux is subnormal or zero
        let r = f32::from_bits(ux);
        black_box(x * x + r * r);
    }
    f32::from_bits(ux)
}
