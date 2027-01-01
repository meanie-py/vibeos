//! What happens to a transfer the miniport refuses (SubmitTransfer returned a failure).
//!
//! Diverges from the C, which leaves it on the endpoint's TransferList and tries again whenever
//! something else visits the endpoint. On a bus with no other traffic nothing does.
//!
//! * If the endpoint has a transfer in flight ahead of it, that one's completion brings the next
//!   visit (a full ring or TD pool is this case), so nothing is done here.
//! * Otherwise one timer per controller marks the endpoint for the worker thread. The wait is as
//!   long as the transfer has been refused so far, so it doubles, from FIRST_WAIT_MS. Visits
//!   before that don't try again: an attempt may itself cause the next visit (usbxhci sends a
//!   command, and its completion visits every endpoint), and the two would drive each other.
//! * A transfer still refused after GIVE_UP_MS completes with USBD_STATUS_INTERNAL_HC_ERROR,
//!   and so do the unsent parts of the same split transfer: sending those would skip data.
//!
//! Locks: `refused` runs under the endpoint's EndpointSpinLock, which guards RefusedSince.
//! SubmitRetrySpinLock guards SubmitRetryDue and is a leaf.
//!
//! The test switch, tripwire token `USBPORT_REFUSE=<hex ms>`, refuses every fourth bulk transfer
//! of exactly TEST_BYTES for that long (tools/payloads/usbrefuse). It is read once, from the
//! kernel's own tripwire value, before any transfer exists.

use core::sync::atomic::{
    AtomicI32, AtomicU32,
    Ordering::{Relaxed, SeqCst},
};

use crate::cb;
use crate::glue::*;
use crate::types::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::ddk::{
    KeInitializeDpc, KeInitializeSpinLock, KeInitializeTimer, KeSetTimer, LARGE_INTEGER,
    PDEVICE_OBJECT, PRKDPC,
};
use ntkrnl_sys::driver_ddk::*;
use ntkrnl_sys::ke::*;
use ntkrnl_sys::rtl::*;

const FIRST_WAIT_MS: u32 = 10;
const LONGEST_WAIT_MS: u32 = 1000;
const GIVE_UP_MS: u32 = 5000;
const USBD_STATUS_INTERNAL_HC_ERROR: USBD_STATUS = 0x8000_0800u32 as USBD_STATUS;

const TEST_BYTES: u32 = 0xA00;
static TEST_MS: AtomicU32 = AtomicU32::new(0);
static TEST_SEEN: AtomicU32 = AtomicU32::new(0);

/// Log lines per boot for "refused" and "accepted after"; giving up is always logged.
static LINES: AtomicU32 = AtomicU32::new(0);
const MAX_LINES: u32 = 64;

extern "system" {
    fn USBPORT_SignalWorkerThread(FdoDevice: PDEVICE_OBJECT);
    fn USBPORT_QueueDoneTransfer(Transfer: PUSBPORT_TRANSFER, USBDStatus: USBD_STATUS) -> BOOLEAN;
}

/// Milliseconds of interrupt time, never 0 (0 means "not refused" and "timer not set").
unsafe fn now_ms() -> u32 {
    (KeQueryInterruptTime() / 10_000) as u32 | 1
}

/// AddDevice (PASSIVE_LEVEL).
pub unsafe fn init(fdo: PDEVICE_OBJECT, ext: PUSBPORT_DEVICE_EXTENSION) {
    KeInitializeSpinLock(&raw mut (*ext).SubmitRetrySpinLock);
    KeInitializeTimer(&raw mut (*ext).SubmitRetryTimer);
    KeInitializeDpc(&raw mut (*ext).SubmitRetryDpc, cb!(retry_dpc), fdo as PVOID);

    if let Some(ms) = crate::msi::tripwire_value(crate::msi::utf16!("USBPORT_REFUSE")) {
        if TEST_MS.swap(ms, Relaxed) == 0 {
            DbgPrint(
                c"[USBPORT] test switch: refusing some %u-byte bulk transfers for %u ms\n".as_ptr(),
                TEST_BYTES,
                ms,
            );
        }
    }
}

/// The test switch: must this transfer be refused without asking the miniport?
pub unsafe fn test_refuses(endpoint: PUSBPORT_ENDPOINT, transfer: PUSBPORT_TRANSFER) -> bool {
    let ms = TEST_MS.load(Relaxed);
    if ms == 0
        || (*transfer).TransferParameters.TransferBufferLength != TEST_BYTES
        || (*endpoint).EndpointProperties.TransferType != USBPORT_TRANSFER_TYPE_BULK
    {
        return false;
    }
    match (*transfer).RefusedSince {
        0 => TEST_SEEN.fetch_add(1, Relaxed) % 4 == 3,
        since => now_ms().wrapping_sub(since) < ms,
    }
}

/// Was `transfer` refused, with the timer for the next attempt still to come? Under
/// EndpointSpinLock.
pub unsafe fn must_wait(endpoint: PUSBPORT_ENDPOINT, transfer: PUSBPORT_TRANSFER) -> bool {
    (*transfer).RefusedSince != 0
        && AtomicI32::from_ptr(&raw mut (*endpoint).SubmitRetry).load(SeqCst) != 0
}

/// The miniport took `transfer`.
pub unsafe fn accepted(transfer: PUSBPORT_TRANSFER) {
    let since = core::mem::replace(&mut (*transfer).RefusedSince, 0);
    if since != 0 && LINES.fetch_add(1, Relaxed) < MAX_LINES {
        DbgPrint(
            c"[USBPORT] transfer %p accepted after %u ms\n".as_ptr(),
            transfer,
            now_ms().wrapping_sub(since),
        );
    }
}

