//! WoW64 wait arguments. Guest addresses are unsigned 32-bit byte offsets.
//! Handle words, including pseudo-handles, widen as signed values.

use core::{ffi::c_void, mem::size_of, ptr};

pub(crate) const MAX_WAIT_OBJECTS: u32 = 64;
const WORD: u32 = size_of::<u32>() as u32;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum WaitError {
    Count,
    Array,
}

/// A nonempty array wholly inside the guest address space. This establishes
/// the arithmetic only. The native caller still supplies readable memory.
pub(crate) struct WaitHandles {
    base: u32,
    count: u32,
}

impl WaitHandles {
    #[inline]
    pub(crate) fn new(base: u32, count: u32) -> Result<Self, WaitError> {
        if count == 0 || count > MAX_WAIT_OBJECTS {
            return Err(WaitError::Count);
        }
        // Check the last byte, allowing a word ending exactly at 0xffff_ffff.
        if base == 0 || base.checked_add(count * WORD - 1).is_none() {
            return Err(WaitError::Array);
        }
        Ok(Self { base, count })
    }

    #[inline]
    pub(crate) fn capture(
        self,
        out: &mut [*mut c_void; MAX_WAIT_OBJECTS as usize],
        mut read: impl FnMut(u32) -> u32,
    ) {
        for (i, slot) in out[..self.count as usize].iter_mut().enumerate() {
            let word = read(self.base + i as u32 * WORD);
            // An opaque handle is never dereferenced as a native pointer.
            *slot = ptr::without_provenance_mut(widen_handle(word));
        }
    }
}

#[inline]
fn widen_handle(word: u32) -> usize {
    word as i32 as isize as usize
}

#[cfg(test)]
#[test]
fn wait_bounds_precede_guest_reads() {
    use WaitError::*;
    for (base, count, expected) in [
        (0, 0, Count),
        (0, MAX_WAIT_OBJECTS + 1, Count),
        (1, u32::MAX, Count),
        (0, 1, Array),
        (u32::MAX - 2, 1, Array),
        (u32::MAX - 6, 2, Array),
    ] {
        assert_eq!(WaitHandles::new(base, count).err(), Some(expected));
    }
}

#[cfg(test)]
#[test]
fn wait_captures_guest_words_once() {
    let mut out = [ptr::null_mut(); MAX_WAIT_OBJECTS as usize];
    let base = u32::MAX - 11;
    let mut index = 0;
    WaitHandles::new(base, 3)
        .unwrap()
        .capture(&mut out, |addr| {
            assert_eq!(addr, base + index * 4);
            let word = [0xffff_ffff, 0x8000_0000, 7][index as usize];
            index += 1;
            word
        });
    assert_eq!(index, 3);
    assert_eq!(out[0].addr(), usize::MAX);
    assert_eq!(out[1].addr() as isize, i32::MIN as isize);
    assert_eq!(out[2].addr(), 7);
    assert!(out[3].is_null());

    WaitHandles::new(1, MAX_WAIT_OBJECTS)
        .unwrap()
        .capture(&mut out, |addr| addr);
    assert_eq!(out.last().unwrap().addr(), 1 + (out.len() - 1) * 4);
}

#[cfg(kani)]
#[kani::proof]
fn wait_guest_extent_and_sign_extension() {
    let (base, count, i, word): (u32, u32, u32, u32) = kani::any();
    let extent = base as u64 + count as u64 * 4;
    match WaitHandles::new(base, count) {
        Err(WaitError::Count) => assert!(count == 0 || count > MAX_WAIT_OBJECTS),
        Err(WaitError::Array) => assert!(base == 0 || extent > (1u64 << 32)),
        Ok(words) => {
            assert!(words.base > 0 && words.count > 0 && words.count <= MAX_WAIT_OBJECTS);
            assert!(extent <= (1u64 << 32));
            if i < words.count {
                let addr = words.base + i * WORD;
                assert!(((addr + 3) as u64) < extent);
            }
        }
    }
    let native = widen_handle(word);
    assert_eq!(native as u32, word);
    assert_eq!((native as isize) < 0, word >= 0x8000_0000);
}
