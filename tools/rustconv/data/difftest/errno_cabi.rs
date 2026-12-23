//! cnt-rust's `cabi::errno_range` as an image without errno has it: the C these contracts
//! compare with reports none.
pub(crate) unsafe fn errno_range(_over: bool) {}