/// The miniport refused `transfer`, the first one on the endpoint's TransferList that is not
/// submitted. DISPATCH_LEVEL, under EndpointSpinLock.
pub unsafe fn refused(
    ext: PUSBPORT_DEVICE_EXTENSION,
    endpoint: PUSBPORT_ENDPOINT,
    transfer: PUSBPORT_TRANSFER,
    status: MPSTATUS,
) {
    if (*endpoint).TransferList.Flink != &raw mut (*transfer).TransferLink {
        (*transfer).RefusedSince = 0;
        return;
    }

    let now = now_ms();
    if (*transfer).RefusedSince == 0 {
        (*transfer).RefusedSince = now;
        if LINES.fetch_add(1, Relaxed) < MAX_LINES {
            DbgPrint(
                c"[USBPORT] transfer %p on endpoint %p refused (status %u), trying again\n"
                    .as_ptr(),
                transfer,
                endpoint,
                status as u32,
            );
        }
    }
    let waited = now.wrapping_sub((*transfer).RefusedSince);
    if waited >= GIVE_UP_MS {
        give_up(endpoint, transfer, waited);
        return;
    }

    // Mark first, then look at the timer: the DPC clears SubmitRetryDue before it collects the
    // marks, so a due time still standing here means it has yet to see this one.
    AtomicI32::from_ptr(&raw mut (*endpoint).SubmitRetry).store(1, SeqCst);
    let wait = waited
        .clamp(FIRST_WAIT_MS, LONGEST_WAIT_MS)
        .min(GIVE_UP_MS - waited);
    let due = now.wrapping_add(wait) | 1;
    KeAcquireSpinLockAtDpcLevel((&raw mut (*ext).SubmitRetrySpinLock).cast());
    if (*ext).SubmitRetryDue == 0 || (due.wrapping_sub((*ext).SubmitRetryDue) as i32) < 0 {
        (*ext).SubmitRetryDue = due;
        let mut relative: LARGE_INTEGER = core::mem::zeroed();
        relative.QuadPart = -(wait as i64 * 10_000);
        KeSetTimer(
            &raw mut (*ext).SubmitRetryTimer,
            relative,
            &raw mut (*ext).SubmitRetryDpc,
        );
    }
    KeReleaseSpinLockFromDpcLevel((&raw mut (*ext).SubmitRetrySpinLock).cast());
}

/// Complete `transfer` with an error, and with it the unsent rest of its split transfer.
unsafe fn give_up(endpoint: PUSBPORT_ENDPOINT, transfer: PUSBPORT_TRANSFER, waited: u32) {
    DbgPrint(
        c"[USBPORT] transfer %p on endpoint %p refused for %u ms, giving up\n".as_ptr(),
        transfer,
        endpoint,
        waited,
    );
    // Queued as done, a transfer may be freed at once on another CPU: read what the walk needs
    // before that. The parent lives until its last part is done.
    let split = (*transfer).Flags & TRANSFER_FLAG_SPLITED != 0;
    let parent = (*transfer).ParentTransfer;
    let head = &raw mut (*endpoint).TransferList;
    let mut entry = (*head).Flink;
    while entry != head {
        let next = (*entry).Flink;
        let t = (entry as usize - core::mem::offset_of!(USBPORT_TRANSFER, TransferLink))
            as PUSBPORT_TRANSFER;
        let same = t == transfer
            || (split && (*t).Flags & TRANSFER_FLAG_SPLITED != 0 && (*t).ParentTransfer == parent);
        if same && (*t).Flags & TRANSFER_FLAG_SUBMITED == 0 {
            (*t).Flags |= TRANSFER_FLAG_COMPLETED;
            (*t).CompletedTransferLen = 0;
            USBPORT_QueueDoneTransfer(t, USBD_STATUS_INTERNAL_HC_ERROR);
        }
        entry = next;
    }
}

/// The timer: hand every marked endpoint to the worker thread.
unsafe extern "system" fn retry_dpc(_dpc: PRKDPC, context: PVOID, _arg1: PVOID, _arg2: PVOID) {
    let fdo = context as PDEVICE_OBJECT;
    let ext = (*fdo).DeviceExtension as PUSBPORT_DEVICE_EXTENSION;

    KeAcquireSpinLockAtDpcLevel((&raw mut (*ext).SubmitRetrySpinLock).cast());
    (*ext).SubmitRetryDue = 0;
    KeReleaseSpinLockFromDpcLevel((&raw mut (*ext).SubmitRetrySpinLock).cast());

    KeAcquireSpinLockAtDpcLevel((&raw mut (*ext).EndpointListSpinLock).cast());
    let head = &raw mut (*ext).EndpointList;
    let mut entry = (*head).Flink;
    while entry != head {
        let endpoint = (entry as usize - core::mem::offset_of!(USBPORT_ENDPOINT, EndpointLink))
            as PUSBPORT_ENDPOINT;
        entry = (*entry).Flink;
        if AtomicI32::from_ptr(&raw mut (*endpoint).SubmitRetry).swap(0, SeqCst) != 0
            && (*endpoint).WorkerLink.Flink.is_null()
        {
            InsertTailList(&raw mut (*ext).WorkerList, &raw mut (*endpoint).WorkerLink);
        }
    }
    KeReleaseSpinLockFromDpcLevel((&raw mut (*ext).EndpointListSpinLock).cast());
    USBPORT_SignalWorkerThread(fdo);
}
