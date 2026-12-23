//! Every pair of Wine's test_unicode_sorting (read from the test source itself, so the two
//! cannot drift), keyed and compared against the committed media/nls/sortdefault.nls.
extern crate std;
use super::*;
use std::string::String;
use std::vec::Vec;
use std::{format, vec};

struct StdHeap;
impl Heap for StdHeap {
    unsafe fn alloc(&self, n: usize) -> *mut u8 {
        let layout = std::alloc::Layout::from_size_align(n.max(1) + 8, 8).unwrap();
        let p = std::alloc::alloc(layout);
        *(p as *mut usize) = n.max(1) + 8;
        p.add(8)
    }
    unsafe fn free(&self, p: *mut u8) {
        let base = p.sub(8);
        let n = *(base as *const usize);
        std::alloc::dealloc(base, std::alloc::Layout::from_size_align(n, 8).unwrap());
    }
}

fn root() -> std::path::PathBuf {
    // Read at run time (`cargo test` sets it), not with `env!`: a compile-time observation
    // of the package's absolute path makes every body linking nlssort store-ineligible,
    // because artifact discovery cannot tell this module is test-only.
    std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("run under cargo test"))
        .join("../../../..")
}

fn nls_bytes() -> Vec<u8> {
    std::fs::read(root().join("media/nls/sortdefault.nls")).expect("media/nls/sortdefault.nls")
}

struct Entry {
    line: usize,
    locale: String,
    sortkey: i32,
    compare: i32,
    flags: u32,
    first: Vec<u16>,
    second: Vec<u16>,
}

/// A C wide literal body: `\xNNNN` (greedy hex, as C), other escapes, plain ASCII.
fn wide(lit: &str) -> Vec<u16> {
    let b = lit.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() && b[i + 1] == b'x' {
            let mut j = i + 2;
            let mut v = 0u32;
            while j < b.len() && (b[j] as char).is_ascii_hexdigit() {
                v = v * 16 + (b[j] as char).to_digit(16).unwrap();
                j += 1;
            }
            out.push(v as u16);
            i = j;
        } else if b[i] == b'\\' && i + 5 < b.len() + 1 && b[i + 1] == b'u' {
            out.push(u16::from_str_radix(&lit[i + 2..i + 6], 16).unwrap());
            i += 6;
        } else if b[i] == b'\\' {
            out.push(match b[i + 1] {
                b'\\' => b'\\' as u16,
                b'"' => b'"' as u16,
                b'0' => 0,
                c => panic!("escape \\{}", c as char),
            });
            i += 2;
        } else {
            out.push(b[i] as u16);
            i += 1;
        }
    }
    out
}

fn flag(name: &str) -> u32 {
    match name.trim() {
        "0" => 0,
        "NORM_IGNORECASE" => NORM_IGNORECASE,
        "NORM_IGNORENONSPACE" => NORM_IGNORENONSPACE,
        "NORM_IGNORESYMBOLS" => NORM_IGNORESYMBOLS,
        "SORT_DIGITSASNUMBERS" => SORT_DIGITSASNUMBERS,
        "SORT_STRINGSORT" => SORT_STRINGSORT,
        "NORM_IGNOREKANATYPE" => NORM_IGNOREKANATYPE,
        "NORM_IGNOREWIDTH" => NORM_IGNOREWIDTH,
        "LINGUISTIC_IGNORECASE" => LINGUISTIC_IGNORECASE,
        "LINGUISTIC_IGNOREDIACRITIC" => LINGUISTIC_IGNOREDIACRITIC,
        "NORM_LINGUISTIC_CASING" => NORM_LINGUISTIC_CASING,
        other => panic!("flag {other}"),
    }
}

