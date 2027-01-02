//! The export table of a PE file, read from the file as it lies on disk. Whatever the table says, only
//! bytes of the file are read: a table or a name that isn't wholly in one section's data is left out.

use core::ffi::CStr;

/// Where a section lies when loaded, and its bytes in the file.
#[derive(Clone, Copy)]
pub struct Section {
    pub rva: u32,
    pub size: u32,
    pub offset: u32,
}

#[derive(Debug, PartialEq)]
pub enum Name<'a> {
    Text(&'a CStr),
    Ordinal(u32),
}

pub struct Exports<'a, S> {
    file: &'a [u8],
    sections: S,
    base: u32,
    functions: &'a [u8],
    names: &'a [u8],
    ordinals: &'a [u8],
}

fn word(table: &[u8], index: usize) -> Option<u16> {
    let at = index.checked_mul(2)?;
    let bytes = table.get(at..)?.first_chunk()?;
    Some(u16::from_le_bytes(*bytes))
}

/// The entries are 32 bits wide in 64-bit files too.
fn dword(table: &[u8], index: usize) -> Option<u32> {
    let at = index.checked_mul(4)?;
    let bytes = table.get(at..)?.first_chunk()?;
    Some(u32::from_le_bytes(*bytes))
}

/// The file's bytes from `rva` to the end of its section.
fn at<'a>(file: &'a [u8], mut sections: impl Iterator<Item = Section>, rva: u32) -> Option<&'a [u8]> {
    let section = sections.find(|s| rva >= s.rva && rva - s.rva < s.size)?;
    let start = (section.offset as usize).checked_add((rva - section.rva) as usize)?;
    let end = (section.offset as usize).saturating_add(section.size as usize);
    file.get(start..end.min(file.len()))
}

impl<'a, S: Iterator<Item = Section> + Clone> Exports<'a, S> {
    /// `directory` is the offset of the IMAGE_EXPORT_DIRECTORY in the file.
    pub fn new(file: &'a [u8], sections: S, directory: usize) -> Option<Self> {
        let directory = file.get(directory..)?;
        // Base, NumberOfFunctions, NumberOfNames and the three tables, from byte 16 on.
        let field = |index: usize| dword(directory, 4 + index);
        let table = |rva, count: u32, width| {
            if count == 0 {
                return Some(&[][..]);
            }
            at(file, sections.clone(), rva)?.get(..(count as usize).checked_mul(width)?)
        };
        let (functions, names) = (field(1)?, field(2)?);
        Some(Self {
            file,
            base: field(0)?,
            functions: table(field(3)?, functions, 4)?,
            names: table(field(4)?, names, 4)?,
            ordinals: table(field(5)?, names, 2)?,
            sections,
        })
    }

    /// Every export with its name and RVA, then those without a name.
    pub fn for_each(&self, mut found: impl FnMut(Name<'a>, u32)) {
        // An ordinal has 16 bits.
        let mut named = [0u64; 1024];
        for index in 0.. {
            let (Some(name), Some(ordinal)) = (dword(self.names, index), word(self.ordinals, index)) else {
                break;
            };
            if name == 0 {
                continue;
            }
            let text = at(self.file, self.sections.clone(), name)
                .and_then(|bytes| CStr::from_bytes_until_nul(bytes).ok());
            let (Some(text), Some(rva)) = (text, dword(self.functions, ordinal as usize)) else {
                continue;
            };
            named[ordinal as usize / 64] |= 1 << (ordinal % 64);
            found(Name::Text(text), rva);
        }
        for index in 0.. {
            let Some(rva) = dword(self.functions, index) else {
                break;
            };
            let has_name = named.get(index / 64).is_some_and(|bits| bits >> (index % 64) & 1 != 0);
            if rva != 0 && !has_name {
                found(Name::Ordinal(self.base.wrapping_add(index as u32)), rva);
            }
        }
    }
}
