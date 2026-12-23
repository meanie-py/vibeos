use ntkrnl_sys::globals::*;
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::base::{NT_SUCCESS, STATUS_SUCCESS, STATUS_INSUFFICIENT_RESOURCES};
use crate::types::*;
use crate::glue::*;
use ntkrnl_sys::constants::*;
use core::ffi::c_void;

// cryptlib-rust's MD4 (NTAPI, as MD5* in crypt.rs); linked via engine:cryptlib_rust.
extern "system" {
    fn MD4Init(ctx: *mut MD4_CTX);
    fn MD4Update(ctx: *mut MD4_CTX, buf: *const u8, len: u32);
    fn MD4Final(ctx: *mut MD4_CTX);
}

// ---- the system DRBG (DIVERGES from random.c; see drbg.rs) ----
//
// The C's KsecGenRandom is RtlRandomEx over a tick-count seed: a 31-bit LCG whose whole
// future follows from one output word, and it backed every key and nonce the system made
// (RtlGenRandom, BCryptGenRandom, CryptGenRandom, rand_s, schannel). It is now a ChaCha20
// DRBG (drbg.rs) seeded from the CPU's hardware generator, timer jitter and
// KsecGatherEntropyData, reseeded after RESEED_BYTES of output or RESEED_AGE of time.

static mut KsecDrbg: crate::drbg::ChaChaDrbg = crate::drbg::ChaChaDrbg::new();
static mut KsecDrbgLock: usize = 0; // KSPIN_LOCK is ULONG_PTR; the guard takes *mut usize
static mut KsecLastReseed: u64 = 0;
static mut KsecDrbgAnnounced: bool = false;

const RESEED_BYTES: u64 = 1 << 20;
/// Five minutes, in the 100 ns units of KeQueryInterruptTime.
const RESEED_AGE: u64 = 5 * 60 * 10_000_000;

/// Gather fresh seed material and absorb it. The cheap sources (hardware RNG, jitter,
/// counters) are always taken; KsecGatherEntropyData queries system information, which
/// needs PASSIVE_LEVEL, so it is added only there.
unsafe fn KsecReseedDrbg(now: u64) {
    let mut fast = [0u8; 64 + 128 + 24];
    let hw = crate::entropy::hardware(&mut fast[..64]);
    crate::entropy::jitter(&mut fast[64..192]);
    fast[192..200].copy_from_slice(&crate::entropy::counter().to_le_bytes());
    fast[200..208].copy_from_slice(&now.to_le_bytes());
    fast[208..216].copy_from_slice(&(hw as u64).to_le_bytes());

    let mut state: KSEC_ENTROPY_DATA = core::mem::zeroed();
    let passive = ntkrnl_sys::ke::KeGetCurrentIrql() == 0;
    if passive {
        // A failing query just leaves the rest of the zeroed snapshot; the sources above
        // are still absorbed.
        let _ = KsecGatherEntropyData(core::ptr::addr_of_mut!(state));
    }
    let state_bytes = core::slice::from_raw_parts(
        core::ptr::addr_of!(state) as *const u8,
        core::mem::size_of::<KSEC_ENTROPY_DATA>(),
    );

    let mut announce = false;
    let mut first_probe: u64 = 0;
    {
        let _lock = ntkrnl_sys::guards::SpinLockGuard::acquire(core::ptr::addr_of_mut!(KsecDrbgLock));
        let drbg = &mut *core::ptr::addr_of_mut!(KsecDrbg);
        drbg.reseed(&fast);
        if passive {
            drbg.reseed(state_bytes);
        }
        KsecLastReseed = now;
        if !KsecDrbgAnnounced {
            KsecDrbgAnnounced = true;
            // One throwaway draw, logged so a guest check can compare boots (they must
            // differ) and test it against the LCG. Fast key erasure means it says nothing
            // about any byte handed out later.
            let mut probe = [0u8; 8];
            drbg.generate(&mut probe);
            first_probe = u64::from_le_bytes(probe);
            announce = true;
        }
    }
    if announce {
        extern "C" {
            fn DbgPrint(Format: *const u8, ...) -> u32;
        }
        DbgPrint(
            b"[KSEC-RNG] seeded: hw=%u passive=%u probe=%08x%08x\n\0".as_ptr(),
            hw as u32,
            passive as u32,
            (first_probe >> 32) as u32,
            first_probe as u32,
        );
    }
    core::ptr::write_volatile(&mut fast, [0u8; 64 + 128 + 24]);
}

