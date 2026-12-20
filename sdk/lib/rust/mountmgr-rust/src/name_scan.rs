//! Pure predicates over counted UTF-16. Keep the DDK and mount-manager
//! policies separate. The latter also recognizes an unassigned letter.
const DOS_PREFIX: &[u8; 12] = b"\\DosDevices\\";

pub(crate) fn drive_letter(units: &[u16]) -> Option<u16> {
    let [prefix @ .., letter, 0x3a] = units else {
        return None;
    };
    if !prefix
        .iter()
        .copied()
        .eq(DOS_PREFIX.iter().copied().map(u16::from))
    {
        return None;
    }
    (0x41..=0x5a).contains(letter).then_some(*letter)
}

/// IsDriveLetter uses the native case-insensitive comparison for the
/// prefix. Check the suffix separately before that call.
pub(crate) fn suggested_suffix(units: &[u16]) -> Option<u16> {
    match units {
        [prefix @ .., letter @ (0x41..=0x5a | 0xffff), 0x3a]
            if prefix.len() == DOS_PREFIX.len() =>
        {
            Some(*letter)
        }
        _ => None,
    }
}

/// Mountmgr.h tests the punctuation only, including either namespace
/// prefix and an optional final slash. GUID payloads are opaque here.
pub(crate) fn volume_name(units: &[u16]) -> bool {
    let base = match units {
        [base @ .., 0x5c] if base.len() == 48 => base,
        _ if units.len() == 48 => units,
        _ => return false,
    };
    base[0] == 0x5c
        && matches!(base[1], 0x3f | 0x5c)
        && base[2..11]
            .iter()
            .copied()
            .eq(b"?\\Volume{".iter().copied().map(u16::from))
        && [19, 24, 29, 34].iter().all(|&i| base[i] == 0x2d)
        && base[47] == 0x7d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letter_and_suggested_marker_have_different_policies() {
        let mut name = *b"\\DosDevices\\Z:";
        let mut units = name.map(u16::from);
        // The ordinary host run checks all 65,536 units. Miri exercises
        // both policy boundaries without interpreting the full sweep.
        #[cfg(miri)]
        let letters = [0u16, 0x40, 0x41, 0x5a, 0x5b, 0xfffe, 0xffff];
        #[cfg(not(miri))]
        let letters = 0..=u16::MAX;
        for letter in letters {
            units[12] = letter;
            let ordinary = (0x41..=0x5a).contains(&letter);
            assert_eq!(drive_letter(&units), ordinary.then_some(letter));
            assert_eq!(
                suggested_suffix(&units),
                (ordinary || letter == 0xffff).then_some(letter)
            );
        }
        name[1] = b'd';
        let mut units = name.map(u16::from);
        assert_eq!(drive_letter(&units), None);
        assert_eq!(suggested_suffix(&units), Some(0x5a));
        units[13] = 0;
        assert_eq!(suggested_suffix(&units), None);
        for n in 0..14 {
            assert_eq!(drive_letter(&units[..n]), None);
            assert_eq!(suggested_suffix(&units[..n]), None);
        }
    }

    #[test]
    fn volume_shape_checks_only_the_native_separators() {
        let mut text = (*b"\\??\\Volume{12345678-1234-1234-1234-123456789012}\\").map(u16::from);
        for n in 0..48 {
            assert!(!volume_name(&text[..n]));
        }
        assert!(volume_name(&text[..48]));
        assert!(volume_name(&text));
        text[1] = 0x5c;
        text[12] = 0xd800;
        assert!(volume_name(&text));
        for i in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 19, 24, 29, 34, 47, 48] {
            let mut bad = text;
            bad[i] = 0;
            assert!(!volume_name(&bad));
        }
    }
}
