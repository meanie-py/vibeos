//! `RuntimeData` (`STARTUPINFO.lpReserved2`), where the C runtime passes open files to a child:
//! a u32 count, `count` flag bytes, then `count` HANDLEs in the parent's width. Windows 11
//! converts the handles when parent and child differ in width, so PEB64 always holds the 64-bit
//! form. The rules here were measured on it (2026-12-23) with blocks of every size around full.

/// Where the handles start and end. `None` if the block is too short for its count: anyone may
/// use it for something else, and then it passes through unchanged.
fn handles(src: &[u8], width: usize) -> Option<(usize, usize)> {
    let count = u32::from_le_bytes(src.get(..4)?.try_into().ok()?) as usize;
    let start = count.checked_add(4)?;
    let end = count.checked_mul(width)?.checked_add(start)?;
    (end <= src.len()).then_some((start, end))
}

/// The most that `convert` writes for a source of `len` bytes.
pub(crate) const fn room(len: usize) -> usize {
    2 * len
}

/// Copies `src`, whose handles are `from` bytes each, to `dst` with handles of `to` bytes. What
/// follows the handles is kept. Widening adds zeros, even to -1, as Windows does. Returns the
/// length written; `dst` must hold `room(src.len())`, or nothing is written.
pub(crate) fn convert(src: &[u8], from: usize, dst: &mut [u8], to: usize) -> usize {
    if dst.len() < room(src.len()) {
        return 0;
    }
    let (start, end) = handles(src, from).unwrap_or((src.len(), src.len()));
    dst[..start].copy_from_slice(&src[..start]);
    let mut at = start;
    for handle in src[start..end].chunks_exact(from) {
        for i in 0..to {
            dst[at + i] = handle.get(i).copied().unwrap_or(0);
        }
        at += to;
    }
    let tail = &src[end..];
    dst[at..at + tail.len()].copy_from_slice(tail);
    at + tail.len()
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::{vec, vec::Vec};

    fn conv(src: &[u8], from: usize, to: usize) -> Vec<u8> {
        let mut dst = vec![0xAA; room(src.len())];
        let n = convert(src, from, &mut dst, to);
        dst.truncate(n);
        dst
    }
    fn block(handles: &[u64], width: usize, tail: &[u8]) -> Vec<u8> {
        let mut b = (handles.len() as u32).to_le_bytes().to_vec();
        b.extend(handles.iter().map(|_| 0x81));
        handles.iter().for_each(|h| b.extend(&h.to_le_bytes()[..width]));
        b.extend(tail);
        b
    }

    #[test]
    fn handles_change_width_as_on_windows() {
        let b32 = block(&[0x6c, 0xffff_ffff, 0x8000_0012], 4, b"xy");
        assert_eq!(conv(&b32, 4, 8), block(&[0x6c, 0xffff_ffff, 0x8000_0012], 8, b"xy"));
        assert_eq!(conv(&block(&[0x6c, u64::MAX, 0x8000_0012], 8, b"xy"), 8, 4), b32);
    }
    #[test]
    fn a_block_too_short_for_its_count_is_unchanged() {
        for (from, to) in [(4, 8), (8, 4)] {
            let b = block(&[1, 2, 3], from, b"");
            for len in 0..b.len() {
                assert_eq!(conv(&b[..len], from, to), b[..len]);
            }
        }
        assert_eq!(conv(&[0xff; 40], 4, 8), [0xff; 40]);
    }
    /// A 32-bit child of a 32-bit parent gets the same bytes back, whatever they are.
    #[test]
    fn every_block_survives_the_round_trip() {
        for len in 0..80usize {
            for count in 0..40u32 {
                let mut b: Vec<u8> = (0..len).map(|i| (i * 37) as u8).collect();
                let n = len.min(4);
                b[..n].copy_from_slice(&count.to_le_bytes()[..n]);
                assert_eq!(conv(&conv(&b, 4, 8), 8, 4), b, "len {len} count {count}");
            }
        }
    }
    #[test]
    fn a_short_destination_gets_nothing() {
        assert_eq!(convert(&block(&[1], 4, b""), 4, &mut [0; 10], 8), 0);
    }
}
