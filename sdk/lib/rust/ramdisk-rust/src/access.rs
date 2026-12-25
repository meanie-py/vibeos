//! Who may open the bus device: SYSTEM and Administrators.
//!
//! The driver checks it at every open.

const FILE_ALL_ACCESS: u32 = 0x001F_01FF;
const ADMINISTRATORS: u32 = 20;
const DACL: u32 = 36;

#[repr(C, align(4))]
pub struct Descriptor(pub [u8; 88]);

/// A self-relative security descriptor. Owner and group: Administrators; DACL: everything for
/// SYSTEM (S-1-5-18) and Administrators (S-1-5-32-544).
pub static BUS_DEVICE: Descriptor = Descriptor(descriptor());

const fn put(mut to: [u8; 88], at: usize, bytes: &[u8]) -> [u8; 88] {
    let mut i = 0;
    while i < bytes.len() {
        to[at + i] = bytes[i];
        i += 1;
    }
    to
}

const fn descriptor() -> [u8; 88] {
    let system = [1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
    let administrators = [1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 0x20, 2, 0, 0];
    let mut d = [0u8; 88];
    // Revision 1; SE_SELF_RELATIVE | SE_DACL_PRESENT; no SACL.
    d = put(d, 0, &[1, 0, 0x04, 0x80]);
    d = put(d, 4, &ADMINISTRATORS.to_le_bytes());
    d = put(d, 8, &ADMINISTRATORS.to_le_bytes());
    d = put(d, 16, &DACL.to_le_bytes());
    d = put(d, ADMINISTRATORS as usize, &administrators);
    // The ACL: revision 2, 52 bytes, two entries that allow.
    d = put(d, 36, &[2, 0, 52, 0, 2, 0, 0, 0]);
    d = put(d, 44, &[0, 0, 20, 0]);
    d = put(d, 48, &FILE_ALL_ACCESS.to_le_bytes());
    d = put(d, 52, &system);
    d = put(d, 64, &[0, 0, 24, 0]);
    d = put(d, 68, &FILE_ALL_ACCESS.to_le_bytes());
    put(d, 72, &administrators)
}

#[cfg(test)]
mod tests {
    use super::{BUS_DEVICE, FILE_ALL_ACCESS};

    fn u16_at(at: usize) -> usize {
        usize::from(u16::from_le_bytes(
            BUS_DEVICE.0[at..at + 2].try_into().unwrap(),
        ))
    }

    fn u32_at(at: usize) -> u32 {
        u32::from_le_bytes(BUS_DEVICE.0[at..at + 4].try_into().unwrap())
    }

    /// The sub-authorities, zero where there is only one.
    fn sid_at(at: usize) -> [u32; 2] {
        assert_eq!(BUS_DEVICE.0[at..at + 2], [1, BUS_DEVICE.0[at + 1]]);
        assert_eq!(BUS_DEVICE.0[at + 2..at + 8], [0, 0, 0, 0, 0, 5]);
        let count = BUS_DEVICE.0[at + 1];
        assert!(matches!(count, 1 | 2));
        [u32_at(at + 8), if count == 2 { u32_at(at + 12) } else { 0 }]
    }

    /// Walks the descriptor the way the kernel does, by its own offsets and sizes.
    #[test]
    fn allows_system_and_administrators_only() {
        assert_eq!(u16_at(2), 0x8004);
        assert_eq!(sid_at(u32_at(4) as usize), [32, 544]);
        assert_eq!(sid_at(u32_at(8) as usize), [32, 544]);
        assert_eq!(u32_at(12), 0);
        let acl = u32_at(16) as usize;
        assert_eq!(acl + u16_at(acl + 2), BUS_DEVICE.0.len());
        let mut at = acl + 8;
        assert_eq!(u16_at(acl + 4), 2);
        for who in [[18, 0], [32, 544]] {
            assert_eq!((u16_at(at), u32_at(at + 4)), (0, FILE_ALL_ACCESS));
            assert_eq!(sid_at(at + 8), who);
            at += u16_at(at + 2);
        }
        assert_eq!(at, BUS_DEVICE.0.len());
    }
}
