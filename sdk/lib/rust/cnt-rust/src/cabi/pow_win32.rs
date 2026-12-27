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

use super::x87_nan::{is_nan, pick_nan, F64_INF, F64_QUIET, F64_SIGN};

/// The NaN of an invalid operation on an x86, sign bit set. A constant, because SSE code gets it
/// from the processor, and an arm64 host running this DLL answers with the positive one.
const F64_INDEFINITE: u64 = F64_SIGN | F64_INF | F64_QUIET;

const F64_ONE: u64 = 0x3FF0_0000_0000_0000;

/// ntdll's errno: EDOM for every NaN result, ERANGE for a pole or an overflow.
fn set_errno(_e: i32) {
    #[cfg(feature = "ntdll-errno")]
    super::math::set_errno(_e);
}

/// The body, run with both units at 53 bits and round-to-nearest. The operands arrive as bits
/// (the same stack slots): loading a signalling NaN as a double would quiet it.
/// `cw` is the caller's control word.
extern "C" fn pow_rn53(x: u64, y: u64, cw: u32) -> f64 {
    if is_nan(x) || is_nan(y) {
        set_errno(33);
        return super::math::fb64(pick_nan(x, y));
    }
    if x & !F64_SIGN == F64_ONE && y == F64_INF | F64_SIGN {
        set_errno(33);
        return super::math::fb64(F64_INDEFINITE);
    }
    let (r, err) = musl_math::pow(super::math::fb64(x), super::math::fb64(y));
    match err {
        musl_math::MathErr::None | musl_math::MathErr::Underflow => {}
        musl_math::MathErr::Domain => {
            set_errno(33);
            return super::math::fb64(F64_INDEFINITE);
        }
        _ => set_errno(34),
    }
    if err == musl_math::MathErr::Overflow {
        // The arithmetic raised Overflow and Inexact; the caller's mode then picks the value.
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
///
/// The body computes in SSE2, and Windows' in x87: a program finds the exceptions in the x87
/// status word, and its MXCSR as it was. So the body runs on a default MXCSR of its own, and what
/// that collected is put in the status word, where an unmasked one faults at the next x87
/// instruction, as after any x87 arithmetic. Invalid is not taken from there but from the result:
/// FEX, which runs this DLL on arm64, keeps no flags in MXCSR.
///
/// Windows raises Invalid exactly when the result is a NaN, a quiet NaN argument included, where
/// IEEE 754 would raise nothing: of the 1,775 rows recorded from Windows 11 (win11_pow.inc), 332
/// have both and 1,443 neither.
#[unsafe(naked)]
#[no_mangle]
pub extern "C" fn pow(x: f64, y: f64) -> f64 {
    core::arch::naked_asm!(
        "push ebp",
        "mov ebp, esp",
        "sub esp, 16",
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
        "stmxcsr dword ptr [ebp - 12]",
        "mov dword ptr [ebp - 16], 0x1f80",
        "ldmxcsr dword ptr [ebp - 16]",
        "call {body}",
        // Round to double here, under round-to-nearest, not in the caller's mode.
        "fstp qword ptr [esp]",
        "stmxcsr dword ptr [ebp - 16]",
        "ldmxcsr dword ptr [ebp - 12]",
        // The flags have the same places in both words. Denormal is left out: which
        // step meets a small operand differs from Windows' algorithm.
        "mov eax, dword ptr [ebp - 16]",
        "and eax, 0x3d",
        "mov ecx, dword ptr [esp + 4]",
        "and ecx, 0x7fffffff",
        "cmp ecx, 0x7ff80000",
        "jb 3f",
        "or eax, 1",
        "3:",
        "test eax, eax",
        "jz 2f",
        "sub esp, 28",
        "fnstenv [esp]",
        "or dword ptr [esp + 4], eax",
        "fldenv [esp]",
        "add esp, 28",
        "2:",
        "fld qword ptr [esp]",
        "fldcw word ptr [ebp - 4]",
        "leave",
        "ret",
        body = sym pow_rn53,
    )
}
