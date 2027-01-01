//! Path handling without the system: a `Path` always ends in a zero.

use crate::{Path, MAX_CHARS};

/// Length of the text in `path`, up to its first zero or its end.
pub fn len(path: &[u16]) -> usize {
    path.iter().position(|&c| c == 0).unwrap_or(path.len())
}

/// `name` up to its first zero, as a `Path`. None if it is too long.
pub fn terminated(name: &[u16]) -> Option<Path> {
    let name = name.split(|&c| c == 0).next()?;
    let mut path = [0; MAX_CHARS];
    path[..MAX_CHARS - 1]
        .get_mut(..name.len())?
        .copy_from_slice(name);
    Some(path)
}

/// `~xxxxxxx.tmp` (it fits 8.3) in the folder of `target`, seven hex digits from `number`. None
/// without a folder or if it would be too long.
pub fn sibling(target: &Path, number: u32) -> Option<Path> {
    let slash = [u16::from(b'\\'), u16::from(b'/')];
    let folder = target[..len(target)]
        .iter()
        .rposition(|c| slash.contains(c))?
        + 1;
    let mut path = [0; MAX_CHARS];
    path[..folder].copy_from_slice(&target[..folder]);
    let name = path[..MAX_CHARS - 1].get_mut(folder..folder + 12)?;
    for (i, c) in name.iter_mut().enumerate() {
        *c = u16::from(match i {
            0 => b'~',
            1..=7 => b"0123456789abcdef"[(number >> (4 * (i - 1)) & 15) as usize],
            _ => b".tmp"[i - 8],
        });
    }
    Some(path)
}

/// Puts `text` into `out` with `file` in place of the first "%s", and a zero at the end. What
/// doesn't fit is left out.
pub fn insert(text: &[u16], file: &[u16], out: &mut [u16]) {
    let text = &text[..len(text)];
    let at = text
        .windows(2)
        .position(|two| two == [u16::from(b'%'), u16::from(b's')]);
    let (before, after) = at.map_or((text, &[][..]), |at| (&text[..at], &text[at + 2..]));
    let file = if at.is_some() {
        &file[..len(file)]
    } else {
        &[]
    };
    let room = out.len() - 1;
    let all = before.iter().chain(file).chain(after);
    let mut n = 0;
    for (to, from) in out[..room].iter_mut().zip(all) {
        *to = *from;
        n += 1;
    }
    out[n] = 0;
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::String;
    use std::vec::Vec;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    fn text(p: &Path) -> String {
        String::from_utf16_lossy(&p[..len(p)])
    }

    #[test]
    fn a_name_ends_at_its_zero() {
        assert_eq!(
            text(&terminated(&wide("C:\\a.bmp\0rest")).unwrap()),
            "C:\\a.bmp"
        );
        assert_eq!(text(&terminated(&[]).unwrap()), "");
        assert!(terminated(&[65; MAX_CHARS - 1]).is_some());
        assert!(terminated(&[65; MAX_CHARS]).is_none());
    }

    #[test]
    fn the_temporary_file_is_a_sibling() {
        let t = terminated(&wide("C:\\pics\\a long name.jpeg")).unwrap();
        assert_eq!(
            text(&sibling(&t, 0x1234_5678).unwrap()),
            "C:\\pics\\~8765432.tmp"
        );
        let t = terminated(&wide("C:\\a")).unwrap();
        assert_eq!(text(&sibling(&t, 0).unwrap()), "C:\\~0000000.tmp");
        assert!(sibling(&terminated(&wide("a")).unwrap(), 0).is_none());
    }

    #[test]
    fn a_long_folder_leaves_no_room() {
        let folder = |n: usize| {
            let mut v = std::vec![65u16; n - 1];
            v.push(92);
            v.push(66);
            terminated(&v).unwrap()
        };
        assert_eq!(
            len(&sibling(&folder(MAX_CHARS - 13), 0).unwrap()),
            MAX_CHARS - 1
        );
        assert!(sibling(&folder(MAX_CHARS - 12), 0).is_none());
    }

    #[test]
    fn the_file_goes_into_the_text() {
        let insert_into = |text: &str, file: &str, room: usize| {
            let mut out = std::vec![7u16; room];
            insert(&wide(text), &wide(file), &mut out);
            std::string::String::from_utf16(&out[..len(&out)]).unwrap()
        };
        assert_eq!(insert_into("Over %s?\0rest", "C:\\a\0b", 50), "Over C:\\a?");
        assert_eq!(insert_into("No file", "C:\\a", 50), "No file");
        assert_eq!(insert_into("%s%s", "a", 50), "a%s");
        assert_eq!(insert_into("Over %s?", "abcdef", 8), "Over ab");
        assert_eq!(insert_into("", "a", 1), "");
    }
}
