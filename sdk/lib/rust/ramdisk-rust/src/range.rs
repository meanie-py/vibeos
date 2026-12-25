//! Which requests lie inside the disk, without kernel imports.

/// Whether `length` bytes from `offset` lie inside a disk of `disk_length` bytes. One that starts
/// inside and runs past the end does not; as on a real disk, it is refused as a whole.
pub fn is_inside(offset: i64, length: u32, disk_length: i64) -> bool {
    offset >= 0
        && disk_length
            .checked_sub(offset)
            .is_some_and(|left| i64::from(length) <= left)
}

#[cfg(test)]
mod tests {
    use super::is_inside;

    #[test]
    fn whole_requests_inside() {
        assert!(is_inside(0, 512, 512));
        assert!(is_inside(1024, 1024, 2048));
        assert!(is_inside(2048, 0, 2048));
        assert!(is_inside(i64::MAX - 512, 512, i64::MAX));
    }

    #[test]
    fn past_the_end() {
        assert!(!is_inside(1024, 1025, 2048));
        assert!(!is_inside(2048, 1, 2048));
        assert!(!is_inside(4096, 0, 2048));
        assert!(!is_inside(i64::MAX, u32::MAX, 2048));
        assert!(!is_inside(0, 1, 0));
    }

    #[test]
    fn before_the_start() {
        assert!(!is_inside(-1, 4096, 1 << 30));
        assert!(!is_inside(-2, 4096, 1 << 30));
        assert!(!is_inside(i64::MIN, u32::MAX, i64::MAX));
        assert!(!is_inside(0, 1, -1));
    }
}
