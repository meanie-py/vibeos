//! The SCM's byte-buffer replies, read by a 32-bit client of a 64-bit services.exe.
//!
//! svcctl.idl returns the service configuration, the enumerations and the lock
//! status as `[out, size_is(n)] LPBYTE` (its own FIXME: they should be typed
//! structs), so NDR carries the server's bytes untouched. services.exe writes
//! them in its own layout: each string pointer slot holds an offset from the
//! buffer start, at pointer width. A 32-bit advapi32 in a WoW64 process talks
//! to the native 64-bit services.exe, so its structs arrive with 8-byte pointer
//! slots that it reads as 4-byte ones (msconfig's `QueryServiceConfigW` read
//! half of `lpBinaryPathName`'s offset as the pointer and faulted).
//!
//! The fix is the client's: before its offset fix-up, rewrite each record in
//! place from the 64-bit layout into the 32-bit one. The strings stay where the
//! server put them, since the offsets are from the buffer start, and a 32-bit
//! record is never larger than its 64-bit form, so records compact toward the
//! start without touching data not yet read. The server's required sizes are
//! the 64-bit ones, a little more than a 32-bit caller needs, which is harmless.
//! On a native client (32-bit on i386, 64-bit on amd64/arm64) nothing changes.

use core::sync::atomic::{AtomicBool, Ordering};

/// Set once from DllMain when this 32-bit advapi32 runs under WoW64.
static SCM_WOW64: AtomicBool = AtomicBool::new(false);

pub fn set_scm_wow64(on: bool) {
    SCM_WOW64.store(on, Ordering::Relaxed);
}

/// The services.exe this process talks to lays its replies out 64-bit-wide.
pub fn scm_wow64() -> bool {
    cfg!(target_pointer_width = "32") && SCM_WOW64.load(Ordering::Relaxed)
}

#[derive(Clone, Copy)]
pub enum Field {
    /// A pointer slot holding a buffer offset: 8 bytes in, 4 out.
    Ptr(usize, usize),
    /// Bytes copied as they are (DWORDs and nested pointer-free structs).
    Copy(usize, usize, usize),
}

pub struct Record {
    pub size64: usize,
    pub size32: usize,
    pub fields: &'static [Field],
}

use Field::{Copy as C, Ptr as P};

/// QUERY_SERVICE_CONFIG{A,W}.
pub static QUERY_SERVICE_CONFIG: Record = Record {
    size64: 64,
    size32: 36,
    fields: &[
        C(0, 0, 12),  // dwServiceType, dwStartType, dwErrorControl
        P(16, 12),    // lpBinaryPathName
        P(24, 16),    // lpLoadOrderGroup
        C(32, 20, 4), // dwTagId
        P(40, 24),    // lpDependencies
        P(48, 28),    // lpServiceStartName
        P(56, 32),    // lpDisplayName
    ],
};

/// ENUM_SERVICE_STATUS{A,W}: two names, then SERVICE_STATUS (7 DWORDs).
pub static ENUM_SERVICE_STATUS: Record = Record {
    size64: 48,
    size32: 36,
    fields: &[P(0, 0), P(8, 4), C(16, 8, 28)],
};

/// ENUM_SERVICE_STATUS_PROCESS{A,W}: two names, then SERVICE_STATUS_PROCESS (9 DWORDs).
pub static ENUM_SERVICE_STATUS_PROCESS: Record = Record {
    size64: 56,
    size32: 44,
    fields: &[P(0, 0), P(8, 4), C(16, 8, 36)],
};

/// QUERY_SERVICE_LOCK_STATUS{A,W}.
pub static QUERY_SERVICE_LOCK_STATUS: Record = Record {
    size64: 24,
    size32: 12,
    fields: &[C(0, 0, 4), P(8, 4), C(16, 8, 4)],
};

/// SERVICE_DESCRIPTION{A,W}.
pub static SERVICE_DESCRIPTION: Record = Record {
    size64: 8,
    size32: 4,
    fields: &[P(0, 0)],
};

/// SERVICE_FAILURE_ACTIONS{A,W}. Its SC_ACTION array is pointer-free.
pub static SERVICE_FAILURE_ACTIONS: Record = Record {
    size64: 40,
    size32: 20,
    fields: &[
        C(0, 0, 4),   // dwResetPeriod
        P(8, 4),      // lpRebootMsg
        P(16, 8),     // lpCommand
        C(24, 12, 4), // cActions
        P(32, 16),    // lpsaActions
    ],
};

