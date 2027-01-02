//! The controller's surroundings in the kernel: the mapped registers, the clock and the interrupt.

use ntkrnl_sys::ddk::{KeQueryPerformanceCounter, KeStallExecutionProcessor, LARGE_INTEGER};
use sdhci_rust::Platform;

pub struct Kernel {
    regs: *mut u32,
}

impl Kernel {
    /// # Safety
    /// `regs` must map the controller's register window, uncached.
    pub unsafe fn new(regs: *mut u8) -> Self {
        Self { regs: regs.cast() }
    }
}

impl Platform for Kernel {
    fn rd(&self, off: usize) -> u32 {
        unsafe { core::ptr::read_volatile(self.regs.add(off / 4)) }
    }
    fn wr(&self, off: usize, v: u32) {
        unsafe { core::ptr::write_volatile(self.regs.add(off / 4), v) }
    }
    fn now_us(&self) -> u64 {
        now_us()
    }
    fn stall_us(&self, us: u32) {
        unsafe { KeStallExecutionProcessor(us) }
    }
    fn irq_connected(&self) -> bool {
        crate::irq::connected()
    }
    fn irq_wait(&self, us: u64) -> bool {
        crate::irq::wait(us)
    }
}

/// Microseconds on the ARM generic timer: KUSER_SHARED_DATA's interrupt time does not advance on this port.
pub fn now_us() -> u64 {
    let mut freq: LARGE_INTEGER = unsafe { core::mem::zeroed() };
    let count = unsafe { KeQueryPerformanceCounter(&mut freq) };
    let f = unsafe { freq.QuadPart }.max(1) as u128;
    (unsafe { count.QuadPart } as u128 * 1_000_000 / f) as u64
}

/// Microseconds since `start`, for the bring-up throughput lines.
pub fn elapsed_us(start: u64) -> u64 {
    now_us().wrapping_sub(start)
}
