//! [`below`] turns the name that an archive gives a file into a path relative to the folder the user
//! chose, or refuses it. It's shared by zipfldr, cabview, extrac32, cabinet's Extract, rapps and setup16.
//!
//! Compared with Windows 11 (Explorer with zip files and cabinets, `expand -F:*`):
//! - `..` and a drive are refused, as there. Explorer leaves the file out, `expand` refuses the cabinet.
//! - A separator at the start is dropped, as `expand` does; Explorer leaves such a file out.
//! - `:` becomes `_`, as Explorer does with zip files.
//! - Characters that no file name can have are refused.
//! - Names of devices, such as `NUL` and `com1.txt`, are refused: here they open the device in every folder.
//!   `expand` makes files of them, and Explorer leaves some of them out.
//! - `.` and empty parts are dropped. Windows refuses `./name`, which ordinary Unix tools write.
#![forbid(unsafe_code)]

const BACKSLASH: u16 = b'\\' as u16;
const SLASH: u16 = b'/' as u16;
const COLON: u16 = b':' as u16;
const DOT: u16 = b'.' as u16;
const SPACE: u16 = b' ' as u16;
const UNDERSCORE: u16 = b'_' as u16;

fn is_separator(c: u16) -> bool {
    c == BACKSLASH || c == SLASH
}

fn is_letter(c: u16) -> bool {
    u8::try_from(c).is_ok_and(|c| c.is_ascii_alphabetic())
}

/// Control characters and the ones that Windows keeps out of file names, except `:` and the separators.
fn is_refused(c: u16) -> bool {
    c < SPACE || u8::try_from(c).is_ok_and(|c| b"<>\"|?*".contains(&c))
}

/// The names that `RtlIsDosDeviceName_U` takes for a device, whatever the extension.
fn is_device(part: &[u16]) -> bool {
    let stem = part
        .split(|&c| c == DOT || c == COLON)
        .next()
        .unwrap_or(part);
    let end = stem
        .iter()
        .rposition(|&c| c != SPACE)
        .map_or(0, |last| last + 1);
    let is = |name: &[u8]| {
        stem.len() >= name.len()
            && name
                .iter()
                .zip(stem)
                .all(|(&n, &c)| u8::try_from(c).is_ok_and(|c| c.eq_ignore_ascii_case(&n)))
    };
    match end {
        3 => is(b"CON") || is(b"PRN") || is(b"AUX") || is(b"NUL"),
        4 => {
            (is(b"COM") || is(b"LPT"))
                && stem
                    .get(3)
                    .is_some_and(|c| (u16::from(b'1')..=u16::from(b'9')).contains(c))
        }
        _ => false,
    }
}

/// Writes the relative path for `name` to `out`, with a NUL at its end and `\` between its parts, and returns its
/// length without the NUL. A separator at the end, which zip files use for folders, is kept.
///
/// `None` means that the file must not be unpacked: the name leads out of the folder, holds characters that a
/// file name can't have, names a device or nothing, or doesn't fit into `out`.
pub fn below(name: &[u16], out: &mut [u16]) -> Option<usize> {
    if let [letter, COLON, ..] = *name {
        if is_letter(letter) {
            return None;
        }
    }
    let mut length = 0;
    let mut push = |c: u16| -> Option<()> {
        *out.get_mut(length)? = c;
        length += 1;
        Some(())
    };
    let mut parts = 0;
    for part in name.split(|&c| is_separator(c)) {
        let end = part
            .iter()
            .rposition(|&c| c != SPACE)
            .map_or(0, |last| last + 1);
        let trimmed = part.get(..end)?;
        if trimmed == [DOT, DOT] || is_device(part) {
            return None;
        }
        if part.is_empty() || trimmed == [DOT] {
            continue;
        }
        if parts > 0 {
            push(BACKSLASH)?;
        }
        parts += 1;
        // Only dots and spaces: Windows drops them from the end of a name, and nothing would be left.
        if part.iter().all(|&c| c == DOT || c == SPACE) {
            push(UNDERSCORE)?;
            continue;
        }
        for &c in part {
            if is_refused(c) {
                return None;
            }
            push(if c == COLON { UNDERSCORE } else { c })?;
        }
    }
    let folder = name.last().is_some_and(|&c| is_separator(c));
    if parts == 0 && !folder {
        return None;
    }
    if parts > 0 && folder {
        push(BACKSLASH)?;
    }
    push(0)?;
    Some(length - 1)
}

