//! The values behind DPI_AWARENESS_CONTEXT. Windows takes the five pseudo-handles -1..-5 and
//! always hands out the encoded form: bits 0-3 the awareness, 4-7 a version (2 is per-monitor
//! V2), 8-16 the DPI (none for per-monitor), then the two flags below. user32:sysparams spells
//! out which values are valid.

pub const DEFAULT_DPI: u32 = 96;

/// The thread has no context of its own and follows the process.
pub const FOLLOWS_PROCESS: u32 = 0x8000_0000;
const GDI_SCALED: u32 = 0x4000_0000;

pub const UNAWARE: u32 = 0x6010;
pub const PER_MONITOR: u32 = 0x12;
const PER_MONITOR_V2: u32 = 0x22;

pub const AWARENESS_INVALID: i32 = -1;
pub const AWARENESS_UNAWARE: i32 = 0;

pub const fn system_aware(system_dpi: u32) -> u32 {
    0x11 | system_dpi << 8
}

/// The DPI in an encoded context, 0 for per-monitor.
pub const fn dpi(context: u32) -> u32 {
    context >> 8 & 0x1ff
}

/// A caller's handle as an encoded context, or None if Windows would refuse it. A system-aware
/// one may carry any DPI, even none; `must_be_system_dpi` limits it to this machine's.
pub fn decode(handle: isize, system_dpi: u32, must_be_system_dpi: bool) -> Option<u32> {
    let context = match handle {
        -1 => UNAWARE,
        -2 => system_aware(system_dpi),
        -3 => PER_MONITOR,
        -4 => PER_MONITOR_V2,
        -5 => UNAWARE | GDI_SCALED,
        // 32 bits, whether or not bit 31, the flag, was sign-extended.
        _ if handle as u32 as isize == handle || handle as i32 as isize == handle => handle as u32,
        _ => return None,
    };
    let valid = match context & !FOLLOWS_PROCESS {
        PER_MONITOR | PER_MONITOR_V2 => true,
        c if c & !GDI_SCALED == UNAWARE => true,
        c if c == system_aware(dpi(c)) => !must_be_system_dpi || dpi(c) == system_dpi,
        _ => false,
    };
    valid.then_some(context)
}

/// Which pseudo-handle a thread's or a process's context is, negated: 1 to 5.
pub const fn kind(context: u32) -> u32 {
    match context & !FOLLOWS_PROCESS {
        UNAWARE => 1,
        PER_MONITOR => 3,
        PER_MONITOR_V2 => 4,
        c if c == UNAWARE | GDI_SCALED => 5,
        _ => 2,
    }
}

/// The context of a `kind`; None for 0, a window that was given none.
pub fn from_kind(kind: u32, system_dpi: u32) -> Option<u32> {
    decode(-(kind as isize), system_dpi, true)
}

/// DPI_AWARENESS_*.
pub const fn awareness(context: u32) -> i32 {
    (context & 3) as i32
}

/// Whether two encoded contexts mean the same.
pub const fn same(a: u32, b: u32) -> bool {
    a & !FOLLOWS_PROCESS == b & !FOLLOWS_PROCESS
}
