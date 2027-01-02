//! The SD card protocol, on the shared SDHCI controller layer (`sdhci-rust`, which
//! holds the register rules: dword access only, PIO, interrupt-paced waits).
//!
//! Written for the Raspberry Pi 4's EMMC2 (BCM2711, `ACPI\BRCME88C`), measured
//! from the UEFI Shell before the first line of this file: SDHCI version 3.00,
//! a 100 MHz base clock in the capabilities register, the card at 3.3 V
//! signalling, and the firmware running it at 25 MHz on a 1-bit bus.
//!
//! - **No card-detect line.** The slot's CD pin is not wired to EMMC2; the
//!   firmware forces "card inserted" through the card-detect test bits, and
//!   SDHCI refuses bus power when it believes the slot is empty. So the reset
//!   path forces it again, and "no card" shows up as a command timeout instead.
//! - **Errors.** The controller reports what goes wrong on the bus. What goes wrong in the card only shows in
//!   the card status of a later answer, so that is looked at after every transfer.

use scsidisk::Fault;
use sdhci_rust::{
    Platform, Sdhci, CMD_DATA, INT_CMD_TIMEOUT, RESP_NONE, RESP_R1, RESP_R1B, RESP_R2, RESP_R3, XFER_AUTO_CMD12,
    REG_RESP, XFER_BLOCK_COUNT, XFER_MULTI, XFER_READ,
};
pub use sdhci_rust::Error;

use crate::print::sdprint;

pub const SECTOR: usize = 512;

const ID_CLOCK_HZ: u32 = 400_000;
const XFER_CLOCK_HZ: u32 = 25_000_000;
/// SEND_IF_COND argument: 2.7-3.6 V, check pattern 0xAA.
const IF_COND_ARG: u32 = 0x1AA;
/// ACMD41: the 3.2-3.4 V window, plus HCS for a card that answered CMD8.
const OCR_VOLTAGE: u32 = 0x00FF_8000;
const OCR_HCS: u32 = 1 << 30;
const OCR_BUSY_DONE: u32 = 1 << 31;
/// Card status, which comes with every R1 answer. The errors stay until they are read once, so no answer after a
/// transfer may go unread. Bits 23 and 22 (CRC, illegal command) are about the command before and aren't here: the
/// controller sees those itself.
const STATUS_OUT_OF_RANGE: u32 = 1 << 31;
const STATUS_ADDRESS: u32 = 1 << 30;
const STATUS_BLOCK_LENGTH: u32 = 1 << 29;
const STATUS_WRITE_PROTECTED: u32 = 1 << 26;
const STATUS_ECC_FAILED: u32 = 1 << 21;
const STATUS_CONTROLLER: u32 = 1 << 20;
const STATUS_GENERAL: u32 = 1 << 19;
const STATUS_ERRORS: u32 = STATUS_OUT_OF_RANGE
    | STATUS_ADDRESS
    | STATUS_BLOCK_LENGTH
    | STATUS_WRITE_PROTECTED
    | STATUS_ECC_FAILED
    | STATUS_CONTROLLER
    | STATUS_GENERAL;
/// CMD13 status: READY_FOR_DATA, and CURRENT_STATE = tran.
const STATUS_READY: u32 = 1 << 8;
const STATE_TRAN: u32 = 4;
/// How often a transfer is tried before it is reported as failed.
const TRANSFER_TRIES: u32 = 3;

/// Why a transfer failed: what classpnp gets to know, and what the log says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Failure {
    pub fault: Fault,
    pub error: Error,
}

impl From<Error> for Failure {
    /// The bus or the controller: the next try may well go through.
    fn from(error: Error) -> Self {
        Self { fault: Fault::Passing, error }
    }
}

/// The error in a card status. `after` is what the status came after.
fn check(after: &'static str, status: u32, errors: u32) -> Result<(), Failure> {
    let set = status & errors;
    let fault = if set == 0 {
        return Ok(());
    } else if set & STATUS_WRITE_PROTECTED != 0 {
        Fault::Protected
    } else if set & STATUS_OUT_OF_RANGE != 0 {
        Fault::Range
    } else if set & STATUS_ECC_FAILED != 0 {
        Fault::Medium
    } else {
        Fault::Passing
    };
    Err(Failure { fault, error: Error::Card(after, status) })
}

