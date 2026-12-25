//! What uniata does after an IDE transfer (transfer_end.rs), from the register values.
//! QEMU's controllers never report an error of their own, so no guest reaches that part.
#[path = "../../../sdk/lib/rust/uniata-rust/src/transfer_end.rs"]
mod transfer_end;
use transfer_end::*;

const READY: u8 = 0x50; // DRDY | DSC
const DRIVE_FAILED: u8 = 0x51;
const INTERRUPT: u8 = 0x04; // the bus master's interrupt bit, always set at the end

const DISK: Failed = Failed {
    atapi: false,
    ahci: false,
    dma: true,
    sectors: true,
    flush: false,
    lowered: false,
    retry: 0,
    mode: 0x45,
    error: 0,
    engine_status: INTERRUPT,
};
const CD: Failed = Failed { atapi: true, mode: 0x42, ..DISK };

#[test]
fn one_side_reporting_an_error_is_enough() {
    assert!(!failed(READY, INTERRUPT));
    assert!(failed(DRIVE_FAILED, INTERRUPT));
    assert!(failed(READY, INTERRUPT | ENGINE_ERROR));
    assert!(failed(READY, ENGINE_ERROR));
    assert!(failed(DRIVE_FAILED, INTERRUPT | ENGINE_ERROR));
}

#[test]
fn an_error_survives_stopping_the_engine() {
    let mut flags = 0x104;
    engine_stopped(&mut flags, INTERRUPT | ENGINE_ERROR);
    // The register reads clean by now.
    let status = engine_status(&mut flags, true, 0);
    assert!(failed(READY, status));
    assert_eq!(flags, 0x104, "taken once, other flags untouched");
    assert!(!failed(READY, engine_status(&mut flags, true, INTERRUPT)), "the next transfer is clean");
}

#[test]
fn a_clean_stop_is_success_and_a_kept_error_is_not_pios() {
    let mut flags = 0;
    engine_stopped(&mut flags, INTERRUPT);
    assert!(!failed(READY, engine_status(&mut flags, true, INTERRUPT)));
    engine_stopped(&mut flags, ENGINE_ERROR);
    assert!(!failed(READY, engine_status(&mut flags, false, 0)));
    assert_eq!(flags, 0);
}

/// The modes a disk request that keeps failing goes through.
#[test]
fn a_disk_steps_down_to_pio_and_then_fails() {
    for engine_only in [true, false] {
        let mut f = Failed { engine_status: if engine_only { ENGINE_ERROR } else { INTERRUPT }, ..DISK };
        let mut modes = Vec::new();
        loop {
            let (next, retry) = after_error(&f);
            if next == Next::Fail {
                break;
            }
            assert_eq!(next, Next::Lower);
            let (udma, wdma) = (RETRY_UDMA[retry as usize], RETRY_WDMA[retry as usize]);
            modes.push((udma, wdma));
            f = Failed { retry, lowered: true, dma: udma >= 0 || wdma >= 0, ..f };
        }
        assert_eq!(modes, [(2, 2), (-1, 2), (-1, -1)]);
        assert!(!f.dma, "the last try was PIO");
    }
}

#[test]
fn no_disk_error_is_repeated_for_ever() {
    for ahci in [false, true] {
        let mut f = Failed { ahci, ..DISK };
        let tries = (0..100).take_while(|_| {
            let (next, retry) = after_error(&f);
            f.retry = retry;
            next != Next::Fail
        });
        assert!(tries.count() < TRIES as usize);
    }
    // AHCI adds TRIES for an error it can't recover from.
    assert_eq!(after_error(&Failed { ahci: true, retry: TRIES, ..DISK }).0, Next::Fail);
    assert_eq!(after_error(&Failed { retry: u8::MAX, ..DISK }).0, Next::Fail);
}

#[test]
fn a_cd_request_is_repeated_once_in_pio_when_the_transfer_failed() {
    let engine = Failed { engine_status: ENGINE_ERROR, ..CD };
    let crc = Failed { error: 0xB4, ..CD };
    let hardware = Failed { error: 0x44, mode: 0x44, ..CD };
    for f in [engine, crc, hardware] {
        assert_eq!(after_error(&f), (Next::Pio, 0));
        assert_eq!(after_error(&Failed { lowered: true, ..f }).0, Next::Fail);
        assert_eq!(after_error(&Failed { lowered: true, dma: false, ..f }).0, Next::Fail);
    }
}

#[test]
fn other_cd_errors_are_reported_at_once() {
    for error in [0x24, 0x34, 0x54, 0x64] {
        // not ready, medium, illegal request, unit attention
        assert_eq!(after_error(&Failed { error, ..CD }).0, Next::Fail);
    }
    let engine = Failed { engine_status: ENGINE_ERROR, ..CD };
    assert_eq!(after_error(&Failed { sectors: false, ..engine }).0, Next::Fail);
    assert_eq!(after_error(&Failed { ahci: true, ..engine }).0, Next::Fail);
}

