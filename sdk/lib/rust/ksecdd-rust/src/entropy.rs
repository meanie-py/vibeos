//! Raw entropy for the system DRBG (drbg.rs): a hardware generator where the CPU has one,
//! plus timer jitter. Each source is detected, never assumed, and each one's absence only
//! shortens the sample; random.rs also mixes in KsecGatherEntropyData's system-state
//! snapshot when it runs at PASSIVE_LEVEL.
//!
//! Measured 2026-12-04 (the `[KSEC-RNG] seeded: hw=N` line at first seed): the default
//! smokes boot CPUs with NO hardware RNG (x86 passes no -cpu, so QEMU's qemu64/qemu32;
//! arm64 is cortex-a72, which predates FEAT_RNG), and seed with hw=0 from jitter and
//! system state. With `VIBEOS_QEMU_EXTRA_ARGS="-cpu max"` on amd64/i386 and
//! `--cpu neoverse-v1` on arm64, RDSEED/RDRAND and RNDR fill all 64 bytes (hw=64). Under
//! TCG the guest counters follow the host clock, so jitter is real host noise.

/// Append up to `out.len()` bytes from the CPU's hardware generator; returns how many.
pub unsafe fn hardware(out: &mut [u8]) -> usize {
    imp::hardware(out)
}

/// A free-running high-resolution counter (TSC / CNTVCT_EL0).
#[inline(always)]
pub unsafe fn counter() -> u64 {
    imp::counter()
}

/// Fill `out` with timer jitter: each byte folds the low bits of several counter deltas
/// around a short data-dependent loop.
pub unsafe fn jitter(out: &mut [u8]) {
    let mut prev = counter();
    let mut spin: u64 = prev;
    for b in out.iter_mut() {
        let mut acc: u8 = 0;
        for round in 0..8u32 {
            for _ in 0..(spin & 7) + 1 {
                spin = core::ptr::read_volatile(&spin).rotate_left(5) ^ 0x9E37_79B9_7F4A_7C15;
            }
            let now = counter();
            let d = now.wrapping_sub(prev);
            prev = now;
            acc = acc.rotate_left(3) ^ (d as u8) ^ ((d >> 8) as u8).rotate_left(round);
        }
        *b = acc;
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod imp {
    #[cfg(target_arch = "x86")]
    use core::arch::x86::{__cpuid, __cpuid_count, _rdtsc};
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::{__cpuid, __cpuid_count, _rdtsc};

    pub unsafe fn counter() -> u64 {
        _rdtsc()
    }

    /// CPUID.1:ECX[30] = RDRAND, CPUID.(7,0):EBX[18] = RDSEED.
    unsafe fn features() -> (bool, bool) {
        let max = __cpuid(0).eax;
        let rdrand = max >= 1 && (__cpuid(1).ecx >> 30) & 1 == 1;
        let rdseed = max >= 7 && (__cpuid_count(7, 0).ebx >> 18) & 1 == 1;
        (rdrand, rdseed)
    }

    /// One native word from RDSEED (true entropy) or RDRAND (DRBG output of the CPU's own
    /// conditioner), with CF reporting success. Retries are bounded: a starved RDSEED
    /// falls through to RDRAND, and a failing RDRAND just yields nothing.
    unsafe fn word(seed: bool) -> Option<usize> {
        for _ in 0..32 {
            let v: usize;
            let ok: u8;
            if seed {
                core::arch::asm!("rdseed {v}", "setc {ok}", v = out(reg) v, ok = out(reg_byte) ok, options(nomem, nostack));
            } else {
                core::arch::asm!("rdrand {v}", "setc {ok}", v = out(reg) v, ok = out(reg_byte) ok, options(nomem, nostack));
            }
            if ok != 0 {
                return Some(v);
            }
        }
        None
    }

    pub unsafe fn hardware(out: &mut [u8]) -> usize {
        let (rdrand, rdseed) = features();
        if !rdrand && !rdseed {
            return 0;
        }
        let mut n = 0;
        while n < out.len() {
            let w = (if rdseed { word(true) } else { None }).or_else(|| if rdrand { word(false) } else { None });
            let Some(w) = w else { break };
            let bytes = w.to_le_bytes();
            let take = core::cmp::min(bytes.len(), out.len() - n);
            out[n..n + take].copy_from_slice(&bytes[..take]);
            n += take;
        }
        n
    }
}

#[cfg(target_arch = "aarch64")]
mod imp {
    pub unsafe fn counter() -> u64 {
        let v: u64;
        core::arch::asm!("isb", "mrs {}, cntvct_el0", out(reg) v, options(nomem, nostack));
        v
    }

    /// ID_AA64ISAR0_EL1[63:60] (RNDR) is nonzero when FEAT_RNG is implemented.
    unsafe fn has_rndr() -> bool {
        let v: u64;
        core::arch::asm!("mrs {}, ID_AA64ISAR0_EL1", out(reg) v, options(nomem, nostack));
        (v >> 60) & 0xF != 0
    }

    pub unsafe fn hardware(out: &mut [u8]) -> usize {
        if !has_rndr() {
            return 0;
        }
        let mut n = 0;
        'fill: while n < out.len() {
            for _ in 0..32 {
                let v: u64;
                let ok: u64;
                // RNDR is s3_3_c2_c4_0; NZCV.Z is set when no value was available.
                core::arch::asm!("mrs {v}, s3_3_c2_c4_0", "cset {ok}, ne", v = out(reg) v, ok = out(reg) ok, options(nomem, nostack));
                if ok != 0 {
                    let bytes = v.to_le_bytes();
                    let take = core::cmp::min(8, out.len() - n);
                    out[n..n + take].copy_from_slice(&bytes[..take]);
                    n += take;
                    continue 'fill;
                }
            }
            break;
        }
        n
    }
}
