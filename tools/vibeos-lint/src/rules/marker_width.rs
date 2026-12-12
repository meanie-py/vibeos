//! A 32-bit all-ones marker stored in a wider field, then compared against a bare `!0`.
//!
//! C writes `x.count = ~0u;` and tests `x.count == ~0u` on a size_t: both ends mean
//! 0x0000_0000_FFFF_FFFF on 64-bit. A translation that keeps the store's width
//! (`!(0 as c_uint) as size_t`) but writes the test as `== !0` lets Rust infer `usize::MAX`,
//! so the test never holds on 64-bit. dwrite's system font fallback did exactly this and read
//! its own empty table as ~4 billion mappings (windowed Chrome died on its first UI string).
//! The rule pairs the two ends within one crate by field name.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub struct MarkerWidth;
impl Rule for MarkerWidth {
    fn name(&self) -> &'static str {
        "scan_marker_width"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        // crate dir -> (files' paths + texts)
        let mut crates: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for file in corpus.rust_files() {
            let path = file.path.display().to_string();
            crates
                .entry(crate_key(&path))
                .or_default()
                .push((path, file.text.clone()));
        }
        let mut out = Vec::new();
        for files in crates.values() {
            let texts: Vec<&str> = files.iter().map(|(_, t)| t.as_str()).collect();
            let stored = stored_fields(&texts);
            if stored.is_empty() {
                continue;
            }
            for (path, text) in files {
                for (line, field) in wide_compares(text, &stored) {
                    out.push(format!(
                        "{path}:{line}: `.{field}` is stored as a 32-bit all-ones marker widened \
                         to a wider type, but compared against a bare `!0` (the wider type's MAX); \
                         name the marker once and use it at both ends"
                    ));
                }
            }
        }
        Ok(out)
    }
}

/// `sdk/lib/rust/<crate>/...` -> `sdk/lib/rust/<crate>`; anything else groups by its directory.
fn crate_key(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    if let Some(i) = parts.iter().position(|p| *p == "rust") {
        if i + 1 < parts.len() {
            return parts[..=i + 1].join("/");
        }
    }
    parts[..parts.len().saturating_sub(1)].join("/")
}

static STORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\.\s*(\w+)\s*=\s*(?:",
        r"!\s*\(\s*0\s+as\s+(?:core::ffi::|std::ffi::|libc::)?(?:c_uint|u32|UINT|ULONG|DWORD|UINT32)\s*\)",
        r"|!\s*0u32|(?:core::)?u32::MAX|0x[Ff]{4}_?[Ff]{4}(?:u32)?|UINT_MAX|ULONG_MAX",
        r")\s+as\s+(?:size_t|usize|u64|SIZE_T|ULONG_PTR|UINT_PTR|DWORD_PTR|ULONGLONG|ULONG64|DWORD64)\b",
    ))
    .unwrap()
});
static CMP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.\s*(\w+)\s*(?:==|!=)\s*!\s*0([\w.]*)(\s*as\b)?").unwrap());

fn stored_fields(texts: &[&str]) -> BTreeSet<String> {
    texts
        .iter()
        .flat_map(|t| STORE.captures_iter(t).map(|c| c[1].to_string()))
        .collect()
}

fn wide_compares(text: &str, stored: &BTreeSet<String>) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for c in CMP.captures_iter(text) {
        // `!0u32`, `!0usize`, `!0 as T`: the width is spelled, so it is not this bug.
        if !c[2].is_empty() || c.get(3).is_some() {
            continue;
        }
        if !stored.contains(&c[1]) {
            continue;
        }
        let at = c.get(0).unwrap().start();
        let line = text[..at].bytes().filter(|&b| b == b'\n').count() + 1;
        if text
            .lines()
            .nth(line - 1)
            .unwrap_or("")
            .contains("nolint: marker-width")
        {
            continue;
        }
        out.push((line, c[1].to_string()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str) -> Vec<(usize, String)> {
        wide_compares(text, &stored_fields(&[text]))
    }

    #[test]
    fn the_dwrite_shape_is_found() {
        // Verbatim shape of dwrite-rust analyzer.rs before the fix.
        let text = "\
    data = if (*fallback).data.count == !0 {\n\
        &raw const system_fallback\n\
    } else { &raw const (*fallback).data };\n\
    (*fallback).data.count = !(0 as core::ffi::c_uint) as size_t;\n";
        assert_eq!(run(text), vec![(1, "count".into())]);
    }

    #[test]
    fn spelled_widths_and_unrelated_fields_pass() {
        let text = "\
x.count = !0u32 as usize;\n\
if x.count == !0u32 as usize {}\n\
if x.count != !0usize {}\n\
if x.count == SYSTEM_FALLBACK_COUNT {}\n\
if y.index == !0 {}\n\
if x.count == !0 {} // nolint: marker-width (the field is really a u32 here)\n";
        assert!(run(text).is_empty(), "{:?}", run(text));
    }

    #[test]
    fn other_32bit_spellings_of_the_store() {
        for store in [
            "s.n = u32::MAX as usize;",
            "s.n = 0xFFFFFFFF as SIZE_T;",
            "s.n = 0xffff_ffffu32 as ULONG_PTR;",
            "s.n = !(0 as DWORD) as u64;",
        ] {
            let text = format!("{store}\nif s.n != !0 {{}}\n");
            assert_eq!(run(&text), vec![(2, "n".into())], "{store}");
        }
    }

    #[test]
    fn pairs_across_files_of_one_crate_only() {
        assert_eq!(
            crate_key("sdk/lib/rust/dwrite-rust/src/dwrite/analyzer.rs"),
            "sdk/lib/rust/dwrite-rust"
        );
        assert_eq!(crate_key("tools/x/src/a.rs"), "tools/x/src");
    }
}
