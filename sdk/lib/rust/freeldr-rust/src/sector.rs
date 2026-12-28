//! Which sector size the loader reads a drive with. Pure, so kernel-safety tests it on the host.

/// A CD's sector size, whatever the BIOS reports for it.
const CD_SECTOR: u32 = 2048;

/// The size to read a drive with, or None when the loader can't: a sector has to be a power of
/// two of at least 512 bytes and fit the read buffer. A BIOS that names no size means 512.
pub(crate) fn drive_sector_size(is_cd: bool, reported: u32, read_buffer: usize) -> Option<u32> {
    let size = match (is_cd, reported) {
        (true, _) => CD_SECTOR,
        (false, 0) => 512,
        (false, size) => size,
    };
    (size.is_power_of_two() && size >= 512 && size as usize <= read_buffer).then_some(size)
}

#[cfg(test)]
mod tests {
    use super::drive_sector_size;

    const BUFFER: usize = 0xFE00;

    #[test]
    fn a_disk_has_its_own_sector_size() {
        for size in [512, 1024, 2048, 4096] {
            assert_eq!(drive_sector_size(false, size, BUFFER), Some(size));
        }
        assert_eq!(drive_sector_size(false, 0, BUFFER), Some(512));
    }

    #[test]
    fn a_cd_has_2048_whatever_is_reported() {
        for reported in [0, 512, 2048, 4096, 0xFFFF] {
            assert_eq!(drive_sector_size(true, reported, BUFFER), Some(2048));
        }
    }

    #[test]
    fn a_size_that_cannot_be_read_is_refused() {
        for size in [1, 256, 511, 513, 520, 4095, 4160, 0x10000, u32::MAX] {
            assert_eq!(drive_sector_size(false, size, BUFFER), None);
        }
        // It has to fit the buffer, to the byte.
        assert_eq!(drive_sector_size(false, 4096, 4096), Some(4096));
        assert_eq!(drive_sector_size(false, 4096, 4095), None);
        assert_eq!(drive_sector_size(true, 0, 2047), None);
    }
}
