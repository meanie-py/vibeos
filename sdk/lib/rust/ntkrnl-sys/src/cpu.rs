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
    sync::atomic::{compiler_fence, AtomicU32, Ordering},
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
    pub fn dpc_stack_containing(
        &self,
        address: usize,
        stack_bytes: usize,
    ) -> Option<(usize, usize)> {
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
            let kernel = CpuCounter::KernelTime.sample(p);
            let user = CpuCounter::UserTime.sample(p);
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
        // SAFETY: the caller supplies the full accounting contract.
        unsafe { with_masked(body) }
    }
}

// Internal leaf operations can run before the idle thread exists. Only
// access fields whose initialization the particular operation requires.
#[inline]
unsafe fn with_masked<R>(body: impl for<'cpu> FnOnce(CurrentCpu<'cpu>) -> R) -> R {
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

// KiInitializePcr binds the current PRCB to this embedded object. Use the
// kernel segment directly so the local identity and the access are one
// instruction, even if the thread is preempted immediately beforehand.
#[cfg(all(target_os = "windows", target_arch = "x86"))]
const LOCAL: usize = core::mem::offset_of!(ddk::_KIPCR, PrcbData);
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
const LOCAL: usize = core::mem::offset_of!(ddk::_KIPCR, Prcb);

/// Per-processor statistics with wrapping ULONG semantics. No arbitrary
/// offset, pointer to the current processor or caller-chosen width.
#[derive(Clone, Copy)]
pub enum CpuCounter {
    Interrupt,
    ExceptionDispatch,
    SystemCall,
    UserTime,
    KernelTime,
    InterruptTime,
    DpcTime,
}

impl CpuCounter {
    // Keep the native field type checked even on segment-relative targets.
    #[inline(always)]
    unsafe fn field(self, p: *mut ddk::_KPRCB) -> *mut u32 {
        // SAFETY: the supplied PRCB is resident and initialized.
        unsafe {
            match self {
                Self::Interrupt => &raw mut (*p).InterruptCount,
                Self::ExceptionDispatch => &raw mut (*p).KeExceptionDispatchCount,
                Self::SystemCall => &raw mut (*p).KeSystemCalls,
                Self::UserTime => &raw mut (*p).UserTime,
                Self::KernelTime => &raw mut (*p).KernelTime,
                Self::InterruptTime => &raw mut (*p).InterruptTime,
                Self::DpcTime => &raw mut (*p).DpcTime,
            }
        }
    }

    /// Read one counter from an explicitly selected processor. A scan
    /// across processors is approximate and establishes no ordering.
    ///
    /// # Safety
    /// Supply a live, aligned PRCB. Concurrent writers must use atomic
    /// 32-bit updates. No plain Rust access may race this operation.
    #[inline]
    pub unsafe fn sample(self, p: *mut ddk::_KPRCB) -> u32 {
        // SAFETY: restricted to the aligned ULONG fields above.
        unsafe { AtomicU32::from_ptr(self.field(p)).load(Ordering::Relaxed) }
    }

    /// # Safety
    /// The native kernel PCR must be installed, with initialized aligned
    /// statistics and matching atomic readers. Only for accounting.
    #[inline(always)]
    pub unsafe fn increment(self) {
        #[cfg(all(
            target_os = "windows",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        {
            macro_rules! bump {
                ($field:ident) => {{
                    const OFFSET: usize = LOCAL + core::mem::offset_of!(ddk::_KPRCB, $field);
                    const _: () = assert!(OFFSET % 4 == 0);
                    // SAFETY: the kernel segment names the active PCR.
                    // LOCK makes the update atomic to remote samplers too.
                    unsafe {
                        #[cfg(target_arch = "x86")]
                        core::arch::asm!("lock inc dword ptr fs:[{0}]", const OFFSET, options(nostack));
                        #[cfg(target_arch = "x86_64")]
                        core::arch::asm!("lock inc dword ptr gs:[{0}]", const OFFSET, options(nostack));
                    }
                }};
            }
            match self {
                Self::Interrupt => bump!(InterruptCount),
                Self::ExceptionDispatch => bump!(KeExceptionDispatchCount),
                Self::SystemCall => bump!(KeSystemCalls),
                Self::UserTime => bump!(UserTime),
                Self::KernelTime => bump!(KernelTime),
                Self::InterruptTime => bump!(InterruptTime),
                Self::DpcTime => bump!(DpcTime),
            }
        }
        #[cfg(not(all(
            target_os = "windows",
            any(target_arch = "x86", target_arch = "x86_64")
        )))]
        // SAFETY: ARM64 obtains the PCR via TPIDR_EL1. Exclude local
        // migration through the update and restore the incoming mask.
        unsafe {
            with_masked(|cpu| {
                AtomicU32::from_ptr(self.field(cpu.prcb)).fetch_add(1, Ordering::Relaxed);
            })
        }
    }
}

/// Instantaneous identity. A copy cannot pin later operations to this CPU.
///
/// # Safety
/// The kernel PCR and its resident embedded PRCB must be installed.
#[inline(always)]
pub unsafe fn current_number() -> u32 {
    #[cfg(all(
        target_os = "windows",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    {
        const OFFSET: usize = LOCAL + core::mem::offset_of!(ddk::_KPRCB, Number);
        let number: u32;
        // SAFETY: both x86 bindings use UCHAR for Number. Keep the read
        // ordered with respect to interrupt transitions and migrations.
        unsafe {
            #[cfg(target_arch = "x86")]
            core::arch::asm!("movzx {0:e}, byte ptr fs:[{1}]", out(reg) number, const OFFSET, options(nostack, preserves_flags));
            #[cfg(target_arch = "x86_64")]
            core::arch::asm!("movzx {0:e}, byte ptr gs:[{1}]", out(reg) number, const OFFSET, options(nostack, preserves_flags));
        }
        number
    }
    #[cfg(not(all(
        target_os = "windows",
        any(target_arch = "x86", target_arch = "x86_64")
    )))]
    // SAFETY: the view and the local read end before restoration.
    unsafe {
        with_masked(|cpu| (&raw const (*cpu.prcb).Number).read_volatile() as u32)
    }
}

/// # Safety
/// Local clock accounting is initialized. The system call count and
/// interrupt time must come from the same CPU, even at PASSIVE_LEVEL.
#[inline]
pub unsafe fn current_activity() -> (u32, u32) {
    // SAFETY: local clock ticks cannot change InterruptTime in this scope.
    unsafe {
        with_masked(|cpu| {
            let calls = CpuCounter::SystemCall.sample(cpu.prcb);
            let time = CpuCounter::InterruptTime.sample(cpu.prcb);
            (calls, time)
        })
    }
}

/// # Safety
/// The local page fault field is initialized with no remote writer.
/// Read it on the same processor as the interrupt time sample.
#[inline]
pub unsafe fn current_fault_activity() -> (u32, u32) {
    // SAFETY: both fields remain resident while interrupts are masked.
    unsafe {
        with_masked(|cpu| {
            let faults = (&raw const (*cpu.prcb).MmPageFaultCount).read_volatile();
            (faults as u32, CpuCounter::InterruptTime.sample(cpu.prcb))
        })
    }
}

/// # Safety
/// Use with an initialized PRCB and a stable boot frequency.
#[inline]
pub unsafe fn current_mhz() -> u32 {
    // SAFETY: MHz is resident and fixed after startup.
    unsafe { with_masked(|cpu| (&raw const (*cpu.prcb).MHz).read_volatile()) }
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
                    crate::bugcodes::IRQL_NOT_GREATER_OR_EQUAL,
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