/// The string literals of one entry line, in order.
fn literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'L' && i + 1 < b.len() && b[i + 1] == b'"' {
            let mut j = i + 2;
            while b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            out.push(String::from(&line[i + 2..j]));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn entries() -> Vec<Entry> {
    let src = std::fs::read_to_string(root().join("modules/rostests/winetests/kernel32/locale.c")).unwrap();
    let start = src.find("unicode_sorting_tests[] =").expect("unicode_sorting_tests");
    let mut out = Vec::new();
    let first_line = src[..start].lines().count();
    for (n, line) in src[start..].lines().enumerate().skip(1) {
        let t = line.trim();
        if t.starts_with("};") {
            break;
        }
        if !t.starts_with("{ L\"") {
            continue;
        }
        let lits = literals(t);
        assert_eq!(lits.len(), 3, "{t}");
        // { L"loc", sortkey, CSTR_x, flags, L"a", L"b" }
        let after_loc = &t[t.find("\",").unwrap() + 2..];
        let fields: Vec<&str> = after_loc.splitn(4, ',').collect();
        let sortkey: i32 = fields[0].trim().parse().unwrap();
        let compare = match fields[1].trim() {
            "CSTR_LESS_THAN" => -1,
            "CSTR_EQUAL" => 0,
            "CSTR_GREATER_THAN" => 1,
            c => panic!("{c}"),
        };
        let flags = fields[2].split('|').map(flag).fold(0, |a, b| a | b);
        out.push(Entry { line: first_line + n, locale: lits[0].clone(), sortkey, compare, flags, first: wide(&lits[1]), second: wide(&lits[2]) });
    }
    assert!(out.len() > 200, "parsed only {} entries", out.len());
    out
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
}

fn key(sort: &Sort, flags: u32, s: &[u16]) -> Vec<u8> {
    let n = sort.sort_key(&StdHeap, flags, s, &mut []).unwrap();
    let mut v = vec![0u8; n];
    assert_eq!(sort.sort_key(&StdHeap, flags, s, &mut v), Ok(n));
    v
}

/// The test's own memcmp-then-length order of two keys, which include their terminator.
fn key_order(a: &[u8], b: &[u8]) -> i32 {
    let n = a.len().min(b.len());
    match a[..n].cmp(&b[..n]) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Greater => 1,
        core::cmp::Ordering::Equal => (a.len() as i32 - b.len() as i32).signum(),
    }
}

