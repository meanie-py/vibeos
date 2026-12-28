//! An ISO `swprintf(buf, count, fmt, ...)` imported under its own name.
//!
//! In the CRT headers the four-argument `swprintf`/`vswprintf` is a `static inline` wrapper
//! over `_vsnwprintf`; the symbol msvcrt (and ntdll, and the kernel CRT) EXPORT as
//! `swprintf` is the legacy `(buf, fmt, ...)`. An `extern` declaration with a count
//! parameter therefore binds the legacy export and hands it the count as the format
//! pointer. fusion's GetCachePath did exactly that: msvcrt read a wide string at 0x104
//! (MAX_PATH) and Wine's fusion suite died with an access violation. The substrate's own
//! declarations carry `#[link_name = "_snwprintf"]` (or `_vsnwprintf`); this flags one that
//! does not.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct SwprintfIsoImport;
impl Rule for SwprintfIsoImport {
    fn name(&self) -> &'static str {
        "scan_swprintf_iso_import"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            for (line, name) in scan_text(&file.text) {
                let target = if name == "swprintf" {
                    "_snwprintf"
                } else {
                    "_vsnwprintf"
                };
                out.push(format!(
                    "{}:{line}: extern `{name}` with a count parameter binds the legacy (buf, fmt, ...) export; add #[link_name = \"{target}\"]",
                    file.path.display()
                ));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

/// An extern declaration (ends in `;`, no body) of swprintf/vswprintf, with the attributes
/// written above it.
static DECL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?fn\s+(v?swprintf)\s*\(([^)]*)\)[^;{]*;",
    )
    .unwrap()
});

fn scan_text(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for m in DECL.captures_iter(text) {
        if m[1].contains("link_name") {
            continue;
        }
        let fixed = m[3]
            .split(',')
            .map(str::trim)
            .filter(|p| {
                !p.is_empty() && *p != "..." && !p.contains("va_list") && !p.contains("VaList")
            })
            .count();
        // vswprintf's va_list is excluded above, so both forms are ISO at three fixed.
        if fixed < 3 {
            continue;
        }
        let line = text[..m.get(0).unwrap().start()].matches('\n').count() + 1;
        out.push((line, m[2].to_owned()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedicated_fixture() {
        let text = "\
extern \"C\" {
    fn swprintf(buffer: *mut u16, n: usize, format: *const u16, ...) -> i32;
}
extern \"C\" {
    #[link_name = \"_snwprintf\"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int;
    pub fn vswprintf(s: *mut u16, fmt: *const u16, args: va_list) -> c_int;
}
";
        assert_eq!(scan_text(text), vec![(2, "swprintf".to_owned())]);
    }
    #[test]
    fn scanner_controls() {
        // The legacy two-argument import is what the DLL exports: quiet.
        assert!(
            scan_text("extern \"C\" { fn swprintf(b: *mut u16, f: *const u16, ...) -> i32; }")
                .is_empty()
        );
        // An ISO vswprintf without the redirect: flagged.
        assert_eq!(
            scan_text("extern \"C\" { fn vswprintf(b: *mut u16, n: usize, f: *const u16, a: va_list) -> i32; }").len(),
            1
        );
        // A Rust DEFINITION (a body) is not an import: quiet.
        assert!(scan_text(
            "unsafe fn vswprintf(b: *mut u16, n: usize, f: *const u16, a: va_list) -> i32 { 0 }"
        )
        .is_empty());
    }
}
