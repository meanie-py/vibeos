//! Counted object paths and DOS symbolic-link names. Return only indices and copied units so
//! the shared borrow always ends before the next Object Manager call.
use core::ops::Range;

const SEP: u16 = b'\\' as u16;
pub(crate) const DOS_PREFIX: [u16; 4] = [SEP, b'?' as u16, b'?' as u16, SEP];

pub(crate) fn drive_letter(name: &[u16]) -> Option<u16> {
    match name {
        &[letter, colon] if colon == b':' as u16 => Some(letter),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Component {
    pub units: Range<usize>,
    pub enter_dos_directory: bool,
}

/// Consume one optional separator and one nonempty component. Leave the next
/// separator for the next call. A DOS prefix is special only at target start.
pub(crate) fn component(target: &[u16], offset: usize, allow_dos: bool) -> Option<Component> {
    let enter_dos_directory = offset == 0 && allow_dos && target.starts_with(&DOS_PREFIX);
    let mut start = if enter_dos_directory {
        DOS_PREFIX.len()
    } else {
        offset
    };
    if target.get(start) == Some(&SEP) {
        start += 1;
    }
    let rest = target.get(start..)?;
    let len = rest.iter().position(|&c| c == SEP).unwrap_or(rest.len());
    (len != 0).then_some(Component {
        units: start..start + len,
        enter_dos_directory,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Start {
    Empty,
    Relative,
    Absolute,
    DosRoot,
    DosPrefix,
}

impl Start {
    pub(crate) fn absolute(self) -> bool {
        matches!(self, Self::Absolute | Self::DosRoot | Self::DosPrefix)
    }
}

/// Classify the counted path independently of the device-map alignment policy.
pub(crate) fn start(path: &[u16]) -> Start {
    match path.first() {
        None => Start::Empty,
        Some(&SEP) if path == &DOS_PREFIX[..3] => Start::DosRoot,
        Some(&SEP) if path.starts_with(&DOS_PREFIX) => Start::DosPrefix,
        Some(&SEP) => Start::Absolute,
        Some(_) => Start::Relative,
    }
}

/// Layout in UTF-16 units. Reparse-to-object keeps the resolved prefix.
/// A normal reparse replaces it with the symbolic link's full target.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Splice {
    pub prefix: usize,
    pub insert: usize,
    pub total: usize,
}

/// The caller has verified that a nonempty suffix starts with a separator.
/// Keep that separator and drop at most one from the end of the target.
pub(crate) fn splice(prefix: usize, target: &[u16], suffix: usize) -> Option<Splice> {
    let overlap = suffix != 0 && target.last() == Some(&SEP);
    let insert = target.len() - usize::from(overlap);
    let total = prefix.checked_add(insert)?.checked_add(suffix)?;
    // Same byte limit as ObpParseSymbolicLink, with room for a final WCHAR.
    (total <= 0xfff0 / 2).then_some(Splice {
        prefix,
        insert,
        total,
    })
}
