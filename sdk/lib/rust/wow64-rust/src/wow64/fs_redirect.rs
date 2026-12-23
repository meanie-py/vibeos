//! Which system32 paths WoW64 leaves alone. Everything else under system32 goes to syswow64.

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

/// Whether `rest`, the part of a path after `\system32\`, is one of the shared folders or
/// inside one.
#[inline]
pub(crate) fn shared_with_64_bit(rest: &[u16]) -> bool {
    SHARED.iter().any(|folder| {
        rest.len() >= folder.len()
            && rest
                .iter()
                .zip(folder.iter())
                .all(|(&c, &f)| u8::try_from(c).is_ok_and(|c| c.eq_ignore_ascii_case(&f)))
            && matches!(rest.get(folder.len()).copied(), None | Some(0x5c))
    })
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::shared_with_64_bit;
    use std::vec::Vec;

    fn shared(rest: &str) -> bool {
        shared_with_64_bit(&rest.encode_utf16().collect::<Vec<_>>())
    }

    #[test]
    fn only_the_shared_folders_stay_in_system32() {
        for rest in ["drivers\\etc\\hosts", "Drivers\\ETC", "spool\\prtprocs\\x64\\winprint.dll", "CatRoot2\\x"] {
            assert!(shared(rest), "{rest}");
        }
        // drivers itself is redirected, and a longer name is another folder.
        for rest in ["", "drivers\\afd.sys", "drivers\\etcetera\\x", "spoolss.dll", "catroot3\\x", "wbem\\wmiutils.dll"] {
            assert!(!shared(rest), "{rest}");
        }
    }
}
