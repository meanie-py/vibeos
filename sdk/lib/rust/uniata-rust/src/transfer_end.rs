//! What happens after a transfer: done, repeated in a safer mode, or failed. No hardware
//! access: the interrupt worker passes in what it read. tools/vibeos-test/tests/uniata_transfer.rs
//! tests it on the host, since QEMU can't produce an error that only the controller reports.

/// The drive's status register: the command failed.
const DRIVE_ERROR: u8 = 0x01;
/// The bus master's status register: the controller failed to move the data.
pub const ENGINE_ERROR: u8 = 0x02;
/// Channel flag: the engine had ENGINE_ERROR set when it was stopped. Stopping clears the
/// register, so the interrupt worker, which reads it later, would find no error. (Unused in
/// bsmaster.h's CTRFLAGS_*.)
pub const CTRFLAGS_DMA_ERROR: u32 = 0x0200;

const SENSE_HARDWARE_ERROR: u8 = 4;
const SENSE_ABORTED_COMMAND: u8 = 11;
const MODE_UDMA2: u8 = 0x42;

/// Tries of one request.
pub const TRIES: u8 = 6;
/// The modes for each try of a disk request; -1 for none, so the third try has WDMA2 and
/// the fourth PIO. One entry more than there are tries: a bus reset can add one.
pub static RETRY_WDMA: [i8; TRIES as usize + 1] = [2, 2, 2, -1, -1, -1, -1];
pub static RETRY_UDMA: [i8; TRIES as usize + 1] = [6, 2, -1, -1, -1, -1, -1];

/// The engine was stopped with this status: remember an error.
pub fn engine_stopped(flags: &mut u32, engine_status: u8) {
    if engine_status & ENGINE_ERROR != 0 {
        *flags |= CTRFLAGS_DMA_ERROR;
    }
}

/// The engine's status with an error that `engine_stopped` kept. Takes it: it belongs to
/// one transfer only.
pub fn engine_status(flags: &mut u32, dma: bool, status: u8) -> u8 {
    let kept = *flags & CTRFLAGS_DMA_ERROR != 0;
    *flags &= !CTRFLAGS_DMA_ERROR;
    if dma && kept { status | ENGINE_ERROR } else { status }
}

/// Either side may report the failure; one is enough.
pub fn failed(drive_status: u8, engine_status: u8) -> bool {
    drive_status & DRIVE_ERROR != 0 || engine_status & ENGINE_ERROR != 0
}

/// The command that writes a disk's cache to its medium; `None` if it has none. The arguments
/// are IDENTIFY's word 83: bits 12, 13 and 10. The 48-bit command can also name a bad sector
/// past 2^28.
pub fn flush_command(flush: bool, flush48: bool, address48: bool) -> Option<u8> {
    match (flush48 && address48, flush) {
        (true, _) => Some(0xEA),
        (false, true) => Some(0xE7),
        (false, false) => None,
    }
}

/// What a disk's flushes say about the next one. Times are in 100 ns, from boot.
#[derive(Clone, Copy, Default)]
pub struct Flushes {
    sent: u64,
    silent_until: u64,
}

const SECOND: u64 = 10_000_000;
/// A reset this soon after the flush was sent has some other cause than its time limit.
const UNANSWERED: u64 = 5 * SECOND;
/// Each try costs the caller the whole time limit, 40 seconds, so don't try every time.
const SILENCE: u64 = 300 * SECOND;

impl Flushes {
    /// Whether to send a flush. If not, it has to fail: the disk let an earlier one run into
    /// the time limit. The flush at shutdown is the last chance, so it is always sent.
    pub fn send(&mut self, now: u64, shutdown: bool) -> bool {
        let send = shutdown || now >= self.silent_until;
        if send {
            self.sent = now;
        }
        send
    }

    /// The channel was reset while the disk was working on a flush.
    pub fn reset(&mut self, now: u64) {
        if now.saturating_sub(self.sent) >= UNANSWERED {
            self.silent_until = now + SILENCE;
        }
    }
}

/// A request that failed.
#[derive(Clone, Copy)]
pub struct Failed {
    pub atapi: bool,
    pub ahci: bool,
    pub dma: bool,
    /// It reads or writes sectors, so it can be sent again.
    pub sectors: bool,
    /// This try already ran in a lower mode.
    pub lowered: bool,
    pub retry: u8,
    pub mode: u8,
    /// The drive's error register; for ATAPI the high half is the sense key.
    pub error: u8,
    pub engine_status: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Next {
    /// Send it again; the retry count picks the mode.
    Lower,
    /// Send it again in PIO.
    Pio,
    /// Report the error.
    Fail,
}

/// What to do with a failed request, and its new retry count.
pub fn after_error(f: &Failed) -> (Next, u8) {
    // A try that wasn't in a lower mode counts twice when it isn't repeated here.
    let once_more = |retry: u8| if f.lowered { retry } else { retry.saturating_add(1) };
    if !f.atapi {
        let retry = f.retry.saturating_add(1);
        return match (retry < TRIES, f.dma) {
            (true, true) => (Next::Lower, retry),
            (true, false) => (Next::Fail, once_more(retry)),
            (false, _) => (Next::Fail, retry),
        };
    }
    // The C repeats only a hardware error above UDMA2. Two more cases say that the transfer
    // failed and not the medium: the controller's own error, and ABORTED COMMAND, which is
    // how a drive reports an Ultra DMA CRC error. Only once: on AHCI, where every request
    // counts as DMA, it would otherwise never end.
    let sense = f.error >> 4;
    let transfer = !f.ahci
        && f.sectors
        && (f.engine_status & ENGINE_ERROR != 0 || sense == SENSE_ABORTED_COMMAND);
    let hardware = f.mode > MODE_UDMA2 && sense == SENSE_HARDWARE_ERROR;
    if f.dma && !f.lowered && f.retry < TRIES && (transfer || hardware) {
        (Next::Pio, f.retry)
    } else {
        (Next::Fail, once_more(f.retry))
    }
}

/// A request worked in a lower mode: count it, and say whether the drive should stay there.
/// A CD drive needs two, since one timeout may only have been the disc spinning up.
pub fn stay_lower(recovered: &mut [i64; TRIES as usize], retry: u8, requests: i64, atapi: bool) -> bool {
    let slot = usize::from(retry.min(TRIES - 1));
    recovered[slot] += 1;
    recovered[slot] >= (requests / 3).max(if atapi { 2 } else { 1 })
}
