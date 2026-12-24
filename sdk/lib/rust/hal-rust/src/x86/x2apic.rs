//! Takes a processor that arrives in x2APIC mode back to xAPIC mode.
//!
//! This HAL uses the memory-mapped APIC registers, which don't answer in x2APIC mode. Firmware
//! may hand over in that mode, each processor on its own, and INIT keeps it, so every processor
//! does this first, before anything uses its APIC. The way back leads through the disabled
//! state and resets all registers except the ID (Intel SDM vol. 3A 11.12.5);
//! ApicInitializeLocalApic then sets them all.

use core::arch::x86_64::{__cpuid, __cpuid_count};
use core::sync::atomic::{AtomicU32, Ordering};
use ntkrnl_sys::driver_ddk::DbgPrint;

use super::apic::{read_msr, write_msr, MSR_APIC_BASE};

const X2APIC: u64 = 1 << 10;
const ENABLE: u64 = 1 << 11;
const MSR_X2APIC_ID: u32 = 0x802;
/// xAPIC IDs have 8 bits, and 0xFF is the broadcast.
const XAPIC_MAX_ID: u32 = 0xFE;
const HAL_INITIALIZATION_FAILED: u32 = 0x5C;

/// A bit for each processor that arrived in x2APIC mode.
static ARRIVED: AtomicU32 = AtomicU32::new(0);

extern "system" {
    fn KeBugCheckEx(Code: u32, P1: usize, P2: usize, P3: usize, P4: usize) -> !;
    fn VibeTripwireHasToken(needle: *const u8, len: usize) -> u8;
}

/// The processor refuses to leave x2APIC mode (SDM 11.12.1): CPUID.7.0:EDX[29] announces
/// IA32_ARCH_CAPABILITIES, whose bit 21 announces the MSR with the lock in bit 0.
unsafe fn is_locked() -> bool {
    __cpuid(0).eax >= 7
        && __cpuid_count(7, 0).edx & (1 << 29) != 0
        && read_msr(0x10A) & (1 << 21) != 0
        && read_msr(0xBD) & 1 != 0
}

/// Called on processor `cpu` with interrupts off.
pub(crate) unsafe fn leave_x2apic(cpu: u32) {
    // The test: the loader hands processor 0 over in x2APIC mode, the others enter it here.
    if cpu != 0 && VibeTripwireHasToken(b"X2APIC".as_ptr(), 6) != 0 && __cpuid(1).ecx & (1 << 21) != 0 {
        write_msr(MSR_APIC_BASE, read_msr(MSR_APIC_BASE) | ENABLE | X2APIC);
    }

    let base = read_msr(MSR_APIC_BASE);
    if base & X2APIC == 0 {
        return;
    }
    let id = read_msr(MSR_X2APIC_ID) as u32;
    // The loader has refused such a boot processor with a message already. An application
    // processor with a large ID is never started (madt.rs).
    if id > XAPIC_MAX_ID || is_locked() {
        KeBugCheckEx(HAL_INITIALIZATION_FAILED, 0x2A71C, base as usize, id as usize, cpu as usize);
    }
    write_msr(MSR_APIC_BASE, base & !(ENABLE | X2APIC));
    write_msr(MSR_APIC_BASE, base & !X2APIC | ENABLE);
    ARRIVED.fetch_or(1 << cpu, Ordering::Relaxed);
    if cpu != 0 {
        report(cpu);
    }
}

/// Processor 0 arrives before there is debug output; HalpInitPhase0 reports it.
pub(crate) unsafe fn report(cpu: u32) {
    if ARRIVED.load(Ordering::Relaxed) & (1 << cpu) != 0 {
        DbgPrint(
            c"[HAL] processor %u arrived in x2APIC mode; now in xAPIC mode (APIC base %I64x)\n".as_ptr().cast(),
            cpu,
            read_msr(MSR_APIC_BASE),
        );
    }
}
