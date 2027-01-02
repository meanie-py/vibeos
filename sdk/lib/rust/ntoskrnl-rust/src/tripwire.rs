//! vibeos tripwire channel — per-boot debug knobs delivered via QEMU fw_cfg.
//!
//! The harness passes `-fw_cfg name=opt/org.vibeos.tripwire,string=<cfg>` and the
//! kernel reads it during MmArmInitSystem Phase 0, *before* system-PTE sizing and
//! MiInitializeSpecialPool. No boot media rebuild, works on every backend
//! (native / windows-host TCG / WHPX). Real hardware has no fw_cfg; there the same
//! config comes from a `/TRIPWIRE=` boot option (`from_load_options`). Without
//! either this is a no-op.
//!
//! Config grammar (space/semicolon-separated KEY=VAL tokens, no commas — QEMU's
//! -fw_cfg parser owns the comma):
//!
//!   SPECIALPOOL=<tag>   arm special pool for a 4-char pool tag, written as it
//!                       DISPLAYS in pool dumps (e.g. Gla5, Usqu) — i.e. the
//!                       little-endian byte order, same convention as verifier's
//!                       registry PoolTag value. `*` = every eligible allocation.
//!                       A shorter tag is space-padded, as NT pads them: tokens are
//!                       split on spaces, so `SPECIALPOOL=Irp` is how to write 'Irp '.
//!   SPECIALPOOL_UNDERRUNS=1   catch underruns instead of overruns.
//!   SPECIALPOOL_SELFTEST=pattern|guard   deliberately corrupt one allocation
//!                       after pool init and expect BUGCHECK 0xC1 (pattern) or
//!                       0x50 (guard page) — proves the DETECTION machinery. It
//!                       does not prove routing (it calls MmAllocateSpecialPool
//!                       directly), which is why arming now always runs a routing
//!                       probe through ExAllocatePoolWithTag first and says
//!                       "routing verified" only when the allocation really landed
//!                       in special pool.
//!   POOLFAIL=<tag>/<n>  every n-th allocation of a pool tag (written as for SPECIALPOOL)
//!                       fails, from the pool or from a paged lookaside list, to see how
//!                       its owner copes: `POOLFAIL=Gla4/50` for win32k's regions.
//!   CSWITCH_SELFTEST=1  prove cswitchdep barks (needs --cswitchdep build).
//!   QUIET               not read by the kernel: winlogon skips its boot-time
//!                       test ladder (see VibeTripwireRead, and winlogon's
//!                       QuietBootRequested). Conformance boots set it.
//!   NVME_AFFINITY=<hex> not read by the kernel: nvme.sys writes it as its device's
//!                       interrupt Affinity Policy (IrqPolicySpecifiedProcessors),
//!                       the way an INF would, so a boot proves pci.sys, the PnP
//!                       manager and the HAL honour a requested processor set.
//!   NVME_LOSE_COMPLETION=<hex>  not read by the kernel: nvme.sys throws its n-th
//!                       I/O completion away, so the command hangs and the
//!                       controller-reset path runs.
//!   NVME_FAIL_START=1   not read by the kernel: nvme.sys connects its messages, then
//!                       fails START, so the PnP manager removes the device and its
//!                       message vectors go back to the HAL.
//!   LEGIDE_DETECT       not read by the kernel: legide.sys (i386) probes the PC/AT
//!                       IDE channels although the ACPI HAL set DisableFirmwareMapper,
//!                       which otherwise makes it skip detection on every boot we
//!                       ship. `smoke --isa-ide` sets it, with a disk on 0x1E8.
//!   NVME_BAD_DMA=<hex>  not read by the kernel: nvme.sys's bring-up sends one
//!                       Identify whose data goes to <hex> (not memory), so a
//!                       translating SMMU can be seen to fault it.
//!   NVME_PASSIVE_ISR=1  not read by the kernel: nvme.sys connects its interrupts
//!                       with CONNECT_MESSAGE_BASED_PASSIVE, so its routines run
//!                       at PASSIVE_LEVEL on iomgr's worker thread.
//!   NVME_STRAY_DMA=1    not read by the kernel: nvme.sys's bring-up aims one
//!                       Identify at a RAM page its DMA adapter never handed out
//!                       and says whether the controller wrote it.
//!   SMMU=TRANSLATE      not read here: the arm64 HAL drives each SMMUv3 for real
//!                       (an identity map of RAM and MSI doorbells, faults reported)
//!                       instead of bypassing it. Only means something with --smmu.
//!   PCI_SEGMENT_SPLIT   not read here: the arm64 HAL presents segment 0's buses
//!                       from 0x80 up as PCI segment 1 (ecam.rs), for a QEMU
//!                       boot with a device on a segment past 0.
//!   ITS_MISSTEER        not read here: the arm64 HAL binds every LPI one CPU over
//!                       from the one it hands out, so connecting the interrupt
//!                       has to move it (MOVI). Only means something with --gic 3.
//!   XHCI_MSI_MESSAGES=<hex>  not read by the kernel: usbport asks pci.sys for this
//!                       many messages for an xHCI controller instead of one, so
//!                       a rig with MSI-X off proves a multiple-message MSI block.
//!   MEMCENSUS=1         a line splitting physical memory by what holds it at every
//!                       process's address-space teardown (ARM3/census.rs), for a
//!                       sweep that loses free memory the commit charge cannot see.
//!   FEX_TSO=1           not read by the kernel: the FEX CPU layers keep x86 TSO
//!                       emulation on although the system has one processor,
//!                       where they otherwise turn it off (UniprocessorTSO.h).
//!                       For timing the difference.
//!   FEX_<OPTION>=<value>  not read by the kernel: a FEX config option, spelled as
//!                       its environment variable (FEX_MULTIBLOCK=0), which both
//!                       FEX CPU layers load beneath the process's own environment.
//!                       For A/B-ing a JIT option per boot.
//!   KEYEDWAKE=1         release-to-run time of keyed-event waiters (ex-rust
//!                       keyedevt.rs), one line per 64 wakes in a process.
//!   OBDENY=1            explain every object-open access denial (ob-rust
//!                       ObCheckObjectAccess): type, wanted/granted access, the token's
//!                       user and restricted SIDs, and the object's owner and DACL ACEs.
//!   BADCLOSE=1          name everybody who closes a handle that isn't open (ob-rust
//!                       badclose.rs): process, handle and the caller's stack.
//!   IRPTRACE=1          remember the last 4096 IRP init/complete/free events (IRP,
//!                       thread, six unwound callers); a BUGCHECK 0x44 then prints that
//!                       address's history, so the FIRST completer is named too.
//!   KD=KDBG             start the built-in debugger, KDBG (amd64). It reads commands
//!                       from the serial console: `kdb:>`, `help` lists them. Add
//!                       KD=BREAK for one stop at its prompt during the boot.
//!   RUSTPANIC_SELFTEST=1  deliberate Rust panic!() at arm time — proves the
//!                       shared panic handler (panic-common): expect the
//!                       "*** RUST PANIC in ntoskrnl …" report + backtrace,
//!                       then BUGCHECK 0xE0525354 (RUST_PANIC).
//!
//! Transports: x86 (i386/amd64) = port I/O 0x510/0x511; arm64 = MMIO at
//! 0x09020000 on the QEMU virt machine, reached through the early-boot identity
//! map (same mechanism the pre-Phase1 UART writes to phys 0x09000000 use — the
//! whole 0x09000000 2MB device block is identity-mapped during MmArmInitSystem
//! Phase 0). The signature probe guards non-QEMU/real hardware.

