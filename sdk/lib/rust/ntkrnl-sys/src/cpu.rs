//! Keep a PRCB pointer on the CPU where it was obtained. Interrupt
//! masking is strictly local. It is not a lock against other processors.
#![deny(unsafe_op_in_unsafe_fn)]

use crate::{
    ddk,
    inline::ke::{KeDisableInterrupts, KeGetCurrentPrcb, KeRestoreInterrupts},
    token::{AnyIrql, Level, RunToken},
};
use core::{
    marker::PhantomData,
    sync::atomic::{compiler_fence, Ordering},
};

/// A short-lived view of local counters. No PRCB pointer or reference escapes.
pub struct CurrentCpu<'cpu> {
    prcb: *mut ddk::_KPRCB,
    scope: PhantomData<&'cpu mut ()>,
}

pub struct CpuTimes {
    pub number: u32,
    pub idle: u32,
    pub total: u32,
}

impl CpuTimes {
    pub fn usage(&self) -> u32 {
        if self.total == 0 {
            return 0;
        }
        // The individual counters can wrap at different ticks.
        let idle = u64::from(self.idle) * 100 / u64::from(self.total);
        100u64.saturating_sub(idle) as u32
    }
}

impl CurrentCpu<'_> {
    /// Report limits only for a stack address in the active DPC stack.
    /// No pointer or reference into per-CPU storage leaves the scope.
    #[inline]
    pub fn dpc_stack_containing(&self, address: usize, stack_bytes: usize) -> Option<(usize, usize)> {
        // SAFETY: local DPC execution cannot change within the masked scope.
        let high = unsafe {
            if (&raw const (*self.prcb).DpcRoutineActive).read_volatile() == 0 {
                return None;
            }
            (&raw const (*self.prcb).DpcStack).read_volatile().addr()
        };
        let low = high.checked_sub(stack_bytes)?;
        (stack_bytes != 0 && (low..=high).contains(&address)).then_some((low, high))
    }

    #[inline]
    pub fn times(&self) -> CpuTimes {
        // SAFETY: the scope keeps us on the CPU with its local clock
        // excluded. Its idle thread and PRCB remain resident. Copy just
        // these fields without borrowing either scheduler object.
        unsafe {
            let p = self.prcb;
            let idle = (&raw const (*p).IdleThread).read_volatile();
            #[cfg(target_arch = "x86")]
            let idle_ticks = &raw const (*idle).__bindgen_anon_9.__bindgen_anon_3.KernelTime;
            #[cfg(not(target_arch = "x86"))]
            let idle_ticks = &raw const (*idle).__bindgen_anon_7.__bindgen_anon_3.KernelTime;
            let kernel = (&raw const (*p).KernelTime).read_volatile();
            let user = (&raw const (*p).UserTime).read_volatile();
            CpuTimes {
                number: (&raw const (*p).Number).read_volatile() as u32,
                idle: idle_ticks.read_volatile(),
                total: kernel.wrapping_add(user),
            }
        }
    }
}

struct Restore(u8, PhantomData<*mut ()>);

impl Drop for Restore {
    #[inline]
    fn drop(&mut self) {
        // Some architecture intrinsics use nomem. Keep the reads between
        // the hardware transitions even when both intrinsics are inlined.
        compiler_fence(Ordering::SeqCst);
        // SAFETY: saved by this scope on the same CPU, restored once.
        unsafe { KeRestoreInterrupts(self.0) };
    }
}

impl<L: Level> RunToken<'_, L> {
    /// # Safety
    /// Use only after local PRCB and idle thread initialization. The
    /// counters must have only local clock writers. Keep the body short
    /// and resident, with no waits, callouts, migration, IRQL changes,
    /// reenabling of interrupts, or destructors that could do so.
    #[inline]
    pub unsafe fn with_current_cpu<R>(
        &mut self,
        body: impl for<'cpu> FnOnce(CurrentCpu<'cpu>) -> R,
    ) -> R {
        // SAFETY: the caller supplies a legal CPU-local scope. No pointer
        // lookup until migration and the local clock are excluded.
        let _restore = Restore(unsafe { KeDisableInterrupts() }, PhantomData);
        compiler_fence(Ordering::SeqCst);
        body(CurrentCpu {
            // SAFETY: this processor is initialized and current until drop.
            prcb: unsafe { KeGetCurrentPrcb() },
            scope: PhantomData,
        })
    }
}

/// Both Ex queries are legal even above DISPATCH_LEVEL.
///
/// # Safety
/// The PRCB and its idle thread must be initialized with local clock
/// accounting as required by `with_current_cpu`.
#[inline]
pub unsafe fn current_times(mut token: RunToken<'_, AnyIrql>) -> CpuTimes {
    // SAFETY: the caller establishes local accounting. Only copies
    // leave the masked scope. Foreign output writes follow it.
    unsafe { token.with_current_cpu(|cpu| cpu.times()) }
}

/// This processor's PRCB, for code ALREADY pinned to it: IRQL >= DISPATCH_LEVEL, or interrupts
/// off. Otherwise a thread can migrate between fetching the pointer and using a field, and then
/// reads or writes the CPU it left (KeIsExecutingDpc did, and KeStackAttachProcess bugchecked
/// 0x5). The pin is checked on every call: an unpinned caller bugchecks
/// IRQL_NOT_GREATER_OR_EQUAL (0x9) with P1 = IRQL, P2 = DISPATCH_LEVEL, P3 = the caller's source
/// line, P4 = "PRCB". Do not keep the pointer past the pinned region. An unpinned reader raises
/// first (`IrqlGuard::raise_to_dpc()`) or uses `RunToken::with_current_cpu`.
///
/// # Safety
/// This processor's PCR and PRCB must be initialized.
#[inline]
#[track_caller]
pub unsafe fn pinned_prcb() -> *mut ddk::_KPRCB {
    // SAFETY: reads the IRQL, the interrupt flag and the PCR; the caller guarantees the PCR.
    // KeBugCheckEx is legal in any state and does not return.
    unsafe {
        let irql = crate::guards::irql_current();
        if irql < crate::base::DISPATCH_LEVEL {
            #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
            let unmasked = {
                let flags: usize;
                // Never a bare `pushf`: on i386 Intel syntax makes it the 16-bit form.
                #[cfg(target_arch = "x86")]
                core::arch::asm!("pushfd", "pop {:e}", out(reg) flags, options(preserves_flags));
                #[cfg(target_arch = "x86_64")]
                core::arch::asm!("pushfq", "pop {}", out(reg) flags, options(preserves_flags));
                flags & 0x200 != 0
            };
            #[cfg(target_arch = "aarch64")]
            let unmasked = {
                let daif: u64;
                core::arch::asm!("mrs {}, daif", out(reg) daif, options(nomem, nostack, preserves_flags));
                daif & 0x80 == 0
            };
            if unmasked {
                crate::ke::KeBugCheckEx(
                    0x9,
                    irql as _,
                    crate::base::DISPATCH_LEVEL as _,
                    core::panic::Location::caller().line() as _,
                    u32::from_be_bytes(*b"PRCB") as _,
                );
            }
        }
        KeGetCurrentPrcb()
    }
}
