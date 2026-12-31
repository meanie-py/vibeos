//! An SDHCI controller with an SD card in it, for the host tests: as much of both as host.rs uses, and faults on
//! demand. Card and controller behave as the SD specifications have it: an error the card finds while it stores a
//! block shows in the status of its next answer, and only there.

use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};

use sdhci_rust::*;

const SECTOR: usize = 512;
const WORDS: usize = SECTOR / 4;
const DATA_TIMEOUT: u32 = 1 << 20;
const DATA_CRC: u32 = 1 << 21;
const CMD_CRC: u32 = 1 << 17;
const OUT_OF_RANGE: u32 = 1 << 31;
const ECC_FAILED: u32 = 1 << 21;
const RCA: u32 = 0x1234;

/// What goes wrong with one transfer.
#[derive(Clone, Copy, Debug)]
pub enum Trouble {
    /// The card takes the data and doesn't store it. The status bit is set at the end.
    NotStored(u32),
    /// The answer to the read or write command has this bit set, and no data moves.
    Refused(u32),
    /// The command doesn't reach the card.
    NoAnswer,
    /// The answer comes back damaged.
    CommandCrc,
    /// Block n is damaged on the way.
    DataCrc(usize),
    /// Block n doesn't come.
    DataTimeout(usize),
}

struct Running {
    write: bool,
    multi: bool,
    lba: usize,
    blocks: usize,
    word: usize,
    buf: Vec<u8>,
    trouble: Option<Trouble>,
}

#[derive(Default)]
struct State {
    now: u64,
    regs: Vec<u32>,
    int: u32,
    status: u32, // the card's error bits, until they are read
    app: bool,
    data: Vec<u8>,
    bad: BTreeSet<u64>,
    end_complaint: bool,
    troubles: VecDeque<Trouble>,
    running: Option<Running>,
    transfers: usize,
}

pub struct Card(RefCell<State>);

impl Card {
    pub fn new(blocks: usize) -> Self {
        assert_eq!(blocks % 1024, 0);
        let mut s = State { data: vec![0; blocks * SECTOR], regs: vec![0; 64], ..Default::default() };
        s.regs[REG_CAPS / 4] = 100 << 8;
        s.regs[REG_VERSION / 4] = 2 << 16;
        Self(RefCell::new(s))
    }
    /// For the next transfers, one each.
    pub fn trouble<const N: usize>(&self, t: [Trouble; N]) {
        self.0.borrow_mut().troubles = t.into();
    }
    pub fn bad_block(&self, lba: u64) {
        self.0.borrow_mut().bad.insert(lba);
    }
    pub fn complains_at_the_end(&self) {
        self.0.borrow_mut().end_complaint = true;
    }
    /// How many read and write commands were sent.
    pub fn transfers(&self) -> usize {
        self.0.borrow().transfers
    }
    pub fn stored(&self, lba: usize, n: usize) -> Vec<u8> {
        self.0.borrow().data[lba * SECTOR..(lba + n) * SECTOR].to_vec()
    }
}

impl State {
    /// An R1 answer. Reading the errors clears them.
    fn answer(&mut self) -> u32 {
        core::mem::take(&mut self.status) | 4 << 9 | 1 << 8
    }
    fn error(&mut self, bit: u32) {
        self.int |= bit | INT_ERROR;
    }

    fn command(&mut self, v: u32) {
        let index = v >> 24 & 0x3F;
        let arg = self.regs[REG_ARG / 4];
        let app = core::mem::take(&mut self.app);
        let mut r = [0; 4];
        match index {
            0 | 16 => r[0] = self.answer(),
            7 => {
                r[0] = self.answer();
                self.int |= INT_XFER_DONE; // no longer busy
            }
            8 => r[0] = arg,
            55 => {
                self.app = true;
                r[0] = self.answer();
            }
            41 if app => r[0] = 1 << 31 | 1 << 30,
            6 if app => r[0] = self.answer(),
            2 => {}
            3 => r[0] = RCA << 16,
            9 => {
                // CSD 2.0, without the CRC byte, as the controller hands it over.
                let csd = 1u128 << 126 | ((self.data.len() / SECTOR / 1024 - 1) as u128) << 48;
                let shifted = csd >> 8;
                for (i, w) in r.iter_mut().enumerate() {
                    *w = (shifted >> (32 * i)) as u32;
                }
            }
            12 => {
                self.running = None;
                r[0] = self.answer();
                self.int |= INT_XFER_DONE;
            }
            13 => {
                assert_eq!(arg, RCA << 16);
                r[0] = self.answer();
            }
            17 | 18 | 24 | 25 => return self.begin(index, arg, v),
            _ => panic!("CMD{index}"),
        }
        self.regs[REG_RESP / 4..REG_RESP / 4 + 4].copy_from_slice(&r);
        self.int |= INT_CMD_DONE;
    }

