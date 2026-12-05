//! Emit `win32k_sys::win32k` for kbdimage.rs on the host: the items in shim-items.txt are copied
//! verbatim from the shipping bindgen island, with everything they name (transitively). Only the
//! LLP64 base widths are restated, since Linux's `c_ulong`/`c_long` are 64-bit on x86_64.
use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::path::PathBuf;

const BASE: &[(&str, &str)] = &[
    ("BYTE", "u8"), ("UCHAR", "u8"), ("CHAR", "i8"), ("WORD", "u16"), ("USHORT", "u16"),
    ("WCHAR", "u16"), ("SHORT", "i16"), ("ULONG", "u32"), ("DWORD", "u32"), ("UINT", "u32"),
    ("LONG", "i32"), ("INT", "i32"), ("BOOL", "i32"), ("NTSTATUS", "i32"), ("ULONGLONG", "u64"),
    ("LONGLONG", "i64"), ("DWORDLONG", "u64"), ("ULONG_PTR", "usize"), ("LONG_PTR", "isize"),
    ("SIZE_T", "usize"), ("PVOID", "*mut ::core::ffi::c_void"), ("HANDLE", "*mut ::core::ffi::c_void"),
    ("LPWSTR", "*mut u16"), ("PWSTR", "*mut u16"), ("PULONG", "*mut u32"), ("PUSHORT", "*mut u16"),
    ("PBYTE", "*mut u8"), ("BOOLEAN", "u8"),
];

/// `name` of a `pub struct|union|type|const NAME` line, if it is one.
fn item_name(line: &str) -> Option<(&str, &str)> {
    for kw in ["pub struct ", "pub union ", "pub type ", "pub const "] {
        if let Some(rest) = line.strip_prefix(kw) {
            let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
            return Some((kw.trim(), &rest[..end]));
        }
    }
    None
}

/// Every top-level item of a bindgen island, by name (first definition wins), with its leading
/// attributes and, for structs/unions, the `impl` blocks that follow it.
fn items(isl: &str) -> BTreeMap<String, String> {
    let lines: Vec<&str> = isl.lines().collect();
    let mut out = BTreeMap::new();
    let mut i = 0;
    while i < lines.len() {
        let mut j = i;
        while j < lines.len() && lines[j].starts_with("#[") {
            j += 1;
        }
        let Some((kw, name)) = lines.get(j).and_then(|l| item_name(l)) else {
            i = j.max(i) + 1;
            continue;
        };
        let mut end = j;
        if kw == "pub type" || kw == "pub const" || lines[j].trim_end().ends_with(';') {
            while !lines[end].trim_end().ends_with(';') {
                end += 1;
            }
        } else {
            while lines[end] != "}" {
                end += 1;
            }
            // impl blocks directly after the struct belong to it
            while end + 1 < lines.len() && lines[end + 1].starts_with("impl") {
                end += 1;
                while lines[end] != "}" {
                    end += 1;
                }
            }
        }
        let text = lines[i..=end].join("\n") + "\n";
        out.entry(name.to_string()).or_insert(text);
        i = end + 1;
    }
    out
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // sdk/lib/rust/kbdimage-difftest/shim-w32k -> sdk/lib/rust is 2 up.
    let rust = manifest.ancestors().nth(2).unwrap().to_path_buf();
    let ptr64 = env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap() == "64";
    let island = rust.join(format!("win32k-sys/src/bindgen_{}.rs", if ptr64 { "amd64" } else { "i386" }));
    let wanted = manifest.join("shim-items.txt");
    println!("cargo:rerun-if-changed={}", island.display());
    println!("cargo:rerun-if-changed={}", wanted.display());
    let isl = fs::read_to_string(&island).unwrap_or_else(|e| panic!("{}: {e}", island.display()));
    // The prologue (bindgen's helper types) is emitted whole below, so items come after it.
    let pro_end = isl.find("\npub const ").unwrap_or(0);
    let items = items(&isl[pro_end..]);
    let base: HashSet<&str> = BASE.iter().map(|b| b.0).collect();
    let want = fs::read_to_string(&wanted).unwrap();
    let want: Vec<&str> = want.trim().split(',').map(str::trim).collect();
    let missing: Vec<_> = want.iter().filter(|w| !items.contains_key(**w) && !base.contains(**w)).collect();
    assert!(missing.is_empty(), "shim-items.txt names items absent from {}: {missing:?}", island.display());

    let mut seen: HashSet<String> = base.iter().map(|s| s.to_string()).collect();
    let mut emitted = Vec::new();
    fn need(n: &str, items: &BTreeMap<String, String>, seen: &mut HashSet<String>, out: &mut Vec<String>) {
        if seen.contains(n) || !items.contains_key(n) {
            return;
        }
        seen.insert(n.to_string());
        let body = &items[n];
        let mut idents: Vec<&str> = body
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|t| !t.is_empty() && t.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_'))
            .collect();
        idents.sort();
        idents.dedup();
        for t in idents {
            if t != n && !t.starts_with("c_") && !t.starts_with('u') && !t.starts_with('i') {
                need(t, items, seen, out);
            }
        }
        out.push(body.clone());
    }
    for w in &want {
        need(w, &items, &mut seen, &mut emitted);
    }

    let mut s = String::from("pub mod win32k {\nuse core::ffi::*;\n");
    for (k, v) in BASE {
        s += &format!("pub type {k} = {v};\n");
    }
    // bindgen's incomplete-array / union-field helpers come from the island prologue.
    let pro = &isl[..pro_end];
    for l in pro.lines() {
        if !(l.starts_with("#![") || l.starts_with("//!") || l.starts_with("use super::")) {
            s += l;
            s.push('\n');
        }
    }
    for e in emitted {
        s += &e;
    }
    s += "pub const PagedPool: i32 = 1;\n}\n";
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("w32.rs");
    fs::write(out, s).unwrap();
}
