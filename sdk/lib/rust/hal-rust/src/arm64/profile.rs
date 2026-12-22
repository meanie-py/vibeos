//! ProfileTime on arm64: the EL1 physical timer (CNTP), which nothing else here uses.
//!
//! The clock runs on the virtual timer, so profiling can have its own period. Starting
//! or stopping only sets PERIOD. Each CPU has its own CNTP: it starts at that CPU's next
//! clock tick and stops itself at the first interrupt after PERIOD is cleared.

#![cfg(target_arch = "aarch64")]

use core::sync::atomic::{AtomicU64, Ordering};
use ntkrnl_sys::ddk;

/// EL1 physical-timer PPI (architectural INTID for CNTP).
pub(super) const PTIMER_INTID: u32 = 30;

const PROFILE_TIME: ddk::KPROFILE_SOURCE = 0;
/// The limits of HalSetProfileInterval in 100 ns units: 122.1 us, as on x86, and 1 s.
const MIN_INTERVAL: u64 = 1221;
const MAX_INTERVAL: u64 = 10_000_000;

/// The interval to profile at, in 100 ns units. The default is the kernel's KiProfileTimeInterval.
static INTERVAL: AtomicU64 = AtomicU64::new(78_125);
/// The same in counter ticks while profiling runs, else 0.
static PERIOD: AtomicU64 = AtomicU64::new(0);

extern "system" {
    fn KeProfileInterruptWithSource(TrapFrame: *mut core::ffi::c_void, Source: ddk::KPROFILE_SOURCE);
}

/// Whether this CPU's profile timer was running. `Some(ticks)` then starts it, `Some(0)` stops it.
fn timer(set: Option<u64>) -> bool {
    let control: u64;
    // SAFETY: CNTP belongs to this module alone; at worst it interrupts, which `interrupt` handles.
    unsafe {
        core::arch::asm!("mrs {0}, cntp_ctl_el0", out(reg) control, options(nomem, nostack, preserves_flags));
        if let Some(ticks) = set {
            core::arch::asm!("msr cntp_tval_el0, {0}", "msr cntp_ctl_el0, {1}", "isb",
                in(reg) ticks, in(reg) (ticks != 0) as u64, options(nomem, nostack, preserves_flags));
        }
    }
    control & 1 != 0
}

/// From every clock tick: start this CPU's profile timer if profiling runs and it does not.
#[inline]
pub(super) fn arm() {
    let period = PERIOD.load(Ordering::Relaxed);
    if period != 0 && !timer(None) && super::clock::enable_timer_ppi(PTIMER_INTID) {
        timer(Some(period));
    }
}

/// The profile timer fired on this CPU.
pub(super) unsafe fn interrupt(trap_frame: *mut core::ffi::c_void) {
    let period = PERIOD.load(Ordering::Relaxed);
    timer(Some(period));
    if period != 0 {
        KeProfileInterruptWithSource(trap_frame, PROFILE_TIME);
    }
}

fn period() -> u64 {
    (super::clock::read_cntfrq() * INTERVAL.load(Ordering::Relaxed) / 10_000_000).max(1)
}

#[unsafe(no_mangle)]
pub extern "system" fn HalStartProfileInterrupt(ProfileSource: ddk::KPROFILE_SOURCE) {
    if ProfileSource == PROFILE_TIME {
        PERIOD.store(period(), Ordering::Relaxed);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn HalStopProfileInterrupt(ProfileSource: ddk::KPROFILE_SOURCE) {
    if ProfileSource == PROFILE_TIME {
        PERIOD.store(0, Ordering::Relaxed);
    }
}

/// Returns the interval that will be used.
#[unsafe(no_mangle)]
pub extern "system" fn HalSetProfileInterval(Interval: ddk::ULONG_PTR) -> ddk::ULONG_PTR {
    let interval = (Interval as u64).clamp(MIN_INTERVAL, MAX_INTERVAL);
    INTERVAL.store(interval, Ordering::Relaxed);
    if PERIOD.load(Ordering::Relaxed) != 0 {
        PERIOD.store(period(), Ordering::Relaxed);
    }
    interval as ddk::ULONG_PTR
}
