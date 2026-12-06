//! HRESULT_FROM_WIN32 must evaluate its argument once.
//!
//! ReactOS's winerror.h used to define `HRESULT_FROM_WIN32(x)` as the macro
//! `__HRESULT_FROM_WIN32(x)`, which names `x` three times. `HRESULT_FROM_WIN32(RegDeleteKeyW(..))`
//! deleted the key, then called again for the `: (HRESULT)(x)` arm and returned the raw
//! ERROR_FILE_NOT_FOUND (quartz's UnregisterFilter; shell32's shellpath re-ran registry writes).
//! The header now evaluates once, as Wine and the Windows SDK do. Two ways back in:
//!   * C: a call handed to `__HRESULT_FROM_WIN32`, which is still the constant-context macro;
//!   * Rust: a per-crate `macro_rules! HRESULT_FROM_WIN32` lowered from the old macro, which
//!     repeats its argument (fltmc and w32time each had one).
//! `GetLastError()` is allowed: reading it twice returns the same value.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct HresultMultiEval;

const C_ROOTS: &[&str] = &[
    "base", "boot", "dll", "drivers", "hal", "modules", "ntoskrnl", "sdk/include", "sdk/lib",
    "subsystems", "win32ss",
];

struct Patterns {
    c_call: Regex,
    rust_macro: Regex,
    metavar: Regex,
}
static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| {
    let re = |s| Regex::new(s).expect("valid hresult-multi-eval regex");
    Patterns {
        c_call: re(r"\b__HRESULT_FROM_WIN32\s*\("),
        rust_macro: re(r"macro_rules!\s*(?:__)?HRESULT_FROM_WIN32\s*\{"),
        metavar: re(r"\$([A-Za-z_]\w*)\s*:\s*expr"),
    }
});

impl Rule for HresultMultiEval {
    fn name(&self) -> &'static str {
        "scan_hresult_multi_eval"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] =
            &[SourceSet::tree("hresult-multi-eval", C_ROOTS, &["c", "cpp", "h", "hpp"], &[])];
        SETS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        let mut c: Vec<_> = corpus
            .sources("hresult-multi-eval")
            .filter(|f| f.text.contains("__HRESULT_FROM_WIN32"))
            .collect();
        c.sort_by(|a, b| a.path.cmp(&b.path));
        for f in c {
            for line in scan_c(&f.text) {
                out.push(format!(
                    "{}:{line}: __HRESULT_FROM_WIN32 evaluates its argument up to three times; \
                     pass a call through HRESULT_FROM_WIN32 (evaluates once) instead",
                    f.path.display()
                ));
            }
        }
        for f in corpus.rust_files() {
            if !f.text.contains("HRESULT_FROM_WIN32") {
                continue;
            }
            for line in scan_rust(&f.text) {
                out.push(format!(
                    "{}:{line}: macro HRESULT_FROM_WIN32 repeats its argument (the C evaluates \
                     it once); bind it with `let` or use win32macros-rust's",
                    f.resolved_path().display()
                ));
            }
        }
        Ok(out)
    }
}

/// The balanced `(...)` starting at `open` (which must be `(`), without the parentheses.
fn group(text: &str, open: usize) -> Option<&str> {
    let mut depth = 0usize;
    for (i, ch) in text[open..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[open + 1..open + i]);
                }
            }
            _ => {}
        }
    }
    None
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

fn scan_c(text: &str) -> Vec<usize> {
    static CALL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b([A-Za-z_]\w*)\s*\(").expect("valid call regex"));
    let mut out = Vec::new();
    for m in PATTERNS.c_call.find_iter(text) {
        // The `#define __HRESULT_FROM_WIN32(x)` itself.
        let start = text[..m.start()].rfind('\n').map_or(0, |i| i + 1);
        if text[start..m.start()].trim_start().starts_with("#") {
            continue;
        }
        let Some(arg) = group(text, m.end() - 1) else { continue };
        let calls = CALL.captures_iter(arg).filter(|c| {
            let name = &c[1];
            name != "GetLastError" && name != "sizeof"
        });
        if calls.count() > 0 {
            out.push(line_of(text, m.start()));
        }
    }
    out
}

fn scan_rust(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for m in PATTERNS.rust_macro.find_iter(text) {
        let open = m.end() - 1;
        let mut depth = 0usize;
        let mut end = None;
        for (i, ch) in text[open..].char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(open + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else { continue };
        let body = &text[open..end];
        let Some(arrow) = body.find("=>") else { continue };
        let (matcher, expansion) = body.split_at(arrow);
        let repeats = PATTERNS.metavar.captures_iter(matcher).any(|c| {
            let var = format!("${}", &c[1]);
            let uses = expansion.matches(var.as_str()).count();
            // A delegating arm (`$($t:tt)*` to another macro) has no `:expr` and never lands
            // here; `let __x = ($x)` is the single evaluation we want.
            uses > 1
        });
        if repeats {
            out.push(line_of(text, m.start()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_flags_a_call_but_not_a_constant_or_get_last_error() {
        let text = "#define __HRESULT_FROM_WIN32(x) ((HRESULT)(x) > 0 ? (x) : (x))\n\
                    case __HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND): break;\n\
                    hr = __HRESULT_FROM_WIN32(GetLastError());\n\
                    hr = __HRESULT_FROM_WIN32(RegDeleteKeyW(key, path));\n\
                    hr = HRESULT_FROM_WIN32(RegDeleteKeyW(key, path));\n";
        assert_eq!(scan_c(text), vec![4]);
    }

    #[test]
    fn rust_flags_a_repeating_lowering_but_not_a_let_binding() {
        let lowered = "#[macro_export] macro_rules! HRESULT_FROM_WIN32 { ($p0:expr $(,)?) => \
                       { (if (($p0) as i32) > 0 { (($p0 & 0xFFFF) | (7 << 16)) as i32 } \
                       else { ($p0) as i32 }) }; }\n";
        assert_eq!(scan_rust(lowered), vec![1]);
        let shared = "macro_rules! HRESULT_FROM_WIN32 {\n    ($x:expr $(,)?) => {{\n        \
                      let __x = ($x) as i32;\n        if __x > 0 { __x } else { __x }\n    }};\n}\n\
                      macro_rules! __HRESULT_FROM_WIN32 { ($($t:tt)*) => { \
                      $crate::HRESULT_FROM_WIN32!($($t)*) }; }\n";
        assert!(scan_rust(shared).is_empty());
    }
}