    fn begin(&mut self, index: u32, lba: u32, v: u32) {
        self.transfers += 1;
        assert!(self.running.is_none(), "the last transfer was never stopped");
        let multi = index == 18 || index == 25;
        assert_eq!(v & XFER_AUTO_CMD12 as u32 != 0, multi);
        let trouble = self.troubles.pop_front();
        match trouble {
            Some(Trouble::NoAnswer) => return self.error(INT_CMD_TIMEOUT),
            Some(Trouble::Refused(bit)) => {
                self.regs[REG_RESP / 4] = bit | self.answer();
                self.int |= INT_CMD_DONE;
                return;
            }
            _ => {}
        }
        self.running = Some(Running {
            write: index >= 24,
            multi,
            lba: lba as usize,
            blocks: if multi { (self.regs[REG_BLOCK / 4] >> 16) as usize } else { 1 },
            word: 0,
            buf: Vec::new(),
            trouble,
        });
        if matches!(trouble, Some(Trouble::CommandCrc)) {
            return self.error(CMD_CRC); // the card has understood it all the same
        }
        self.regs[REG_RESP / 4] = self.answer();
        self.int |= INT_CMD_DONE;
        self.next_block();
    }

    /// Before each block, and after the last.
    fn next_block(&mut self) {
        let Some(run) = &self.running else { return };
        let block = run.word / WORDS;
        let (write, lba) = (run.write, run.lba + block);
        if block == run.blocks {
            return self.end();
        }
        match run.trouble {
            Some(Trouble::DataCrc(n)) if n == block => return self.error(DATA_CRC),
            Some(Trouble::DataTimeout(n)) if n == block => return self.error(DATA_TIMEOUT),
            _ => {}
        }
        if !write && self.bad.contains(&(lba as u64)) {
            self.status |= ECC_FAILED;
            return self.error(DATA_TIMEOUT);
        }
        self.int |= if write { INT_WRITE_READY } else { INT_READ_READY };
    }

    fn end(&mut self) {
        let Some(run) = self.running.take() else { return };
        if let Some(Trouble::NotStored(bit)) = run.trouble {
            self.status |= bit;
        } else if run.write {
            let at = run.lba * SECTOR;
            self.data[at..at + run.buf.len()].copy_from_slice(&run.buf);
        }
        if run.multi {
            if self.end_complaint && (run.lba + run.blocks) * SECTOR == self.data.len() {
                self.status |= OUT_OF_RANGE;
            }
            self.regs[REG_RESP / 4 + 3] = self.answer();
        }
        self.int |= INT_XFER_DONE;
    }
}

impl Platform for Card {
    fn rd(&self, off: usize) -> u32 {
        let s = &mut *self.0.borrow_mut();
        match off {
            REG_INT_STATUS => s.int,
            REG_CLOCK => s.regs[REG_CLOCK / 4] | CLOCK_STABLE,
            REG_BUFFER => {
                let Some(run) = &mut s.running else { panic!("read without a transfer") };
                assert!(!run.write);
                let at = run.lba * SECTOR + run.word * 4;
                run.word += 1;
                let whole = run.word % WORDS == 0;
                let v = u32::from_le_bytes(core::array::from_fn(|i| s.data[at + i]));
                if whole {
                    s.next_block();
                }
                v
            }
            _ => s.regs[off / 4],
        }
    }
    fn wr(&self, off: usize, v: u32) {
        let s = &mut *self.0.borrow_mut();
        match off {
            REG_INT_STATUS => s.int &= !v,
            REG_CLOCK => s.regs[REG_CLOCK / 4] = v & !(RESET_ALL | RESET_CMD | RESET_DAT),
            REG_XFER_CMD => s.command(v),
            REG_BUFFER => {
                let Some(run) = &mut s.running else { panic!("write without a transfer") };
                assert!(run.write);
                run.buf.extend(v.to_le_bytes());
                run.word += 1;
                if run.word % WORDS == 0 {
                    s.next_block();
                }
            }
            _ => s.regs[off / 4] = v,
        }
    }
    fn now_us(&self) -> u64 {
        let mut s = self.0.borrow_mut();
        s.now += 1;
        s.now
    }
    fn stall_us(&self, us: u32) {
        self.0.borrow_mut().now += us as u64;
    }
}