/// Rewrite `count` records at the start of `buf` from the 64-bit layout to the
/// 32-bit one, in place. Returns false, leaving `buf` untouched, if the 64-bit
/// records do not fit in it or an offset does not fit in 32 bits.
pub fn narrow(buf: &mut [u8], count: usize, r: &Record) -> bool {
    let Some(end) = count.checked_mul(r.size64) else {
        return false;
    };
    if end > buf.len() {
        return false;
    }
    // Validate every pointer slot first, so a refusal leaves the buffer whole.
    for i in 0..count {
        for f in r.fields {
            if let Field::Ptr(o64, _) = *f {
                let at = i * r.size64 + o64;
                // The high half of the 8-byte slot must be zero for the offset to fit.
                if buf[at + 4..at + 8].iter().any(|&b| b != 0) {
                    return false;
                }
            }
        }
    }
    let mut tmp = [0u8; 64];
    for i in 0..count {
        let src = i * r.size64;
        let dst = i * r.size32;
        // Record i's 64-bit form overlaps its own 32-bit destination; take a
        // copy. Later records start at or beyond this one's 32-bit end.
        tmp[..r.size64].copy_from_slice(&buf[src..src + r.size64]);
        let out = &mut buf[dst..dst + r.size32];
        out.fill(0);
        for f in r.fields {
            match *f {
                Field::Ptr(o64, o32) => out[o32..o32 + 4].copy_from_slice(&tmp[o64..o64 + 4]),
                Field::Copy(o64, o32, n) => out[o32..o32 + n].copy_from_slice(&tmp[o64..o64 + n]),
            }
        }
    }
    true
}

/// The header of a control packet from a 64-bit services.exe: four DWORDs, the status handle in 8 bytes, the
/// offsets of the service's name and of its arguments.
const CONTROL_HEADER64: usize = 32;
/// The same with a 4-byte handle.
const CONTROL_HEADER32: usize = 28;

fn dword(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(*b.get(at..)?.first_chunk()?))
}

