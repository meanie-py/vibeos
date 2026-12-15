//! Counted DOS symbolic-link names. Return only indices and copied units so
//! the shared borrow always ends before the next Object Manager call.
use core::ops::Range;

const SEP: u16 = b'\\' as u16;
const DOS_PREFIX: [u16; 4] = [SEP, b'?' as u16, b'?' as u16, SEP];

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
