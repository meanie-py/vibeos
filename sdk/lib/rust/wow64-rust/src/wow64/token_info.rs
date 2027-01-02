//! What the token calls give to and take from a 32-bit program.
//!
//! The kernel answers with 64-bit pointers in structures that are wider for it. Here an answer
//! is laid out as 32-bit Windows 11 does: the fixed part, each list followed by its SIDs in the
//! same order, and no padding. Classes without a pointer are the same on both sides and don't
//! come here.

/// STATUS_BUFFER_TOO_SMALL, STATUS_ACCESS_VIOLATION, STATUS_NO_MEMORY, STATUS_UNSUCCESSFUL.
pub(crate) const TOO_SMALL: i32 = 0xC000_0023_u32 as i32;
pub(crate) const BAD_ADDRESS: i32 = 0xC000_0005_u32 as i32;
pub(crate) const NO_MEMORY: i32 = 0xC000_0017_u32 as i32;
const MALFORMED: i32 = 0xC000_0001_u32 as i32;

/// The kernel's SID_AND_ATTRIBUTES, and the guest's.
const ENTRY64: usize = 16;
const ENTRY32: usize = 8;
const SID_HEADER: usize = 8;

/// The classes whose answer holds pointers.
pub(crate) fn has_pointers(class: u32) -> bool {
    matches!(class, 1 | 2 | 4 | 5 | 6 | 11 | 13 | 25 | 28)
}

/// Whether a NULL length pointer is an error. Windows 11 needs it only for the plain lists.
pub(crate) fn needs_length_pointer(class: u32) -> bool {
    matches!(class, 2 | 11 | 28)
}

fn word(from: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        from.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn pointer(from: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        from.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// The kernel's answer, and the address its pointers were made for.
struct Wide<'a> {
    bytes: &'a [u8],
    base: u64,
}

impl<'a> Wide<'a> {
    fn offset(&self, address: u64) -> Option<usize> {
        usize::try_from(address.checked_sub(self.base)?).ok()
    }

    fn block(&self, address: u64, length: usize) -> Option<&'a [u8]> {
        let at = self.offset(address)?;
        self.bytes.get(at..at.checked_add(length)?)
    }

    fn sid(&self, address: u64) -> Option<&'a [u8]> {
        let authorities = self.block(address, SID_HEADER)?[1];
        self.block(address, SID_HEADER + 4 * usize::from(authorities))
    }

    fn acl(&self, address: u64) -> Option<&'a [u8]> {
        let header = self.block(address, 8)?;
        self.block(
            address,
            usize::from(u16::from_le_bytes([header[2], header[3]])),
        )
    }
}

/// The guest's answer as it grows. Bytes past the end of `out` are only counted.
struct Narrow<'a> {
    out: &'a mut [u8],
    /// Where the guest will find it.
    base: u32,
    used: usize,
}

impl Narrow<'_> {
    fn address(&self) -> Option<u32> {
        self.base.checked_add(u32::try_from(self.used).ok()?)
    }

    fn reserve(&mut self, length: usize) -> Option<usize> {
        let at = self.used;
        self.used = at.checked_add(length)?;
        Some(at)
    }

    fn put(&mut self, at: usize, bytes: &[u8]) {
        if let Some(room) = self.out.get_mut(at..at + bytes.len()) {
            room.copy_from_slice(bytes);
        }
    }

    fn put_word(&mut self, at: usize, value: u32) {
        self.put(at, &value.to_le_bytes());
    }

    fn append(&mut self, bytes: &[u8]) -> Option<()> {
        let at = self.reserve(bytes.len())?;
        self.put(at, bytes);
        Some(())
    }

    /// A pointer field at `at` to `bytes`, which go to the end.
    fn link(&mut self, at: usize, bytes: &[u8]) -> Option<()> {
        let address = self.address()?;
        self.put_word(at, address);
        self.append(bytes)
    }

    /// `count` entries from `from` on, then their SIDs. Returns the bytes this took.
    fn list(&mut self, wide: &Wide<'_>, from: usize, count: u32) -> Option<u32> {
        let count = usize::try_from(count).ok()?;
        if count == 0 {
            return Some(0); // an answer without entries may end before the list
        }
        // Checked before the loop, so a wrong count can't make it long.
        wide.bytes
            .get(from..from.checked_add(count.checked_mul(ENTRY64)?)?)?;
        let first = self.reserve(count * ENTRY32)?;
        for i in 0..count {
            let entry = from + i * ENTRY64;
            self.put_word(first + i * ENTRY32 + 4, word(wide.bytes, entry + 8)?);
            self.link(first + i * ENTRY32, wide.sid(pointer(wide.bytes, entry)?)?)?;
        }
        u32::try_from(self.used - first).ok()
    }
}

