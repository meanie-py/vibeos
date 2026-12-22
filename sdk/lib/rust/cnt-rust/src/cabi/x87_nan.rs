//! Which NaN 32-bit Windows' `pow` returns: ntdll's (`pow_win32.rs`) and msvcrt's (`math.rs`).

pub(super) const F64_QUIET: u64 = 0x0008_0000_0000_0000;
pub(super) const F64_SIGN: u64 = 0x8000_0000_0000_0000;
pub(super) const F64_INF: u64 = 0x7FF0_0000_0000_0000;
const F64_FRAC: u64 = 0x000F_FFFF_FFFF_FFFF;

pub(super) fn is_nan(b: u64) -> bool {
    b & !F64_SIGN > F64_INF
}

/// The x87's rule for an operation on NaNs: a quiet one beats a signalling one, then the
/// larger significand wins, then the positive one.
pub(super) fn pick_nan(x: u64, y: u64) -> u64 {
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
