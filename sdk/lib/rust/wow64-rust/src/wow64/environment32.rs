//! The environment of a 32-bit process, made from the block that its 64-bit parent gave it.
//! Measured on Windows 11 (tools/payloads/env32): `ProgramFiles` and `CommonProgramFiles` take the
//! parent's `(x86)` values, `PROCESSOR_ARCHITECTURE` is x86 and the parent's value moves to
//! `PROCESSOR_ARCHITEW6432`. A variable whose source is missing keeps its value.
//! A 64-bit process that a 32-bit one starts gets the 64-bit values back in the same way.

type Changes = [(&'static [u8], From); 4];

/// What changes for a 32-bit process: each variable, in the block's order, and where its value
/// comes from.
const TO_32: Changes = [
    (
        b"CommonProgramFiles",
        From::Variable(b"CommonProgramFiles(x86)"),
    ),
    (b"PROCESSOR_ARCHITECTURE", From::Text(b"x86")),
    (
        b"PROCESSOR_ARCHITEW6432",
        From::Variable(b"PROCESSOR_ARCHITECTURE"),
    ),
    (b"ProgramFiles", From::Variable(b"ProgramFiles(x86)")),
];

/// And for the 64-bit child of a 32-bit process.
const TO_64: Changes = [
    (b"CommonProgramFiles", From::Variable(b"CommonProgramW6432")),
    (
        b"PROCESSOR_ARCHITECTURE",
        From::Variable(b"PROCESSOR_ARCHITEW6432"),
    ),
    (b"PROCESSOR_ARCHITEW6432", From::Nothing),
    (b"ProgramFiles", From::Variable(b"ProgramW6432")),
];

#[derive(Clone, Copy)]
enum From {
    Variable(&'static [u8]),
    Text(&'static [u8]),
    /// The variable goes.
    Nothing,
}

const EQUALS: u16 = b'=' as u16;

/// The strings of a block, up to the empty one that ends it.
fn entries(block: &[u16]) -> impl Iterator<Item = &[u16]> {
    block.split(|c| *c == 0).take_while(|e| !e.is_empty())
}

/// An entry's name and value. The names of `=C:=C:\dir` entries begin with the `=`.
fn split(entry: &[u16]) -> (&[u16], &[u16]) {
    match entry.iter().skip(1).position(|c| *c == EQUALS) {
        Some(at) => (&entry[..at + 1], &entry[at + 2..]),
        None => (entry, &[]),
    }
}

fn upper(c: u16) -> u16 {
    if (b'a' as u16..=b'z' as u16).contains(&c) {
        c - 32
    } else {
        c
    }
}

fn order(name: &[u16], other: &[u8]) -> core::cmp::Ordering {
    name.iter()
        .map(|c| upper(*c))
        .cmp(other.iter().map(|c| upper(*c as u16)))
}

fn value<'a>(block: &'a [u16], name: &[u8]) -> Option<&'a [u16]> {
    entries(block)
        .map(split)
        .find(|(n, _)| order(n, name).is_eq())
        .map(|(_, v)| v)
}

/// The most WCHARs that a conversion writes for a block of `len`.
pub(crate) const fn room(len: usize) -> usize {
    // The two folders and the processor can each be written a second time, with a name.
    2 * len + 80
}

struct Writer<'a> {
    dst: &'a mut [u16],
    at: usize,
}

impl Writer<'_> {
    fn put(&mut self, text: impl Iterator<Item = u16>) {
        for c in text {
            self.dst[self.at] = c;
            self.at += 1;
        }
    }
    fn change(&mut self, block: &[u16], name: impl Iterator<Item = u16>, from: From) {
        if let From::Nothing = from {
            return;
        }
        self.put(name);
        self.put([EQUALS].into_iter());
        match from {
            From::Variable(source) => self.put(value(block, source).unwrap_or(&[]).iter().copied()),
            From::Text(text) => self.put(text.iter().map(|c| *c as u16)),
            From::Nothing => {}
        }
        self.put([0].into_iter());
    }
}

/// Writes the 32-bit process's block to `dst` and returns its length in WCHARs, the final NUL
/// included. `dst` must hold `room(src.len())`, or nothing is written. The block of a 32-bit
/// parent is already in this form and is copied as it is.
pub(crate) fn convert(src: &[u16], dst: &mut [u16]) -> usize {
    let from_32bit = value(src, b"PROCESSOR_ARCHITECTURE")
        .is_some_and(|p| order(p, b"x86").is_eq())
        && value(src, b"PROCESSOR_ARCHITEW6432").is_some();
    write(src, dst, &TO_32, !from_32bit)
}

