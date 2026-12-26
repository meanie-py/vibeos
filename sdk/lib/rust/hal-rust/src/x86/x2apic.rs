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

/// The test (`--tripwire`), read once on processor 0: fw_cfg has one reader at a time.
/// X2APIC: the loader hands processor 0 over in x2APIC mode, the others enter it here.
/// X2APICLOCKEDAP: the others then also find the mode locked.
static TEST: AtomicU32 = AtomicU32::new(0);
const TEST_ENTER: u32 = 1;
const TEST_LOCKED: u32 = 2;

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

/// Stops this processor for good. KeStartAllProcessors gives up on it, and HalAllProcessorsStarted
/// sends it an INIT.
fn halt() -> ! {
    // SAFETY: interrupts stay off and nothing after this runs.
    unsafe {
        core::arch::asm!(
            "cli",
            "2:",
            "hlt",
            "jmp 2b",
            options(noreturn, nomem, nostack)
        )
    }
}

/// Called on processor `cpu` with interrupts off.
pub(crate) unsafe fn leave_x2apic(cpu: u32) {
    if cpu == 0 {
        let has = |token: &[u8]| VibeTripwireHasToken(token.as_ptr(), token.len()) != 0;
        let mut test = 0;
        if __cpuid(1).ecx & (1 << 21) != 0 {
            if has(b"X2APICLOCKEDAP") {
                test = TEST_ENTER | TEST_LOCKED;
            } else if has(b"X2APIC") {
                test = TEST_ENTER;
            }
        }
        TEST.store(test, Ordering::Relaxed);
    } else if TEST.load(Ordering::Relaxed) & TEST_ENTER != 0 {
        write_msr(MSR_APIC_BASE, read_msr(MSR_APIC_BASE) | ENABLE | X2APIC);
    }

    let base = read_msr(MSR_APIC_BASE);
    if base & X2APIC == 0 {
        return;
    }
    let id = read_msr(MSR_X2APIC_ID) as u32;
    let locked = is_locked() || (cpu != 0 && TEST.load(Ordering::Relaxed) & TEST_LOCKED != 0);
    if id > XAPIC_MAX_ID || locked {
        if cpu != 0 {
            // A bugcheck would send the other processors an IPI, and this one can't. The system
            // runs without it. (One with a large ID is never started: madt.rs.)
            DbgPrint(
                c"[HAL] processor %u (APIC ID %u) can't leave x2APIC mode: left out\n"
                    .as_ptr()
                    .cast(),
                cpu,
                id,
            );
            halt();
        }
        // The loader has refused such a machine already, with a message on the screen.
        KeBugCheckEx(
            HAL_INITIALIZATION_FAILED,
            0x2A71C,
            base as usize,
            id as usize,
            cpu as usize,
        );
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
            c"[HAL] processor %u arrived in x2APIC mode; now in xAPIC mode (APIC base %I64x)\n"
                .as_ptr()
                .cast(),
            cpu,
            read_msr(MSR_APIC_BASE),
        );
    }
}