#![allow(non_snake_case)]

use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::mm::POOL_TYPE;

// Same-crate globals — no FFI decls needed.
// MmSpecialPoolTag: ex-rust global read across the crate boundary as a link symbol
// (#[no_mangle] in ex-rust). crate-split Phase 1b.
extern "C" {
    static mut MmSpecialPoolTag: ntkrnl_sys::base::ULONG;
    static mut ExpPoolFlags: ntkrnl_sys::base::ULONG;
}
use crate::ARM3::special::MmSpecialPoolCatchOverruns;

extern "C" {
    fn DbgPrint(Format: *const u8, ...) -> u32;
}

// ex-rust exports. `extern "system"` is load-bearing on i386 (stdcall, not cdecl).
extern "system" {
    fn ExAllocatePoolWithTag(PoolType: POOL_TYPE, NumberOfBytes: SIZE_T, Tag: ULONG) -> PVOID;
    fn ExFreePoolWithTag(P: PVOID, Tag: ULONG);
}

/// SVCFAIL: tested on every system-call return (amd64 trap.S `KiSystemServiceExit`, i386
/// traphdlr.rs `KiSystemServiceHandler`, arm64 trap.rs `KiSvcDispatch`), so it is one byte
/// and the rest stays out of the hot path until it is set.
#[no_mangle]
pub static mut VibeSvcTraceArmed: u8 = 0;
/// KEYEDWAKE: read by ex-rust keyedevt.rs at every keyed-event release and wake.
#[no_mangle]
pub static mut VibeKeyedWakeArmed: u8 = 0;
/// POOLFAIL: the tag whose allocations fail, how often, and how many were asked for.
static POOLFAIL_TAG: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
static POOLFAIL_EVERY: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
static POOLFAIL_ASKED: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// Whether this allocation of `tag` is one that POOLFAIL makes fail.
#[no_mangle]
pub extern "system" fn VibePoolFail(tag: ULONG) -> u8 {
    use core::sync::atomic::Ordering::Relaxed;
    let every = POOLFAIL_EVERY.load(Relaxed);
    if every == 0 || tag != POOLFAIL_TAG.load(Relaxed) {
        return 0;
    }
    let asked = POOLFAIL_ASKED.fetch_add(1, Relaxed) + 1;
    if asked % every != 0 {
        return 0;
    }
    // The first few, then one in 100: a run proves how many it survived without a log of them all.
    let failed = asked / every;
    if failed <= 10 || failed % 100 == 0 {
        crate::dbg_print!(b"[POOLFAIL] failure %lu, allocation %lu\n\0", failed, asked);
    }
    1
}