#[no_mangle]
pub unsafe extern "system" fn KsecGenRandom(
    Buffer: PVOID,
    Length: SIZE_T,
) -> NTSTATUS {
    if Length == 0 {
        return STATUS_SUCCESS;
    }
    if Buffer.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    let now = ntkrnl_sys::ke::KeQueryInterruptTime();
    let stale = {
        let _lock = ntkrnl_sys::guards::SpinLockGuard::acquire(core::ptr::addr_of_mut!(KsecDrbgLock));
        let drbg = &*core::ptr::addr_of!(KsecDrbg);
        !drbg.seeded || drbg.since_reseed >= RESEED_BYTES || now.wrapping_sub(KsecLastReseed) >= RESEED_AGE
    };
    if stale {
        KsecReseedDrbg(now);
    }

    // Take a 32-byte child key under the lock, then fill the caller's buffer from a
    // private generator outside it, so a large request never holds DISPATCH_LEVEL for
    // its whole length. The child key is erased with the private generator.
    let mut child = [0u8; 32];
    {
        let _lock = ntkrnl_sys::guards::SpinLockGuard::acquire(core::ptr::addr_of_mut!(KsecDrbgLock));
        (*core::ptr::addr_of_mut!(KsecDrbg)).generate(&mut child);
    }
    let mut local = crate::drbg::ChaChaDrbg::new();
    local.reseed(&child);
    core::ptr::write_volatile(&mut child, [0u8; 32]);
    local.generate(core::slice::from_raw_parts_mut(Buffer as *mut u8, Length as usize));
    core::ptr::write_volatile(&mut local, crate::drbg::ChaChaDrbg::new());

    STATUS_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn KsecReadMachineSpecificCounters(
    MachineSpecificCounters: PKSEC_MACHINE_SPECIFIC_COUNTERS,
) {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        const PF_RDTSC_INSTRUCTION_AVAILABLE: u32 = 8;

        /* Check if RDTSC is available */
        if ExIsProcessorFeaturePresent(PF_RDTSC_INSTRUCTION_AVAILABLE) != 0 {
            /* Read the TSC value */
            (*MachineSpecificCounters).Tsc = __rdtsc();
        }
    }
    // ARM64 (upstream 1103f43a0c0): read the virtual count of the generic timer. It is
    // unconditional; PF_RDTSC_INSTRUCTION_AVAILABLE is an x86 feature bit.
    #[cfg(target_arch = "aarch64")]
    {
        let cntvct: u64;
        core::arch::asm!("mrs {}, cntvct_el0", out(reg) cntvct, options(nomem, nostack, preserves_flags));
        (*MachineSpecificCounters).Cntvct = cntvct;
    }
}

