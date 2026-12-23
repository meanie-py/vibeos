//! The DPI awareness context a window was created with, as user32 and win32k share it: a kind,
//! 1 to 5 for DPI_AWARENESS_CONTEXT's pseudo-handles -1 to -5, or 0 for none given. A thread's
//! context is always one of these, because it may only be system-aware at this machine's DPI.
//!
//! user32 sends its thread's kind to NtUserCreateWindowEx above the 16 bits of the expected
//! Windows version. win32k keeps it in the window's ExStyle2, in bits Windows leaves unused,
//! and user32 reads it there.

/// DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE, the desktop's.
pub const KIND_PER_MONITOR: u32 = 3;

const VERSION_BITS: u32 = 16;
const EX_STYLE2_SHIFT: u32 = 28;
const KIND_MASK: u32 = 7;

/// The version argument of NtUserCreateWindowEx.
pub const fn with_version(version: u32, kind: u32) -> u32 {
    version & 0xffff | kind << VERSION_BITS
}

/// The version and the kind in that argument.
pub const fn split_version(argument: u32) -> (u32, u32) {
    (argument & 0xffff, argument >> VERSION_BITS & KIND_MASK)
}

pub const fn from_ex_style2(ex_style2: u32) -> u32 {
    ex_style2 >> EX_STYLE2_SHIFT & KIND_MASK
}

pub const fn set_in_ex_style2(ex_style2: u32, kind: u32) -> u32 {
    ex_style2 & !(KIND_MASK << EX_STYLE2_SHIFT) | (kind & KIND_MASK) << EX_STYLE2_SHIFT
}
