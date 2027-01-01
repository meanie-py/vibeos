//! An NVMe completion status as a [`Fault`], for nvme.sys: which errors another try may get
//! past, and what classpnp is told about the rest. Figures are the NVM Express Base
//! Specification's (2.0d) unless they say NVM Command Set (1.0d).

use crate::Fault;

/// The status in completion dword 3 (figure 93): what failed, and whether the same command
/// may succeed if it is sent again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub kind: u8,
    pub code: u8,
    /// Do Not Retry is clear.
    pub retry: bool,
}

const GENERIC: u8 = 0;
const COMMAND_SPECIFIC: u8 = 1;
const MEDIA: u8 = 2;

// Generic (figure 95).
const OPERATION_DENIED: u8 = 0x15;
const WRITE_PROTECTED: u8 = 0x20;
const LBA_OUT_OF_RANGE: u8 = 0x80;
const CAPACITY_EXCEEDED: u8 = 0x81;
const NAMESPACE_NOT_READY: u8 = 0x82;
const FORMAT_IN_PROGRESS: u8 = 0x84;
// Command specific, I/O (figure 97).
const READ_ONLY_RANGE: u8 = 0x82;
// Media and data integrity (figure 99).
const ACCESS_DENIED: u8 = 0x86;

/// The pauses before each further try, in milliseconds. Five tries in all: figure 95 has a
/// transport error count as lasting after four.
const PAUSES: [u32; 4] = [10, 50, 250, 1000];
/// The drive has already done its own recovery for a bad block, so two more tries are enough.
const MEDIA_PAUSES: usize = 2;

impl Status {
    /// None: the command succeeded.
    pub fn from_dword3(dw3: u32) -> Option<Status> {
        let (kind, code) = ((dw3 >> 25 & 7) as u8, (dw3 >> 17) as u8);
        (kind != 0 || code != 0).then_some(Status {
            kind,
            code,
            retry: dw3 >> 31 == 0,
        })
    }

    fn is_media(self) -> bool {
        self.kind == MEDIA && self.code != ACCESS_DENIED
    }

    /// How long to wait before the request is sent again, having failed `tries` times.
    /// None: not again.
    pub fn pause_ms(self, tries: u32) -> Option<u32> {
        let pauses = if self.is_media() {
            &PAUSES[..MEDIA_PAUSES]
        } else {
            &PAUSES[..]
        };
        pauses
            .get(tries.checked_sub(1)? as usize)
            .copied()
            .filter(|_| self.retry)
    }

    /// What a request that has failed for good (or that classpnp may repeat) ended with.
    pub fn fault(self) -> Fault {
        match (self.kind, self.code) {
            (GENERIC, WRITE_PROTECTED | OPERATION_DENIED)
            | (COMMAND_SPECIFIC, READ_ONLY_RANGE)
            | (MEDIA, ACCESS_DENIED) => Fault::Protected,
            (GENERIC, CAPACITY_EXCEEDED) => Fault::Full,
            (GENERIC, LBA_OUT_OF_RANGE) => Fault::Range,
            (GENERIC, NAMESPACE_NOT_READY | FORMAT_IN_PROGRESS) if self.retry => Fault::NotReady,
            (MEDIA, _) => Fault::Medium,
            _ if self.retry => Fault::Passing,
            _ => Fault::Lasting,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(kind: u32, code: u32, dnr: u32) -> Status {
        // With the phase bit and a command ID, which are no part of the status.
        Status::from_dword3(dnr << 31 | kind << 25 | code << 17 | 1 << 16 | 0x2A).unwrap()
    }

    #[test]
    fn the_status_is_read_from_its_bits() {
        assert_eq!(Status::from_dword3(1 << 16 | 0x2A), None);
        assert_eq!(
            status(2, 0x81, 1),
            Status {
                kind: 2,
                code: 0x81,
                retry: false
            }
        );
        assert_eq!(
            status(0, 0x82, 0),
            Status {
                kind: 0,
                code: 0x82,
                retry: true
            }
        );
        // More and the retry delay lie in between.
        assert_eq!(
            Status::from_dword3(7 << 28 | 6 << 17),
            Some(Status {
                kind: 0,
                code: 6,
                retry: true
            })
        );
    }

    #[test]
    fn tries_are_limited_and_do_not_retry_is_obeyed() {
        let pauses = |s: Status| (1..).map_while(|n| s.pause_ms(n)).collect::<Vec<_>>();
        assert_eq!(pauses(status(0, 0x06, 0)), [10, 50, 250, 1000]);
        assert_eq!(pauses(status(2, 0x80, 0)), [10, 50]);
        assert_eq!(pauses(status(0, 0x06, 1)), []);
        assert_eq!(status(0, 0x06, 0).pause_ms(0), None);
    }

    #[test]
    fn each_status_is_the_right_fault() {
        for dnr in [0, 1] {
            assert_eq!(status(2, 0x80, dnr).fault(), Fault::Medium);
            assert_eq!(status(2, 0x81, dnr).fault(), Fault::Medium);
            assert_eq!(status(2, 0x86, dnr).fault(), Fault::Protected);
            assert_eq!(status(0, 0x20, dnr).fault(), Fault::Protected);
            assert_eq!(status(1, 0x82, dnr).fault(), Fault::Protected);
            assert_eq!(status(0, 0x81, dnr).fault(), Fault::Full);
            assert_eq!(status(0, 0x80, dnr).fault(), Fault::Range);
        }
        for (kind, code, retry, lasting) in [
            (0, 0x82, Fault::NotReady, Fault::Lasting),
            (0, 0x06, Fault::Passing, Fault::Lasting),
            (7, 0xC1, Fault::Passing, Fault::Lasting),
        ] {
            assert_eq!(status(kind, code, 0).fault(), retry);
            assert_eq!(status(kind, code, 1).fault(), lasting);
        }
    }
}
