//! `RuntimeData` (`STARTUPINFO.lpReserved2`), where the C runtime passes open files to a child:
//! a u32 count, `count` flag bytes, then `count` HANDLEs in the parent's width. Windows 11
//! converts the handles when parent and child differ in width (measured 2026-12-23), so PEB64
//! always holds the 64-bit form.

/// The size of `count` and where the handles start, with how many are whole. `None` if the block
/// can't be the C runtime's: it is anyone's to use, and other contents pass through unchanged.
fn handles(src: &[u8], width: usize) -> Option<(usize, usize)> {
    let count = u32::from_le_bytes(src.get(..4)?.try_into().ok()?) as usize;
    let rest = src.len() - 4;
    if count == 0 || count > rest {
        return None;
    }
    // The C runtime's reader takes only this many entries from a block that is too short.
    let entries = count.min(rest / (width + 1));
    Some((4 + count, entries.min((rest - count) / width)))
}

/// The most that `convert` writes for a source of `len` bytes.
pub(crate) const fn room(len: usize) -> usize {
    2 * len
}

/// Copies `src`, whose handles are `from` bytes each, to `dst` with handles of `to` bytes.
/// Widening sign-extends, as for every handle. Returns the length written; `dst` must hold
/// `room(src.len())`, or nothing is written.
pub(crate) fn convert(src: &[u8], from: usize, dst: &mut [u8], to: usize) -> usize {
    if dst.len() < room(src.len()) {
        return 0;
    }
    let Some((start, n)) = handles(src, from) else {
        dst[..src.len()].copy_from_slice(src);
        return src.len();
    };
    dst[..start].copy_from_slice(&src[..start]);
    let (body, tail) = src[start..].split_at(n * from);
    let mut at = start;
    for handle in body.chunks_exact(from) {
        let fill = if handle[from - 1] & 0x80 != 0 { 0xff } else { 0 };
        for i in 0..to {
            dst[at + i] = handle.get(i).copied().unwrap_or(fill);
        }
        at += to;
    }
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
    fn block32(count: u32, handles: &[u32]) -> Vec<u8> {
        let mut b = count.to_le_bytes().to_vec();
        b.extend(handles.iter().map(|_| 0x81));
        handles.iter().for_each(|h| b.extend(h.to_le_bytes()));
        b
    }

    #[test]
    fn handles_change_width_and_keep_their_sign() {
        let b32 = block32(3, &[0x6c, 0xffff_ffff, 0x104]);
        let b64 = conv(&b32, 4, 8);
        assert_eq!(b64[..7], b32[..7]);
        let h: Vec<i64> = b64[7..].chunks(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect();
        assert_eq!(h, [0x6c, -1, 0x104]);
        assert_eq!(conv(&b64, 8, 4), b32);
    }
    /// Whatever a 32-bit parent passes, a 32-bit child gets back: Wine's odd sizes, blocks that
    /// aren't the C runtime's, and every length and small count besides.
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
        assert_eq!(conv(b"Cygwin's own data", 4, 8), b"Cygwin's own data");
    }
    #[test]
    fn a_short_destination_gets_nothing() {
        assert_eq!(convert(&block32(1, &[1]), 4, &mut [0; 10], 8), 0);
    }
}