/// Which errors count once a transfer has begun. One of several blocks is open-ended until CMD12, and if it ends
/// with the card's last block, the card may report the block behind it as out of range though all is well. (Linux
/// allows for that too, in mmc/core/block.c; version 2.00 of the simplified specification doesn't mention it.)
/// Nothing is lost by it: scsidisk refuses what doesn't fit on the card.
fn errors_after(blocks: u16) -> u32 {
    if blocks == 1 { STATUS_ERRORS } else { STATUS_ERRORS & !STATUS_OUT_OF_RANGE }
}

/// What to do with the blocks of a transfer.
enum Data<'a> {
    Read(&'a mut [u8]),
    /// Read, and keep nothing.
    Verify(u16),
    Write(&'a [u8]),
}

impl Data<'_> {
    fn blocks(&self) -> u16 {
        match self {
            Data::Read(b) => (b.len() / SECTOR) as u16,
            Data::Write(b) => (b.len() / SECTOR) as u16,
            Data::Verify(n) => *n,
        }
    }
}

/// What the card told us about itself.
#[derive(Clone, Copy, Default)]
pub struct Card {
    pub rca: u32,
    /// SDHC/SDXC: block-addressed. Otherwise SDSC, byte-addressed.
    pub high_capacity: bool,
    pub blocks: u64,
    pub manufacturer: u8,
    pub name: [u8; 5],
    pub revision: u8,
    pub serial: u32,
    pub clock_hz: u32,
}

pub struct Host<P: Platform> {
    hc: Sdhci<P>,
    pub card: Card,
}

impl<P: Platform> Host<P> {
    pub fn new(platform: P) -> Self {
        Self { hc: Sdhci::new(platform), card: Card::default() }
    }

    fn micros(&self) -> u64 {
        self.hc.p.now_us()
    }

    fn stall_us(&self, us: u32) {
        self.hc.p.stall_us(us)
    }

    fn issue(&self, index: u8, arg: u32, flags: u16, mode: u16, blocks: u16) -> Result<[u32; 4], Error> {
        self.hc.issue(index, arg, flags, mode, SECTOR as u16, blocks)
    }

    fn cmd(&self, index: u8, arg: u32, flags: u16) -> Result<u32, Error> {
        self.hc.cmd(index, arg, flags)
    }

    fn app_cmd(&self, index: u8, arg: u32, flags: u16) -> Result<u32, Error> {
        self.cmd(55, self.card.rca << 16, RESP_R1)?;
        self.cmd(index, arg, flags)
    }

    /// A 136-bit response as the card sent it: SDHCI drops the CRC byte and
    /// right-aligns bits [127:8] in the four response registers.
    fn long_response(r: [u32; 4]) -> u128 {
        ((r[3] as u128) << 96 | (r[2] as u128) << 64 | (r[1] as u128) << 32 | r[0] as u128) << 8
    }

