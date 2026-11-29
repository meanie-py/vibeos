//! The engine worker's watchdog. Everything TDI clients send (AFD's sends, dhcpcsvc's DHCP
//! datagrams) completes from the one worker thread, so a worker that stops looping strands
//! every pending IRP, and their callers wait forever holding whatever they hold (the
//! dhcpcsvc ApiLock deadlock: its dispatch thread sat in send_discover's sendto while the
//! stack went silent). The worker cannot report its own wedge, so it records a heartbeat
//! and what it is doing; this thread prints that, once per stall, when the beat stops.
//!
//! Quiet when healthy: the worker's longest sleep is 100 ms, so 20 s with no beat is a
//! wedge, not idleness.
use core::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
use core::ptr::null_mut;

use crate::serial::nsprint;
use crate::time::{delay_ms, now};
use ntkrnl_sys::ddk::{HANDLE, PsCreateSystemThread};

static BEAT: AtomicU64 = AtomicU64::new(0);
static PHASE: AtomicU32 = AtomicU32::new(0);
static ARG: AtomicUsize = AtomicUsize::new(0);
/// The completion routine `complete` is about to run (the IRP's current stack location's),
/// and the worker thread, for the stall report.
static ROUTINE: AtomicUsize = AtomicUsize::new(0);
static WORKER: AtomicUsize = AtomicUsize::new(0);

/// Called once by the worker thread itself.
pub fn set_worker() {
    // An ETHREAD begins with its KTHREAD (Tcb); KeGetCurrentThread is not a driver export.
    WORKER.store(unsafe { ntkrnl_sys::ddk::PsGetCurrentThread() } as usize, Relaxed);
}

#[inline]
pub fn routine(r: usize) {
    ROUTINE.store(r, Relaxed);
}

/// What the worker is doing; `arg` names it further (a client handler, a command kind).
#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Phase {
    Poll = 1,
    Apply = 2,
    Bridge = 3,
    IndicateDatagram = 4,
    IndicateReceive = 5,
    IndicateConnect = 6,
    Complete = 7,
    Other = 8,
    Wait = 9,
}

const NAMES: [&str; 10] = [
    "?", "poll links", "apply command", "bridge", "indicate datagram (client handler)",
    "indicate receive (client handler)", "indicate connect (client handler)",
    "complete IRP", "other", "wait",
];

/// Once per worker iteration.
#[inline]
pub fn beat() {
    BEAT.fetch_add(1, Relaxed);
}

#[inline]
pub fn phase(p: Phase, arg: usize) {
    ARG.store(arg, Relaxed);
    PHASE.store(p as u32, Relaxed);
}

const STALL_MS: i64 = 20_000;

unsafe extern "system" fn watchdog(_context: ntkrnl_sys::ddk::PVOID) {
    let mut last = BEAT.load(Relaxed);
    let mut since = now().total_millis() as i64;
    let mut reported = false;
    loop {
        delay_ms(5_000);
        let b = BEAT.load(Relaxed);
        let t = now().total_millis() as i64;
        if b != last {
            if reported {
                nsprint!("[NETSTACK] worker resumed after {} ms\n", t - since);
            }
            last = b;
            since = t;
            reported = false;
        } else if !reported && t - since >= STALL_MS && b != 0 {
            let p = PHASE.load(Relaxed) as usize;
            let thr = WORKER.load(Relaxed) as *const ntkrnl_sys::ddk::_KTHREAD;
            let wait_reason = if thr.is_null() { 0xff } else { unsafe { core::ptr::read_volatile(core::ptr::addr_of!((*thr).WaitReason)) } };
            nsprint!(
                "[NETSTACK] worker STALLED {} ms in {} (phase {}, arg {:#x}), beat {}, completion routine {:#x}, thread {:#x} wait reason {}\n",
                t - since,
                NAMES.get(p).copied().unwrap_or("?"),
                p,
                ARG.load(Relaxed),
                b,
                ROUTINE.load(Relaxed),
                thr as usize,
                wait_reason
            );
            reported = true;
        }
    }
}

pub fn start() {
    let mut handle: HANDLE = null_mut();
    let start: ntkrnl_sys::ddk::PKSTART_ROUTINE =
        Some(unsafe { core::mem::transmute(watchdog as *const ()) });
    let status = unsafe { PsCreateSystemThread(&mut handle, 0x001F_03FF, null_mut(), null_mut(), null_mut(), start, null_mut()) };
    if status < 0 {
        nsprint!("[NETSTACK] watchdog: PsCreateSystemThread {:#010x}\n", status as u32);
    } else {
        unsafe { ntkrnl_sys::ddk::ZwClose(handle) };
    }
}
