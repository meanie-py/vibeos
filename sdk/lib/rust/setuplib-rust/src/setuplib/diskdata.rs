//! Does a disk without partitions hold something? Used by partlist.rs; no Windows types, so that
//! setuplib-difftest can run the tests below on the host.

/// Whether a disk without partitions holds something all the same: a file system, an encrypted volume or a RAID
/// member that uses the whole disk. Looks for anything but zeros in the first MiB, after the sector with the partition
/// table if there is one (`Start`), and in the last MiB, where some RAID formats keep their only mark. A disk that
/// can't be read there counts as one that holds something. Not in the C, which takes such a disk for an empty one.
/// `Read` fills the buffer from an offset and says whether it could.
pub fn holds_unknown_data(
    Length: i64,
    Start: i64,
    mut Read: impl FnMut(i64, &mut [u8]) -> bool,
) -> bool {
    const MIB: i64 = 1 << 20;
    /// Disk drivers want an aligned buffer, and no sector is larger than this.
    #[repr(align(4096))]
    struct Block([u8; 4096]);
    static ZEROS: Block = Block([0; 4096]);
    let mut Buffer = Block([0; 4096]);

    let FirstEnd = Length.min(MIB);
    for (Start, End) in [(Start, FirstEnd), ((Length - MIB).max(FirstEnd), Length)] {
        let mut Offset = Start;
        while Offset < End {
            let Size = (End - Offset).min(4096) as usize;
            if !Read(Offset, &mut Buffer.0[..Size]) || Buffer.0[..Size] != ZEROS.0[..Size] {
                return true;
            }
            Offset += Size as i64;
        }
    }
    Length <= 0
}

#[cfg(test)]
mod tests {
    use super::holds_unknown_data;

    const SECTOR: usize = 512;
    const MIB: usize = 1 << 20;

    /// Asks about a disk with these contents; `bad` is an offset that can't be read.
    fn ask(disk: &[u8], start: usize, bad: Option<usize>) -> bool {
        holds_unknown_data(disk.len() as i64, start as i64, |offset, buffer| {
            let from = offset as usize;
            let to = from + buffer.len();
            assert!(from % SECTOR == 0 && buffer.len() % SECTOR == 0 && to <= disk.len());
            assert_eq!(buffer.as_ptr() as usize % SECTOR, 0);
            buffer.copy_from_slice(&disk[from..to]);
            !bad.is_some_and(|b| (from..to).contains(&b))
        })
    }

    fn with(size: usize, at: usize) -> Vec<u8> {
        let mut disk = vec![0; size];
        disk[at] = 1;
        disk
    }

    #[test]
    fn a_blank_disk_holds_nothing() {
        for size in [
            SECTOR,
            MIB - SECTOR,
            MIB,
            MIB + 3 * SECTOR,
            2 * MIB,
            5 * MIB + SECTOR,
        ] {
            assert!(!ask(&vec![0; size], 0, None), "{size}");
            assert!(!ask(&vec![0; size], SECTOR, None), "{size}");
        }
    }

    #[test]
    fn the_first_and_the_last_mib_count() {
        for size in [MIB + 3 * SECTOR, 2 * MIB, 5 * MIB + SECTOR] {
            for at in [0, 4096, MIB - 1, size - MIB, size - SECTOR, size - 1] {
                assert!(ask(&with(size, at), 0, None), "{size} {at}");
                assert!(ask(&vec![0; size], 0, Some(at)), "{size} {at}, unreadable");
            }
        }
        // What lies between them isn't looked at
        assert!(!ask(&with(5 * MIB, 2 * MIB), 0, None));
    }

    #[test]
    fn a_partition_table_alone_is_not_data() {
        assert!(!ask(&with(4 * MIB, 510), SECTOR, None));
        assert!(ask(&with(4 * MIB, SECTOR), SECTOR, None));
    }

    #[test]
    fn a_disk_of_unknown_length_counts_as_used() {
        assert!(ask(&[], 0, None));
        assert!(holds_unknown_data(-1, 0, |_, _| true));
    }
}
