//! A translated condition replaced by a bare `true`/`false` literal, usually with the real
//! test parked in a comment (`if /* TODO: X not in bindgen */ false {`). It compiles and reads
//! like the C, but the branch is decided at translation time. mm/rmap.rs's
//! `MmGetSegmentRmap` lost the C's `MM_SEGMENT_INDELETE` check this way: page-out on another
//! CPU revived a segment that was being freed (amd64 pool corruption in process teardown).
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;
pub struct StubbedCondition;
fn scan_text(text: &str) -> Vec<usize> {
    // `if`/`while` (optionally `!`), then at least one block comment (the parked C test), then a
    // bool literal and `{`. A bare `if false {` is NOT flagged: it is usually a faithful `if (0)`,
    // a debug-channel check or `while (TRUE)` (141 such on 2026-12-18), and nothing tells it apart.
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(if|while)\s+!?\s*(/\*.*?\*/\s*)+(true|false)\s*\{").unwrap()
    });
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let code = line.split_once("//").map_or(line, |x| x.0);
            RE.is_match(code).then_some(i + 1)
        })
        .collect()
}
impl Rule for StubbedCondition {
    fn name(&self) -> &'static str {
        "scan_stubbed_condition"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files() {
            if f.path.to_string_lossy().contains("/target/") {
                continue;
            }
            for n in scan_text(&f.text) {
                out.push(format!("{}:{}: [STUBBED_CONDITION] condition is a bool literal with the real test parked in a comment -- translate the C's test (add the missing type/field) instead of deciding the branch at translation time", f.path.display(), n));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commented_stub_fires() {
        assert_eq!(scan_text("x;\n            if /* TODO: _CACHE_SECTION_PAGE_TABLE not in bindgen */ false {\n"), vec![2]);
    }
    #[test]
    fn negated_and_while_stubs_fire() {
        assert_eq!(scan_text("if !/* (*p).Flags & X */ false {\nwhile /* more() */ true {\n"), vec![1, 2]);
    }
    #[test]
    fn bare_literal_is_not_flagged() {
        assert!(scan_text("if false {\nif true {\nwhile true {\nif false { // TRACE_ON(shell)\n").is_empty());
    }
    #[test]
    fn real_conditions_are_stable() {
        assert!(scan_text("if flags & INDELETE != 0 {\nif is_true {\nif false_positive() {\nwhile done == false {\n").is_empty());
    }
    #[test]
    fn line_comment_is_skipped() {
        assert!(scan_text("// was: if /* TODO */ false {\n").is_empty());
    }
}
