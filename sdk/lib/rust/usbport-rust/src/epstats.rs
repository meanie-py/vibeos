//! Opt-in per-endpoint service counters, for "why does this endpoint crawl?".
//!
//! Tripwire token `USBPORT_EPSTATS=1`. Off, every hook is one relaxed load. On, usbport counts,
//! per endpoint, how it serviced work (the DPC's endpoint walk did it, or skipped it as locked or
//! not ACTIVE; the worker thread did it, or found it busy), and the timer prints a line per
//! endpoint every ~10 s with that and the endpoint's live state, plus the FDO's DMA map queue.
//! (Not counted: which path reported a completion. Our xHCI miniport always invalidates with a
//! NULL endpoint, so a per-endpoint count of that could only read zero.)
//!
//! Built for the -smp 2 second-disk starvation (usbstorm, 2026-12-10): one usb-storage disk ran
//! ~900 reads/s and the other ~0.5 on the same xHCI, at -smp 2 only. ~1.5 s per read is three
//! phases at the timer's 500 ms, i.e. that disk's endpoints looked serviced only by the timer.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};

use crate::types::*;
use ntkrnl_sys::driver_ddk::DbgPrint;
use ntkrnl_sys::ke::{KeAcquireSpinLockAtDpcLevel, KeReleaseSpinLockFromDpcLevel};
use ntkrnl_sys::ddk::LIST_ENTRY;

static ON: AtomicBool = AtomicBool::new(false);
static TICKS: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Kind {
    DpcWorked,
    DpcSkippedLocked,
    DpcSkippedState,
    ThreadWorked,
    ThreadBusy,
}
const EP_KINDS: usize = 5;
const EP_SLOTS: usize = 16;

struct Slot {
    endpoint: AtomicUsize,
    counts: [AtomicU32; EP_KINDS],
}
#[allow(clippy::declare_interior_mutable_const)]
const EMPTY: Slot = Slot {
    endpoint: AtomicUsize::new(0),
    counts: [const { AtomicU32::new(0) }; EP_KINDS],
};
static TABLE: [Slot; EP_SLOTS] = [EMPTY; EP_SLOTS];

/// AddDevice (PASSIVE_LEVEL): read the token once.
pub unsafe fn init() {
    if crate::msi::tripwire_value(&[
        b'U' as u16, b'S' as u16, b'B' as u16, b'P' as u16, b'O' as u16, b'R' as u16, b'T' as u16,
        b'_' as u16, b'E' as u16, b'P' as u16, b'S' as u16, b'T' as u16, b'A' as u16, b'T' as u16,
        b'S' as u16,
    ])
    .is_some()
        && !ON.swap(true, Relaxed)
    {
        DbgPrint(b"[EPSTATS] on: per-endpoint service counters every ~10 s\n\0".as_ptr().cast());
    }
}

#[inline]
pub fn on() -> bool {
    ON.load(Relaxed)
}

pub fn note(endpoint: PUSBPORT_ENDPOINT, kind: Kind) {
    if !on() || endpoint.is_null() {
        return;
    }
    let key = endpoint as usize;
    for slot in &TABLE {
        let cur = slot.endpoint.load(Relaxed);
        if cur == key
            || (cur == 0
                && (slot.endpoint.compare_exchange(0, key, Relaxed, Relaxed).is_ok()
                    || slot.endpoint.load(Relaxed) == key))
        {
            slot.counts[kind as usize].fetch_add(1, Relaxed);
            return;
        }
    }
}

/// USBPORT_TimerDpc (500 ms, DISPATCH_LEVEL): every 20th tick, one line per LIVE endpoint
/// that has been counted. Walks the FDO's EndpointList under its lock rather than the table,
/// because a table slot can outlive its endpoint and SPECIALPOOL=usbp faults on that read. The
/// fields themselves are read without the endpoint's locks: a snapshot for a human.
pub unsafe fn tick(fdo: PUSBPORT_DEVICE_EXTENSION) {
    if !on() || TICKS.fetch_add(1, Relaxed) % 20 != 19 {
        return;
    }
    let lock = core::ptr::addr_of_mut!((*fdo).EndpointListSpinLock) as *mut usize;
    KeAcquireSpinLockAtDpcLevel(lock);
    let head = core::ptr::addr_of_mut!((*fdo).EndpointList) as *mut LIST_ENTRY;
    let mut entry = (*head).Flink;
    while !entry.is_null() && entry != head {
        let ep = (entry as usize - core::mem::offset_of!(USBPORT_ENDPOINT, EndpointLink))
            as PUSBPORT_ENDPOINT;
        entry = (*entry).Flink;
        let Some(slot) = TABLE.iter().find(|s| s.endpoint.load(Relaxed) == ep as usize) else {
            continue;
        };
        let c = |k: Kind| slot.counts[k as usize].load(Relaxed);
        let nonempty = |l: *mut LIST_ENTRY| ((*l).Flink != l) as u32;
        DbgPrint(
            b"[EPSTATS] ep %p flags %x state %u/%u lock %d lists p%u t%u c%u worker %u | dpc work %u locked %u state %u | thread work %u busy %u\n\0"
                .as_ptr()
                .cast(),
            ep,
            (*ep).Flags,
            (*ep).StateLast,
            (*ep).StateNext,
            (*ep).LockCounter,
            nonempty(core::ptr::addr_of_mut!((*ep).PendingTransferList)),
            nonempty(core::ptr::addr_of_mut!((*ep).TransferList)),
            nonempty(core::ptr::addr_of_mut!((*ep).CancelList)),
            (!(*ep).WorkerLink.Flink.is_null()) as u32,
            c(Kind::DpcWorked),
            c(Kind::DpcSkippedLocked),
            c(Kind::DpcSkippedState),
            c(Kind::ThreadWorked),
            c(Kind::ThreadBusy),
        );
    }
    KeReleaseSpinLockFromDpcLevel(lock);
    // A transfer waiting for a DMA adapter channel sits on the FDO's MapTransferList, on no
    // endpoint list, so the lines above cannot see it.
    let map = core::ptr::addr_of_mut!((*fdo).MapTransferList) as *mut LIST_ENTRY;
    DbgPrint(
        b"[EPSTATS] fdo %p map list %u busy %d\n\0".as_ptr().cast(),
        fdo,
        ((*map).Flink != map) as u32,
        (*fdo).MapTransferBusy,
    );
}
