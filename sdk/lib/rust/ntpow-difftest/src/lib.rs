//! cnt-rust's `pow_win32.rs`, compiled as its own crate for the harness in tests/diff.rs.
#![cfg(target_arch = "x86")]

mod math {
    /// cnt-rust `cabi/math.rs`'s helper of the same name.
    pub(super) extern "C" fn fb64(b: u64) -> f64 {
        f64::from_bits(b)
    }
}

#[path = "../../cnt-rust/src/cabi/x87_nan.rs"]
mod x87_nan;

#[path = "../../cnt-rust/src/cabi/pow_win32.rs"]
pub mod pow_win32;