/// Lays the kernel's answer `wide`, whose pointers count from `wide_base`, out for the guest at
/// `guest`. Returns the length it needs there; `out` holds it only if it is that long. None if
/// the answer doesn't hold together.
pub(crate) fn narrow(
    class: u32,
    wide: &[u8],
    wide_base: u64,
    out: &mut [u8],
    guest: u32,
) -> Option<usize> {
    let wide = Wide {
        bytes: wide,
        base: wide_base,
    };
    let mut to = Narrow {
        out,
        base: guest,
        used: 0,
    };
    match class {
        // TOKEN_USER, TOKEN_MANDATORY_LABEL
        1 | 25 => {
            to.list(&wide, 0, 1)?;
        }
        // TOKEN_GROUPS
        2 | 11 | 28 => {
            let count = word(wide.bytes, 0)?;
            to.append(&count.to_le_bytes())?;
            to.list(&wide, 8, count)?;
        }
        // TOKEN_OWNER, TOKEN_PRIMARY_GROUP
        4 | 5 => {
            to.reserve(4)?;
            to.link(0, wide.sid(pointer(wide.bytes, 0)?)?)?;
        }
        // TOKEN_DEFAULT_DACL
        6 => {
            to.reserve(4)?;
            match pointer(wide.bytes, 0)? {
                0 => to.put_word(0, 0),
                acl => to.link(0, wide.acl(acl)?)?,
            }
        }
        // TOKEN_GROUPS_AND_PRIVILEGES: 56 bytes for the kernel, 44 for the guest.
        13 => {
            to.reserve(44)?;
            for (at, length_at, list_at, from) in [(0, 4, 8, 0), (12, 16, 20, 16)] {
                let count = word(wide.bytes, from)?;
                let list = pointer(wide.bytes, from + 8)?;
                to.put_word(at, if list == 0 { 0 } else { count });
                if list == 0 {
                    to.put_word(length_at, 0);
                    to.put_word(list_at, 0);
                } else {
                    let address = to.address()?;
                    to.put_word(list_at, address);
                    let length = to.list(&wide, wide.offset(list)?, count)?;
                    to.put_word(length_at, length);
                }
            }
            let length = word(wide.bytes, 36)?;
            to.put_word(24, word(wide.bytes, 32)?);
            to.put_word(28, length);
            to.link(
                32,
                wide.block(pointer(wide.bytes, 40)?, usize::try_from(length).ok()?)?,
            )?;
            to.put(36, wide.bytes.get(48..56)?);
        }
        _ => return None,
    }
    Some(to.used)
}

/// The guest's side of one query.
pub(crate) struct Guest {
    pub class: u32,
    pub buffer: u32,
    pub length: u32,
    pub length_at: u32,
}

/// Answers `guest`'s query from `wide`, the kernel's answer. `scratch` is at least as long;
/// `write` copies to the guest and says whether it could. The guest's buffer is written only
/// with a whole answer, its length also when the buffer is too short.
pub(crate) fn answer(
    guest: &Guest,
    wide: &[u8],
    wide_base: u64,
    scratch: &mut [u8],
    mut write: impl FnMut(u32, &[u8]) -> bool,
) -> i32 {
    let Some(needed) = narrow(guest.class, wide, wide_base, scratch, guest.buffer) else {
        return MALFORMED;
    };
    let (Ok(length), Some(whole)) = (u32::try_from(needed), scratch.get(..needed)) else {
        return MALFORMED;
    };
    if (guest.length_at != 0 || needs_length_pointer(guest.class))
        && !write(guest.length_at, &length.to_le_bytes())
    {
        return BAD_ADDRESS;
    }
    if guest.length < length {
        return TOO_SMALL;
    }
    if write(guest.buffer, whole) {
        0
    } else {
        BAD_ADDRESS
    }
}

