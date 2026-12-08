//! GPT partition tables, read through the machine's generic sector reader, so every
//! firmware path has them (upstream disk/part_gpt.c, 00ed55bcbac). The UEFI-only reader in
//! uefidisk.rs was all the Rust had: the BIOS loader could not open a GPT partition at all
//! (partition.rs's FIXME), and GPT was detected from the protective MBR alone.

use ntkrnl_sys::base::*;
use crate::frldr::*;

// MachDiskReadLogicalSectors, MachDiskGetDriveGeometry and DiskReadBuffer come from
// crate::frldr (one declaration each, never a second hand-kept copy here).

const HEADER_LBA: ULONGLONG = 1;
const SIGNATURE: &[u8; 8] = b"EFI PART";
const REVISION_1_0: u32 = 0x0001_0000;
/// The spec's minimum entry size; it must also be a power of two.
const MIN_ENTRY_SIZE: u32 = 128;
/// EFI_PART_TYPE_EFI_SYSTEM_PART_GUID {C12A7328-F81F-11D2-BA4B-00A0C93EC93B}, as on disk.
const ESP_TYPE: [u8; 16] = [
    0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B,
];

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct GptHeader {
    pub Signature: [u8; 8],
    pub Revision: u32,
    pub HeaderSize: u32,
    pub HeaderCrc32: u32,
    pub Reserved: u32,
    pub MyLba: u64,
    pub AlternateLba: u64,
    pub FirstUsableLba: u64,
    pub LastUsableLba: u64,
    pub DiskGuid: [u8; 16],
    pub PartitionEntryLba: u64,
    pub NumberOfPartitionEntries: u32,
    pub SizeOfPartitionEntry: u32,
    pub PartitionEntryArrayCrc32: u32,
}

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
pub struct GptEntry {
    pub PartitionTypeGuid: [u8; 16],
    pub UniquePartitionGuid: [u8; 16],
    pub StartingLba: u64,
    pub EndingLba: u64,
    pub Attributes: u64,
    pub PartitionName: [u16; 36],
}

/// Whether `entry_size` is one a sector of `sector_size` bytes holds a whole number of.
/// DIVERGES from upstream, which divides by the on-disk size unchecked: in Rust a header
/// that passes the signature and revision checks with size 0 is a division-by-zero panic.
pub fn entry_size_ok(entry_size: u32, sector_size: u32) -> bool {
    entry_size >= MIN_ENTRY_SIZE && entry_size.is_power_of_two() && entry_size <= sector_size
}

/// The disk's sector size, as its geometry reports it (512 when it does not say).
pub unsafe fn sector_size(drive: UCHAR) -> u32 {
    let mut g: GEOMETRY = core::mem::zeroed();
    if MachDiskGetDriveGeometry(drive, &mut g) != 0 && g.BytesPerSector >= 512 {
        g.BytesPerSector
    } else {
        512
    }
}

/// Upstream DiskReadGptHeader: LBA 1, signature, revision. Also validates the entry size.
pub unsafe fn read_header(drive: UCHAR) -> Option<GptHeader> {
    if MachDiskReadLogicalSectors(drive, HEADER_LBA, 1, DiskReadBuffer) == 0 {
        return None;
    }
    let h = core::ptr::read_unaligned(DiskReadBuffer as *const GptHeader);
    let revision = h.Revision;
    if &h.Signature != SIGNATURE || revision != REVISION_1_0 {
        return None;
    }
    entry_size_ok(h.SizeOfPartitionEntry, sector_size(drive)).then_some(h)
}

/// Upstream DiskGetGptPartitionEntry, into a PARTITION_TABLE_ENTRY in DISK SECTORS (the
/// unit every consumer multiplies by the sector size). A partition the ULONG fields cannot
/// hold is refused, not truncated.
pub unsafe fn get_entry(drive: UCHAR, sector: u32, number: ULONG, out: PPARTITION_TABLE_ENTRY) -> BOOLEAN {
    let Some(h) = read_header(drive) else {
        return 0;
    };
    // The caller's sector size, which may not be the one read_header checked against.
    if !entry_size_ok(h.SizeOfPartitionEntry, sector) {
        return 0;
    }
    let count = h.NumberOfPartitionEntries;
    if number == 0 || number > count {
        return 0;
    }
    let size = h.SizeOfPartitionEntry;
    let per_sector = sector / size;
    let index = number - 1;
    let lba = h.PartitionEntryLba + (index / per_sector) as u64;
    if MachDiskReadLogicalSectors(drive, lba, 1, DiskReadBuffer) == 0 {
        return 0;
    }
    let at = (DiskReadBuffer as *const u8).add(((index % per_sector) * size) as usize);
    let e = core::ptr::read_unaligned(at as *const GptEntry);
    if e.PartitionTypeGuid == [0; 16] {
        return 0; // unused slot
    }
    let (start, end) = (e.StartingLba, e.EndingLba);
    if end < start || start > ULONG::MAX as u64 || end - start + 1 > ULONG::MAX as u64 {
        return 0;
    }
    core::ptr::write_bytes(out, 0, 1);
    (*out).SectorCountBeforePartition = start as ULONG;
    (*out).PartitionSectorCount = (end - start + 1) as ULONG;
    (*out).SystemIndicator = PARTITION_GPT;
    (*out).BootIndicator = if e.PartitionTypeGuid == ESP_TYPE { 0x80 } else { 0 };
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_power_of_two_entry_size_of_at_least_128_is_accepted() {
        assert!(entry_size_ok(128, 512) && entry_size_ok(512, 512) && entry_size_ok(128, 4096));
        for bad in [0, 1, 64, 96, 129, 1024] {
            assert!(!entry_size_ok(bad, 512), "{bad}");
        }
    }

    #[test]
    fn the_on_disk_layouts_are_the_spec_sizes() {
        assert_eq!(core::mem::size_of::<GptHeader>(), 92);
        assert_eq!(core::mem::size_of::<GptEntry>(), 128);
    }
}