    /// Reset the controller and bring a card from idle to the transfer state.
    pub fn init(&mut self) -> Result<(), Error> {
        let hc = &self.hc;
        let (version, caps) = (hc.version(), hc.rd(sdhci_rust::REG_CAPS));
        sdprint!(
            "host: SDHCI spec {} (version {:#x}), caps {:#010x}, base clock {} MHz, firmware left clock {:#06x} host {:#010x}\n",
            match version {
                0 => "1.00",
                1 => "2.00",
                2 => "3.00",
                _ => "4.x",
            },
            hc.rd(sdhci_rust::REG_VERSION) >> 16,
            caps,
            ((caps >> 8) & 0xFF),
            hc.rd(sdhci_rust::REG_CLOCK) & 0xFFFF,
            hc.rd(sdhci_rust::REG_HOST_CTRL)
        );
        self.hc.power_up(ID_CLOCK_HZ)?;

        self.cmd(0, 0, RESP_NONE)?; // GO_IDLE_STATE
        let v2 = match self.cmd(8, IF_COND_ARG, RESP_R1) {
            Ok(r) if r & 0xFFF == IF_COND_ARG => true,
            Ok(r) => return Err(Error::Card("SEND_IF_COND echoed the wrong pattern", r)),
            // A version 1 card does not know CMD8.
            Err(Error::Command(_, s)) if s & INT_CMD_TIMEOUT != 0 => false,
            Err(e) => return Err(e),
        };
        let start = self.micros();
        let ocr = loop {
            let ocr = self.app_cmd(41, OCR_VOLTAGE | if v2 { OCR_HCS } else { 0 }, RESP_R3)?;
            if ocr & OCR_BUSY_DONE != 0 {
                break ocr;
            }
            if self.micros().wrapping_sub(start) > 1_000_000 {
                return Err(Error::Card("never left power-up (ACMD41)", ocr));
            }
            self.stall_us(10_000);
        };
        self.card.high_capacity = ocr & OCR_HCS != 0;

        let cid = Self::long_response(self.issue(2, 0, RESP_R2, 0, 0)?); // ALL_SEND_CID
        self.card.rca = self.cmd(3, 0, RESP_R1)? >> 16; // SEND_RELATIVE_ADDR (R6)
        let csd = Self::long_response(self.issue(9, self.card.rca << 16, RESP_R2, 0, 0)?);
        self.card.blocks = match csd >> 126 {
            // CSD 2.0: C_SIZE [69:48] in 512 KiB units.
            1 => (((csd >> 48) & 0x3F_FFFF) as u64 + 1) * 1024,
            // CSD 1.0: (C_SIZE + 1) << (C_SIZE_MULT + 2) blocks of 2^READ_BL_LEN.
            0 => {
                let c_size = ((csd >> 62) & 0xFFF) as u64;
                let mult = ((csd >> 47) & 7) as u32;
                let bl_len = ((csd >> 80) & 0xF) as u32;
                ((c_size + 1) << (mult + 2) << bl_len) / SECTOR as u64
            }
            s => return Err(Error::Card("unsupported CSD structure (SDUC?)", s as u32)),
        };
        self.card.manufacturer = (cid >> 120) as u8;
        for (i, c) in self.card.name.iter_mut().enumerate() {
            *c = (cid >> (96 - 8 * i)) as u8;
        }
        self.card.revision = (cid >> 56) as u8;
        self.card.serial = (cid >> 24) as u32;

        self.cmd(7, self.card.rca << 16, RESP_R1B)?; // SELECT_CARD
        self.app_cmd(6, 2, RESP_R1)?; // SET_BUS_WIDTH: 4 bits
        self.hc.set_4bit();
        if !self.card.high_capacity {
            self.cmd(16, SECTOR as u32, RESP_R1)?; // SET_BLOCKLEN
        }
        self.card.clock_hz = self.hc.set_clock(XFER_CLOCK_HZ)?;
        self.wait_ready()?;
        Ok(())
    }

    /// Poll SEND_STATUS until the card is back in the transfer state. Returns every status bit seen on the way.
    fn wait_ready(&self) -> Result<u32, Error> {
        let start = self.micros();
        let mut seen = 0;
        loop {
            let s = self.cmd(13, self.card.rca << 16, RESP_R1)?;
            seen |= s;
            if s & STATUS_READY != 0 && (s >> 9) & 0xF == STATE_TRAN {
                return Ok(seen);
            }
            if self.micros().wrapping_sub(start) > 1_000_000 {
                return Err(Error::Card("never returned to the transfer state", s));
            }
            self.stall_us(100);
        }
    }

    fn address(&self, lba: u64) -> u32 {
        if self.card.high_capacity { lba as u32 } else { (lba * SECTOR as u64) as u32 }
    }

    /// An error mid-transfer: reset the lines, stop the card's side and ask it what went wrong. If it knows of
    /// nothing, it was the bus.
    fn abort(&self, index: u8, status: u32, blocks: u16) -> Failure {
        self.hc.recover();
        // STOP_TRANSMISSION; it may not be in a data state, and then it doesn't answer.
        let stopped = self.cmd(12, 0, RESP_R1B).unwrap_or(0);
        let card = stopped | self.wait_ready().unwrap_or(0);
        match check("transfer", card, errors_after(blocks)) {
            Err(failure) => failure,
            Ok(()) => Error::Command(index, status).into(),
        }
    }

    /// Read `buf`'s length (1..=65535 sectors) at `lba`.
    pub fn read(&self, lba: u64, buf: &mut [u8]) -> Result<(), Failure> {
        self.transfer(lba, Data::Read(buf))
    }

