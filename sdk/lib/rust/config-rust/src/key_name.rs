//! Counted registry key paths. Offsets are in code units, not bytes.
use core::ops::Range;

const SEPARATOR: u16 = b'\\' as u16;

pub(crate) fn trimmed_len(text: &[u16]) -> usize {
    text.iter()
        .rposition(|&c| c != SEPARATOR)
        .map_or(0, |i| i + 1)
}

pub(crate) fn components(text: &[u16]) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut at = 0;
    core::iter::from_fn(move || {
        let start = at + text[at..].iter().position(|&c| c != SEPARATOR)?;
        at = start
            + text[start..]
                .iter()
                .take_while(|&&c| c != SEPARATOR)
                .count();
        Some(start..at)
    })
}

pub(crate) fn next_name(text: &[u16]) -> Option<Range<usize>> {
    // CmpGetNextName treats a leading zero as end of input, but it consumes
    // separator-only input and returns an empty component at the end.
    if text.first().copied().unwrap_or(0) == 0 {
        return None;
    }
    Some(components(text).next().unwrap_or(text.len()..text.len()))
}

/// Count a key component plus its leading separator, in bytes.
pub(crate) fn component_bytes(stored: u16, compressed: bool) -> Option<u16> {
    let bytes = if compressed {
        stored.checked_mul(2)?
    } else if stored % 2 == 0 {
        stored
    } else {
        return None;
    };
    bytes.checked_add(2)
}

/// Reserve a suffix of the unfilled prefix, measured in UTF-16 units.
/// The source and cache must expand to exactly the same size.
pub(crate) fn component_slot(
    remaining: usize,
    cached: Option<u16>,
    stored: u16,
    compressed: bool,
) -> Option<Range<usize>> {
    let bytes = component_bytes(stored, compressed)?;
    if cached? != bytes {
        return None;
    }
    Some(remaining.checked_sub(usize::from(bytes) / 2)?..remaining)
}

/// Fill a single slot without assuming that packed hive text is aligned.
/// The leading separator is included in the destination, not the input.
pub(crate) fn fill_component(
    slot: &mut [core::mem::MaybeUninit<u16>],
    bytes: &[u8],
    compressed: bool,
) -> bool {
    let Some((separator, text)) = slot.split_first_mut() else {
        return false;
    };
    if compressed {
        if text.len() != bytes.len() {
            return false;
        }
        for (out, &byte) in text.iter_mut().zip(bytes) {
            out.write(u16::from(byte));
        }
    } else {
        let (units, tail) = bytes.as_chunks::<2>();
        if !tail.is_empty() || text.len() != units.len() {
            return false;
        }
        for (out, &pair) in text.iter_mut().zip(units) {
            out.write(u16::from_le_bytes(pair));
        }
    }
    separator.write(SEPARATOR);
    true
}

#[cfg(kani)]
#[kani::proof]
fn registry_component_extent() {
    let stored: u16 = kani::any();
    let compressed: bool = kani::any();
    let remaining: u16 = kani::any();
    let cached: u16 = kani::any();
    let wide = u32::from(stored) * if compressed { 2 } else { 1 } + 2;
    let slot = component_slot(remaining.into(), Some(cached), stored, compressed);
    assert_eq!(
        slot.is_some(),
        wide % 2 == 0 && wide == u32::from(cached) && wide <= u32::from(remaining) * 2
    );
    if let Some(range) = slot {
        assert_eq!(range.end, usize::from(remaining));
        assert!(range.start < range.end);
        assert_eq!(range.len(), (wide / 2) as usize);
    }
}

// The redirect root and view node are ASCII. Fold only ASCII letters,
// leaving all other UTF-16 units unchanged.
fn eq_ascii(left: &[u16], right: &[u16]) -> bool {
    fn upper(c: u16) -> u16 {
        if (b'a' as u16..=b'z' as u16).contains(&c) {
            c - 0x20
        } else {
            c
        }
    }
    left.iter()
        .copied()
        .map(upper)
        .eq(right.iter().copied().map(upper))
}

/// Only a proper ancestor of the redirect root can cross into the view.
/// The returned suffix borrows the constant root, never the query result.
pub(crate) fn after_parent<'r>(root: &'r [u16], parent: &[u16]) -> Option<&'r [u16]> {
    if root.get(parent.len()) != Some(&SEPARATOR) || !eq_ascii(&root[..parent.len()], parent) {
        return None;
    }
    Some(&root[parent.len() + 1..])
}

// L"CLASSES", no NUL: compared as a component, never handed to an API.
static CLASSES: [u16; 7] = ascii_wide(b"CLASSES");

/// An ASCII byte string as WCHARs, at compile time.
const fn ascii_wide<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = s[i] as u16;
        i += 1;
    }
    out
}

