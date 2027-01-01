//! RtlCopySidAndAttributesArray at every alignment its callers use. A second array may start
//! directly behind a SID, so on a multiple of 4 only, and the SIDs may start in the padding of the
//! array's last entry, as NtQueryInformationToken lays out TokenGroups on 64-bit.

use core::mem::size_of;
use rtl_strings::cabi::{RtlCopySidAndAttributesArray, SidAndAttributes};

const SUCCESS: i32 = 0;
const BUFFER_TOO_SMALL: i32 = 0xC000_0023_u32 as i32;
const ENTRY: usize = size_of::<SidAndAttributes>();

fn sid(subauthorities: usize, seed: u8) -> Vec<u8> {
    let mut bytes = vec![1, subauthorities as u8, 0, 0, 0, 0, 0, 5];
    bytes.extend((0..subauthorities * 4).map(|i| seed ^ (i as u8).wrapping_mul(37)));
    bytes
}

/// Copies `sids` from an array `from` bytes past a multiple of 8 to one `to` bytes past it. The SIDs
/// go to `gap` bytes before the end of the new array, into a room `short` bytes too small.
fn copy(sids: &[Vec<u8>], from: usize, to: usize, gap: usize, short: usize) {
    let mut sids = sids.to_vec();
    let total: usize = sids.iter().map(Vec::len).sum();
    let mut source = vec![0u64; 16];
    let mut target = vec![0xCCCC_CCCC_CCCC_CCCCu64; 64];
    unsafe {
        let source = (source.as_mut_ptr() as *mut u8).add(from);
        for (i, sid) in sids.iter_mut().enumerate() {
            let entry = SidAndAttributes {
                sid: sid.as_mut_ptr(),
                attributes: 0x1000 + i as u32,
            };
            (source as *mut SidAndAttributes)
                .add(i)
                .write_unaligned(entry);
        }
        let target = (target.as_mut_ptr() as *mut u8).add(to);
        let area = target.add(sids.len() * ENTRY - gap);
        let (mut rest, mut rest_size) = (core::ptr::null_mut(), 0);
        let status = RtlCopySidAndAttributesArray(
            sids.len() as u32,
            source as *const SidAndAttributes,
            (total - short) as u32,
            target as *mut SidAndAttributes,
            area,
            &mut rest,
            &mut rest_size,
        );
        let case = format!(
            "{} SIDs, {total} bytes, from {from}, to {to}, gap {gap}, short {short}",
            sids.len()
        );
        // Nothing is written behind the room for the SIDs.
        assert_eq!(area.add(total - short).read(), 0xCC, "{case}");
        if short != 0 {
            assert_eq!(status, BUFFER_TOO_SMALL, "{case}");
            return;
        }
        assert_eq!(
            (status, rest, rest_size),
            (SUCCESS, area.add(total), 0),
            "{case}"
        );
        let mut at = area;
        for (i, sid) in sids.iter().enumerate() {
            let entry = target.add(i * ENTRY) as *const SidAndAttributes;
            assert_eq!(
                (&raw const (*entry).sid).read_unaligned(),
                at,
                "{case}: entry {i}"
            );
            assert_eq!(
                (&raw const (*entry).attributes).read_unaligned(),
                0x1000 + i as u32,
                "{case}: entry {i}"
            );
            assert_eq!(
                core::slice::from_raw_parts(at, sid.len()),
                &sid[..],
                "{case}: SID {i}"
            );
            at = at.add(sid.len());
        }
    }
}

#[test]
fn sids_arrive_whole_at_every_alignment() {
    // Padding at the end of an entry: 4 bytes on 64-bit, none on 32-bit.
    let padding = ENTRY - size_of::<*mut u8>() - size_of::<u32>();
    for count in 1..=3 {
        for lengths in 0..4usize.pow(count) {
            let sids: Vec<_> = (0..count)
                .map(|i| sid(1 + lengths / 4usize.pow(i) % 4, 0x51 + i as u8))
                .collect();
            for (from, to) in [(0, 0), (0, 4), (4, 0), (4, 4)] {
                for gap in [0, padding] {
                    for short in [0, 1] {
                        copy(&sids, from, to, gap, short);
                    }
                }
            }
        }
    }
}