    /// Find out whether `count` (1..=65535) sectors at `lba` can be read.
    pub fn verify(&self, lba: u64, count: u16) -> Result<(), Failure> {
        self.transfer(lba, Data::Verify(count))
    }

    /// Write `buf` (1..=65535 sectors) at `lba`. When it returns, the card has stored it.
    pub fn write(&self, lba: u64, buf: &[u8]) -> Result<(), Failure> {
        self.transfer(lba, Data::Write(buf))
    }

    /// Up to [`TRANSFER_TRIES`] times, unless the card has said that it won't do it.
    fn transfer(&self, lba: u64, mut data: Data) -> Result<(), Failure> {
        let mut tries = 1;
        loop {
            let failure = match self.try_once(lba, &mut data) {
                Ok(()) => return Ok(()),
                Err(f) => f,
            };
            if tries == TRANSFER_TRIES || matches!(failure.fault, Fault::Protected | Fault::Range) {
                return Err(failure);
            }
            sdprint!("{} sectors at LBA {}: try {} failed: {:?}\n", data.blocks(), lba, tries, failure);
            tries += 1;
        }
    }

    fn try_once(&self, lba: u64, data: &mut Data) -> Result<(), Failure> {
        let blocks = data.blocks();
        let write = matches!(data, Data::Write(_));
        let (index, mut mode) = match (write, blocks) {
            (false, 1) => (17, 0),
            (false, _) => (18, XFER_MULTI | XFER_BLOCK_COUNT | XFER_AUTO_CMD12),
            (true, 1) => (24, 0),
            (true, _) => (25, XFER_MULTI | XFER_BLOCK_COUNT | XFER_AUTO_CMD12),
        };
        if !write {
            mode |= XFER_READ;
        }
        let answer = match self.issue(index, self.address(lba), RESP_R1 | CMD_DATA, mode, blocks) {
            Ok(r) => r[0],
            Err(Error::Command(_, s)) => return Err(self.abort(index, s, blocks)),
            Err(e) => return Err(e.into()),
        };
        if let Err(refused) = check("command", answer, STATUS_ERRORS) {
            self.abort(index, 0, blocks); // it may have begun all the same
            return Err(refused);
        }
        let mut unwanted = [0u8; SECTOR];
        for b in 0..blocks as usize {
            let range = b * SECTOR..(b + 1) * SECTOR;
            match data {
                Data::Read(buf) => self.hc.read_data(&mut buf[range]),
                Data::Verify(_) => self.hc.read_data(&mut unwanted),
                Data::Write(buf) => self.hc.write_data(&buf[range]),
            }
            .map_err(|v| self.abort(index, v, blocks))?;
        }
        // For a write, transfer complete waits out the card's busy (programming).
        self.hc.finish(if write { 2_500_000 } else { 1_000_000 }).map_err(|v| self.abort(index, v, blocks))?;
        // The controller puts the answer to its own CMD12 into the last response register.
        let stopped = if blocks == 1 { 0 } else { self.hc.rd(REG_RESP + 12) };
        // Whether the card has stored the data only shows here. On the bus, a write that failed looks like any other.
        let status = stopped | if write { self.wait_ready()? } else { 0 };
        check("transfer", status, errors_after(blocks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Card as SimCard, Trouble};

    fn host(blocks: usize) -> Host<SimCard> {
        let mut h = Host::new(SimCard::new(blocks));
        h.init().unwrap();
        assert_eq!(h.card.blocks, blocks as u64);
        h
    }
    fn sectors(n: usize, seed: usize) -> Vec<u8> {
        (0..n * SECTOR).map(|i| (i * 7 + i / SECTOR + seed) as u8).collect()
    }
    fn card(h: &Host<SimCard>) -> &SimCard {
        &h.hc.p
    }

    #[test]
    fn what_is_written_is_read() {
        let h = host(1024);
        for (lba, n) in [(0, 1), (5, 2), (100, 128), (1023, 1), (1000, 24)] {
            let data = sectors(n, lba);
            h.write(lba as u64, &data).unwrap();
            let mut back = vec![0; data.len()];
            h.read(lba as u64, &mut back).unwrap();
            assert!(back == data, "{n} sectors at {lba}");
            h.verify(lba as u64, n as u16).unwrap();
        }
        assert_eq!(card(&h).transfers(), 15); // nothing was done twice
    }

    /// The fault that lost data: all is well on the bus, and the card says only in its status that it hasn't
    /// stored the blocks. That is in the answer to CMD12 for several blocks, else in CMD13's.
    #[test]
    fn a_write_the_card_failed_is_repeated() {
        for n in [1, 8] {
            for bit in [STATUS_GENERAL, STATUS_CONTROLLER, STATUS_ECC_FAILED] {
                let h = host(1024);
                card(&h).trouble([Trouble::NotStored(bit)]);
                let data = sectors(n, 3);
                h.write(10, &data).unwrap();
                assert_eq!(card(&h).transfers(), 2);
                assert!(card(&h).stored(10, n) == data);
            }
        }
    }

    #[test]
    fn a_write_that_keeps_failing_is_reported() {
        for n in [1, 8] {
            for (bit, fault) in [
                (STATUS_GENERAL, Fault::Passing),
                (STATUS_CONTROLLER, Fault::Passing),
                (STATUS_ECC_FAILED, Fault::Medium),
            ] {
                let h = host(1024);
                card(&h).trouble([Trouble::NotStored(bit); TRANSFER_TRIES as usize]);
                assert_eq!(h.write(10, &sectors(n, 3)).unwrap_err().fault, fault);
                assert_eq!(card(&h).transfers(), TRANSFER_TRIES as usize);
                h.write(10, &sectors(n, 3)).unwrap(); // and nothing of it is left over
                assert_eq!(card(&h).transfers(), TRANSFER_TRIES as usize + 1);
            }
        }
    }

    #[test]
    fn a_refusal_is_not_repeated() {
        for n in [1, 8] {
            for (trouble, fault) in [
                (Trouble::NotStored(STATUS_WRITE_PROTECTED), Fault::Protected),
                (Trouble::Refused(STATUS_WRITE_PROTECTED), Fault::Protected),
                (Trouble::Refused(STATUS_OUT_OF_RANGE), Fault::Range),
            ] {
                let h = host(1024);
                card(&h).trouble([trouble]);
                assert_eq!(h.write(10, &sectors(n, 3)).unwrap_err().fault, fault, "{trouble:?}");
                assert_eq!(card(&h).transfers(), 1);
                h.write(10, &sectors(n, 3)).unwrap();
            }
        }
    }

    #[test]
    fn a_disturbed_bus_is_tried_again() {
        for n in [1, 64] {
            for trouble in [Trouble::NoAnswer, Trouble::CommandCrc, Trouble::DataCrc(n / 2), Trouble::DataTimeout(n - 1)] {
                let h = host(1024);
                let data = sectors(n, 9);
                card(&h).trouble([trouble, trouble]);
                h.write(20, &data).unwrap_or_else(|e| panic!("write {n} {trouble:?}: {e:?}"));
                assert!(card(&h).stored(20, n) == data);
                card(&h).trouble([trouble, trouble]);
                let mut back = vec![0; data.len()];
                h.read(20, &mut back).unwrap_or_else(|e| panic!("read {n} {trouble:?}: {e:?}"));
                assert!(back == data);
                card(&h).trouble([trouble; TRANSFER_TRIES as usize]);
                assert_eq!(h.read(20, &mut back).unwrap_err().fault, Fault::Passing);
                h.verify(20, n as u16).unwrap();
            }
        }
    }

    /// A block that can't be read: the card sends nothing and gives the reason when asked.
    #[test]
    fn a_bad_block_is_a_medium_error() {
        for n in [1, 8] {
            let h = host(1024);
            card(&h).bad_block(10 + n as u64 - 1);
            assert_eq!(h.verify(10, n as u16).unwrap_err().fault, Fault::Medium);
            assert_eq!(h.read(10, &mut vec![0; n * SECTOR]).unwrap_err().fault, Fault::Medium);
            h.verify(0, 10).unwrap();
        }
    }

    /// The card may call the block behind its last one out of range when a transfer of several ends there.
    #[test]
    fn the_end_of_the_card_is_no_error() {
        let h = host(1024);
        card(&h).complains_at_the_end();
        let data = sectors(8, 1);
        h.write(1016, &data).unwrap();
        let mut back = vec![0; data.len()];
        h.read(1016, &mut back).unwrap();
        assert!(back == data);
        assert_eq!(card(&h).transfers(), 2);
    }
}
