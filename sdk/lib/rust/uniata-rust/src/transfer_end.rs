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

/// The CDB is a SYNCHRONIZE CACHE, in its 10 or 16-byte form.
pub fn is_flush(operation: u8) -> bool {
    matches!(operation, 0x35 | 0x91)
}

/// What the class driver is told about a failed disk request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskError {
    /// SRB_STATUS_*: never success.
    pub srb_status: u8,
    /// Sense key, additional sense code and its qualifier.
    pub sense: (u8, u8, u8),
    pub end_of_media: bool,
    pub incorrect_length: bool,
    /// Counts towards giving up multi-sector transfers.
    pub counts: bool,
}

const SRB_ABORTED: u8 = 0x02;
const SRB_ERROR: u8 = 0x04;
const SRB_INVALID_REQUEST: u8 = 0x06;

/// A disk request failed with this in the error register. `media_status`: the drive reports
/// changed media itself, so its media errors don't count.
pub fn disk_error(error: u8, flush: bool, media_status: bool) -> DiskError {
    let told = |srb_status, sense, counts| DiskError {
        srb_status,
        sense,
        end_of_media: false,
        incorrect_length: false,
        counts,
    };
    if flush {
        // Not repeated: the drive may have dropped what it couldn't write, and a second
        // flush would then succeed.
        return told(SRB_ERROR, (SENSE_HARDWARE_ERROR, 0, 0), false);
    }
    match error {
        e if e & 0x08 != 0 => told(SRB_ERROR, (6, 0x28, 0), false), // media change requested
        e if e & 0x04 != 0 => told(SRB_ABORTED, (SENSE_ABORTED_COMMAND, 0, 0), true),
        e if e & 0x02 != 0 => DiskError {
            end_of_media: true,
            ..told(SRB_ERROR, (6, 0x3B, 0x0F), !media_status)
        },
        e if e & 0x01 != 0 => DiskError {
            incorrect_length: true,
            ..told(SRB_INVALID_REQUEST, (5, 0x26, 2), false)
        },
        e if e & 0x80 != 0 => told(SRB_ERROR, (3, 0, 0), false), // bad block
        e if e & 0x10 != 0 => told(SRB_ERROR, (3, 0, 0), true),  // sector not found
        e if e & 0x20 != 0 => told(SRB_ERROR, (6, 0x28, 0), false), // media changed
        e if e & 0x40 != 0 => told(SRB_ERROR, (3, 0, 0), !media_status), // unreadable
        // The drive gives no reason: the link or the controller failed. The C left the status
        // at success here, so a request that moved nothing came back as done with 0 bytes, and
        // autochk found no file system on a good disk. ABORTED COMMAND makes the class driver
        // repeat it.
        _ => told(SRB_ERROR, (SENSE_ABORTED_COMMAND, 0, 0), false),
    }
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
    /// When the disk last let a flush run into the time limit; 0 if it has answered since.
    unanswered: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flush {
    Send,
    /// Send it: the disk gets another chance.
    SendAgain,
    /// Don't send it, and report an error.
    Fail,
}

const SECOND: u64 = 10_000_000;
/// A reset this soon after the flush was sent has some other cause than its time limit.
const UNANSWERED: u64 = 5 * SECOND;
/// Each try costs the caller the whole time limit, 40 seconds, so don't try every time.
pub const SILENCE_SECONDS: u32 = 300;
/// The flush at shutdown is the last chance, so it waits less. But the volumes are flushed just
/// before it, and one wait is enough.
const SILENCE_AT_SHUTDOWN: u64 = 60 * SECOND;

impl Flushes {
    pub fn next(&mut self, now: u64, shutdown: bool) -> Flush {
        let silence = if shutdown {
            SILENCE_AT_SHUTDOWN
        } else {
            u64::from(SILENCE_SECONDS) * SECOND
        };
        let answer = match self.unanswered {
            0 => Flush::Send,
            since if now.saturating_sub(since) >= silence => Flush::SendAgain,
            _ => return Flush::Fail,
        };
        self.sent = now;
        self.unanswered = 0;
        answer
    }

    /// The channel was reset while the disk was working on a flush. True if the disk had its
    /// time: its next flushes will fail.
    pub fn reset(&mut self, now: u64) -> bool {
        let late = now.saturating_sub(self.sent) >= UNANSWERED;
        if late {
            self.unanswered = now;
        }
        late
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
    /// It empties the drive's cache. Never sent again: the drive may have dropped what it
    /// couldn't write, and would then report success.
    pub flush: bool,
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
    if f.flush {
        return (Next::Fail, f.retry);
    }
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
