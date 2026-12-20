//! Math + ctype leaves: sincos (math/sincos.c), round[f] (math/round[f].c),
//! exp2[f] (math/exp2[f].c), sqrtf (math/i386/sqrtf.c, i386 only),
//! isblank (misc/isblank.c), iswblank (misc/iswblank.c).
//!
//! The transcendental kernels delegate to msvcrt's libm; only the thin
//! wrappers live here (matching the C, which exists to satisfy Clang's
//! optimizer / GCC 11). i386 builds no-SSE (`.cargo/config.toml`), so the
//! f64/f32 arithmetic lowers to x87 — same as the C msvcrtex compile.

extern "C" {
    fn sin(x: f64) -> f64;
    fn cos(x: f64) -> f64;
    fn pow(b: f64, e: f64) -> f64;
    // i386 msvcrt exports no float forms: math.h makes powf an inline over pow there.
    #[cfg(not(target_arch = "x86"))]
    fn powf(b: f32, e: f32) -> f32;
    fn ceil(x: f64) -> f64;
    fn floor(x: f64) -> f64;
    fn ceilf(x: f32) -> f32;
    fn floorf(x: f32) -> f32;
    #[cfg(target_arch = "x86")]
    fn sqrt(x: f64) -> f64;
    // ctype classification (msvcrt).
    fn _isctype(c: i32, mask: i32) -> i32;
    fn iswctype(c: u16, mask: u16) -> i32;
}

const _BLANK: i32 = 0x40;

// math/sincos.c
#[no_mangle]
pub unsafe extern "C" fn sincos(x: f64, s: *mut f64, c: *mut f64) {
    *s = sin(x);
    *c = cos(x);
}

// math/round.c
#[no_mangle]
pub unsafe extern "C" fn round(arg: f64) -> f64 {
    if arg < 0.0 {
        ceil(arg - 0.5)
    } else {
        floor(arg + 0.5)
    }
}

// math/roundf.c
#[no_mangle]
pub unsafe extern "C" fn roundf(arg: f32) -> f32 {
    if arg < 0.0 {
        ceilf(arg - 0.5)
    } else {
        floorf(arg + 0.5)
    }
}

// math/exp2[f].c — LLVM rewrites pow(2, x) as exp2(x), which here is a call to the function
// itself. The base must therefore be unknown to it. A `static` is not enough, `mut` or not:
// nothing in this crate writes it, so LLVM proves it constant, and the resulting endless
// recursion is undefined behaviour it then deletes (exp2 returned 0 on i386 and x on x64, and
// spun for large x: dsound was silent, calc's 2^x was wrong). Only a volatile read hides the
// value. It reads the bits, because i386 has no SSE
// and `black_box`, `read_volatile::<f64>` and `from_bits` all pass or return a float by value.
static TWO_F64: u64 = 2.0f64.to_bits();
#[cfg(not(target_arch = "x86"))]
static TWO_F32: u32 = 2.0f32.to_bits();

#[no_mangle]
pub unsafe extern "C" fn exp2(x: f64) -> f64 {
    let two = core::ptr::read_volatile(&raw const TWO_F64);
    pow(*(&raw const two as *const f64), x)
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "C" fn exp2f(x: f32) -> f32 {
    exp2(x as f64) as f32
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn exp2f(x: f32) -> f32 {
    let two = core::ptr::read_volatile(&raw const TWO_F32);
    powf(*(&raw const two as *const f32), x)
}

// math/i386/sqrtf.c
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "C" fn sqrtf(x: f32) -> f32 {
    sqrt(x as f64) as f32
}

// misc/isblank.c
#[no_mangle]
pub unsafe extern "C" fn isblank(c: i32) -> i32 {
    (_isctype(c, _BLANK) != 0 || c == b'\t' as i32) as i32
}

// misc/iswblank.c — wint_t is 16-bit on Windows.
#[no_mangle]
pub unsafe extern "C" fn iswblank(c: u16) -> i32 {
    (iswctype(c, _BLANK as u16) != 0 || c == b'\t' as u16) as i32
}