fn wname(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn wine_unicode_sorting_sort_keys() {
    let bytes = nls_bytes();
    let nls = Nls::parse(&bytes).expect("sortdefault.nls parses");
    let mut bad = Vec::new();
    let all = entries();
    for (i, e) in all.iter().enumerate() {
        let sort = nls.sort_for_name(&wname(&e.locale));
        let (k1, k2) = (key(&sort, e.flags, &e.first), key(&sort, e.flags, &e.second));
        let got = key_order(&k1, &k2);
        if got != e.sortkey {
            bad.push(format!(
                "test {i} (locale.c:{}) {} {:04x?} vs {:04x?} flags {:#x}: want {}, got {got}\n  {}\n  {}",
                e.line, e.locale, e.first, e.second, e.flags, e.sortkey, hex(&k1), hex(&k2)
            ));
        }
    }
    assert!(bad.is_empty(), "{} of {} sort-key pairs wrong:\n{}", bad.len(), all.len(), bad.join("\n"));
}

#[test]
fn wine_unicode_sorting_compare() {
    let bytes = nls_bytes();
    let nls = Nls::parse(&bytes).unwrap();
    let mut bad = Vec::new();
    let all = entries();
    for (i, e) in all.iter().enumerate() {
        let sort = nls.sort_for_name(&wname(&e.locale));
        let got = sort.compare(&StdHeap, e.flags, &e.first, &e.second).unwrap();
        if got != e.compare {
            bad.push(format!("test {i} (locale.c:{}) {} {:04x?} vs {:04x?} flags {:#x}: want {}, got {got}", e.line, e.locale, e.first, e.second, e.flags, e.compare));
        }
    }
    assert!(bad.is_empty(), "{} of {} compares wrong:\n{}", bad.len(), all.len(), bad.join("\n"));
}

#[test]
fn short_buffer_keeps_the_sections_that_fit() {
    let bytes = nls_bytes();
    let nls = Nls::parse(&bytes).unwrap();
    let sort = nls.sort_for_name(&wname("en-US"));
    let s = wname("ab");
    let full = key(&sort, 0, &s);
    let mut short = vec![0xaau8; full.len() - 1];
    assert_eq!(sort.sort_key(&StdHeap, 0, &s, &mut short), Err(Error::InsufficientBuffer));
    // "ab" is primary 01 01 01 01 00: everything up to the last separator fits.
    assert_eq!(&short[..full.len() - 2], &full[..full.len() - 2]);
}

#[test]
fn long_strings_grow_onto_the_heap() {
    let bytes = nls_bytes();
    let nls = Nls::parse(&bytes).unwrap();
    let sort = nls.sort_for_name(&wname("en-US"));
    let a: Vec<u16> = (0..1000).map(|i| b'a' as u16 + (i % 26) as u16).collect();
    let mut b = a.clone();
    *b.last_mut().unwrap() = b'Z' as u16;
    let (ka, kb) = (key(&sort, 0, &a), key(&sort, 0, &b));
    assert!(ka.len() > INLINE * 2);
    assert_eq!(key_order(&ka, &kb), sort.compare(&StdHeap, 0, &a, &b).unwrap());
}

/// Wine's test_GetNLSVersion GUIDs: {0000000N-57EE-1E5C-00B4-D0000BB1E11E}.
#[test]
fn sort_guids_and_version() {
    let bytes = nls_bytes();
    let nls = Nls::parse(&bytes).unwrap();
    let guid = |d1: u8| {
        let mut g = DEFAULT_SORT_GUID;
        g[0] = d1;
        g
    };
    assert_eq!(nls.sort_for_name(&wname("fr-CA")).guid(), guid(0x03));
    assert_eq!(nls.sort_for_name(&wname("fr")).guid(), guid(0x03));
    assert_eq!(nls.sort_for_name(&wname("ja-JP")).guid(), guid(0x46));
    assert_eq!(nls.sort_for_name(&wname("en-US")).guid(), guid(0x01));
    assert_eq!(nls.sort_for_name(&[]).guid(), guid(0x01));
    assert_eq!(nls.version(), 0x0006_0305);
    assert!(nls.has_guid(&guid(0x01)) && nls.has_guid(&guid(0x03)) && nls.has_guid(&guid(0x46)));
    let mut bogus = guid(0x03);
    bogus[0] = 0x23;
    bogus[1] = 0x01;
    assert!(!nls.has_guid(&bogus));
}

#[test]
fn refuses_a_truncated_or_foreign_file() {
    let bytes = nls_bytes();
    assert!(Nls::parse(&bytes[..bytes.len() - 1]).is_none());
    let mut bad = bytes.clone();
    bad[0] ^= 1;
    assert!(Nls::parse(&bad).is_none());
}

/// Wine's test_FindNLSStringEx, with its en-US expectations.
#[test]
fn wine_find_nls_string() {
    const FROMEND: u32 = 0x0080_0000; // FIND_FROMEND
    let bytes = nls_bytes();
    let nls = Nls::parse(&bytes).unwrap();
    let sort = nls.sort_for_name(&wname("en-US"));
    let cases: [(u32, &str, &str, Option<(usize, usize)>); 16] = [
        (FIND_FROMSTART, "SimpleSimple", "Simple", Some((0, 6))),
        (FROMEND, "SimpleSimple", "Simp", Some((6, 4))),
        (FIND_STARTSWITH, "SimpleSimple", "Simp", Some((0, 4))),
        (FIND_ENDSWITH, "SimpleSimple", "Simple", Some((6, 6))),
        (FIND_ENDSWITH, "SimpleSimple", "Simp", None),
        (FIND_FROMSTART, "\u{1e69}ource", "s\u{323}\u{307}ource", Some((0, 6))),
        (FIND_FROMSTART, "abq\u{307}\u{323}uote\n", "q\u{323}\u{307}uote", Some((2, 7))),
        (FIND_STARTSWITH, "--Option", "--", Some((0, 2))),
        (FIND_ENDSWITH, "Option--", "--", Some((6, 2))),
        (FIND_FROMSTART, "----", "--", Some((0, 2))),
        (FROMEND, "----", "--", Some((2, 2))),
        (FIND_FROMSTART, "opt1--opt2--opt3", "--", Some((4, 2))),
        (FROMEND, "opt1--opt2--opt3", "--", Some((10, 2))),
        (FIND_FROMSTART, "x-oss-security", "x-oss-", Some((0, 6))),
        (FIND_FROMSTART, "x-oss-security", "-oss", Some((1, 4))),
        (FROMEND, "x-oss-oss2", "-oss", Some((5, 4))),
    ];
    for (flags, src, value, want) in cases {
        let got = sort.find(&StdHeap, flags, &wname(src), &wname(value)).unwrap();
        assert_eq!(got, want, "{src:?} {value:?} {flags:#x}");
    }
    assert_eq!(sort.find(&StdHeap, FIND_FROMSTART, &wname("x-oss-security"), &wname("-oss--")).unwrap(), None);
    // Ignoring case, and a string long enough to leave the inline key buffers.
    let long: Vec<u16> = wname(&("ab".repeat(400) + "Needle"));
    assert_eq!(sort.find(&StdHeap, FIND_FROMSTART | NORM_IGNORECASE, &long, &wname("nEEDLE")).unwrap(), Some((800, 6)));
}
