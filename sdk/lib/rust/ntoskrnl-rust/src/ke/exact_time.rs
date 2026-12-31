//! The interrupt time between two clock ticks.
//!
//! `InterruptTime` only moves with the tick, so a wait counted from it ends up to a tick early.
//! Windows 11 counts a relative due time from the exact moment, and the wait ends on the first
//! tick after it (measured for Sleep, waits with a timeout and waitable timers).
//!
//! The tick publishes one number, the performance counter minus the interrupt time, both in
//! 100 ns. One number can't be read half old and half new, so readers need no lock on any
//! processor or at any IRQL.

use core::sync::atomic::{AtomicI64, Ordering::Relaxed};
use super::clock::KeMaximumIncrement;

extern "system" {
    fn KeQueryInterruptTime() -> u64;
}

/// No tick has published an offset yet.
const NONE: i64 = i64::MIN;
static OFFSET: AtomicI64 = AtomicI64::new(NONE);

/// How far past the last tick the exact time may lie, in ticks. More than one, because a tick is
/// often late, and waits must not end early then. Not without end: a machine that was paused, or
/// processors whose counters differ, would add that time to every timer set before the next tick.
const MOST_TICKS: u64 = 8;

/// The new offset at a tick, from the old one and from what this tick shows (`seen`).
///
/// A tick is never early, so the smallest offset seen is the right one. If a tick is late by whole
/// periods, the clock has lost them or they are still to come. arm64's clock skips them for good,
/// so the offset has to grow, or all later waits would be too long. An emulated amd64 clock may
/// deliver them in a burst; then each of them brings the offset back down. The small step towards
/// `seen` follows a counter whose frequency was measured slightly wrong. It is no larger because
/// ticks that stay late on a busy machine move the offset too, and waits then end early by that much.
const fn next_offset(old: i64, seen: i64, increment: u32) -> i64 {
    let late = seen.wrapping_sub(old);
    if old == NONE || late < 0 {
        return seen;
    }
    let increment = increment as i64;
    let rest = late % increment;
    old.wrapping_add(late - rest).wrapping_add(rest / 256)
}

/// The exact time for a counter value: never before the last tick, at most MOST_TICKS after it.
const fn exact(counter: i64, offset: i64, last_tick: u64, increment: u32) -> u64 {
    let since = counter.wrapping_sub(offset).wrapping_sub(last_tick as i64);
    let most = MOST_TICKS * increment as u64;
    if offset == NONE || since <= 0 {
        last_tick
    } else if since as u64 > most {
        last_tick + most
    } else {
        last_tick + since as u64
    }
}

/// When a periodic timer that was due at `due` is due again: the next multiple of the period
/// after `due` that is still to come. Counting from the tick that ended it would round every
/// period up to whole ticks (20 ms to 31 at 15.6 ms per tick).
const fn next_period(due: u64, period: u64, now: u64) -> u64 {
    let next = due + period;
    if next > now { next } else { next + ((now - next) / period + 1) * period }
}

const _: () = {
    const T: u32 = 100_000;
    assert!(next_offset(NONE, 500, T) == 500);
    assert!(next_offset(500, 400, T) == 400); // the earlier tick was late
    assert!(next_offset(500, 500 + 6_400, T) == 525); // this one is: 0.64 ms, and the offset barely moves
    assert!(next_offset(500, 500 + 3 * 100_000, T) == 300_500); // three ticks lost
    assert!(exact(NONE, NONE, 700_000, T) == 700_000 && exact(5, NONE, 700_000, T) == 700_000);
    assert!(exact(1_730_000, 1_000_000, 700_000, T) == 730_000); // 3 ms after the tick
    assert!(exact(1_850_000, 1_000_000, 700_000, T) == 850_000); // the next tick is 5 ms late
    assert!(exact(1_600_000, 1_000_000, 700_000, T) == 700_000); // a counter that is behind adds nothing
    assert!(exact(99_000_000, 1_000_000, 700_000, T) == 1_500_000); // paused
    assert!(matches!(in_100ns(5, 0), None) && matches!(in_100ns(3_000, 1_000), Some(30_000_000)));
    assert!(next_period(100, 20, 100) == 120 && next_period(100, 20, 119) == 120);
    assert!(next_period(100, 20, 120) == 140 && next_period(100, 20, 175) == 180);
};

/// The interrupt time at the last tick, the most a tick adds, and the performance counter in units
/// of 100 ns once its frequency is known. The tick is read first: one that comes in between can only
/// make the exact time later.
fn clock() -> (u64, u32, Option<i64>) {
    // SAFETY: reads of kernel globals that only the clock tick and the clock's setup write; both calls work
    // at any IRQL.
    unsafe {
        let last_tick = KeQueryInterruptTime();
        // The counter may otherwise be read ahead of the tick.
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!("isb", options(nostack, preserves_flags));
        let mut frequency: ntkrnl_sys::ddk::LARGE_INTEGER = core::mem::zeroed();
        let count = ntkrnl_sys::ddk::KeQueryPerformanceCounter(&mut frequency).QuadPart as u64;
        (last_tick, KeMaximumIncrement, in_100ns(count, frequency.QuadPart as u64))
    }
}

/// In two parts, or the product overflows after a few minutes.
const fn in_100ns(count: u64, frequency: u64) -> Option<i64> {
    if frequency == 0 {
        return None;
    }
    Some((count / frequency * 10_000_000 + count % frequency * 10_000_000 / frequency) as i64)
}

/// Called at each tick by the processor that keeps the clock, after the interrupt time has moved.
pub(super) fn tick(increment: u32) {
    let (interrupt_time, _, counter) = clock();
    if let (Some(counter), true) = (counter, increment != 0) {
        let seen = counter.wrapping_sub(interrupt_time as i64);
        OFFSET.store(next_offset(OFFSET.load(Relaxed), seen, increment), Relaxed);
    }
}

/// The interrupt time now, not at the last tick.
#[no_mangle]
pub extern "C" fn KiQueryExactInterruptTime() -> u64 {
    let offset = OFFSET.load(Relaxed);
    let (last_tick, increment, counter) = clock();
    counter.map_or(last_tick, |counter| exact(counter, offset, last_tick, increment))
}

/// The due time that follows `due` for a timer with this period in milliseconds. A timer whose
/// absolute time had already passed when it was set has no due time (0) and starts now.
pub(super) fn next_due_time(due: u64, period: u32) -> u64 {
    let from = if due == 0 { KiQueryExactInterruptTime() } else { due };
    next_period(from, period as u64 * 10_000, clock().0)
}
