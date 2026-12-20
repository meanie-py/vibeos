//! WoW64 wait arrays and manual syscall argument frames. Guest addresses are unsigned 32-bit byte offsets.
//! Handle words, including pseudo-handles, widen as signed values.

use core::{ffi::c_void, mem::size_of, ptr};

pub(crate) const MAX_WAIT_OBJECTS: u32 = 64;
const WORD: u32 = size_of::<u32>() as u32;

// Inclusive last byte. A frame may end at 0xffff_ffff, but it cannot
// straddle the end of the guest address space or start in native memory.
#[inline]
fn guest_extent(base: usize, words: usize) -> bool {
    let (Ok(base), Ok(words)) = (u32::try_from(base), u32::try_from(words)) else {
        return false;
    };
    let Some(bytes) = words.checked_mul(WORD) else {
        return false;
    };
    base != 0 && bytes != 0 && base.checked_add(bytes - 1).is_some()
}

/// Snapshot all input slots before a manual thunk starts marshalling pointers.
/// This checks guest address arithmetic, not mappings or nested descriptors.
///
/// # Safety
/// For a frame within the guest address space, the dispatcher's argument
/// pointer must supply N initialized, readable words without concurrent writes.
/// It need not be aligned. No frame borrow survives this copy.
#[inline]
pub(crate) unsafe fn capture_args<const N: usize>(args: *const u32) -> Option<[u32; N]> {
    if !guest_extent(args.addr(), N) {
        return None;
    }
    // SAFETY: the caller provides the complete frame for the duration of the copy.
    Some(unsafe { read_words(args) })
}

/// # Safety
/// Requires N readable, initialized words as in capture_args.
#[inline]
unsafe fn read_words<const N: usize>(args: *const u32) -> [u32; N] {
    unsafe { args.cast::<[u32; N]>().read_unaligned() }
}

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
        if !guest_extent(base as usize, count as usize) {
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
pub(crate) fn widen_handle(word: u32) -> usize {
    word as i32 as isize as usize
}

#[cfg(test)]
#[test]
fn manual_arg_frames_are_bounded_snapshots() {
    assert!(!guest_extent(1, 0));
    assert!(guest_extent(1, 1));
    assert!(guest_extent(u32::MAX as usize - 11, 3));
    assert!(!guest_extent(u32::MAX as usize - 10, 3));
    assert!(!guest_extent(1, usize::MAX));
    // Neither invalid extent is readable. Both must fail before any load.
    unsafe {
        assert_eq!(capture_args::<1>(ptr::null()), None);
        assert_eq!(
            capture_args::<2>(ptr::without_provenance(u32::MAX as usize - 3)),
            None
        );
    }
    #[cfg(target_pointer_width = "64")]
    assert!(!guest_extent(u32::MAX as usize + 2, 1));

    // Host storage can live above 4 GiB. Exercise the copy separately.
    #[repr(align(4))]
    struct Bytes([u8; 13]);
    let mut storage = Bytes([0; 13]);
    let expected = [0xffff_ffffu32, 0x8000_0000, 7];
    for (word, chunk) in expected.iter().zip(storage.0[1..].chunks_exact_mut(4)) {
        chunk.copy_from_slice(&word.to_ne_bytes());
    }
    // SAFETY: the 12 bytes at offset one are initialized and readable.
    let args = unsafe { read_words::<3>(storage.0[1..].as_ptr().cast()) };
    storage.0.fill(0);
    assert_eq!(args, expected);
    assert_eq!(widen_handle(args[0]), usize::MAX);
    assert_eq!(args[1] as usize, 0x8000_0000);
}

#[cfg(kani)]
#[kani::proof]
fn manual_arg_frame_extent() {
    let (base, words): (usize, usize) = kani::any();
    let end = base as u128 + words as u128 * 4;
    assert_eq!(
        guest_extent(base, words),
        base != 0 && words != 0 && end <= (1u128 << 32)
    );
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
