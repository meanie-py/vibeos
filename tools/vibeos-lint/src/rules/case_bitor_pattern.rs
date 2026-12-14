//! Detect a C `case A | B:` translated as Rust's alternative `A | B` pattern, by the C
//! `case` labels the arm spells, and in its parenthesized form `(A | B)` by shape alone
//! (`or_pattern_bitor.rs`).
use crate::{lexical, regexes::cached, Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub struct CaseBitorPattern;
impl Rule for CaseBitorPattern {
    fn name(&self) -> &'static str {
        "scan_case_bitor_pattern"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[
            SourceSet::tracked("case-repo", &["c", "cpp", "h"], &[]),
            SourceSet::tree("case-inputs", &["sdk/lib/rust"], &["c", "cpp"], &[]).with_inputs(),
        ];
        SETS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut labels = BTreeSet::new();
        for file in corpus.sources("case-repo") {
            if has_c_case_prefix(&file.text) {
                labels.extend(c_bitor_labels(&file.text));
            }
        }
        for file in corpus.sources("case-inputs") {
            labels.extend(c_bitor_labels(&file.text));
        }
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            // `(A | B)` as one alternative of an arm: C's `case A|B:` transcribed with its
            // parentheses, which the label cross-check below cannot read (uxtheme's
            // draw_diag_edge, 17 cases, 2026-12-13). Needs no C: Rust never needs them.
            if file.text.contains("match") && file.text.contains('|') {
                for (line, group) in super::or_pattern_bitor::sites(&file.text) {
                    if file
                        .text
                        .lines()
                        .nth(line - 1)
                        .is_some_and(|l| l.contains("nolint: case-bitor-pattern"))
                    {
                        continue;
                    }
                    out.push(format!(
                        "{}: or-pattern `{group}` is a C `case` that ORs them into one value \
                         (parenthesized: name the value, `const X: T = A | B;`, and match that)",
                        if file.resolved_path().is_absolute() {
                            &file.path
                        } else {
                            file.resolved_path()
                        }
                        .display()
                    ));
                }
            }
            for (_line, alts) in scan_text(&file.text, &labels) {
                out.push(format!(
                    "{}: or-pattern `{alts}` is a C `case` that ORs them into one value",
                    if file.resolved_path().is_absolute() {
                        &file.path
                    } else {
                        file.resolved_path()
                    }
                    .display()
                ));
            }
        }
        Ok(out)
    }
}
struct Patterns {
    comments: Regex,
    c_case_prefix: Regex,
    c_case: Regex,
    arm: Regex,
    matches: Regex,
}
fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| {
        let ident = r"[A-Za-z_]\w*";
        let path = format!(r"{ident}(?:::{ident})*");
        Patterns {
            comments: cached(r"(?s)//[^\n]*|/\*.*?\*/").unwrap(),
            c_case_prefix: cached(r"\bcase\s+\(?\s*\w+\s*\|").unwrap(),
            c_case: cached(&format!(r"\bcase\s+\(?\s*({ident}(?:\s*\|\s*{ident})+)\s*\)?\s*:")).unwrap(),
            arm: cached(&format!(r"(?m)(?:^|[{{,])[ \t]*({path}(?:\s*\|\s*{path})+)\s*(?:=>|\bif\b)")).unwrap(),
            matches: cached(&format!(r"\bmatches!\s*\([^,()]*(?:\([^()]*\)[^,()]*)*,\s*({path}(?:\s*\|\s*{path})+)\s*[,)]")).unwrap(),
        }
    })
}
fn blank(m: &regex::Match<'_>) -> String {
    m.as_str()
        .chars()
        .map(|c| if c == '\n' { '\n' } else { ' ' })
        .collect()
}
fn last_segment(p: &str) -> String {
    p.trim().rsplit("::").next().unwrap_or("").to_owned()
}
fn idents(expr: &str) -> BTreeSet<String> {
    expr.split('|').map(last_segment).collect()
}
/// The C `case` label an arm's alternatives spell, if any. The whole arm can be one label
/// (`case A|B:` -> `A | B =>`), or C FALLTHROUGH cases merged into one arm put several labels
/// side by side: mapi32's PROP_IsBadAccess `case RO|CLEAN: case RO|DIRTY: case RW|CLEAN:
/// case RW|DIRTY:` became `RO | CLEAN | RO | DIRTY | RW | CLEAN | RW | DIRTY =>`, whose
/// identifier SET equals no label, so an exact-set test missed it and SetPropAccess accepted
/// the bare flags and refused every valid combination. A label counts when its members are a
/// contiguous run of the arm's alternatives.
fn folded_label(arm: &str, labels: &BTreeSet<BTreeSet<String>>) -> Option<BTreeSet<String>> {
    let seq: Vec<String> = arm.split('|').map(last_segment).collect();
    let whole: BTreeSet<String> = seq.iter().cloned().collect();
    if whole.len() >= 2 && labels.contains(&whole) {
        return Some(whole);
    }
    for width in 2..seq.len() {
        for window in seq.windows(width) {
            let set: BTreeSet<String> = window.iter().cloned().collect();
            if set.len() == width && labels.contains(&set) {
                return Some(set);
            }
        }
    }
    None
}
fn has_c_case_prefix(text: &str) -> bool {
    text.lines()
        .any(|line| patterns().c_case_prefix.is_match(line))
}
fn c_bitor_labels(text: &str) -> BTreeSet<BTreeSet<String>> {
    let code = patterns()
        .comments
        .replace_all(text, |caps: &regex::Captures| blank(&caps.get(0).unwrap()));
    patterns()
        .c_case
        .captures_iter(&code)
        .filter_map(|cap| {
            let m = cap.get(0)?;
            if code[m.end()..].starts_with(':') {
                return None;
            }
            Some(idents(cap.get(1)?.as_str()))
        })
        .collect()
}
fn scan_text(text: &str, labels: &BTreeSet<BTreeSet<String>>) -> Vec<(usize, String)> {
    if !patterns()
        .arm
        .captures_iter(text)
        .any(|c| folded_label(c.get(1).unwrap().as_str(), labels).is_some())
        && !patterns()
            .matches
            .captures_iter(text)
            .any(|c| folded_label(c.get(1).unwrap().as_str(), labels).is_some())
    {
        return Vec::new();
    }
    let code = lexical::strip_noise(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut hits = BTreeSet::new();
    for regex in [&patterns().arm, &patterns().matches] {
        for cap in regex.captures_iter(&code) {
            let Some(group) = cap.get(1) else {
                continue;
            };
            let Some(alts) = folded_label(group.as_str(), labels) else {
                continue;
            };
            let line = code[..group.start()]
                .bytes()
                .filter(|b| *b == b'\n')
                .count()
                + 1;
            if lines
                .get(line - 1)
                .is_some_and(|s| s.contains("nolint: case-bitor-pattern"))
            {
                continue;
            }
            hits.insert((line, alts.into_iter().collect::<Vec<_>>().join(" | ")));
        }
    }
    hits.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: &str = r#"
switch (action) {
case TVGN_CARET|TVSI_NOSINGLEEXPAND:   /* one value: the OR */
case (A_FLAG | B_FLAG | C_FLAG):
    break;
case PLAIN:
case OTHER:
    break;
}
"#;
    #[test]
    fn c_labels_are_or_expressions_only() {
        let labels = c_bitor_labels(C);
        assert!(labels.contains(
            &["TVGN_CARET", "TVSI_NOSINGLEEXPAND"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        ));
        assert!(labels.contains(
            &["A_FLAG", "B_FLAG", "C_FLAG"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        ));
        assert!(!labels.contains(&["PLAIN", "OTHER"].into_iter().map(str::to_owned).collect()));
    }
    #[test]
    fn or_patterns_and_matches_are_flagged() {
        let rust = "\nmatch action {\n TVGN_CARET | TVSI_NOSINGLEEXPAND => {}\n crate::A_FLAG\n | B_FLAG\n | C_FLAG => {}\n _ => {}\n}\nlet b = matches!(action, TVGN_CARET | TVSI_NOSINGLEEXPAND);\n";
        assert_eq!(
            scan_text(rust, &c_bitor_labels(C)),
            vec![
                (3, "TVGN_CARET | TVSI_NOSINGLEEXPAND".into()),
                (4, "A_FLAG | B_FLAG | C_FLAG".into()),
                (9, "TVGN_CARET | TVSI_NOSINGLEEXPAND".into())
            ]
        );
    }
    #[test]
    fn fallthrough_labels_merged_into_one_arm_are_flagged() {
        let c = "switch (a) {\ncase RO|CLEAN:\ncase RO|DIRTY:\ncase RW|CLEAN:\ncase RW|DIRTY:\n    return FALSE;\n}\n";
        let rust = "\nmatch a {\n RO | CLEAN\n | RO | DIRTY\n | RW | CLEAN\n | RW | DIRTY => {}\n _ => {}\n}\n";
        assert_eq!(
            scan_text(rust, &c_bitor_labels(c)),
            vec![(3, "CLEAN | RO".into())]
        );
        // Plain fallthrough of single labels stays clean.
        let plain = "\nmatch a {\n RO | RW | CLEAN => {}\n _ => {}\n}\n";
        let c2 =
            "switch (a) {\ncase RO:\ncase RW:\ncase CLEAN:\n break;\ncase RW|DIRTY: break;\n}\n";
        assert!(scan_text(plain, &c_bitor_labels(c2)).is_empty());
    }
    #[test]
    fn guards_comments_nolint_and_unmatched_pairs_are_clean() {
        let rust = "\nmatch action {\n x if x == TVGN_CARET | TVSI_NOSINGLEEXPAND => {}\n PLAIN | OTHER => {}\n TVGN_CARET | TVSI_NOSINGLEEXPAND => {} // nolint: case-bitor-pattern (C lists both)\n // TVGN_CARET | TVSI_NOSINGLEEXPAND => {}\n _ => {}\n}\nlet m = TVGN_CARET | TVSI_NOSINGLEEXPAND;\n";
        assert!(scan_text(rust, &c_bitor_labels(C)).is_empty());
    }
    #[test]
    fn scanner_control_fixture_bad_and_good() {
        let c = "switch (action) {\ncase TVGN_CARET|TVSI_NOSINGLEEXPAND:\n    bSingleExpand = FALSE;\n    break;\n}\n";
        let bad = "unsafe fn select(action: u32) {\n    match action {\n        TVGN_CARET | TVSI_NOSINGLEEXPAND => { single = 0; }\n        _ => {}\n    }\n}\n";
        let good = "unsafe fn select(action: u32) {\n    match action {\n        x if x == TVGN_CARET | TVSI_NOSINGLEEXPAND => { single = 0; }\n        _ => {}\n    }\n}\n";
        assert_eq!(
            scan_text(bad, &c_bitor_labels(c)),
            vec![(3, "TVGN_CARET | TVSI_NOSINGLEEXPAND".into())]
        );
        assert!(scan_text(good, &c_bitor_labels(c)).is_empty());
    }
    #[test]
    fn comment_colon_and_string_noise_do_not_add_c_labels() {
        // Python c_bitor_labels masks comments only; it intentionally sees this string label.
        assert!(c_bitor_labels("// case X|Y:\nconst char *s=\"case P|Q:\";")
            .contains(&["P", "Q"].into_iter().map(str::to_owned).collect()));
        assert!(has_c_case_prefix("/* case A|B: */ case C;"));
        assert!(c_bitor_labels("case (A | B): break;")
            .contains(&["A", "B"].into_iter().map(str::to_owned).collect()));
        assert!(scan_text("let s = \"A | B =>\";\n", &c_bitor_labels(C)).is_empty());
    }
}
