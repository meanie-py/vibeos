//! Owned results of the object type name inspection. No input borrow is
//! needed during directory lookup or allocation.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    File,
    WaitablePort,
    Other,
}

pub(crate) struct Name {
    pub kind: Kind,
    pub fallback_key: u32,
}

pub(crate) fn inspect(units: &[u16], separator: u16) -> Option<Name> {
    if units.contains(&separator) {
        return None;
    }
    let (&first, rest) = units.split_first()?;
    let matches = |ascii: &[u8]| {
        units
            .iter()
            .copied()
            .eq(ascii.iter().copied().map(u16::from))
    };
    let kind = if matches(b"File") {
        Kind::File
    } else if matches(b"WaitablePort") {
        Kind::WaitablePort
    } else {
        Kind::Other
    };
    // Conversion failure uses the first two UTF-16 units as a tag. A
    // one-unit name need not have a readable terminator or ULONG alignment.
    let fallback_key = u32::from(first) | (u32::from(rest.first().copied().unwrap_or(0)) << 16);
    Some(Name { kind, fallback_key })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_counted_names() {
        for (name, kind) in [
            ("File", Kind::File),
            ("WaitablePort", Kind::WaitablePort),
            ("file", Kind::Other),
            ("File\0", Kind::Other),
            ("WaitablePor", Kind::Other),
        ] {
            let mut buf = [0; 16];
            let len = name.len();
            for (out, unit) in buf.iter_mut().zip(name.encode_utf16()) {
                *out = unit;
            }
            let units = &buf[..len];
            assert_eq!(inspect(units, 92).unwrap().kind, kind);
        }
        assert!(inspect(&[65, 0, 92], 92).is_none());
        assert!(inspect(&[], 92).is_none());
    }

    #[test]
    fn failed_conversion_uses_only_counted_units() {
        assert_eq!(inspect(&[0xd800], 92).unwrap().fallback_key, 0xd800);
        assert_eq!(inspect(&[65, 66, 67], 92).unwrap().fallback_key, 0x00420041);
    }
}
