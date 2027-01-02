//! The shipping file itself, against small files made here.
#![cfg(test)]

#[path = "../../dbghelp-rust/src/dbghelp/exports.rs"]
mod exports;

use exports::{Exports, Name, Section};

/// One section: 0x200 bytes at 0x100 in the file, loaded at 0x1000, with the directory at its start.
const SECTION: Section = Section { rva: 0x1000, size: 0x200, offset: 0x100 };
const DIRECTORY: usize = 0x100;
const FUNCTIONS: u32 = 0x1040;
const NAMES: u32 = 0x1080;
const ORDINALS: u32 = 0x10C0;
const TEXT: u32 = 0x1100;

struct File(Vec<u8>);

impl File {
    fn put(&mut self, rva: u32, bytes: &[u8]) -> &mut Self {
        let at = (rva - SECTION.rva + SECTION.offset) as usize;
        self.0[at..at + bytes.len()].copy_from_slice(bytes);
        self
    }
    fn dwords(&mut self, rva: u32, values: &[u32]) -> &mut Self {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.put(rva, &bytes)
    }
    /// Number of functions, of names, and the three tables.
    fn directory(&mut self, functions: u32, names: u32, tables: [u32; 3]) -> &mut Self {
        self.dwords(0x1010, &[5, functions, names, tables[0], tables[1], tables[2]])
    }
    fn exports(&self) -> Option<Vec<(String, u32)>> {
        // A copy of exactly this size, so that Miri or a guard would see a read past it.
        let file = self.0.clone().into_boxed_slice();
        let mut all = Vec::new();
        Exports::new(&file, std::iter::once(SECTION), DIRECTORY)?.for_each(|name, rva| {
            let name = match name {
                Name::Text(text) => text.to_str().unwrap().to_owned(),
                Name::Ordinal(number) => format!("#{number}"),
            };
            all.push((name, rva));
        });
        Some(all)
    }
}

/// Four functions: 0 is "one", 1 is empty, 2 has no name, 3 is "two".
fn good() -> File {
    let mut file = File(vec![0; 0x300]);
    file.directory(4, 2, [FUNCTIONS, NAMES, ORDINALS])
        .dwords(FUNCTIONS, &[0x2000, 0, 0x2020, 0x2030])
        .dwords(NAMES, &[TEXT, TEXT + 4])
        .put(ORDINALS, &[0, 0, 3, 0])
        .put(TEXT, b"one\0two\0");
    file
}

fn list(entries: &[(&str, u32)]) -> Option<Vec<(String, u32)>> {
    Some(entries.iter().map(|&(name, rva)| (name.to_owned(), rva)).collect())
}

#[test]
fn names_first_then_numbers() {
    assert_eq!(good().exports(), list(&[("one", 0x2000), ("two", 0x2030), ("#7", 0x2020)]));
}

#[test]
fn an_ordinal_past_the_functions_is_left_out() {
    let mut file = good();
    file.put(ORDINALS, &[4, 0, 0xFF, 0xFF]);
    assert_eq!(file.exports(), list(&[("#5", 0x2000), ("#7", 0x2020), ("#8", 0x2030)]));
}

#[test]
fn a_name_outside_the_file_or_without_an_end_is_left_out() {
    let mut file = good();
    file.dwords(NAMES, &[0x9000, SECTION.rva + SECTION.size - 1]);
    file.put(SECTION.rva + SECTION.size - 1, b"x");
    assert_eq!(file.exports(), list(&[("#5", 0x2000), ("#7", 0x2020), ("#8", 0x2030)]));
}

#[test]
fn tables_that_do_not_fit_are_refused() {
    let end = SECTION.rva + SECTION.size;
    for (functions, names, tables) in [
        (0x71, 2, [FUNCTIONS, NAMES, ORDINALS]),
        (u32::MAX, 2, [FUNCTIONS, NAMES, ORDINALS]),
        (4, u32::MAX, [FUNCTIONS, NAMES, ORDINALS]),
        (4, 2, [end - 15, NAMES, ORDINALS]),
        (4, 2, [FUNCTIONS, end - 7, ORDINALS]),
        (4, 2, [FUNCTIONS, NAMES, end - 3]),
        (4, 2, [end, NAMES, ORDINALS]),
        (4, 2, [0, NAMES, ORDINALS]),
    ] {
        let mut file = good();
        file.directory(functions, names, tables);
        assert_eq!(file.exports(), None, "{functions:#x} {names:#x} {tables:x?}");
    }
    let mut file = good();
    file.directory(4, 0, [end - 16, 0, 0]);
    assert!(file.exports().is_some());
}

#[test]
fn only_numbers() {
    let mut file = good();
    file.directory(4, 0, [FUNCTIONS, 0, 0]);
    assert_eq!(file.exports(), list(&[("#5", 0x2000), ("#7", 0x2020), ("#8", 0x2030)]));
}

#[test]
fn a_file_that_ends_early() {
    for length in 0..0x300 {
        let mut file = good();
        file.0.truncate(length);
        file.exports();
    }
    let mut file = good();
    file.0.truncate(0x100 + 0x40 + 15);
    assert_eq!(file.exports(), None);
}

#[test]
fn a_section_past_the_address_space() {
    let file = good();
    let far = Section { rva: 0x1000, size: u32::MAX, offset: u32::MAX };
    assert!(Exports::new(&file.0, std::iter::once(far), DIRECTORY).is_none());
    assert!(Exports::new(&file.0, std::iter::once(SECTION), usize::MAX).is_none());
}