/// OBDENY: read by ob-rust obsecure.rs on an ObCheckObjectAccess denial.
#[no_mangle]
pub static mut VibeObDenyArmed: u8 = 0;
/// BADCLOSE: read by ob-rust badclose.rs when a close finds no handle.
#[no_mangle]
pub static mut VibeBadCloseArmed: u8 = 0;
/// IRPTRACE: read by iomgr-rust irp.rs at every IofCompleteRequest.
#[no_mangle]
pub static mut VibeIrpTraceArmed: u8 = 0;
static mut SVCFAIL_IMAGE: [u8; 15] = [0; 15];
static mut SVCFAIL_IMAGE_LEN: usize = 0;
/// A runaway retry loop must not bury the boot log.
const SVCFAIL_MAX_LINES: u32 = 20000;
static SVCFAIL_LINES: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

/// Log one failing system call if the current process matches the armed image: the
/// service's return value, the number the caller asked for (bit 12 set for win32k's table)
/// and its first six arguments. Each arch's dispatcher calls this when SVCFAIL is armed.
pub unsafe fn svcfail_log(status: u32, service: u32, args: [usize; 6]) {
    if status < 0xC000_0000 {
        return; // success, informational and warning codes (STATUS_BUFFER_OVERFLOW...)
    }
    extern "system" {
        fn PsGetCurrentProcess() -> *mut core::ffi::c_void;
        fn PsGetProcessImageFileName(p: *mut core::ffi::c_void) -> *const u8;
        fn PsGetCurrentProcessId() -> PVOID;
        fn PsGetCurrentThreadId() -> PVOID;
    }
    let name = PsGetProcessImageFileName(PsGetCurrentProcess());
    if name.is_null() {
        return;
    }
    let want = &SVCFAIL_IMAGE[..SVCFAIL_IMAGE_LEN];
    if want != b"*" {
        for (i, w) in want.iter().enumerate() {
            if (*name.add(i)).to_ascii_lowercase() != w.to_ascii_lowercase() {
                return;
            }
        }
    }
    let n = SVCFAIL_LINES.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    if n == SVCFAIL_MAX_LINES {
        DbgPrint(b"[SVCFAIL] line cap reached; the rest are dropped\n\0".as_ptr());
    }
    if n >= SVCFAIL_MAX_LINES {
        return;
    }
    DbgPrint(
        b"[SVCFAIL] %.15s pid=%p tid=%p svc=0x%04lx status=0x%08lx args=%p %p %p %p %p %p\n\0"
            .as_ptr(),
        name,
        PsGetCurrentProcessId(),
        PsGetCurrentThreadId(),
        service & 0xFFFF,
        status,
        args[0] as PVOID,
        args[1] as PVOID,
        args[2] as PVOID,
        args[3] as PVOID,
        args[4] as PVOID,
        args[5] as PVOID,
    );
}

/// trap.S calls this when SVCFAIL is armed, with the service's return value, the number
/// the caller asked for (the trap frame's Rax), the trap frame (the first four arguments
/// are its Rcx/Rdx/R8/R9) and the kernel copy of the stack arguments (the fifth on).
#[cfg(target_arch = "x86_64")]
#[no_mangle]
pub unsafe extern "system" fn VibeSvcTraceExit(
    status: u64,
    service: u64,
    tf: ntkrnl_sys::ddk::PKTRAP_FRAME,
    stack_args: *const u64,
) {
    if (status as u32) < 0xC000_0000 {
        return;
    }
    svcfail_log(
        status as u32,
        service as u32,
        [
            (*tf).Rcx as usize,
            (*tf).Rdx as usize,
            (*tf).R8 as usize,
            (*tf).R9 as usize,
            *stack_args as usize,
            *stack_args.add(1) as usize,
        ],
    );
}

/// Selftest mode parsed from the tripwire blob: 0 none, 1 pattern, 2 guard.
static mut VIBE_SELFTEST: u8 = 0;
/// CSWITCH_SELFTEST=1 armed via fw_cfg (consumed by `KiStartSyncCensus`).
pub static mut CSWITCH_SELFTEST_ARMED: bool = false;
/// FREEZE_SELFTEST=1: see `ke::census::freeze_selftest`. Destructive.
pub static mut FREEZE_SELFTEST_ARMED: bool = false;
/// `UEXCVERBOSE`: no cap on the arm64 first-chance user-exception records.
pub static mut UEXC_VERBOSE: bool = false;

const TRIPWIRE_FILE: &[u8] = b"opt/org.vibeos.tripwire";
const CFG_MAX: usize = 256;

// ---------------------------------------------------------------------------
// fw_cfg transport (x86: ports 0x510 selector / 0x511 data;
//                   arm64: MMIO 0x09020000 — data @+0, selector @+8 big-endian)
// ---------------------------------------------------------------------------

mod fwcfg {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    use core::arch::asm;