/// Rewrite a control packet from services.exe's 64-bit layout to the 32-bit one, in place. The name and the
/// arguments' text stay where they are; the arguments' offsets, counted from the first offset, move together, and
/// an event's data (`event`) moves up to the shorter header. Returns false, leaving `packet` untouched, if a part
/// lies outside the packet or a value needs more than 32 bits.
pub fn narrow_control_packet(packet: &mut [u8], event: bool) -> bool {
    let header = |at| dword(packet, at);
    let (Some(count), Some(0), Some(name), Some(first)) =
        (header(8), header(20), header(24), header(28))
    else {
        return false;
    };
    let (count, name, first) = (count as usize, name as usize, first as usize);
    if name < CONTROL_HEADER64 || name > packet.len() {
        return false;
    }
    if count != 0 {
        let Some(slots) = count
            .checked_mul(8)
            .and_then(|n| packet.get(first..first.checked_add(n)?))
        else {
            return false;
        };
        if first < CONTROL_HEADER64 || slots.chunks_exact(8).any(|slot| slot[4..] != [0; 4]) {
            return false;
        }
        for i in 0..count {
            packet.copy_within(first + i * 8..first + i * 8 + 4, first + i * 4);
        }
    }
    if event {
        packet.copy_within(CONTROL_HEADER64..name, CONTROL_HEADER32);
        packet[name - (CONTROL_HEADER64 - CONTROL_HEADER32)..name].fill(0);
    }
    packet.copy_within(24..32, 20);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put64(b: &mut [u8], at: usize, v: u64) {
        b[at..at + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn get32(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    }

    #[test]
    fn enum_records_compact_and_keep_offsets() {
        let mut b = vec![0u8; 3 * 56 + 16];
        for i in 0..3 {
            put64(&mut b, i * 56, 200 + i as u64);
            put64(&mut b, i * 56 + 8, 300 + i as u64);
            for k in 0..9 {
                b[i * 56 + 16 + k * 4] = (10 * i + k) as u8;
            }
        }
        assert!(narrow(&mut b, 3, &ENUM_SERVICE_STATUS_PROCESS));
        for i in 0..3 {
            assert_eq!(get32(&b, i * 44), 200 + i as u32);
            assert_eq!(get32(&b, i * 44 + 4), 300 + i as u32);
            for k in 0..9 {
                assert_eq!(b[i * 44 + 8 + k * 4], (10 * i + k) as u8);
            }
        }
    }

    #[test]
    fn config_header_moves_pointer_slots() {
        let mut b = vec![0u8; 64];
        b[0] = 0x10;
        b[4] = 2;
        b[8] = 1;
        put64(&mut b, 16, 64);
        put64(&mut b, 24, 70);
        b[32] = 7;
        put64(&mut b, 40, 72);
        put64(&mut b, 48, 74);
        put64(&mut b, 56, 80);
        assert!(narrow(&mut b, 1, &QUERY_SERVICE_CONFIG));
        let got: Vec<u32> = (0..9).map(|k| get32(&b, k * 4)).collect();
        assert_eq!(got, [0x10, 2, 1, 64, 70, 7, 72, 74, 80]);
    }

    /// A packet as services.exe writes it: header, name "ab", offsets (8 bytes each), "x", "yz".
    fn control_packet() -> Vec<u8> {
        let mut b = vec![0u8; 32];
        for (at, v) in [
            (4, 81u32),
            (8, 2),
            (12, 5),
            (16, 0x1234),
            (24, 32),
            (28, 40),
        ] {
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        b.extend([b'a', 0, b'b', 0, 0, 0, 0, 0]);
        b.extend(16u64.to_le_bytes());
        b.extend(20u64.to_le_bytes());
        b.extend([b'x', 0, 0, 0, b'y', 0, b'z', 0, 0, 0]);
        let size = b.len() as u32;
        b[..4].copy_from_slice(&size.to_le_bytes());
        b
    }

    #[test]
    fn control_packet_keeps_name_and_arguments() {
        let mut b = control_packet();
        assert!(narrow_control_packet(&mut b, false));
        let got: Vec<u32> = (0..7).map(|k| get32(&b, k * 4)).collect();
        assert_eq!(got, [66, 81, 2, 5, 0x1234, 32, 40]);
        assert_eq!(b[32..36], [b'a', 0, b'b', 0]);
        assert_eq!((get32(&b, 40), get32(&b, 44)), (16, 20));
        assert_eq!(b[40 + 16..], [b'x', 0, 0, 0, b'y', 0, b'z', 0, 0, 0]);
    }

    #[test]
    fn control_packet_moves_event_data() {
        let mut b = control_packet();
        b[8] = 0;
        b[24] = 40; // the data lies in 32..40
        b[32..40].copy_from_slice(&[0, 0x80, 0, 0, 4, 0, 0, 0]);
        assert!(narrow_control_packet(&mut b, true));
        assert_eq!(
            (get32(&b, 20), get32(&b, 28), get32(&b, 32), get32(&b, 36)),
            (40, 0x8000, 4, 0)
        );
    }

    #[test]
    fn control_packet_outside_its_bounds_is_refused_untouched() {
        // The count, the handle's high half, the name, the arguments, an offset's high half.
        for (at, v) in [
            (8, u32::MAX),
            (8, 4),
            (20, 1),
            (24, 31),
            (24, 67),
            (28, 31),
            (28, 60),
            (28, u32::MAX),
            (44, 1),
        ] {
            let mut b = control_packet();
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
            let before = b.clone();
            assert!(!narrow_control_packet(&mut b, false), "{at} {v}");
            assert_eq!(b, before);
        }
        assert!(!narrow_control_packet(&mut control_packet()[..31], false));
    }

    #[test]
    fn short_buffers_and_wide_offsets_are_refused_untouched() {
        let mut b = vec![0xAAu8; 47];
        assert!(!narrow(&mut b, 1, &ENUM_SERVICE_STATUS));
        assert!(b.iter().all(|&x| x == 0xAA));
        let mut b = vec![0u8; 24];
        put64(&mut b, 8, 1 << 33);
        assert!(!narrow(&mut b, 1, &QUERY_SERVICE_LOCK_STATUS));
        assert_eq!(b[8..16], (1u64 << 33).to_le_bytes());
    }
}
