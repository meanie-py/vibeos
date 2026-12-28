//! Which pixels GDI's round shapes cover, as Windows 11 draws them. Pure integer code without
//! allocation or panics; win32k sends the runs to the engine. ALGORITHM.md has the sources, the
//! measurements and what is known to differ.
#![no_std]
#![forbid(unsafe_code)]

mod recent;
mod shapes;
pub use recent::{Recent, Shape};
pub use shapes::*;

/// Where the ray from the middle of `r` through `p` meets the ellipse in `r`: the end of a
/// chord's or pie's straight side. None if the ray has no direction or the shape is too large to
/// be drawn.
pub fn on_curve(r: Rect, p: (i32, i32)) -> Option<(i32, i32)> {
    // Twice the middle and twice the half axes, to stay with whole numbers.
    let (w, h) = (
        r.right as i128 - r.left as i128,
        r.bottom as i128 - r.top as i128,
    );
    let (mx, my) = (
        r.left as i128 + r.right as i128,
        r.top as i128 + r.bottom as i128,
    );
    let (dx, dy) = (2 * p.0 as i128 - mx, 2 * p.1 as i128 - my);
    if w <= 0 || h <= 0 || w >= 1 << 27 || h >= 1 << 27 {
        return None;
    }
    // Unsigned, and with a checked division: nothing here can end in a panic.
    let square = |v: i128| v.unsigned_abs() * v.unsigned_abs();
    let far = (square(dx * h) + square(dy * w)).isqrt() as i128;
    let at = |middle: i128, d: i128| {
        let v = (middle * far + d * w * h).checked_div_euclid(2 * far)?;
        Some(v as i32)
    };
    Some((at(mx, dx)?, at(my, dy)?))
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
