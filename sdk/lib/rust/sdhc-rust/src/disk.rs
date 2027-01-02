//! What Windows gets to see of the card: the disk that scsidisk answers for, and the names in the PnP IDs.

use scsidisk::Disk;

use crate::host::{Card, SECTOR};

/// The most one SRB moves, as the adapter descriptor tells classpnp.
const MAX_TRANSFER: u32 = 64 * 1024;

pub struct Ident {
    /// The CID's product name, letters and digits only.
    pub product: [u8; 5],
    /// The CID's product revision as "n.m".
    pub revision: [u8; 3],
    pub serial: [u8; 8],
}

impl Ident {
    pub fn of(card: &Card) -> Self {
        let hex = |n: u32| b"0123456789ABCDEF"[n as usize & 0xF];
        let r = card.revision as u32;
        Ident {
            product: card.name.map(|b| if b.is_ascii_alphanumeric() { b } else { b'_' }),
            revision: [hex(r >> 4), b'.', hex(r)],
            serial: core::array::from_fn(|i| hex(card.serial >> (28 - 4 * i))),
        }
    }

    pub fn disk(&self, blocks: u64, writable: bool) -> Disk {
        fn padded<const N: usize>(s: &[u8]) -> [u8; N] {
            let mut field = [0; N];
            scsidisk::ascii_field(&mut field, s);
            field
        }
        Disk {
            vendor: padded(b"SD"),
            product: padded(&self.product),
            revision: padded(&self.revision),
            serial: padded(&self.serial),
            block_size: SECTOR as u32,
            blocks,
            removable: true,
            writable,
            write_cache: false, // a write ends when the card has stored it
            bus_type: scsidisk::BUS_TYPE_SD,
            bus_version: (3, 0),
            max_transfer: MAX_TRANSFER,
            address: [0; 4],
        }
    }
}
