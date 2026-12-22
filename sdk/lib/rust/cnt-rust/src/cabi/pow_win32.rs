//! i386 ntdll's `pow` (feature `win32-pow`): musl's algorithm with 32-bit Windows' contract.
//!
//! It replaces `sdk/lib/crt/math/i386/pow_asm.s` (glibc's x87 body), which needs 64-bit
//! intermediates and so was wrong at the precision Windows runs every process at: with the
//! control word at 0x027F, `pow(0.9999999999999999, -9007199254740991.0)` gave 7.389, not
//! 2.718, and a negative base to an exponent of 2^63 or more gave NaN.
//!
//! The contract is what Windows 11's own 32-bit ntdll does (`tools/payloads/ntpow`, 2,524
//! rows; its msvcrt answers every row identically), and it is not C99's:
//!   * a NaN operand always gives a NaN, even `pow(NaN, 0)` and `pow(1, NaN)`, and always
//!     raises Invalid, quiet or not;
//!   * `pow(±1, -inf)` is the default NaN, while `pow(±1, +inf)` is 1;
//!   * the caller's rounding mode changes only an overflow, which stops at the largest finite
//!     value when the mode rounds toward it; every other result is rounded to nearest.
//! Known differences, kept: the last digit on ~3% of ordinary arguments (musl's is the
//! correctly rounded one nearly every time); Windows also raises Inexact on some exact zeros
//! and domain errors; and under a 24-bit x87 precision (Direct3D's) Windows' digits degrade
//! to single precision or worse, where these do not.

const F64_QUIET: u64 = 0x0008_0000_0000_0000;
const F64_SIGN: u64 = 0x8000_0000_0000_0000;
const F64_INF: u64 = 0x7FF0_0000_0000_0000;
const F64_ONE: u64 = 0x3FF0_0000_0000_0000;
const F64_FRAC: u64 = 0x000F_FFFF_FFFF_FFFF;

fn is_nan(b: u64) -> bool {
    b & !F64_SIGN > F64_INF
}

/// The x87's rule for an operation on NaNs: a quiet one beats a signalling one, then the
/// larger significand wins, then the positive one.
fn pick_nan(x: u64, y: u64) -> u64 {
    let r = match (is_nan(x), is_nan(y)) {
        (true, false) => x,
        (false, _) => y,
        _ => {
            let (qx, qy) = (x & F64_QUIET != 0, y & F64_QUIET != 0);
            if qx != qy {
                if qx { x } else { y }
            } else if x & F64_FRAC != y & F64_FRAC {
                if x & F64_FRAC > y & F64_FRAC { x } else { y }
            } else {
                x & y // equal payloads: negative only if both are
            }
        }
    };
    r | F64_QUIET
}

/// Raise Invalid the way an instruction does, so an unmasked one faults.
fn raise_invalid() {
    let z = core::hint::black_box(0u64);
    core::hint::black_box((super::math::fb64(z) / super::math::fb64(z)).to_bits());
}

/// The body, run with the x87 at 53 bits and round-to-nearest. The operands arrive as bits
/// (the same stack slots): loading a signalling NaN as a double would quiet it.
/// `cw` is the caller's control word.
extern "C" fn pow_rn53(x: u64, y: u64, cw: u32) -> f64 {
    if is_nan(x) || is_nan(y) {
        raise_invalid();
        return super::math::fb64(pick_nan(x, y));
    }
    if x & !F64_SIGN == F64_ONE && y == F64_INF | F64_SIGN {
        raise_invalid();
        return super::math::fb64(F64_SIGN | F64_INF | F64_QUIET);
    }
    let (r, err) = musl_math::pow(super::math::fb64(x), super::math::fb64(y));
    if err == musl_math::MathErr::Overflow {
        // The store raises Overflow and Inexact; the caller's mode then picks the value.
        let inf = core::hint::black_box(r.to_bits());
        let toward_zero = match cw >> 10 & 3 {
            0 => false,
            1 => inf & F64_SIGN == 0, // down
            2 => inf & F64_SIGN != 0, // up
            _ => true,
        };
        return super::math::fb64(if toward_zero { inf & F64_SIGN | (F64_INF - 1) } else { inf });
    }
    r
}

/// `double pow(double, double)`. Pins the x87 control word's precision (53 bits) and rounding
/// (nearest) around the body and restores the caller's: Direct3D leaves the precision at 24
/// bits, where musl's split arithmetic is no longer exact. The caller's exception masks stay.
#[unsafe(naked)]
#[no_mangle]
pub extern "C" fn pow(x: f64, y: f64) -> f64 {
    core::arch::naked_asm!(
        "push ebp",
        "mov ebp, esp",
        "sub esp, 8",
        "fnstcw word ptr [ebp - 4]",
        "movzx eax, word ptr [ebp - 4]",
        "mov dword ptr [ebp - 4], eax",
        "and eax, 0xf0ff",
        "or eax, 0x0200",
        "mov dword ptr [ebp - 8], eax",
        "push dword ptr [ebp - 4]",
        "push dword ptr [ebp + 20]",
        "push dword ptr [ebp + 16]",
        "push dword ptr [ebp + 12]",
        "push dword ptr [ebp + 8]",
        "fldcw word ptr [ebp - 8]",
        "call {body}",
        // Round to double here, under round-to-nearest, not in the caller's mode.
        "fstp qword ptr [esp]",
        "fld qword ptr [esp]",
        "fldcw word ptr [ebp - 4]",
        "leave",
        "ret",
        body = sym pow_rn53,
    )
}
