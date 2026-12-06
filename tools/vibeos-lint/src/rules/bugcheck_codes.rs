//! Literal kernel stop codes, including wrapped and suffixed integer spellings.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;
pub struct BugcheckCodes;
impl Rule for BugcheckCodes {
    fn name(&self) -> &'static str {
        "scan_bugcheck_codes"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        let index = corpus.c_twins();
        for file in corpus.rust_files() {
            if SKIP.is_match(&file.path.to_string_lossy()) {
                continue;
            }
            let hits = scan_text(&file.text);
            if hits.is_empty() {
                continue;
            }
            let fns =
                crate::twins::rust_functions(&crate::twins::blank_rust(&file.text), &file.path);
            for (line, literal) in hits {
                if c_twin_writes(&file.text, &file.path, &fns, line, &literal, index) {
                    continue;
                }
                out.push(format!(
                    "{}:{line}: bugcheck-code {literal}",
                    file.path.display()
                ));
            }
        }
        Ok(out)
    }
}
static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(bindgen_[a-z0-9_]+\.rs$|/target/|/\.responses/|/tests?/)").unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"//\s*nolint(?::\s*bugcheck-code\b|\s*$|:?\s*\()").unwrap());
static CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bKeBugCheck(?:Ex)?\s*\(").unwrap());
static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(0x[0-9A-Fa-f_]+|\d[\d_]*)(?:[ui](?:8|16|32|64|128|size))?\s*[,)]").unwrap()
});
/// The C twin of the enclosing function passes the SAME literal to KeBugCheck(Ex): ucx01000's
/// `KeBugCheckEx(0x144, ..)` is urbroute.cpp's own spelling, for a code bugcodes.mc does not
/// name. The rule keeps out INVENTED codes; a literal copied from the C is not one.
fn c_twin_writes(
    text: &str,
    path: &std::path::Path,
    fns: &[crate::twins::Function],
    line: usize,
    literal: &str,
    index: &crate::twins::CIndex,
) -> bool {
    let Some(value) = parse(literal) else {
        return false;
    };
    let at: usize = text.lines().take(line - 1).map(|l| l.len() + 1).sum();
    let Some(fun) = fns
        .iter()
        .find(|f| f.body_start <= at && at < f.body_start + f.body.len())
    else {
        return false;
    };
    index
        .get(&fun.name)
        .iter()
        .filter(|t| crate::twins::same_module(path, t))
        .any(|t| {
            scan_text(&t.body)
                .iter()
                .any(|(_, lit)| parse(lit) == Some(value))
        })
}

fn parse(literal: &str) -> Option<u64> {
    let l = literal.trim_end_matches('_').replace('_', "");
    match l.strip_prefix("0x").or_else(|| l.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => l.parse().ok(),
    }
}

fn scan_text(text: &str) -> Vec<(usize, String)> {
    let lines: Vec<_> = text.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if line.trim().starts_with("//") || line.trim().starts_with('*') {
            continue;
        }
        for m in CALL.find_iter(line) {
            let mut probe = &line[m.end()..];
            let mut probe_line = i;
            for ahead in 1..3 {
                if !probe.trim().is_empty() || i + ahead >= lines.len() {
                    break;
                }
                probe_line = i + ahead;
                probe = lines[probe_line];
            }
            let Some(hit) = NUMBER.captures(probe) else {
                continue;
            };
            if NOLINT.is_match(line) || NOLINT.is_match(lines[probe_line]) {
                continue;
            }
            out.push((i + 1, hit[1].into()));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_literal_the_c_twin_writes_is_not_invented() {
        use std::path::{Path, PathBuf};
        let c = "VOID UcxPrepare(PURB Urb)\n{\n    KeBugCheckEx(0x144, 0x807, 0, (ULONG_PTR)Urb, 0);\n}\n";
        let file =
            crate::SourceFile::new(PathBuf::from("drivers/usb/ucx01000/urbroute.cpp"), c.into());
        let index = crate::twins::CIndex::from_files([&file]);
        let path = Path::new("sdk/lib/rust/ucx01000-rust/src/ucx01000/urbroute_cpp_h.rs");
        let check = |rust: &str| {
            let fns = crate::twins::rust_functions(&crate::twins::blank_rust(rust), path);
            scan_text(rust)
                .into_iter()
                .filter(|(l, lit)| !c_twin_writes(rust, path, &fns, *l, lit, &index))
                .count()
        };
        let same = "unsafe extern \"C\" fn UcxPrepare(Urb: PURB) {\n    KeBugCheckEx(0x144, 0x807, 0, Urb as ULONG_PTR, 0);\n}\n";
        assert_eq!(check(same), 0);
        let other = same.replace("0x144", "0x44");
        assert_eq!(check(&other), 1);
    }

    #[test]
    fn scanner_control() {
        let bad = "#[no_mangle]\npub unsafe extern \"system\" fn Boom() {\n    // The literal that hid from this very scanner for six weeks (§9.120).\n    KeBugCheckEx(0x35u32, 0, 0, 0, 0);\n}\n";
        assert_eq!(scan_text(bad), vec![(4, "0x35".into())]);
        assert!(scan_text("#[no_mangle]\npub unsafe extern \"system\" fn Boom() {\n    KeBugCheckEx(ntkrnl_sys::bugcodes::INVALID_AFFINITY_SET, 0, 0, 0, 0);\n}\n").is_empty());
    }
    #[test]
    fn wrapping_suffixes_suppression_and_comment_lines() {
        assert_eq!(
            scan_text("KeBugCheckEx(\n\n0x1E_u32, 0);"),
            vec![(1, "0x1E_".into())]
        );
        assert!(scan_text("KeBugCheckEx(\n\n\n0x1E, 0);").is_empty());
        assert!(scan_text(
            "KeBugCheck(5usize); // nolint: bugcheck-code\n// KeBugCheck(5);\n* KeBugCheck(5);"
        )
        .is_empty());
        assert!(scan_text("KeBugCheck(\n5); // nolint (reviewed)").is_empty());
    }
}