    const FW_CFG_SIGNATURE: u16 = 0x0000;
    const FW_CFG_FILE_DIR: u16 = 0x0019;

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    unsafe fn select(key: u16) {
        const PORT_SEL: u16 = 0x510;
        asm!("out dx, ax", in("dx") PORT_SEL, in("ax") key, options(nomem, nostack));
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    unsafe fn read_u8() -> u8 {
        const PORT_DATA: u16 = 0x511;
        let v: u8;
        asm!("in al, dx", in("dx") PORT_DATA, out("al") v, options(nomem, nostack));
        v
    }

    // QEMU virt fw_cfg MMIO block, reached via the early-boot identity map
    // (proven live for this 2MB device block by the pre-Phase1 UART writes to
    // phys 0x09000000). Selector is BIG-ENDIAN on the MMIO transport; the data
    // register streams successive bytes on repeated 1-byte reads.
    /// Zero unless the loader identified this as QEMU virt AND identity-mapped
    /// the page (ke::arm64::stubs). Never a bare constant: `select` WRITES, and
    /// on a physical board this address is DRAM or unmapped, so an ungated probe
    /// corrupts memory or faults. `present()` is the only way in.
    #[cfg(target_arch = "aarch64")]
    unsafe fn fw_cfg_base() -> usize {
        extern "C" {
            static mut Arm64FwCfgPhysical: u64;
        }
        Arm64FwCfgPhysical as usize
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn present() -> bool {
        fw_cfg_base() != 0
    }

    #[cfg(not(target_arch = "aarch64"))]
    unsafe fn present() -> bool {
        true
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn select(key: u16) {
        core::ptr::write_volatile((fw_cfg_base() + 8) as *mut u16, key.to_be());
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn read_u8() -> u8 {
        core::ptr::read_volatile(fw_cfg_base() as *const u8)
    }

    unsafe fn read_into(buf: &mut [u8]) {
        for b in buf.iter_mut() {
            *b = read_u8();
        }
    }

    unsafe fn skip(n: usize) {
        for _ in 0..n {
            read_u8();
        }
    }

    unsafe fn read_be32() -> u32 {
        let mut b = [0u8; 4];
        read_into(&mut b);
        u32::from_be_bytes(b)
    }

    /// Read the named fw_cfg file into `out`; returns the byte count read, or
    /// None if fw_cfg is absent (not QEMU / signature mismatch) or no such file.
    pub unsafe fn read_file(name: &[u8], out: &mut [u8]) -> Option<usize> {
        // No fw_cfg here — do not touch the MMIO window at all (see fw_cfg_base).
        if !present() {
            return None;
        }
        // Probe the signature: "QEMU". Real hardware floats the port (0xFF).
        select(FW_CFG_SIGNATURE);
        let mut sig = [0u8; 4];
        read_into(&mut sig);
        if &sig != b"QEMU" {
            return None;
        }

        // Walk the file directory: be32 count, then 64-byte entries of
        // { be32 size, be16 select, u16 reserved, char name[56] }.
        select(FW_CFG_FILE_DIR);
        let count = read_be32();
        if count > 0x1000 {
            return None; // implausible — treat as absent
        }
        for _ in 0..count {
            let size = read_be32() as usize;
            let mut sel_b = [0u8; 2];
            read_into(&mut sel_b);
            let sel = u16::from_be_bytes(sel_b);
            skip(2); // reserved
            let mut fname = [0u8; 56];
            read_into(&mut fname);

            let nul = fname.iter().position(|&c| c == 0).unwrap_or(56);
            if &fname[..nul] == name {
                // Found it — select and stream out the contents.
                select(sel);
                let n = core::cmp::min(size, out.len());
                read_into(&mut out[..n]);
                return Some(n);
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Config parsing
// ---------------------------------------------------------------------------

fn token_val<'a>(tok: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    if tok.len() > key.len() && &tok[..key.len()] == key && tok[key.len()] == b'=' {
        Some(&tok[key.len() + 1..])
    } else {
        None
    }
}

unsafe fn apply_token(tok: &[u8]) {
    if let Some(val) = token_val(tok, b"SPECIALPOOL") {
        let tag: ULONG = if val == b"*" {
            b'*' as ULONG
        } else if (1..=4).contains(&val.len()) {
            // Tag written as displayed in pool dumps => little-endian bytes, space-padded.
            let mut b = [b' '; 4];
            b[..val.len()].copy_from_slice(val);
            u32::from_le_bytes(b)
        } else {
            DbgPrint(
                b"[TRIPWIRE] ERROR: SPECIALPOOL tag must be 1-4 chars or '*' (got %lu bytes)\n\0"
                    .as_ptr(),
                val.len() as u32,
            );
            return;
        };
        MmSpecialPoolTag = tag;
        DbgPrint(
            b"[TRIPWIRE] special pool armed: tag=0x%08lX (%c%c%c%c)\n\0".as_ptr(),
            tag,
            (tag & 0xFF) as u32,
            ((tag >> 8) & 0xFF) as u32,
            ((tag >> 16) & 0xFF) as u32,
            ((tag >> 24) & 0xFF) as u32,
        );
    } else if let Some(val) = token_val(tok, b"POOLFAIL") {
        let mut parts = val.splitn(2, |&c| c == b'/');
        let tag = parts.next().unwrap_or(b"");
        let every = parts.next().and_then(|n| core::str::from_utf8(n).ok()?.parse::<u32>().ok()).unwrap_or(0);
        if !(1..=4).contains(&tag.len()) || every == 0 {
            DbgPrint(b"[TRIPWIRE] ERROR: POOLFAIL wants <1-4 char tag>/<n>, n at least 1\n\0".as_ptr());
            return;
        }
        let mut b = [b' '; 4];
        b[..tag.len()].copy_from_slice(tag);
        let tag = u32::from_le_bytes(b);
        POOLFAIL_TAG.store(tag, core::sync::atomic::Ordering::Relaxed);
        POOLFAIL_EVERY.store(every, core::sync::atomic::Ordering::Relaxed);
        ExpPoolFlags |= ntkrnl_sys::mm::POOL_FLAG_FAIL_TAG;
        DbgPrint(
            b"[TRIPWIRE] every %luth allocation of tag 0x%08lX fails\n\0".as_ptr(),
            every,
            tag,
        );
    } else if let Some(val) = token_val(tok, b"SPECIALPOOL_UNDERRUNS") {
        if val == b"1" {
            MmSpecialPoolCatchOverruns = 0;
            DbgPrint(b"[TRIPWIRE] special pool mode: catch UNDERRUNS\n\0".as_ptr());
        }
    } else if let Some(val) = token_val(tok, b"SPECIALPOOL_SELFTEST") {
        VIBE_SELFTEST = match val {
            b"pattern" => 1,
            b"guard" => 2,
            _ => {
                DbgPrint(b"[TRIPWIRE] ERROR: unknown SPECIALPOOL_SELFTEST value\n\0".as_ptr());
                0
            }
        };
    } else if let Some(val) = token_val(tok, b"CSWITCH_SELFTEST") {
        // cswitchdep-design.md: prove the detector barks — deliberately hold a
        // spinlock across a (simulated) voluntary switch at census start and
        // expect SLEEP_WITH_SPINLOCK. Non-destructive; runs once at PASSIVE.
        if val == b"1" {
            CSWITCH_SELFTEST_ARMED = true;
            #[cfg(feature = "cswitchdep")]
            DbgPrint(b"[TRIPWIRE] cswitchdep selftest armed\n\0".as_ptr());
            // Fail loud, never silently degrade: armed without the detector
            // in the build is a config error, not a no-op.
            #[cfg(not(feature = "cswitchdep"))]
            DbgPrint(
                b"[TRIPWIRE] ERROR: CSWITCH_SELFTEST armed but cswitchdep NOT built in (need --cswitchdep)\n\0"
                    .as_ptr(),
            );
        }
    } else if let Some(val) = token_val(tok, b"FREEZE_SELFTEST") {
        // Prove a bugcheck stops the OTHER CPUs: once the system is up, a thread on
        // the last CPU prints ticks while this one bugchecks. Pass = ticks stop at the
        // *** BUGCHECK banner (which prints before the freeze, on purpose: a hung freeze
        // still leaves the crash code). Destructive by design -- the boot dies (0xE2).
        if val == b"1" {
            FREEZE_SELFTEST_ARMED = true;
            DbgPrint(b"[TRIPWIRE] freeze selftest armed\n\0".as_ptr());
        }
    } else if let Some(val) = token_val(tok, b"RUSTPANIC_SELFTEST") {
        // crash-value lane: prove the shared panic handler barks — deliberate
        // panic!() with a formatted message. Expect on serial: the full
        // "*** RUST PANIC in ntoskrnl at …tripwire.rs:…" report (message +
        // location + raw-PC backtrace) followed by BUGCHECK 0xE0525354
        // (panic_common::RUST_PANIC). Destructive by design — the boot dies.
        if val == b"1" {
            // Seed a few recognizable flight-recorder events so the Layer-3
            // crash sidecar (KeBugCheckWithTf -> flightrec_dump_recent) has
            // content to format. The selftest fires at Mm Phase 0, before any
            // real gate/pushlock traffic, so the ring is otherwise empty here.
            // Sentinel obj/thr values (0xABCD.../0x1111...) make the seeded
            // rows unmistakable in the [FLIGHTREC] tail. Destructive path only.
            use crate::ke::flightrec;
            flightrec::flightrec_log(flightrec::OP_GATE_PARK, 0xABCD_0001, 0x1111_0001, 0);
            flightrec::flightrec_log(flightrec::OP_GATE_SIGNAL, 0xABCD_0001, 0x2222_0002, 0);
            flightrec::flightrec_log(flightrec::OP_PL_WAKE, 0xABCD_0002, 0x3333_0003, 2);
            DbgPrint(
                b"[TRIPWIRE] rust-panic selftest: panicking NOW (expect *** RUST PANIC + BUGCHECK 0xE0525354)\n\0"
                    .as_ptr(),
            );
            panic!("rust-panic selftest: deliberate panic via tripwire (answer={})", 42);
        }
    } else if token_val(tok, b"KD").is_some() {
        // KD=COM2 and KD=KDBG are consumed directly by kd64 KdInitSystem (via
        // VibeTripwireHasToken, long before this Mm-phase parse), KD=BREAK by
        // ex-rust's init.rs: one stop at KDBG's prompt. Recognized
        // here only so it doesn't trip the unknown-token error below.
    } else if let Some(val) = token_val(tok, b"MEMCENSUS") {
        if val == b"1" {
            crate::ARM3::census::MEMCENSUS_ARMED.store(true, core::sync::atomic::Ordering::Relaxed);
            DbgPrint(b"[TRIPWIRE] memory census armed: a [MEMCENSUS] line at every process teardown\n\0".as_ptr());
        }
    } else if let Some(val) = token_val(tok, b"OBDENY") {
        if val == b"1" {
            VibeObDenyArmed = 1;
            DbgPrint(b"[TRIPWIRE] object access denials explained: [OBDENY] lines\n\0".as_ptr());
        }
    } else if let Some(val) = token_val(tok, b"BADCLOSE") {
        if val == b"1" {
            VibeBadCloseArmed = 1;
            DbgPrint(
                b"[TRIPWIRE] closes of handles that aren't open: [BADCLOSE] lines\n\0".as_ptr(),
            );
        }
    } else if let Some(val) = token_val(tok, b"IRPTRACE") {
        if val == b"1" {
            VibeIrpTraceArmed = 1;
            DbgPrint(b"[TRIPWIRE] IRP completion trace armed: a BUGCHECK 0x44 names every completer\n\0".as_ptr());
        }
    } else if let Some(val) = token_val(tok, b"KEYEDWAKE") {
        if val == b"1" {
            VibeKeyedWakeArmed = 1;
            DbgPrint(b"[TRIPWIRE] keyed-event wake timing armed: a [KEYEDWAKE] line per 64 wakes in a process\n\0".as_ptr());
        }
    } else if let Some(val) = token_val(tok, b"SVCFAIL") {
        // Log every system call from the named image (a case-insensitive prefix of its
        // 15-char ImageFileName, or `*` for all) that returns an NTSTATUS error.
        let n = val.len().min((*&raw const SVCFAIL_IMAGE).len());
        SVCFAIL_IMAGE[..n].copy_from_slice(&val[..n]);
        SVCFAIL_IMAGE_LEN = n;
        VibeSvcTraceArmed = 1;
        DbgPrint(b"[TRIPWIRE] SVCFAIL armed: failing system calls are logged as [SVCFAIL]\n\0".as_ptr());
    } else if tok == b"UEXCVERBOSE" {
        // Print EVERY first-chance user exception in full, lifting the per-code
        // cap in ke/arm64/stubs.rs `uexc_should_print` (which exists because
        // FEX takes access violations and alignment faults by design).
        UEXC_VERBOSE = true;
    } else if token_val(tok, b"NVME_AFFINITY").is_some()
        || token_val(tok, b"NVME_LOSE_COMPLETION").is_some()
        || token_val(tok, b"NVME_FAIL_START").is_some()
        || token_val(tok, b"NVME_BAD_DMA").is_some()
        || token_val(tok, b"NVME_STRAY_DMA").is_some()
        || token_val(tok, b"NVME_PASSIVE_ISR").is_some()
        || token_val(tok, b"NVME_KEEP_CACHE").is_some()
        || token_val(tok, b"XHCI_MSI_MESSAGES").is_some()
        || token_val(tok, b"USBPORT_EPSTATS").is_some()
        || token_val(tok, b"USBPORT_REFUSE").is_some()
    {
        // For nvme.sys and usbport, through the registry copy, like QUIET.
    } else if tok == b"APLATECOUNT" || tok == b"APLATEMASK" {
        // For KeStartAllProcessors (ke/amd64/mproc.rs), which asks VibeTripwireHasToken.
    } else if tok == b"X2APIC" || tok == b"X2APICLOCKED" || tok == b"X2APICLOCKEDAP" {
        // For the loader and the amd64 HAL (x2apic.rs in both).
    } else if tok == b"LEGIDE_DETECT" {
        // For legide.sys, which asks VibeTripwireHasToken from DriverEntry.
    } else if tok == b"PCI_SEGMENT_SPLIT" {
        // For the arm64 HAL's ECAM (ecam.rs), asked when it first reads the MCFG.
    } else if tok == b"ITS_MISSTEER" {
        // For the arm64 HAL's ITS (its.rs), which asks VibeTripwireHasToken when it
        // is first probed.
    } else if tok == b"SMMU=TRANSLATE" {
        // For the arm64 HAL, which asks VibeTripwireHasToken before the first
        // driver starts (smmu.rs): drive each SMMUv3 for real, not in bypass.
    } else if tok == b"FEX_TSO=1" || (tok.starts_with(b"FEX_") && tok.contains(&b'=')) {
        // For the FEX CPU layers (vendor/fex Common/UniprocessorTSO.h), through the
        // registry copy, like QUIET.
    } else if tok == b"QUIET" {
        // For user mode, not the kernel: winlogon reads it back through
        // VibeTripwireRead's registry copy. Recognized here only so it doesn't
        // trip the unknown-token error below.
    } else if !tok.is_empty() {
        // A run with this line fails (vibeos-test smoke_checks.rs, tripwire_check): it didn't
        // test what it was asked to. A word that something else reads gets an arm above.
        let mut word = [0u8; 64];
        let n = tok.len().min(word.len() - 1);
        word[..n].copy_from_slice(&tok[..n]);
        DbgPrint(
            b"[TRIPWIRE] ERROR: unknown tripwire token '%s' (ignored)\n\0".as_ptr(),
            word.as_ptr(),
        );
    }
}

// ---------------------------------------------------------------------------
// Entry points
// ---------------------------------------------------------------------------

/// This boot's raw config, kept from `vibe_tripwire_init` for `VibeTripwireRead`.
/// A copy rather than a re-read: arm64 reaches fw_cfg through the early-boot
/// identity map, which a Phase 1 caller cannot count on.
struct TripwireCopy {
    len: usize,
    bytes: [u8; CFG_MAX],
}
static mut TRIPWIRE_COPY: TripwireCopy = TripwireCopy { len: 0, bytes: [0; CFG_MAX] };

/// Called at the top of MmArmInitSystem Phase 0 — before system-PTE sizing and
/// MiInitializeSpecialPool, so an armed MmSpecialPoolTag influences both.
pub unsafe fn vibe_tripwire_init(load_options: *const u8) {
    let mut cfg = [0u8; CFG_MAX];
    let n = match fwcfg::read_file(TRIPWIRE_FILE, &mut cfg) {
        Some(n) => {
            DbgPrint(b"[TRIPWIRE] config received (%lu bytes)\n\0".as_ptr(), n as u32);
            n
        }
        None => match from_load_options(load_options, &mut cfg) {
            Some(n) => {
                DbgPrint(b"[TRIPWIRE] config from the boot options (%lu bytes)\n\0".as_ptr(), n as u32);
                n
            }
            None => return, // no tripwire — normal boot
        },
    };
    let copy = core::ptr::addr_of_mut!(TRIPWIRE_COPY);
    core::ptr::copy_nonoverlapping(cfg.as_ptr(), (*copy).bytes.as_mut_ptr(), n);
    (*copy).len = n;

    for tok in cfg[..n].split(|&c| c == b' ' || c == b';' || c == b'\n' || c == b'\0') {
        if !tok.is_empty() {
            apply_token(tok);
        }
    }
}

/// The tripwire on real hardware, which has no fw_cfg: a `/TRIPWIRE=<cfg>` boot
/// option (freeldr.ini `Options=`), tokens separated by commas, since the load
/// options are themselves space-separated (`/TRIPWIRE=SPECIALPOOL=*,QUIET`).
/// The key is matched in either case; a pool tag is taken as written.
unsafe fn from_load_options(opts: *const u8, out: &mut [u8; CFG_MAX]) -> Option<usize> {
    if opts.is_null() {
        return None;
    }
    let mut len = 0usize;
    while *opts.add(len) != 0 && len < 4096 {
        len += 1;
    }
    let opts = core::slice::from_raw_parts(opts, len);
    const KEY: &[u8] = b"TRIPWIRE=";
    for word in opts.split(|&c| c == b' ' || c == b'\t') {
        let word = word.strip_prefix(b"/").unwrap_or(word);
        if word.len() > KEY.len() && word[..KEY.len()].eq_ignore_ascii_case(KEY) {
            let val = &word[KEY.len()..];
            let n = val.len().min(CFG_MAX);
            for (o, &c) in out.iter_mut().zip(&val[..n]) {
                *o = if c == b',' { b' ' } else { c };
            }
            return Some(n);
        }
    }
    None
}

/// FFI lookup for OTHER kernel crates (crash-value: kd64-rust's `KD=COM2`
/// opt-in runs at KdInitSystem time, long BEFORE `vibe_tripwire_init`).
/// Re-reads the fw_cfg tripwire blob (cheap port/MMIO I/O, side-effect-free)
/// and reports whether an exact space/semicolon-separated token is present.
/// Returns 0 on non-QEMU / no tripwire file.
#[no_mangle]
pub unsafe extern "system" fn VibeTripwireHasToken(needle: *const u8, len: usize) -> u8 {
    if needle.is_null() || len == 0 {
        return 0;
    }
    let mut cfg = [0u8; CFG_MAX];
    let n = match fwcfg::read_file(TRIPWIRE_FILE, &mut cfg) {
        Some(n) => n,
        // Real hardware: the boot-option copy, once vibe_tripwire_init has run.
        None => VibeTripwireRead(cfg.as_mut_ptr(), CFG_MAX),
    };
    if n == 0 {
        return 0;
    }
    let needle = core::slice::from_raw_parts(needle, len);
    for tok in cfg[..n].split(|&c| c == b' ' || c == b';' || c == b'\n' || c == b'\0') {
        if tok == needle {
            return 1;
        }
    }
    0
}

/// FFI for OTHER kernel crates: copy this boot's raw tripwire config (no NUL)
/// into `out`, returning the bytes copied, 0 when the boot had none. Lets the
/// config manager publish it to user mode (`VibeTripwire` under
/// CurrentControlSet\Control), so a user-mode harness hook can take per-boot
/// knobs too: winlogon's QUIET, which conformance boots set. Valid from
/// MmArmInitSystem Phase 0 on.
#[no_mangle]
pub unsafe extern "system" fn VibeTripwireRead(out: *mut u8, cap: usize) -> usize {
    let copy = core::ptr::addr_of!(TRIPWIRE_COPY);
    let n = core::cmp::min((*copy).len, cap);
    if out.is_null() || n == 0 {
        return 0;
    }
    core::ptr::copy_nonoverlapping((*copy).bytes.as_ptr(), out, n);
    n
}

/// Called right after MiInitializeSpecialPool. Reports arming outcome loudly and
/// runs the destructive selftest when requested (expected result: BUGCHECK).
pub unsafe fn vibe_tripwire_post_pool_init() {
    use crate::ARM3::special::{
        MmAllocateSpecialPool, MmFreeSpecialPool, MiSpecialPoolCapacity, MmIsSpecialPoolAddress, MmSpecialPoolStart,
    };

    if MmSpecialPoolTag == 0 || MmSpecialPoolTag == u32::MAX {
        return;
    }

    // Fail loud: the tag was armed but init didn't produce a pool.
    if MmSpecialPoolStart.is_null() {
        DbgPrint(b"[TRIPWIRE] ERROR: special pool armed but NOT initialized\n\0".as_ptr());
        return;
    }

    // ROUTING CHECK — the one that matters, and the one whose absence let a dead
    // tripwire ship. An initialized special pool proves nothing on its own: the
    // production path is ExAllocatePoolWithTag consulting ExpPoolFlags, and when
    // MiInitializeSpecialPool set the wrong flag bit, every allocation went to
    // ordinary pool while this function still printed "ACTIVE". Anything that only
    // calls MmAllocateSpecialPool directly is a component test wearing an
    // end-to-end label. So: allocate the way a driver does, and ask where it landed.
    // Probe with the ARMED tag: MmUseSpecialPool routes only that tag (or every tag for
    // '*'), so a fixed probe tag reported "NOT ROUTING" for every per-tag hunt
    // (SPECIALPOOL=pMrM, 2026-12-05) while those allocations were in fact routed.
    let probe_tag = if MmSpecialPoolTag == '*' as u32 { u32::from_le_bytes(*b"Vibe") } else { MmSpecialPoolTag };
    let probe = ExAllocatePoolWithTag(0 /* NonPagedPool */, 64, probe_tag);
    if probe.is_null() {
        DbgPrint(b"[TRIPWIRE] ERROR: routing probe allocation failed\n\0".as_ptr());
        return;
    }
    if MmIsSpecialPoolAddress(probe) == 0 {
        // Loud and specific: armed, initialized, and NOT routing. Every corruption
        // hunt run in this state silently produces a normal-pool boot.
        DbgPrint(
            b"[TRIPWIRE] ERROR: special pool NOT ROUTING - ExAllocatePoolWithTag returned\
              \n[TRIPWIRE]        ordinary pool %p. Corruption hunting is DISABLED this boot.\n\0"
                .as_ptr(),
            probe,
        );
        ExFreePoolWithTag(probe, probe_tag);
        return;
    }
    ExFreePoolWithTag(probe, probe_tag);
    DbgPrint(b"[TRIPWIRE] special pool ACTIVE (routing verified)\n\0".as_ptr());
    DbgPrint(
        b"[TRIPWIRE] special pool holds %lu allocations under a page each; what it can't take, and what was\
          \n[TRIPWIRE] allocated before now, is in ordinary pool. Each MISS line below names a reason.\n\0"
            .as_ptr(),
        MiSpecialPoolCapacity,
    );

    match VIBE_SELFTEST {
        1 => {
            // Pattern selftest: corrupt the fill pattern just BEFORE the user
            // buffer (overrun mode places data at page end; the slack between
            // POOL_HEADER and the buffer is pattern-checked at free time) =>
            // BUGCHECK 0xC1 case 0x23. NB `p.add(size)` would hit the GUARD
            // page instead when size is align-multiple — that's the other test.
            DbgPrint(b"[TRIPWIRE] SELFTEST pattern: expecting BUGCHECK 0xC1\n\0".as_ptr());
            let p = MmAllocateSpecialPool(64, u32::from_le_bytes(*b"Vibe"), 0 /* NonPagedPool */, 2);
            if p.is_null() {
                DbgPrint(b"[TRIPWIRE] ERROR: selftest allocation failed\n\0".as_ptr());
                return;
            }
            core::ptr::write_volatile((p as *mut u8).sub(1), 0xAA);
            MmFreeSpecialPool(p);
            DbgPrint(b"[TRIPWIRE] ERROR: pattern selftest NOT caught\n\0".as_ptr());
        }
        2 => {
            // Guard selftest: touch the guard page just past the allocation's
            // page => immediate fault (BUGCHECK 0x50) at the corrupting store.
            DbgPrint(b"[TRIPWIRE] SELFTEST guard: expecting BUGCHECK 0x50\n\0".as_ptr());
            let p = MmAllocateSpecialPool(64, u32::from_le_bytes(*b"Vibe"), 0 /* NonPagedPool */, 2);
            if p.is_null() {
                DbgPrint(b"[TRIPWIRE] ERROR: selftest allocation failed\n\0".as_ptr());
                return;
            }
            let guard = ((p as usize & !(PAGE_SIZE - 1)) + PAGE_SIZE) as *mut u8;
            core::ptr::write_volatile(guard, 0xAA);
            DbgPrint(b"[TRIPWIRE] ERROR: guard selftest NOT caught\n\0".as_ptr());
        }
        _ => {}
    }
}