#[test]
fn a_drive_stays_in_the_lower_mode_once_that_is_common() {
    let mut n = [0; TRIES as usize];
    assert!(stay_lower(&mut n, 1, 0, false), "a disk that fails from the start");
    let mut n = [0; TRIES as usize];
    assert!(!stay_lower(&mut n, 1, 30_000, false), "one bad sector among many requests");
    let mut n = [0; TRIES as usize];
    assert!(!stay_lower(&mut n, 0, 0, true));
    assert!(stay_lower(&mut n, 0, 1, true));
    // A bus reset on the last try leaves the count one past the statistics.
    let mut n = [0; TRIES as usize];
    stay_lower(&mut n, TRIES, 100, false);
    assert_eq!(n, [0, 0, 0, 0, 0, 1]);
}

#[test]
fn a_disk_is_flushed_with_the_command_it_has() {
    // flush, flush48, address48
    assert_eq!(flush_command(true, true, true), Some(0xEA));
    assert_eq!(flush_command(true, false, true), Some(0xE7));
    assert_eq!(
        flush_command(true, true, false),
        Some(0xE7),
        "no 48-bit commands"
    );
    assert_eq!(flush_command(true, false, false), Some(0xE7));
    assert_eq!(flush_command(false, false, true), None);
}

#[test]
fn a_disk_that_never_answers_a_flush_costs_one_time_limit() {
    const S: u64 = 10_000_000;
    let mut disk = Flushes::default();
    assert_eq!(disk.next(100 * S, false), Flush::Send);
    assert!(disk.reset(140 * S));
    assert_eq!(disk.next(141 * S, false), Flush::Fail, "at once");
    assert_eq!(disk.next(439 * S, false), Flush::Fail);
    assert_eq!(disk.next(440 * S, false), Flush::SendAgain);
    assert_eq!(disk.next(441 * S, false), Flush::Send, "it answered");
}

#[test]
fn a_shutdown_waits_once_for_a_disk_that_does_not_answer() {
    const S: u64 = 10_000_000;
    let mut disk = Flushes::default();
    assert_eq!(disk.next(100 * S, false), Flush::Send);
    assert!(disk.reset(140 * S));
    assert_eq!(
        disk.next(141 * S, true),
        Flush::Fail,
        "right after a volume's"
    );
    assert_eq!(
        disk.next(200 * S, true),
        Flush::SendAgain,
        "the last chance"
    );
    assert!(disk.reset(240 * S));
    assert_eq!(disk.next(241 * S, true), Flush::Fail);
}

#[test]
fn a_reset_for_another_reason_is_not_held_against_the_disk() {
    const S: u64 = 10_000_000;
    let mut disk = Flushes::default();
    assert_eq!(disk.next(100 * S, false), Flush::Send);
    assert!(!disk.reset(101 * S));
    assert_eq!(disk.next(102 * S, false), Flush::Send);
}

/// Reads, writes and VERIFYs alike: the request isn't named, only whether it was a flush.
#[test]
fn a_failed_request_is_never_reported_as_done() {
    const SUCCESS: u8 = 1;
    for error in 0..=255 {
        for (flush, media_status) in [(false, false), (false, true), (true, false), (true, true)] {
            let e = disk_error(error, flush, media_status);
            assert_ne!(e.srb_status, SUCCESS, "error {error:#04x}, flush {flush}");
            assert_ne!(
                e.sense.0, 0,
                "error {error:#04x}, flush {flush}: no sense key"
            );
        }
    }
}

/// On AHCI every request counts as DMA, so a flush was sent six times.
#[test]
fn a_failed_flush_is_not_sent_again() {
    assert!(is_flush(0x35) && is_flush(0x91) && !is_flush(0x2A));
    for ahci in [false, true] {
        for error in [0, 0x04] {
            let f = Failed {
                flush: true,
                sectors: false,
                dma: ahci,
                ahci,
                error,
                ..DISK
            };
            assert_eq!(after_error(&f).0, Next::Fail);
        }
    }
}

/// Status says failed, error register 0: a link or controller error.
#[test]
fn an_error_without_a_reason_is_repeated_but_not_for_a_flush() {
    assert!(failed(0x51, 0));
    let transfer = disk_error(0, false, false);
    assert_eq!((transfer.srb_status, transfer.sense), (0x04, (11, 0, 0)));
    let flush = disk_error(0, true, false);
    assert_eq!((flush.srb_status, flush.sense), (0x04, (4, 0, 0)));
}

/// The answers the C gives for the reasons it knows.
#[test]
fn a_reason_from_the_drive_is_passed_on() {
    for (error, srb_status, sense, counts) in [
        (0x04, 0x02, (11, 0, 0), true),
        (0x40, 0x04, (3, 0, 0), true),
        (0x10, 0x04, (3, 0, 0), true),
        (0x80, 0x04, (3, 0, 0), false),
        (0x01, 0x06, (5, 0x26, 2), false),
        (0x20, 0x04, (6, 0x28, 0), false),
    ] {
        let e = disk_error(error, false, false);
        assert_eq!(
            (e.srb_status, e.sense, e.counts),
            (srb_status, sense, counts),
            "{error:#04x}"
        );
    }
    assert!(!disk_error(0x40, false, true).counts);
    assert!(disk_error(0x02, false, false).end_of_media);
}
