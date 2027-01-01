//! What to do when a command fails and the drive doesn't say why: the REQUEST SENSE about it failed too.
//!
//! Not in the C, whose queue stands still then.
//!
//! - The question is asked once more. A drive with a unit attention still to report may fail the first one
//!   with it, and answers the second.
//! - Without an answer to that either, the command ends with a unit attention of ours: what was to be reported
//!   may have been a change of the medium. That has the volume verified, and the command comes again.
//! - It may fail in the same way again, so that answer is given once a minute at most. Otherwise the command
//!   ends with a plain error, which the class driver repeats a limited number of times.

/// A minute, in the 100 ns of the interrupt time.
const PAUSE: u64 = 60 * 10_000_000;
const SENSE_UNIT_ATTENTION: u8 = 6;

/// Of one drive, all zeroes at first. Only the routine that ends the running command uses it.
pub struct Reason {
    asked_again: bool,
    /// Until then no unit attention of ours.
    plain_until: u64,
}

pub enum Next {
    AskAgain,
    UnitAttention,
    PlainError,
}

impl Reason {
    /// A command has failed, and the drive is asked for the first time.
    pub fn asked(&mut self) {
        self.asked_again = false;
    }

    /// The drive has answered with this sense key.
    pub fn answered(&mut self, key: u8) {
        if key == SENSE_UNIT_ATTENTION {
            self.plain_until = 0;
        }
    }

    pub fn question_failed(&mut self, now: u64) -> Next {
        if !core::mem::replace(&mut self.asked_again, true) {
            Next::AskAgain
        } else if now < self.plain_until {
            Next::PlainError
        } else {
            self.plain_until = now + PAUSE;
            Next::UnitAttention
        }
    }
}