/// Both the explicit view node and the shared COM registration tree
/// bypass redirection. Only a complete first component matches.
pub(crate) fn shared_view_component(text: &[u16], view: &[u16]) -> bool {
    text.split(|&c| c == SEPARATOR)
        .next()
        .is_some_and(|first| eq_ascii(first, view) || eq_ascii(first, &CLASSES))
}

/// Is the first component of `text` exactly `name`?
pub(crate) fn first_component_is(text: &[u16], name: &[u16]) -> bool {
    text.split(|&c| c == SEPARATOR).next().is_some_and(|first| eq_ascii(first, name))
}

/// The part of `parent` below the 32-bit view node (`root` + `view`), with its
/// leading separator; empty for the node itself, `None` for a key outside it.
/// `view` includes its leading separator.
pub(crate) fn below_view<'p>(root: &[u16], view: &[u16], parent: &'p [u16]) -> Option<&'p [u16]> {
    let node = parent.get(..root.len())?;
    let end = root.len() + view.len();
    if !eq_ascii(node, root) || !eq_ascii(parent.get(root.len()..end)?, view) {
        return None;
    }
    let rest = &parent[end..];
    (rest.is_empty() || rest[0] == SEPARATOR).then_some(rest)
}

/// Offset in the original counted name, including any leading separators.
pub(crate) fn redirect_split(
    text: &[u16],
    wanted: &[u16],
    shared: impl FnOnce(&[u16]) -> bool,
) -> Option<usize> {
    let start = text.iter().take_while(|&&c| c == SEPARATOR).count();
    let end = start.checked_add(wanted.len())?;
    if !eq_ascii(text.get(start..end)?, wanted) {
        return None;
    }
    if end != text.len() && shared(text[end..].strip_prefix(&[SEPARATOR])?) {
        return None;
    }
    Some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_packed_and_compressed_components() {
        use core::mem::MaybeUninit;
        let mut slot = [MaybeUninit::uninit(); 3];
        assert!(fill_component(&mut slot, &[0xff, 0], true));
        // SAFETY: a successful fill initializes the entire exact-size slot.
        assert_eq!(
            slot.map(|v| unsafe { v.assume_init() }),
            [SEPARATOR, 0xff, 0]
        );
        let packed = [0, 0x34, 0x12, 0, 0xd8];
        assert!(fill_component(&mut slot, &packed[1..], false));
        // SAFETY: the packed branch initialized all three units.
        assert_eq!(
            slot.map(|v| unsafe { v.assume_init() }),
            [SEPARATOR, 0x1234, 0xd800]
        );
        assert!(!fill_component(&mut slot, &[1, 2, 3], false));
        assert!(!fill_component(&mut [], &[], true));
    }

    #[test]
    fn wow64_shares_classes_and_the_explicit_view_only_at_component_boundaries() {
        let view = ascii_wide(b"WOW6432NODE");
        let wanted = ascii_wide(b"SOFTWARE");
        let split =
            |text: &[u16]| redirect_split(text, &wanted, |name| shared_view_component(name, &view));
        assert_eq!(split(&ascii_wide(br"Software\Classes")), None);
        assert_eq!(split(&ascii_wide(br"\software\CLasSes\CLSID")), None);
        assert_eq!(split(&ascii_wide(br"Software\Wow6432Node\App")), None);
        assert_eq!(split(&ascii_wide(br"Software\Classes2")), Some(8));
        assert_eq!(split(&ascii_wide(br"Software\Class")), Some(8));
        assert_eq!(split(&ascii_wide(br"Software\App\Classes")), Some(8));
        assert_eq!(split(&ascii_wide(br"Software\Wow6432NodeX")), Some(8));
    }

    #[test]
    fn redirect_requires_complete_components_and_preserves_leading_separators() {
        let root = [SEPARATOR, 65, SEPARATOR, 66];
        let wanted = after_parent(&root, &[SEPARATOR, 97]).unwrap();
        assert_eq!(wanted, &[66]);
        assert_eq!(after_parent(&root, &root), None);
        assert_eq!(after_parent(&root, &[SEPARATOR]), None);
        assert_eq!(after_parent(&root, &[SEPARATOR, 0x141]), None);
        assert_eq!(after_parent(&root, &[0; 5]), None);
        let split =
            |text: &[u16]| redirect_split(text, wanted, |s| shared_view_component(s, &[67]));
        assert_eq!(split(&[]), None);
        assert_eq!(split(&[SEPARATOR]), None);
        assert_eq!(split(&[98]), Some(1));
        assert_eq!(split(&[SEPARATOR, SEPARATOR, 98]), Some(3));
        assert_eq!(split(&[SEPARATOR, 66, SEPARATOR, 68]), Some(2));
        assert_eq!(split(&[66, 0]), None);
        assert_eq!(split(&[66, SEPARATOR, 99]), None);
        assert_eq!(split(&[66, SEPARATOR, 67, SEPARATOR, 68]), None);
        assert_eq!(split(&[66, SEPARATOR, 67, 88]), Some(1));
    }

    #[test]
    fn below_view_takes_whole_components_and_keeps_the_separator() {
        let root = ascii_wide(br"\REGISTRY\MACHINE\SOFTWARE");
        let view = ascii_wide(br"\WOW6432NODE");
        let node = ascii_wide(br"\Registry\Machine\Software\Wow6432Node");
        assert_eq!(below_view(&root, &view, &node), Some(&[][..]));
        let child = ascii_wide(br"\REGISTRY\MACHINE\SOFTWARE\WOW6432NODE\Microsoft\X");
        assert_eq!(below_view(&root, &view, &child), Some(&ascii_wide(br"\Microsoft\X")[..]));
        assert_eq!(below_view(&root, &view, &ascii_wide(br"\REGISTRY\MACHINE\SOFTWARE\WOW6432NODEX")), None);
        assert_eq!(below_view(&root, &view, &ascii_wide(br"\REGISTRY\MACHINE\SOFTWARE\Microsoft")), None);
        assert_eq!(below_view(&root, &view, &root), None);
        assert_eq!(below_view(&root, &view, &ascii_wide(br"\REGISTRY\MACHINE\SYSTEM")), None);
        assert!(first_component_is(&ascii_wide(br"wow6432node\X"), &view[1..]));
        assert!(!first_component_is(&ascii_wide(br"wow6432nodeX"), &view[1..]));
    }

    #[test]
    fn name_allocation_and_backward_fill_agree() {
        // Cached "ABC" followed by two non-Latin code units. A hive
        // may store the parent as six bytes despite cache compression.
        let parent = component_bytes(3, true);
        let child = component_bytes(4, false);
        let allocation = parent.unwrap().checked_add(child.unwrap()).unwrap();
        assert_eq!(allocation, 14);
        let last = component_slot(usize::from(allocation) / 2, child, 4, false).unwrap();
        assert_eq!(last, 4..7);
        assert_eq!(component_slot(last.start, parent, 6, false), Some(0..4));
        assert_eq!(component_slot(last.start, parent, 3, true), Some(0..4));
        assert_eq!(component_slot(1, Some(2), 0, true), Some(0..1));
    }

    #[test]
    fn name_allocation_refuses_malformed_or_oversized_components() {
        assert_eq!(component_bytes(3, false), None);
        assert_eq!(component_bytes(32766, true), Some(65534));
        assert_eq!(component_bytes(32767, true), None);
        assert_eq!(component_bytes(32768, true), None);
        assert_eq!(component_bytes(65534, false), None);
        assert_eq!(component_slot(2, Some(6), 4, false), None);
        assert_eq!(component_slot(3, Some(6), 1, true), None);
        assert_eq!(component_slot(3, None, 2, true), None);
    }

    #[test]
    fn next_name_and_hash_ranges() {
        assert_eq!(next_name(&[]), None);
        assert_eq!(next_name(&[0, 1]), None);
        assert_eq!(next_name(&[SEPARATOR, SEPARATOR]), Some(2..2));
        assert_eq!(trimmed_len(&[SEPARATOR, SEPARATOR]), 0);
        let text = [SEPARATOR, 1, 0, SEPARATOR, SEPARATOR, 0xd800, SEPARATOR];
        assert_eq!(trimmed_len(&text), 6);
        assert_eq!(next_name(&text), Some(1..3));
        assert!(components(&text).eq([1..3, 5..6]));
        assert_eq!(next_name(&text[3..]), Some(2..3));
    }

    #[test]
    fn cached_cursor_matches_removing_each_key_and_its_separators() {
        for pattern in 0u16..1024 {
            let text: [u16; 10] = core::array::from_fn(|i| {
                if pattern & (1 << i) == 0 {
                    SEPARATOR
                } else {
                    1
                }
            });
            let mut cursor = 0;
            for (i, part) in components(&text).enumerate() {
                while text.get(cursor) == Some(&SEPARATOR) {
                    cursor += 1;
                }
                assert_eq!(part.start, cursor);
                while text.get(cursor) == Some(&1) {
                    cursor += 1;
                }
                assert_eq!(part.end, cursor);
                while text.get(cursor) == Some(&SEPARATOR) {
                    cursor += 1;
                }
                let next = components(&text).nth(i + 1);
                assert_eq!(next.map_or(text.len(), |r| r.start), cursor);
            }
        }
    }

    #[test]
    fn counts_past_the_cache_depth() {
        let mut text = [SEPARATOR; 66];
        for c in text.iter_mut().step_by(2) {
            *c = 42;
        }
        assert_eq!(components(&text).count(), 33);
        assert_eq!(components(&text).nth(31), Some(62..63));
        assert_eq!(trimmed_len(&text), 65);
    }
}
