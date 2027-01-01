//! Byte extents for a single allocation or copy. Zero is a valid extent.
//! Individual consumers may impose a tighter limit or reject empty requests.
use core::mem;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct ByteLen(usize);

impl ByteLen {
    /// An extent must also fit signed pointer offsets on this target.
    pub const fn new(bytes: usize) -> Option<Self> {
        if bytes <= isize::MAX as usize {
            Some(Self(bytes))
        } else {
            None
        }
    }

    pub fn array<T>(count: usize) -> Option<Self> {
        Self::new(count.checked_mul(mem::size_of::<T>())?)
    }

    pub fn checked_add(self, bytes: usize) -> Option<Self> {
        Self::new(self.0.checked_add(bytes)?)
    }

    pub fn checked_mul(self, count: usize) -> Option<Self> {
        Self::new(self.0.checked_mul(count)?)
    }

    pub const fn get(self) -> usize {
        self.0
    }

    /// Narrow only at an ABI boundary that takes a ULONG.
    pub fn as_u32(self) -> Option<u32> {
        u32::try_from(self.0).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_keep_target_and_abi_limits_separate() {
        let max = isize::MAX as usize;
        assert_eq!(ByteLen::array::<()>(usize::MAX), ByteLen::new(0));
        assert_eq!(ByteLen::array::<u16>(0).unwrap().get(), 0);
        assert!(ByteLen::array::<u16>(max / 2 + 1).is_none());
        assert!(ByteLen::array::<u64>(usize::MAX).is_none());
        assert!(ByteLen::new(max + 1).is_none());
        let full = ByteLen::new(max).unwrap();
        assert!(full.checked_add(1).is_none());
        assert!(full.checked_add(usize::MAX).is_none());
        assert!(full.checked_mul(3).is_none());
        assert_eq!(full.checked_mul(0), ByteLen::new(0));
        if let Some(limit) = ByteLen::new(u32::MAX as usize) {
            assert_eq!(limit.as_u32(), Some(u32::MAX));
            assert_eq!(limit.checked_add(1).unwrap().as_u32(), None);
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn array_plus_header() {
    let count: usize = kani::any();
    let header: usize = kani::any();
    let expected = count as u128 * 12 + header as u128;
    let bytes = ByteLen::array::<[u32; 3]>(count).and_then(|v| v.checked_add(header));
    assert_eq!(bytes.is_some(), expected <= isize::MAX as u128);
    assert_eq!(
        ByteLen::new(12).unwrap().checked_mul(count),
        ByteLen::array::<[u32; 3]>(count)
    );
    if let Some(n) = bytes {
        assert_eq!(n.get() as u128, expected);
        assert_eq!(
            n.as_u32().map(u128::from),
            (expected <= u32::MAX as u128).then_some(expected)
        );
    }
}