#[no_mangle]
pub unsafe extern "system" fn KsecGatherEntropyData(
    EntropyData: PKSEC_ENTROPY_DATA,
) -> NTSTATUS {
    let mut Md4Context: MD4_CTX = core::mem::zeroed();
    let mut Teb: PTEB;
    let mut Peb: PPEB;
    let mut String: PWSTR = core::ptr::null_mut();
    let mut ReturnLength: ULONG = 0;
    let mut Status: NTSTATUS;

    /* Query some generic values */
    (*EntropyData).CurrentProcessId = PsGetCurrentProcessId();
    (*EntropyData).CurrentThreadId = PsGetCurrentThreadId();
    KeQueryTickCount(core::ptr::addr_of_mut!((*EntropyData).TickCount) as *mut i64);
    /* KeQuerySystemTime expansion */
    // SystemTime sits at KUSER_SHARED_DATA+0x14, 4-aligned: a typed u64 deref is UB (it panicked
    // once the crate was armed). The shared helper reads it the way the C macro means.
    *(core::ptr::addr_of_mut!((*EntropyData).SystemTime) as *mut i64) = ntkrnl_sys::ke::ke_query_system_time();
    (*EntropyData).PerformanceCounter =
        KeQueryPerformanceCounter(core::ptr::addr_of_mut!((*EntropyData).PerformanceFrequency));

    /* Check if we have a TEB/PEB for the process environment */
    Teb = (*PsGetCurrentThread()).Tcb.Teb as PTEB;
    if !Teb.is_null() {
        Peb = (*Teb).ProcessEnvironmentBlock;

        // C: hash the process environment under a catch-all __try. The PEB and
        // its environment are user memory, and a system thread (ksecdd's own
        // DriverEntry) may have no usable PEB at all; a fault just leaves the
        // hash over whatever was read. This was skipped while nothing could
        // catch the fault, which cost the entropy pool the environment hash.
        MD4Init(core::ptr::addr_of_mut!(Md4Context));
        let ctx = core::ptr::addr_of_mut!(Md4Context);
        let _ = ntkrnl_sys::seh::try_except_all(|| {
            use ntkrnl_sys::probe::read_back;
            let Ok(params) = read_back(core::ptr::addr_of!((*Peb).ProcessParameters)) else {
                return;
            };
            let Ok(env) = read_back(core::ptr::addr_of!((*params).Environment)) else {
                return;
            };
            let env = env as *const u16;
            let mut p = env;
            // Each string ends in a zero, and the block in one more. Read every character once.
            let mut at_start = true;
            loop {
                let Ok(ch) = read_back(p) else { return };
                if ch == 0 && at_start {
                    break;
                }
                at_start = ch == 0;
                p = p.add(1);
            }
            MD4Update(ctx, env as *const u8, (p as usize - env as usize) as u32);
        });
        MD4Final(ctx);
        (*EntropyData).EnvironmentHash = Md4Context.digest;
    }

    /* Read some machine specific hardware counters */
    KsecReadMachineSpecificCounters(core::ptr::addr_of_mut!((*EntropyData).MachineSpecificCounters));

    /* Query processor performance information */
    Status = ZwQuerySystemInformation(
        SystemProcessorPerformanceInformation,
        core::ptr::addr_of_mut!((*EntropyData).SystemProcessorPerformanceInformation) as PVOID,
        core::mem::size_of::<SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION>() as ULONG,
        core::ptr::addr_of_mut!(ReturnLength),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    /* Query system performance information */
    Status = ZwQuerySystemInformation(
        SystemPerformanceInformation,
        core::ptr::addr_of_mut!((*EntropyData).SystemPerformanceInformation) as PVOID,
        core::mem::size_of::<SYSTEM_PERFORMANCE_INFORMATION>() as ULONG,
        core::ptr::addr_of_mut!(ReturnLength),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    /* Query exception information */
    Status = ZwQuerySystemInformation(
        SystemExceptionInformation,
        core::ptr::addr_of_mut!((*EntropyData).SystemExceptionInformation) as PVOID,
        core::mem::size_of::<SYSTEM_EXCEPTION_INFORMATION>() as ULONG,
        core::ptr::addr_of_mut!(ReturnLength),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    /* Query lookaside information */
    Status = ZwQuerySystemInformation(
        SystemLookasideInformation,
        core::ptr::addr_of_mut!((*EntropyData).SystemLookasideInformation) as PVOID,
        core::mem::size_of::<SYSTEM_LOOKASIDE_INFORMATION>() as ULONG,
        core::ptr::addr_of_mut!(ReturnLength),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    /* Query interrupt information */
    Status = ZwQuerySystemInformation(
        SystemInterruptInformation,
        core::ptr::addr_of_mut!((*EntropyData).SystemInterruptInformation) as PVOID,
        core::mem::size_of::<SYSTEM_INTERRUPT_INFORMATION>() as ULONG,
        core::ptr::addr_of_mut!(ReturnLength),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    /* Query process information */
    Status = ZwQuerySystemInformation(
        SystemProcessInformation,
        core::ptr::addr_of_mut!((*EntropyData).SystemProcessInformation) as PVOID,
        core::mem::size_of::<SYSTEM_PROCESS_INFORMATION>() as ULONG,
        core::ptr::addr_of_mut!(ReturnLength),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    let _ = String;
    return STATUS_SUCCESS;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS Drivers
//  * PURPOSE:         Kernel Security Support Provider Interface Driver
//  *
//  * PROGRAMMERS:     Timo Kreuzer (timo.kreuzer@reactos.org)
//  */
//
// /* INCLUDES *******************************************************************/
//
// #include "ksecdd.h"
//
// #define NDEBUG
// #include <debug.h>
//
//
// /* GLOBALS ********************************************************************/
//
// static ULONG KsecRandomSeed = 0x62b409a1;
//
//
// /* FUNCTIONS ******************************************************************/
//
// NTSTATUS
// NTAPI
// KsecGenRandom(
//     PVOID Buffer,
//     SIZE_T Length)
// {
//     LARGE_INTEGER TickCount;
//     ULONG i, RandomValue;
//     PULONG P;
//
//     /* Try to generate a more random seed */
//     KeQueryTickCount(&TickCount);
//     KsecRandomSeed ^= _rotl(TickCount.LowPart, (KsecRandomSeed % 23));
//
//     P = Buffer;
//     for (i = 0; i < Length / sizeof(ULONG); i++)
//     {
//         P[i] = RtlRandomEx(&KsecRandomSeed);
//     }
//
//     Length &= (sizeof(ULONG) - 1);
//     if (Length > 0)
//     {
//         RandomValue = RtlRandomEx(&KsecRandomSeed);
//         RtlCopyMemory(&P[i], &RandomValue, Length);
//     }
//
//     return STATUS_SUCCESS;
// }
//
// VOID
// NTAPI
// KsecReadMachineSpecificCounters(
//      PKSEC_MACHINE_SPECIFIC_COUNTERS MachineSpecificCounters)
// {
// #if defined(_M_IX86) || defined(_M_AMD64)
//     /* Check if RDTSC is available */
//     if (ExIsProcessorFeaturePresent(PF_RDTSC_INSTRUCTION_AVAILABLE))
//     {
//         /* Read the TSC value */
//         MachineSpecificCounters->Tsc = __rdtsc();
//     }
// #elif defined(_M_ARM)
//     /* Read the Cycle Counter Register */
//     MachineSpecificCounters->Ccr = _MoveFromCoprocessor(CP15_PMCCNTR);
// #elif defined(_M_ARM64)
//     /* Use the performance counter as entropy source */
//     {
//         LARGE_INTEGER pc = KeQueryPerformanceCounter(NULL);
//         MachineSpecificCounters->Tsc = pc.QuadPart;
//     }
// #else
//     #error Implement me!
// #endif
// }
//
// /*!
//  *  \see http://blogs.msdn.com/b/michael_howard/archive/2005/01/14/353379.aspx (DEAD_LINK)
//  */
// NTSTATUS
// NTAPI
// KsecGatherEntropyData(
//     PKSEC_ENTROPY_DATA EntropyData)
// {
//     MD4_CTX Md4Context;
//     PTEB Teb;
//     PPEB Peb;
//     PWSTR String;
//     ULONG ReturnLength;
//     NTSTATUS Status;
//
//     /* Query some generic values */
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '0');
// #endif
//     EntropyData->CurrentProcessId = PsGetCurrentProcessId();
//     EntropyData->CurrentThreadId = PsGetCurrentThreadId();
//     KeQueryTickCount(&EntropyData->TickCount);
//     KeQuerySystemTime(&EntropyData->SystemTime);
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '1');
// #endif
//     EntropyData->PerformanceCounter = KeQueryPerformanceCounter(
//                                             &EntropyData->PerformanceFrequency);
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '2');
// #endif
//
//     /* Check if we have a TEB/PEB for the process environment */
//     Teb = PsGetCurrentThread()->Tcb.Teb;
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '3');
// #endif
//     if (Teb != NULL)
//     {
//         Peb = Teb->ProcessEnvironmentBlock;
//
//         /* Skip environment hashing — with DUMMY_PSEH, faulting on
//          * invalid PEB/ProcessParameters/Environment pointers is fatal.
//          * During early boot (ksecdd.sys DriverEntry), the calling thread
//          * may be a System process thread with a kernel-mode TEB but no
//          * valid user-mode PEB layout. */
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '4');
// #endif
//     /* Read some machine specific hardware counters */
//     KsecReadMachineSpecificCounters(&EntropyData->MachineSpecificCounters);
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '5');
// #endif
//     /* Query processor performance information */
//     Status = ZwQuerySystemInformation(SystemProcessorPerformanceInformation,
//                                       &EntropyData->SystemProcessorPerformanceInformation,
//                                       sizeof(SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION),
//                                       &ReturnLength);
//     if (!NT_SUCCESS(Status))
//     {
// #ifdef _M_IX86
//         __outbyte(0xE9, 'e'); __outbyte(0xE9, 'X');
// #endif
//         return Status;
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '6');
// #endif
//     /* Query system performance information */
//     Status = ZwQuerySystemInformation(SystemPerformanceInformation,
//                                       &EntropyData->SystemPerformanceInformation,
//                                       sizeof(SYSTEM_PERFORMANCE_INFORMATION),
//                                       &ReturnLength);
//     if (!NT_SUCCESS(Status))
//     {
// #ifdef _M_IX86
//         __outbyte(0xE9, 'e'); __outbyte(0xE9, 'X');
// #endif
//         return Status;
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '7');
// #endif
//     /* Query exception information */
//     Status = ZwQuerySystemInformation(SystemExceptionInformation,
//                                       &EntropyData->SystemExceptionInformation,
//                                       sizeof(SYSTEM_EXCEPTION_INFORMATION),
//                                       &ReturnLength);
//     if (!NT_SUCCESS(Status))
//     {
// #ifdef _M_IX86
//         __outbyte(0xE9, 'e'); __outbyte(0xE9, 'X');
// #endif
//         return Status;
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '8');
// #endif
//     /* Query lookaside information */
//     Status = ZwQuerySystemInformation(SystemLookasideInformation,
//                                       &EntropyData->SystemLookasideInformation,
//                                       sizeof(SYSTEM_LOOKASIDE_INFORMATION),
//                                       &ReturnLength);
//     if (!NT_SUCCESS(Status))
//     {
// #ifdef _M_IX86
//         __outbyte(0xE9, 'e'); __outbyte(0xE9, 'X');
// #endif
//         return Status;
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, '9');
// #endif
//     /* Query interrupt information */
//     Status = ZwQuerySystemInformation(SystemInterruptInformation,
//                                       &EntropyData->SystemInterruptInformation,
//                                       sizeof(SYSTEM_INTERRUPT_INFORMATION),
//                                       &ReturnLength);
//     if (!NT_SUCCESS(Status))
//     {
// #ifdef _M_IX86
//         __outbyte(0xE9, 'e'); __outbyte(0xE9, 'X');
// #endif
//         return Status;
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, 'A');
// #endif
//     /* Query process information */
//     Status = ZwQuerySystemInformation(SystemProcessInformation,
//                                       &EntropyData->SystemProcessInformation,
//                                       sizeof(SYSTEM_PROCESS_INFORMATION),
//                                       &ReturnLength);
//     if (!NT_SUCCESS(Status))
//     {
// #ifdef _M_IX86
//         __outbyte(0xE9, 'e'); __outbyte(0xE9, 'X');
// #endif
//         return Status;
//     }
//
// #ifdef _M_IX86
//     __outbyte(0xE9, 'e'); __outbyte(0xE9, 'B');
// #endif
//     return STATUS_SUCCESS;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