/// What NtSetInformationToken is to be given for the guest's `bytes`, with the length to say:
/// the same structure with 64-bit pointers. SIDs and ACLs stay where the guest has them. None
/// if the class has no pointers or the guest's length is less than its structure, which the
/// kernel then refuses in its own words.
pub(crate) fn widen_set(class: u32, bytes: [u8; 8], length: u32) -> Option<([u64; 2], u32)> {
    let at = |from: usize| word(&bytes, from).map(u64::from);
    match class {
        4..=6 if length >= 4 => Some(([at(0)?, 0], 8)),
        25 if length >= 8 => Some(([at(0)?, at(4)?], 16)),
        _ => None,
    }
}

/// The most groups the kernel takes, and what it says to more (STATUS_INVALID_PARAMETER).
const MOST_GROUPS: u32 = 0x1000;
const BAD_PARAMETER: i32 = 0xC000_000D_u32 as i32;
/// Where the entries of a TOKEN_GROUPS start, for the kernel and the guest.
const LIST64: usize = 8;
const LIST32: u32 = 4;

/// The bytes that a TOKEN_GROUPS with the guest's `count` entries takes for the kernel.
pub(crate) fn wide_groups_length(count: u32) -> Result<usize, i32> {
    match usize::try_from(count) {
        Ok(n) if count <= MOST_GROUPS => Ok(LIST64 + n * ENTRY64),
        _ => Err(BAD_PARAMETER),
    }
}

