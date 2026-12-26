//! Firmware may hand over with the local APIC in x2APIC mode, which is reached through MSRs.
//! The HAL uses the memory-mapped registers and puts each processor back into xAPIC mode
//! (hal-rust x86/x2apic.rs). Where a processor can't go back, say so here, while there is a
//! screen to say it on.

use crate::frldr::dbgcon_str;
use core::arch::x86_64::{__cpuid, __cpuid_count};

const MSR_APIC_BASE: u32 = 0x1B;
const APIC_BASE_X2APIC: u64 = 1 << 10;
const APIC_BASE_ENABLE: u64 = 1 << 11;
const MSR_X2APIC_ID: u32 = 0x802;
/// xAPIC IDs have 8 bits, and 0xFF is the broadcast.
const XAPIC_MAX_ID: u32 = 0xFE;

unsafe fn rdmsr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    core::arch::asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack, preserves_flags));
    (hi as u64) << 32 | lo as u64
}

/// The processor refuses to leave x2APIC mode (Intel SDM vol. 3A 11.12.1): CPUID.7.0:EDX[29]
/// announces IA32_ARCH_CAPABILITIES, whose bit 21 announces the MSR with the lock in bit 0.
unsafe fn is_locked() -> bool {
    __cpuid(0).eax >= 7
        && __cpuid_count(7, 0).edx & (1 << 29) != 0
        && rdmsr(0x10A) & (1 << 21) != 0
        && rdmsr(0xBD) & 1 != 0
}

/// Why this machine can't be booted because of its APIC mode, or None.
pub unsafe fn refusal() -> Option<&'static core::ffi::CStr> {
    let test_locked = has_tripwire(b"X2APICLOCKED");
    if enters_for_test() && __cpuid(1).ecx & (1 << 21) == 0 {
        // Going on would pass a test that tests nothing.
        return Some(c"X2APIC test: this processor has no x2APIC mode. Run it with KVM.");
    }
    if !test_locked
        && (__cpuid(1).edx & (1 << 9) == 0 || rdmsr(MSR_APIC_BASE) & APIC_BASE_X2APIC == 0)
    {
        return None;
    }
    dbgcon_str(b"[FLDR] the firmware left the local APIC in x2APIC mode\r\n");
    if test_locked || is_locked() {
        return Some(c"This computer's firmware locked the processors in x2APIC mode, which is not supported yet.\nTurn x2APIC off in the firmware setup, if it has that setting.");
    }
    if rdmsr(MSR_X2APIC_ID) as u32 > XAPIC_MAX_ID {
        return Some(
            c"The boot processor's APIC ID needs x2APIC mode, which is not supported yet.",
        );
    }
    None
}

fn port_u8(port: u16) -> u8 {
    let v: u8;
    // SAFETY: only fw_cfg's data port is read, after its selector was written.
    unsafe { core::arch::asm!("in al, dx", in("dx") port, out("al") v, options(nomem, nostack)) };
    v
}

fn fwcfg_read(out: &mut [u8]) {
    out.fill_with(|| port_u8(0x511));
}

fn fwcfg_select(key: u16) {
    // SAFETY: called under a hypervisor only; fw_cfg's selector port changes nothing else.
    unsafe {
        core::arch::asm!("out dx, ax", in("dx") 0x510u16, in("ax") key, options(nomem, nostack))
    };
}

/// Whether QEMU was given this token (`vibeos-cli smoke --tripwire`).
fn has_tripwire(token: &[u8]) -> bool {
    // SAFETY: CPUID has no side effects.
    if unsafe { __cpuid(1) }.ecx & (1 << 31) == 0 {
        return false; // no hypervisor
    }
    let mut word = [0u8; 4];
    fwcfg_select(0);
    fwcfg_read(&mut word);
    if &word != b"QEMU" {
        return false;
    }
    fwcfg_select(0x19); // the file directory
    fwcfg_read(&mut word);
    for _ in 0..u32::from_be_bytes(word).min(0x1000) {
        let mut entry = [0u8; 64]; // size, selector, reserved, name
        fwcfg_read(&mut entry);
        if entry[8..].starts_with(b"opt/org.vibeos.tripwire\0") {
            let size = u32::from_be_bytes([entry[0], entry[1], entry[2], entry[3]]) as usize;
            let mut text = [0u8; 256];
            let size = size.min(text.len());
            fwcfg_select(u16::from_be_bytes([entry[4], entry[5]]));
            fwcfg_read(&mut text[..size]);
            return text[..size]
                .split(|c| b" ;\n\0".contains(c))
                .any(|t| t == token);
        }
    }
    false
}

/// The tests that hand over in x2APIC mode.
fn enters_for_test() -> bool {
    has_tripwire(b"X2APIC") || has_tripwire(b"X2APICLOCKEDAP")
}

/// For the test: hand over as such firmware does (tripwire X2APIC or X2APICLOCKEDAP). Interrupts are off, and
/// nothing between here and the kernel uses the APIC.
pub unsafe fn enter_for_test() {
    if !enters_for_test() {
        return;
    }
    let base = rdmsr(MSR_APIC_BASE) | APIC_BASE_ENABLE | APIC_BASE_X2APIC;
    core::arch::asm!("wrmsr", in("ecx") MSR_APIC_BASE, in("eax") base as u32, in("edx") (base >> 32) as u32,
                     options(nostack, preserves_flags));
    dbgcon_str(b"[FLDR] X2APIC test: handing over in x2APIC mode\r\n");
}
