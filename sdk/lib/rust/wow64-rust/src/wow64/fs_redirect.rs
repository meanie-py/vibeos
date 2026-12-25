//! Which files a 32-bit program's paths name. As measured on Windows 11 (the `xstart` payload),
//! only `\??\` followed by the Windows folder counts, and below that:
//! - `system32` is syswow64, but for the folders in `SHARED`, unless the thread turned this off;
//! - `regedit.exe` is syswow64's, unless the thread turned this off;
//! - `sysnative` is system32, always.
//!
//! A name relative to a folder handle counts as the whole path. Every other spelling of a path
//! (`\DosDevices\`, `\SystemRoot`, `\??\GLOBALROOT`) is left alone.

/// The system32 folders both kinds of process share, as Windows exempts them: there is one
/// hosts file, one spooler and one catalog store, and syswow64 has no copy of any of them.
const SHARED: [&[u8]; 6] = [
    b"catroot",
    b"catroot2",
    b"driverstore",
    b"drivers\\etc",
    b"logfiles",
    b"spool",
];

pub(crate) const BACKSLASH: u16 = b'\\' as u16;

/// `path` after the folder `folder` and a backslash; empty for the folder itself.
pub(crate) fn below<'a>(
    path: &'a [u16],
    folder: impl ExactSizeIterator<Item = u16>,
) -> Option<&'a [u16]> {
    let lower = |c: u16| u8::try_from(c).map_or(c, |c| c.to_ascii_lowercase().into());
    let len = folder.len();
    if path.len() < len || !path.iter().zip(folder).all(|(&a, b)| lower(a) == lower(b)) {
        return None;
    }
    match &path[len..] {
        [] => Some(&[]),
        [BACKSLASH, rest @ ..] => Some(rest),
        _ => None,
    }
}

fn below_ascii<'a>(path: &'a [u16], folder: &[u8]) -> Option<&'a [u16]> {
    below(path, folder.iter().map(|&c| c.into()))
}

/// Where `path`, relative to the Windows folder, really is: a folder there, and the path in it.
pub(crate) fn target(path: &[u16], enabled: bool) -> Option<(&'static [u8], &[u16])> {
    if let Some(rest) = below_ascii(path, b"sysnative") {
        return Some((b"system32", rest));
    }
    if !enabled {
        return None;
    }
    if let Some(rest) = below_ascii(path, b"system32") {
        let shared = SHARED
            .iter()
            .any(|folder| below_ascii(rest, folder).is_some());
        return (!shared).then_some((b"syswow64", rest));
    }
    let regedit = below_ascii(path, b"regedit.exe")?;
    regedit
        .is_empty()
        .then_some((b"syswow64\\regedit.exe", regedit))
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::{below_ascii, target};
    use std::string::String;
    use std::vec::Vec;

    fn found(path: &str, enabled: bool) -> Option<String> {
        let path: Vec<u16> = path.encode_utf16().collect();
        target(&path, enabled).map(|(place, rest)| {
            let mut s = String::from_utf8(place.to_vec()).unwrap();
            if !rest.is_empty() {
                s.push('\\');
                s += &String::from_utf16(rest).unwrap();
            }
            s
        })
    }

    #[test]
    fn paths_below_the_windows_folder() {
        for (path, on, off) in [
            (
                "system32\\kernel32.dll",
                Some("syswow64\\kernel32.dll"),
                None,
            ),
            (
                "SysTem32\\KERNEL32.dll",
                Some("syswow64\\KERNEL32.dll"),
                None,
            ),
            ("system32", Some("syswow64"), None),
            ("system32\\", Some("syswow64"), None),
            ("system32\\drivers", Some("syswow64\\drivers"), None),
            (
                "sysnative\\kernel32.dll",
                Some("system32\\kernel32.dll"),
                Some("system32\\kernel32.dll"),
            ),
            ("SysNative", Some("system32"), Some("system32")),
            (
                "sysnative\\drivers\\etc\\hosts",
                Some("system32\\drivers\\etc\\hosts"),
                Some("system32\\drivers\\etc\\hosts"),
            ),
            ("regedit.exe", Some("syswow64\\regedit.exe"), None),
            ("syswow64\\kernel32.dll", None, None),
            ("sysnativex", None, None),
            ("system32x", None, None),
            ("explorer.exe", None, None),
            ("fonts\\system32\\x", None, None),
            ("", None, None),
        ] {
            assert_eq!(found(path, true).as_deref(), on, "{path}");
            assert_eq!(
                found(path, false).as_deref(),
                off,
                "{path}, redirection off"
            );
        }
    }

    #[test]
    fn only_the_shared_folders_stay_in_system32() {
        for rest in [
            "drivers\\etc\\hosts",
            "Drivers\\ETC",
            "spool\\prtprocs\\x64\\winprint.dll",
            "CatRoot2\\x",
        ] {
            assert_eq!(
                found(&std::format!("system32\\{rest}"), true),
                None,
                "{rest}"
            );
        }
        // drivers itself is redirected, and a longer name is another folder.
        for rest in [
            "drivers\\afd.sys",
            "drivers\\etcetera\\x",
            "spoolss.dll",
            "catroot3\\x",
            "wbem\\wmiutils.dll",
        ] {
            assert_eq!(
                found(&std::format!("system32\\{rest}"), true),
                Some(std::format!("syswow64\\{rest}"))
            );
        }
    }

    #[test]
    fn a_folder_ends_at_a_backslash() {
        let path: Vec<u16> = "ab\\c".encode_utf16().collect();
        assert_eq!(below_ascii(&path, b"AB"), Some(&path[3..]));
        assert_eq!(below_ascii(&path, b"a"), None);
        assert_eq!(below_ascii(&path[..1], b"ab"), None);
    }
}
