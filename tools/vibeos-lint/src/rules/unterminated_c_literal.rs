//! A Rust string literal with no NUL handed to C as a `char *`.
//!
//! `"%s"` and `b"%s"` are not NUL-terminated (only `c"%s"` is), and rustc packs literals end
//! to end, so `printf(b"%s".as_ptr() as *const i8, ..)` reads on into the NEXT literal. arp
//! shipped five (`_tprintf(_T!("  %-22s").as_ptr() ..)`, `_putts(_T!("").as_ptr() ..)`, its
//! `_T!` being the identity macro of an ANSI module); the tree held 28 across 15 files, among
//! them msgina's `ERR!`, scsiport's ISR `DbgPrint` and cdrom's exclusive-access traces.
//! Found while installfreeldr's `_T("..")` translations were being lowered (2026-12-05).
//!
//! Fix: end it with `\0`, or spell it `c".."`. `// nolint: unterminated-c-literal (why)` on
//! the line suppresses. Baseline EMPTY.

use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct UnterminatedCLiteral;

const INPUTS: &[SourceSet] = &[SourceSet::tree(
    "unterminated-c-literal-rust",
    &["sdk/lib/rust"],
    &["rs"],
    &[],
)
.with_inputs()];

/// A `"..."`/`b"..."` literal (not `c"..."`, not raw) whose pointer is cast to a C char pointer.
static CAST: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r#"(?:^|[^\w"])b?"((?:[^"\\]|\\.)*)"\)?\.as_ptr\(\)\s*as\s+\*(?:const|mut)\s+(?:[\w:]+::)?(?:c_char|i8|u8|TCHAR|CHAR|CCHAR)\b"#,
    )
    .unwrap()
});

fn scan(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| {
            !l.trim_start().starts_with("//")
                && !l.contains("nolint: unterminated-c-literal")
                && CAST
                    .captures_iter(l)
                    .any(|c| !c[1].ends_with("\\0") && !c[1].ends_with("\\x00"))
        })
        .map(|(i, _)| i + 1)
        .collect()
}

impl Rule for UnterminatedCLiteral {
    fn name(&self) -> &'static str {
        "scan_unterminated_c_literal"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.sources("unterminated-c-literal-rust") {
            let rel = file.path.to_string_lossy().replace('\\', "/");
            if rel.contains("/target/") || rel.contains("/.responses/") {
                continue;
            }
            for line in scan(&file.text) {
                out.push(format!(
                    "{rel}:{line}: [UNTERMINATED_C_LITERAL] a string literal with no NUL handed to C as a char pointer -- C reads on into the next literal: end it with \\0, or use c\"..\""
                ));
            }
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arps_unterminated_formats_are_flagged() {
        let bad = "    _tprintf(_T!(\"  %-22s\").as_ptr() as *const TCHAR, x);\n    _putts(_T!(\"\").as_ptr() as *const TCHAR);\n    ERR!(b\"failed!\\n\".as_ptr() as *const i8);\n    f(\"x\".as_ptr() as *const core::ffi::c_char);\n";
        assert_eq!(scan(bad), vec![1, 2, 3, 4]);
    }

    #[test]
    fn terminated_and_c_literals_are_not() {
        let good = "printf(b\"%s\\0\".as_ptr() as *const i8, p);\nf(c\"x\".as_ptr() as *const i8);\n_putts(_T!(\"\\0\").as_ptr() as *const TCHAR);\nlet w = \"ab\".as_ptr() as *const u16;\n// printf(b\"%s\".as_ptr() as *const i8)\ng(b\"a\\x00\".as_ptr() as *const u8);\n";
        assert!(scan(good).is_empty());
    }
}
