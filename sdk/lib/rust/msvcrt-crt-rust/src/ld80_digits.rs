//! The decimal digits of an x87 extended value, for `$I10_OUTPUT`.
//!
//! Follows Windows 11's 32-bit msvcrt, measured on 11,000 values (2026-12-23): the value is
//! scaled into [0.1, 1) by a power of ten rounded to 80 bits, the product is rounded to 80 bits
//! and cut to 82 fraction bits, and one digit more than asked for is taken from it. That extra
//! digit decides the rounding and stays in the caller's buffer. The C went through a `double`
//! and `sprintf`, so it had 17 good digits where Windows has 21.

/// The most digits `$I10_OUTPUT` gives.
pub(crate) const MAX_DIGITS: usize = 21;

pub(crate) struct Digits {
    /// The value is `0.DDD` times ten to this.
    pub pos: i32,
    /// How many of `text` are the result; what follows is left over from rounding.
    pub len: usize,
    /// How many of `text` are written.
    pub written: usize,
    pub text: [u8; MAX_DIGITS + 1],
}

const ZERO: Digits = {
    let mut text = [0; MAX_DIGITS + 1];
    text[0] = b'0';
    Digits { pos: 0, len: 1, written: 1, text }
};

/// A positive number, `mant * 2^exp`, with the top bit of `mant` set. `exact` is false if
/// digits below `mant` were dropped.
struct Wide {
    mant: u128,
    exp: i32,
    exact: bool,
}

/// Holds 5^4951, the largest power needed, or its reciprocal to over 128 bits.
const WORDS: usize = 380;
const FIVE_13: u32 = 5u32.pow(13);

fn pow10(k: i32) -> Wide {
    let mut words = [0u32; WORDS];
    let mut left = k.unsigned_abs();
    let mut used;
    let mut exp = k;
    if k >= 0 {
        words[0] = 1;
        used = 1;
    } else {
        // 2^n / 5^|k|, n large enough to leave over 128 bits. Dividing in steps, dropping each
        // remainder, gives the same quotient as dividing once.
        used = (left as usize * 3 / 40 + 6).min(WORDS);
        words[used - 1] = 1 << 31;
        exp -= used as i32 * 32 - 1;
    }
    while left != 0 {
        let step = left.min(13);
        let five = if step == 13 { FIVE_13 } else { 5u32.pow(step) } as u64;
        left -= step;
        let mut carry = 0u64;
        if k >= 0 {
            for word in &mut words[..used] {
                carry += *word as u64 * five;
                *word = carry as u32;
                carry >>= 32;
            }
            if carry != 0 {
                words[used] = carry as u32;
                used += 1;
            }
        } else {
            for word in words[..used].iter_mut().rev() {
                carry = carry << 32 | *word as u64;
                *word = (carry / five) as u32;
                carry %= five;
            }
            while words[used - 1] == 0 {
                used -= 1;
            }
        }
    }
    let shift = words[used - 1].leading_zeros();
    let word = |i: usize| if i < used { words[used - 1 - i] } else { 0 };
    let mut mant = 0u128;
    for i in 0..4 {
        mant = mant << 32 | word(i) as u128;
    }
    if shift != 0 {
        mant = mant << shift | (word(4) >> (32 - shift)) as u128;
    }
    let below = word(4) << shift != 0 || (5..used).any(|i| word(i) != 0);
    Wide { mant, exp: exp + used as i32 * 32 - 128 - shift as i32, exact: k >= 0 && !below }
}

/// `value / 2^bits` to the nearest, ties to even. `below` is whether nonzero bits were dropped
/// under `value`.
fn round_off(value: u128, bits: u32, below: bool) -> u128 {
    let quotient = value >> bits;
    let rest = value & ((1 << bits) - 1);
    let half = 1 << (bits - 1);
    quotient + (rest > half || rest == half && (below || quotient & 1 != 0)) as u128
}

/// The digits of `mant * 2^exp`: `count` of them or, with `after_point`, that many after the
/// decimal point.
pub(crate) fn digits(mant: u64, exp: i32, count: i32, after_point: bool) -> Digits {
    if mant == 0 {
        return ZERO;
    }
    let shift = mant.leading_zeros();
    let (mant, exp) = (mant << shift, exp - shift as i32);

    // The value is in [2^top, 2^(top+1)), which holds at most one power of ten.
    let top = exp + 63;
    let mut pos = (top as i64 * 1_292_913_986 >> 32) as i32 + 1; // log10(2) * 2^32
    let limit = pow10(pos);
    let limit_top = limit.exp + 127;
    let wide = (mant as u128) << 64;
    if (top, wide) > (limit_top, limit.mant) || (top, wide) == (limit_top, limit.mant) && limit.exact {
        pos += 1;
    }

    let count = if after_point { count.saturating_add(pos) } else { count };
    if count < 0 || count == 0 && after_point {
        return ZERO;
    }
    let count = (count as usize).min(MAX_DIGITS);

    // scale: 80 bits, times 2^scale_exp.
    let power = pow10(-pos);
    let scale = round_off(power.mant, 48, !power.exact);
    let scale_exp = power.exp + 48;
    // mant * scale is `high * 2^40 + low`.
    let low = mant as u128 * (scale as u64 & 0xff_ffff_ffff) as u128;
    let high = mant as u128 * (scale >> 40) as u128 + (low >> 40);
    let low = low & 0xff_ffff_ffff;
    let bits = 128 - high.leading_zeros() + 40 - 80;
    let product = round_off(high, bits - 40, low != 0);
    // Rounding may reach 1; the digits stop just below it.
    let point = exp + scale_exp + bits as i32 + 82;
    let one = 1u128 << 82;
    let fraction = if point >= 0 { product << point } else { product >> -point };
    let mut fraction = fraction.min(one - 1);

    let mut text = [0u8; MAX_DIGITS + 1];
    for digit in &mut text[..=count] {
        fraction = (fraction << 3) + (fraction << 1);
        *digit = b'0' + (fraction >> 82) as u8;
        fraction &= one - 1;
    }

    let len = if text[count] >= b'5' {
        match text[..count].iter().rposition(|&d| d != b'9') {
            Some(last) => {
                text[last + 1..count].fill(b'0');
                text[last] += 1;
                last + 1
            }
            // All nines, or no digits: then the rounding digit itself is bumped, even past '9'.
            None => {
                text[..count].fill(b'0');
                text[0] += 1;
                pos += 1;
                1
            }
        }
    } else {
        match text[..count].iter().rposition(|&d| d != b'0') {
            Some(last) => last + 1,
            None => return ZERO,
        }
    };
    Digits { pos, len, written: count + 1, text }
}
