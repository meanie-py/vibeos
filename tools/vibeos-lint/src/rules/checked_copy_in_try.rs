//! A pointer-checking std copy inside an SEH `try_except` body.
//!
//! Copies from caller memory must fault inside the handler, not in a Rust precondition check.
//! In a crate built with `debug-assertions` the std copies test their pointers before the
//! access; `ntkrnl_sys::rtl::RtlCopyMemory` / `RtlZeroMemory` use the kernel's memmove/memset,
//! as the C does, and `ntkrnl_sys::probe::read_back` loads one value. Flagged in those crates,
//! in the BODY of any `*try_except*` / `page_fault_try` (its filter and handler run after the
//! fault): `copy_nonoverlapping`, `ptr::copy`, `write_bytes`, `slice::from_raw_parts*`, and the
//! `_volatile` / `_unaligned` accesses. Put `// nolint: checked-copy-in-try (why)` on the line
//! for the kernel's own memory.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

pub struct CheckedCopyInTry;
impl Rule for CheckedCopyInTry {
    fn name(&self) -> &'static str {
        "scan_checked_copy_in_try"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let manifest = c.root.join("sdk/lib/rust/Cargo.toml");
        let text = std::fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
        let armed = armed_crates(&text);
        if armed.is_empty() {
            return Err(format!("{}: no crate sets debug-assertions; the scan would check nothing", manifest.display()));
        }
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| f.text.contains("try_except") || f.text.contains("page_fault_try"))
            .filter(|f| {
                let path = f.path.to_string_lossy();
                let mut parts = path.split("sdk/lib/rust/").nth(1).unwrap_or("").split('/');
                parts.next().is_some_and(|name| armed.contains(name))
            })
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text).into_iter().map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

static PACKAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\[profile\.release\.package\."?([\w-]+)"?\]"#).unwrap());
static TRY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:\w*try_except\w*|page_fault_try)\s*(?:::\s*<[^>]*>\s*)?\(").unwrap());
static CHECKED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(copy_nonoverlapping|ptr::copy|write_bytes|from_raw_parts(?:_mut)?|(?:read|write)_(?:volatile|unaligned))\s*(?:::\s*<[^>]*>\s*)?\(",
    )
    .unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bchecked-copy-in-try\b").unwrap());

/// Packages whose release profile turns debug assertions on. Directory and package names agree.
fn armed_crates(manifest: &str) -> HashSet<String> {
    let mut armed = HashSet::new();
    let mut current = None;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            current = PACKAGE.captures(line).map(|m| m[1].to_owned());
        } else if line.split('#').next().unwrap().replace(' ', "") == "debug-assertions=true" {
            armed.extend(current.clone());
        }
    }
    armed
}

/// The byte range of the try's body closure: the first argument holding a closure, up to the
/// comma that ends it (or the call's closing parenthesis).
fn body_range(blank: &str, open: usize) -> Option<(usize, usize)> {
    let bytes = blank.as_bytes();
    let mut depth = 0i32;
    let mut start = None;
    let mut in_params = false;
    for (i, &b) in bytes.iter().enumerate().skip(open) {
        match b {
            b'|' if depth == 1 && start.is_none() => {
                start = Some(i);
                in_params = bytes.get(i + 1) != Some(&b'|');
            }
            b'|' if in_params => in_params = false,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return start.map(|s| (s, i));
                }
            }
            b',' if depth == 1 && !in_params => {
                if let Some(s) = start {
                    return Some((s, i));
                }
            }
            _ => (),
        }
    }
    None
}

fn scan(text: &str) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let raw: Vec<&str> = text.split('\n').collect();
    let mut hits = std::collections::BTreeMap::new();
    for call in TRY.find_iter(&blank) {
        if blank[..call.start()].trim_end().ends_with("fn") {
            continue;
        }
        let Some((start, end)) = body_range(&blank, call.end() - 1) else {
            continue;
        };
        for m in CHECKED.captures_iter(&blank[start..end]) {
            let at = start + m.get(0).unwrap().start();
            let line = newlines.partition_point(|&nl| nl < at);
            if !NOLINT.is_match(raw[line]) {
                hits.insert(at, (line + 1, m[1].to_owned()));
            }
        }
    }
    hits.into_values()
        .map(|(line, name)| {
            format!("{line}: checked-copy-in-try {name}: must fault inside the handler; use ntkrnl_sys::rtl::RtlCopyMemory/RtlZeroMemory, or probe::read_back")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checked_copy_in_the_body_is_flagged_and_the_rtl_one_is_not() {
        let hits = scan("let r = seh::try_except_all(|| {\n    core::ptr::copy_nonoverlapping(s, d, n)\n});\n");
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].starts_with("2: checked-copy-in-try copy_nonoverlapping"), "{hits:?}");
        assert_eq!(scan("fat_try_except(p, || { core::ptr::write_bytes(d, 0, n); });\n").len(), 1);
        assert_eq!(scan("page_fault_try(|| core::ptr::read_volatile(p));\n").len(), 1);
        assert!(scan("seh::try_except_all(|| RtlCopyMemory(d, s, n));\n").is_empty());
        assert!(scan("// try_except_all(|| copy_nonoverlapping(s, d, n));\n").is_empty());
    }

    #[test]
    fn only_the_body_counts() {
        let filter = "try_except(&mut (), |_| f(a, b), |_, p| { ptr::write_bytes(q, 0, n); 1 });\n";
        assert!(scan(filter).is_empty(), "{:?}", scan(filter));
        let two = "try_except(&mut (a, b), |s: &mut (u8, u8)| { g(s, 1); ptr::copy(s, d, n) }, |_, _| 1);\n";
        assert_eq!(scan(two).len(), 1);
        assert!(scan("ptr::copy(s, d, n);\ntry_finally(&mut (), |_| ptr::copy(s, d, n), |_, _| ());\n").is_empty());
        assert!(scan("pub unsafe fn try_except_all<T>(f: F) -> T { ptr::copy(s, d, n) }\n").is_empty());
    }

    #[test]
    fn a_nested_try_is_reported_once_and_nolint_is_honoured() {
        let nested = "try_except_all(|| {\n    try_except_all(|| ptr::copy(s, d, n));\n});\n";
        assert_eq!(scan(nested).len(), 1);
        assert!(scan("try_except_all(|| ptr::copy(s, d, n)); // nolint: checked-copy-in-try (own pool)\n").is_empty());
    }

    #[test]
    fn only_crates_with_debug_assertions_are_armed() {
        let m = "[profile.release.package.npfs-rust]\ndebug-assertions = true\n[profile.release.package.uuid-rust]\ndebug = 0\n[profile.release]\ndebug-assertions = true\n";
        assert_eq!(armed_crates(m), HashSet::from(["npfs-rust".to_owned()]));
    }
}
