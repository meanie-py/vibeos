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

#[cfg(test)]
mod tests {
    use super::*;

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