/// Makes `block`, as long as `wide_groups_length` says, the kernel's TOKEN_GROUPS for the one of
/// the guest at `guest`. SIDs stay where the guest has them. `read` copies from the guest and
/// says whether it could.
pub(crate) fn widen_groups(
    guest: u32,
    count: u32,
    block: &mut [u8],
    read: impl FnOnce(u32, &mut [u8]) -> bool,
) -> i32 {
    let Some((head, list)) = block.split_at_mut_checked(LIST64) else {
        return MALFORMED;
    };
    head.fill(0);
    head[..4].copy_from_slice(&count.to_le_bytes());
    // The guest's entries go into the second half. Each one moves down before the next is read.
    let half = list.len() / 2;
    let Some(from) = guest.checked_add(LIST32) else {
        return BAD_ADDRESS;
    };
    if half != 0 && !read(from, &mut list[half..]) {
        return BAD_ADDRESS;
    }
    for i in 0..half / ENTRY32 {
        let at = half + i * ENTRY32;
        let (Some(sid), Some(attributes)) = (word(list, at), word(list, at + 4)) else {
            return MALFORMED;
        };
        let wide = [u64::from(sid), u64::from(attributes)];
        for (to, part) in list[i * ENTRY64..].chunks_exact_mut(8).zip(wide) {
            to.copy_from_slice(&part.to_le_bytes());
        }
    }
    0
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::{vec, vec::Vec};

    const WIDE_AT: u64 = 0x7ff6_1234_0000;
    const GUEST: u32 = 0x8010_0001; // above 2 GB and unaligned, as a guest may have it

    fn sid(authorities: u8) -> Vec<u8> {
        let mut s = vec![1, authorities, 0, 0, 0, 0, 0, 5];
        (0..authorities).for_each(|i| s.extend(u32::from(i + authorities * 16).to_le_bytes()));
        s
    }

    /// Entries at `at`, their SIDs after them.
    fn wide_list(out: &mut Vec<u8>, entries: &[(u8, u32)]) {
        let mut next = out.len() + entries.len() * ENTRY64;
        let mut sids = Vec::new();
        for &(authorities, attributes) in entries {
            out.extend((WIDE_AT + next as u64).to_le_bytes());
            out.extend(attributes.to_le_bytes());
            out.extend([0xEE; 4]); // padding, which must not reach the guest
            sids.extend(sid(authorities));
            next += sid(authorities).len();
        }
        out.extend(sids);
    }

    fn groups(entries: &[(u8, u32)]) -> Vec<u8> {
        let mut w = (entries.len() as u32).to_le_bytes().to_vec();
        w.extend([0xEE; 4]);
        wide_list(&mut w, entries);
        w
    }

    fn convert(class: u32, wide: &[u8]) -> Vec<u8> {
        let mut out = vec![0xCC; wide.len()];
        let n = narrow(class, wide, WIDE_AT, &mut out, GUEST).unwrap();
        assert!(out[n..].iter().all(|&b| b == 0xCC));
        out.truncate(n);
        out
    }

    fn sid_at(out: &[u8], field: usize) -> (usize, Vec<u8>) {
        let at = (word(out, field).unwrap() - GUEST) as usize;
        (at, out[at..at + 8 + 4 * usize::from(out[at + 1])].to_vec())
    }

    #[test]
    fn groups_are_laid_out_as_on_windows_11() {
        let out = convert(2, &groups(&[(5, 7), (1, 0xC000_0007), (2, 0x60)]));
        assert_eq!(out.len(), 4 + 3 * 8 + 28 + 12 + 16);
        assert_eq!(word(&out, 0), Some(3));
        assert_eq!(sid_at(&out, 4), (28, sid(5)));
        assert_eq!(sid_at(&out, 12), (56, sid(1)));
        assert_eq!(sid_at(&out, 20), (68, sid(2)));
        assert_eq!(
            [word(&out, 8), word(&out, 16), word(&out, 24)],
            [Some(7), Some(0xC000_0007), Some(0x60)]
        );
    }

    #[test]
    fn an_empty_list_is_its_count() {
        assert_eq!(convert(11, &groups(&[])), [0; 4]);
        // The kernel may stop after the count.
        assert_eq!(convert(11, &[0; 4]), [0; 4]);
        assert_eq!(convert(11, &[0; 8]), [0; 4]);
    }

    #[test]
    fn one_sid_classes() {
        let mut w = Vec::new();
        wide_list(&mut w, &[(5, 0)]);
        let out = convert(1, &w);
        assert_eq!(
            (out.len(), sid_at(&out, 0), word(&out, 4)),
            (36, (8, sid(5)), Some(0))
        );
        let mut w = Vec::new();
        wide_list(&mut w, &[(1, 0x60)]);
        let out = convert(25, &w);
        assert_eq!(
            (out.len(), sid_at(&out, 0), word(&out, 4)),
            (20, (8, sid(1)), Some(0x60))
        );
        let mut w = (WIDE_AT + 8).to_le_bytes().to_vec();
        w.extend(sid(5));
        let out = convert(4, &w);
        assert_eq!((out.len(), sid_at(&out, 0)), (32, (4, sid(5))));
    }

    #[test]
    fn a_default_dacl_or_none() {
        let mut w = (WIDE_AT + 8).to_le_bytes().to_vec();
        let acl = [2, 0, 12, 0, 0, 0, 0, 0, 9, 9, 9, 9];
        w.extend(acl);
        let out = convert(6, &w);
        assert_eq!(word(&out, 0), Some(GUEST + 4));
        assert_eq!(out[4..], acl);
        assert_eq!(convert(6, &[0; 8]), [0; 4]);
    }

    #[test]
    fn groups_and_privileges() {
        let (user, limit) = ([(5u8, 0u32), (2, 7)], [(2u8, 7u32)]);
        let mut w = vec![0u8; 56];
        let sids = w.len() as u64;
        wide_list(&mut w, &user);
        let limits = w.len() as u64;
        wide_list(&mut w, &limit);
        let privileges = w.len() as u64;
        w.extend([5u8; 24]);
        for (at, value) in [
            (0, 2u32),
            (4, (limits - sids) as u32),
            (16, 1),
            (20, 32),
            (32, 2),
            (36, 24),
        ] {
            w[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        for (at, value) in [
            (8, WIDE_AT + sids),
            (24, WIDE_AT + limits),
            (40, WIDE_AT + privileges),
            (48, 0x1122),
        ] {
            w[at..at + 8].copy_from_slice(&value.to_le_bytes());
        }
        let out = convert(13, &w);
        assert_eq!(out.len(), 44 + (16 + 28 + 16) + (8 + 16) + 24);
        let fields: Vec<u32> = (0..11).map(|i| word(&out, i * 4).unwrap()).collect();
        assert_eq!(
            fields,
            [
                2,
                60,
                GUEST + 44,
                1,
                24,
                GUEST + 104,
                2,
                24,
                GUEST + 128,
                0x1122,
                0
            ]
        );
        assert_eq!(sid_at(&out, 44), (60, sid(5)));
        assert_eq!(sid_at(&out, 104), (112, sid(2)));
        assert_eq!(out[128..], [5; 24]);
        // Without a list there are no entries and no length, whatever the count says.
        w[24..32].fill(0);
        let out = convert(13, &w);
        assert_eq!(
            [word(&out, 12), word(&out, 16), word(&out, 20)],
            [Some(0); 3]
        );
        assert_eq!(word(&out, 32), Some(GUEST + 104));
    }

    #[test]
    fn an_answer_that_points_outside_itself_is_refused() {
        let good = groups(&[(1, 7)]);
        let mut out = vec![0; good.len()];
        let mut try_it = |w: &[u8]| narrow(2, w, WIDE_AT, &mut out, GUEST);
        assert!(try_it(&good).is_some());
        for cut in 0..good.len() {
            assert_eq!(try_it(&good[..cut]), None, "cut to {cut}");
        }
        for address in [0, WIDE_AT - 1, WIDE_AT + good.len() as u64, u64::MAX] {
            let mut w = good.clone();
            w[8..16].copy_from_slice(&address.to_le_bytes());
            assert_eq!(try_it(&w), None);
        }
        let mut w = good;
        w[..4].fill(0xFF);
        assert_eq!(try_it(&w), None);
    }

    #[test]
    fn the_guest_gets_a_whole_answer_or_the_length() {
        let wide = groups(&[(2, 7)]);
        let ask = |class, length, length_at, bad: u32| {
            let mut writes = Vec::new();
            let guest = Guest {
                class,
                buffer: GUEST,
                length,
                length_at,
            };
            let status = answer(
                &guest,
                &wide,
                WIDE_AT,
                &mut vec![0; wide.len()],
                |to, bytes| {
                    writes.push((to, bytes.len()));
                    to != bad
                },
            );
            (status, writes)
        };
        assert_eq!(ask(2, 28, 64, 1), (0, vec![(64, 4), (GUEST, 28)]));
        assert_eq!(ask(2, 27, 64, 1), (TOO_SMALL, vec![(64, 4)]));
        assert_eq!(
            ask(2, 28, 64, GUEST),
            (BAD_ADDRESS, vec![(64, 4), (GUEST, 28)])
        );
        assert_eq!(ask(2, 28, 0, 0), (BAD_ADDRESS, vec![(0, 4)]));
        let one = {
            let mut w = Vec::new();
            wide_list(&mut w, &[(1, 0)]);
            w
        };
        let guest = Guest {
            class: 1,
            buffer: GUEST,
            length: 20,
            length_at: 0,
        };
        assert_eq!(
            answer(&guest, &one, WIDE_AT, &mut vec![0; one.len()], |to, _| to
                == GUEST),
            0
        );
    }

    #[test]
    fn what_is_set_gets_64_bit_pointers() {
        let guest = [0x10, 0, 0, 0x80, 0x20, 0, 0, 0];
        for class in 4..=6 {
            assert_eq!(widen_set(class, guest, 4), Some(([0x8000_0010, 0], 8)));
            assert_eq!(widen_set(class, guest, 3), None);
        }
        assert_eq!(widen_set(25, guest, 20), Some(([0x8000_0010, 0x20], 16)));
        assert_eq!(widen_set(25, guest, 7), None);
        assert_eq!(widen_set(12, guest, 4), None);
    }

    #[test]
    fn a_list_from_the_guest_gets_the_kernels_entries() {
        for count in [0u32, 1, 2, 7] {
            let guest: Vec<u8> = (0..count)
                .flat_map(|i| [0x8000_1000 + i, 0x10 + i])
                .flat_map(u32::to_le_bytes)
                .collect();
            let mut block = vec![0xCC; wide_groups_length(count).unwrap()];
            let st = widen_groups(0x5000, count, &mut block, |from, to| {
                assert_eq!(from, 0x5004);
                to.copy_from_slice(&guest);
                true
            });
            assert_eq!(st, 0);
            let wanted: Vec<u8> = [u64::from(count)]
                .into_iter()
                .chain((0..u64::from(count)).flat_map(|i| [0x8000_1000 + i, 0x10 + i]))
                .flat_map(u64::to_le_bytes)
                .collect();
            assert_eq!(block, wanted);
        }
    }

    #[test]
    fn a_list_that_cannot_be_read_or_is_too_long_is_refused() {
        assert_eq!(wide_groups_length(0x1000), Ok(8 + 0x1000 * 16));
        assert_eq!(wide_groups_length(0x1001), Err(BAD_PARAMETER));
        assert_eq!(wide_groups_length(u32::MAX), Err(BAD_PARAMETER));
        let mut block = vec![0; wide_groups_length(2).unwrap()];
        assert_eq!(
            widen_groups(0x5000, 2, &mut block, |_, _| false),
            BAD_ADDRESS
        );
        assert_eq!(
            widen_groups(u32::MAX, 2, &mut block, |_, _| true),
            BAD_ADDRESS
        );
    }
}