/// The same for a 64-bit process, from the block of its 32-bit parent.
pub(crate) fn convert_back(src: &[u16], dst: &mut [u16]) -> usize {
    write(src, dst, &TO_64, true)
}

fn write(src: &[u16], dst: &mut [u16], changes: &Changes, any: bool) -> usize {
    if dst.len() < room(src.len()) {
        return 0;
    }
    let applies = |from: From| match from {
        _ if !any => false,
        From::Variable(source) => value(src, source).is_some(),
        From::Text(_) => value(src, b"PROCESSOR_ARCHITECTURE").is_some(),
        From::Nothing => true,
    };
    let mut out = Writer { dst, at: 0 };
    let mut written = [false; 4];
    for entry in entries(src) {
        let (name, _) = split(entry);
        for (i, (new, from)) in changes.iter().enumerate() {
            // A new variable goes before the first name that sorts after it.
            if !written[i]
                && name[0] != EQUALS
                && order(name, new).is_gt()
                && value(src, new).is_none()
                && applies(*from)
            {
                out.change(src, new.iter().map(|c| *c as u16), *from);
                written[i] = true;
            }
        }
        match changes.iter().position(|(new, _)| order(name, new).is_eq()) {
            Some(i) if matches!(changes[i].1, From::Nothing) && any => {}
            // Only the first of a name that is there twice: that one is read, and `room` counts one.
            Some(i) if !written[i] && applies(changes[i].1) => {
                out.change(src, name.iter().copied(), changes[i].1);
                written[i] = true;
            }
            _ => {
                out.put(entry.iter().copied());
                out.put([0].into_iter());
            }
        }
    }
    for (i, (new, from)) in changes.iter().enumerate() {
        if !written[i] && value(src, new).is_none() && applies(*from) {
            out.change(src, new.iter().map(|c| *c as u16), *from);
        }
    }
    if out.at == 0 {
        out.put([0].into_iter());
    }
    out.put([0].into_iter());
    out.at
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::{string::String, vec, vec::Vec};

    fn block(entries: &[&str]) -> Vec<u16> {
        let mut b: Vec<u16> = entries
            .iter()
            .flat_map(|e| e.encode_utf16().chain([0]))
            .collect();
        b.resize(b.len() + if entries.is_empty() { 2 } else { 1 }, 0);
        b
    }
    fn conv(entries: &[&str]) -> Vec<String> {
        let src = block(entries);
        let mut dst = vec![0xAAAA; room(src.len())];
        let n = convert(&src, &mut dst);
        let out: Vec<String> = super::entries(&dst[..n])
            .map(String::from_utf16_lossy)
            .collect();
        assert_eq!(
            dst[..n],
            block(&out.iter().map(String::as_str).collect::<Vec<_>>()),
            "form"
        );
        out
    }

    #[test]
    fn a_64_bit_parents_block_changes_as_on_windows() {
        let got = conv(&[
            r"=C:=C:\winref",
            r"CommonProgramFiles=C:\Program Files\Common Files",
            r"CommonProgramFiles(x86)=C:\Program Files (x86)\Common Files",
            r"CommonProgramW6432=C:\Program Files\Common Files",
            "NUMBER_OF_PROCESSORS=2",
            "PROCESSOR_ARCHITECTURE=AMD64",
            "PROCESSOR_LEVEL=6",
            r"ProgramFiles=C:\Program Files",
            r"ProgramFiles(x86)=C:\Program Files (x86)",
            r"ProgramW6432=C:\Program Files",
            "windir=C:\\WINDOWS",
        ]);
        assert_eq!(
            got,
            [
                r"=C:=C:\winref",
                r"CommonProgramFiles=C:\Program Files (x86)\Common Files",
                r"CommonProgramFiles(x86)=C:\Program Files (x86)\Common Files",
                r"CommonProgramW6432=C:\Program Files\Common Files",
                "NUMBER_OF_PROCESSORS=2",
                "PROCESSOR_ARCHITECTURE=x86",
                "PROCESSOR_ARCHITEW6432=AMD64",
                "PROCESSOR_LEVEL=6",
                r"ProgramFiles=C:\Program Files (x86)",
                r"ProgramFiles(x86)=C:\Program Files (x86)",
                r"ProgramW6432=C:\Program Files",
                "windir=C:\\WINDOWS",
            ]
        );
    }
    #[test]
    fn a_missing_source_leaves_the_old_value() {
        let got = conv(&[
            "CommonProgramFiles=a",
            "PROCESSOR_ARCHITECTURE=odd",
            "ProgramFiles=b",
            "ProgramFiles(x86)=c",
        ]);
        assert_eq!(
            got,
            [
                "CommonProgramFiles=a",
                "PROCESSOR_ARCHITECTURE=x86",
                "PROCESSOR_ARCHITEW6432=odd",
                "ProgramFiles=c",
                "ProgramFiles(x86)=c"
            ]
        );
        assert_eq!(conv(&["A=1", "Z=2"]), ["A=1", "Z=2"]);
        assert!(conv(&[]).is_empty());
    }
    #[test]
    fn a_64_bit_child_gets_the_64_bit_values_back() {
        let back = |entries: &[&str]| {
            let src = block(entries);
            let mut dst = vec![0xAAAA; room(src.len())];
            let n = convert_back(&src, &mut dst);
            let out: Vec<String> = super::entries(&dst[..n])
                .map(String::from_utf16_lossy)
                .collect();
            assert_eq!(
                dst[..n],
                block(&out.iter().map(String::as_str).collect::<Vec<_>>())
            );
            out
        };
        // The lines "64 from that 32" of tools/payloads/env32/windows11.txt.
        let got = back(&[
            r"CommonProgramFiles=C:\Program Files\Common Files",
            r"CommonProgramW6432=C:\Program Files\Common Files",
            "PROCESSOR_ARCHITECTURE=x86",
            "PROCESSOR_ARCHITEW6432=odd",
            r"ProgramFiles=Q:\changed86",
            r"ProgramFiles(x86)=Q:\changed86",
            r"ProgramW6432=C:\Program Files",
        ]);
        assert_eq!(
            got,
            [
                r"CommonProgramFiles=C:\Program Files\Common Files",
                r"CommonProgramW6432=C:\Program Files\Common Files",
                "PROCESSOR_ARCHITECTURE=odd",
                r"ProgramFiles=C:\Program Files",
                r"ProgramFiles(x86)=Q:\changed86",
                r"ProgramW6432=C:\Program Files",
            ]
        );
        let own = ["SystemRoot=C:\\Windows", "XSTART=own"];
        assert_eq!(back(&own), own);
        assert!(back(&[]).is_empty());
    }
    #[test]
    fn a_32_bit_parents_block_stays() {
        let b = [
            "PROCESSOR_ARCHITECTURE=x86",
            "PROCESSOR_ARCHITEW6432=AMD64",
            "ProgramFiles=own",
            "ProgramFiles(x86)=c",
        ];
        assert_eq!(conv(&b), b);
    }
    #[test]
    fn unsorted_names_and_odd_entries_are_kept_once() {
        let got = conv(&[
            "Z=1",
            "programfiles(X86)=c",
            "programfiles=b",
            "noequals",
            "PROCESSOR_ARCHITECTURE=AMD64",
        ]);
        assert_eq!(
            got.iter()
                .filter(|e| e.to_uppercase().starts_with("PROGRAMFILES="))
                .count(),
            1
        );
        assert_eq!(
            got.iter()
                .filter(|e| e.starts_with("PROCESSOR_ARCHITEW6432="))
                .count(),
            1
        );
        assert!(got.contains(&"programfiles=c".into()) && got.contains(&"noequals".into()));
        assert_eq!(got.len(), 6);
    }
    #[test]
    fn the_largest_growth_fits() {
        // Miri took 9 to 14 minutes for the large block. In the small one a text or an entry too
        // many still takes far more than the 80 WCHARs `room` has to spare.
        let (length, times) = if cfg!(miri) { (200, 10) } else { (5000, 50) };
        let long = "x".repeat(length);
        let (p, c) = (
            std::format!("ProgramFiles(x86)={long}"),
            std::format!("CommonProgramFiles(x86)={long}"),
        );
        let twice: Vec<&str> = [p.as_str()]
            .into_iter()
            .chain(["ProgramFiles="].repeat(times))
            .collect();
        assert_eq!(conv(&twice).iter().filter(|e| e.len() > length).count(), 2);
        for b in [
            &[p.as_str()][..],
            &[c.as_str(), p.as_str()],
            &["PROCESSOR_ARCHITECTURE=", c.as_str(), p.as_str()],
        ] {
            conv(b);
        }
        assert_eq!(convert(&block(&["A=1"]), &mut [0; 40]), 0);
    }
}