#[cfg(test)]
mod tests {
    use super::below;

    fn run(name: &str) -> Option<String> {
        let wide: Vec<u16> = name.encode_utf16().collect();
        let mut out = [0xFFFFu16; 64];
        let length = below(&wide, &mut out)?;
        assert_eq!(out[length], 0);
        Some(String::from_utf16(&out[..length]).unwrap())
    }

    #[test]
    fn ordinary_names_stay() {
        for name in [
            "a.txt",
            "folder\\sub\\a.txt",
            ".profile",
            "a..b",
            "..a",
            "a b.txt",
            "Grüße\\ß.txt",
        ] {
            assert_eq!(run(name).as_deref(), Some(name));
        }
    }

    #[test]
    fn names_that_windows_changes() {
        for (name, path) in [
            ("folder/sub/a.txt", "folder\\sub\\a.txt"),
            ("folder/", "folder\\"),
            ("./a.txt", "a.txt"),
            ("./", ""),
            ("folder//a.txt", "folder\\a.txt"),
            ("/a.txt", "a.txt"),
            ("\\\\server\\share\\a.txt", "server\\share\\a.txt"),
            ("12:30.txt", "12_30.txt"),
            (".../a.txt", "_\\a.txt"),
        ] {
            assert_eq!(run(name).as_deref(), Some(path), "{name}");
        }
    }

    #[test]
    fn names_that_are_refused() {
        for name in [
            "", "..", "../a", "a/../b", "a\\..", ".. /a", "c:a", "C:\\a", "a?", "a\nb", "a\0b",
            "<a>",
        ] {
            assert_eq!(run(name), None, "{name:?}");
        }
    }

    #[test]
    fn names_of_devices_are_refused() {
        for name in [
            "NUL",
            "nul.txt",
            "NUL .txt",
            "NUL.",
            "nul ",
            "Nul. .",
            "a/Con",
            "com1 .log",
            "LPT9",
            "aux.",
            "prn:x",
        ] {
            assert_eq!(run(name), None, "{name:?}");
        }
        for name in [
            "null",
            "com0",
            "com10.txt",
            "a.nul",
            " nul",
            "con_1",
            "comx",
        ] {
            assert_eq!(run(name).as_deref(), Some(name));
        }
    }

    #[test]
    fn a_path_that_does_not_fit_is_refused() {
        let name = [b'a' as u16; 4];
        assert_eq!(below(&name, &mut [0; 4]), None);
        assert_eq!(below(&name, &mut [0; 5]), Some(4));
        assert_eq!(below(&name, &mut []), None);
    }

    /// Every result is a relative path that can't climb: no empty part, no `.` or `..`, no drive.
    #[test]
    fn every_short_name_stays_below() {
        let letters: Vec<u16> = "a. :/\\?".encode_utf16().collect();
        for length in 0..=6u32 {
            for mut n in 0..letters.len().pow(length) {
                let name: Vec<u16> = (0..length)
                    .map(|_| {
                        let c = letters[n % letters.len()];
                        n /= letters.len();
                        c
                    })
                    .collect();
                let mut out = [0u16; 32];
                let Some(end) = below(&name, &mut out) else {
                    continue;
                };
                let path = String::from_utf16(&out[..end]).unwrap();
                assert!(!path.contains([':', '/', '?']), "{path:?}");
                let path = path.strip_suffix('\\').unwrap_or(&path);
                if path.is_empty() {
                    continue;
                }
                for part in path.split('\\') {
                    assert!(
                        !part.trim_end_matches([' ', '.']).is_empty(),
                        "{name:?} -> {path:?}"
                    );
                }
            }
        }
    }
}
