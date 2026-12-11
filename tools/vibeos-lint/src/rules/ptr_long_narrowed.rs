//! A pointer-width value cut to 32 bits on its way into `SetWindowLongPtr`/`SetClassLongPtr`.
//!
//! desk's translated dialog procs stored their GLOBALS/page data with
//! `SetWindowLongPtr(hwndDlg, DWLP_USER, ((g as isize) as i32) as LPARAM)`: the C's
//! `(LONG_PTR)g`, read as if LONG_PTR were LONG. On i386 that is exact; on amd64/arm64 it keeps
//! the low 32 bits and sign-extends them back, so every later `GetWindowLongPtr` hands back a
//! different pointer whenever the heap block sits above 2 GiB. Seven property pages carried it,
//! hidden only because their heaps happen to start low. The *LongPtr entry points exist to carry
//! a whole pointer, so a cast from a pointer-width type to a 32-bit one inside their argument
//! list is always this bug: pass `x as LONG_PTR` (exact on every arch).
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct PtrLongNarrowed;
const INPUTS: &[SourceSet] = &[SourceSet::tree("ptr-long-rust", &["sdk/lib/rust"], &["rs"], &[])
    .with_pruning(&["target", "tests", "examples", "benches"])];
static LONG_PTR_CALL: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bSet(?:Window|Class)LongPtr[AW]?\s*\(").unwrap());
static NARROWING: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"as\s+(?:isize|usize|LONG_PTR|ULONG_PTR|INT_PTR|UINT_PTR|LPARAM|WPARAM|DWORD_PTR)\s*\)?\s*as\s+(?:i32|u32|LONG|ULONG|DWORD|INT|UINT|c_long|c_ulong|c_int|c_uint)\b",
    )
    .unwrap()
});

impl Rule for PtrLongNarrowed {
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn name(&self) -> &'static str {
        "scan_ptr_long_narrowed"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in corpus.sources("ptr-long-rust") {
            let path = f.path.strip_prefix(".").unwrap_or(&f.path);
            out.extend(scan(&path.display().to_string(), &f.text));
        }
        Ok(out)
    }
}
pub fn scan(path: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") || line.contains("nolint: ptr-long-narrowed") {
            continue;
        }
        let Some(call) = LONG_PTR_CALL.find(line) else { continue };
        if NARROWING.is_match(&line[call.end()..]) {
            out.push(format!(
                "{path}:{}: [PTR_LONG_NARROWED] a pointer-width value cast to 32 bits inside a *LongPtr call -- truncates the pointer on amd64/arm64; pass `x as LONG_PTR`",
                n + 1
            ));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_the_narrowing_and_nothing_else() {
        let text = "SetWindowLongPtr(hwndDlg, DWLP_USER, ((g as isize) as i32) as LPARAM);\n\
                    SetWindowLongPtrW(h, GWLP_USERDATA, p as LONG_PTR);\n\
                    SetWindowLongPtr(h, GWL_STYLE, (style as i32) as LPARAM);\n\
                    // SetWindowLongPtr(h, DWLP_USER, (p as isize) as i32);\n\
                    SetClassLongPtrW(h, GCLP_HICON, h as usize as u32 as _);\n\
                    x = (p as isize) as i32;\n";
        let hits = scan("a.rs", text);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert!(hits[0].starts_with("a.rs:1: [PTR_LONG_NARROWED]"));
        assert!(hits[1].starts_with("a.rs:5: [PTR_LONG_NARROWED]"));
    }
}
