//! An `if`/`while` condition whose `&&` (or `||`) chain repeats the SAME comparison twice.
//!
//! In a chain of one connective a repeated operand is always redundant, so it is either dead
//! code or, the case this exists for, a translation that collapsed DISTINCT operands into one.
//! riched20's EM_GETCHARFORMAT accepted four sizes in the C (CHARFORMATA, CHARFORMATW,
//! CHARFORMAT2A, CHARFORMAT2W). The Rust compared `cbSize` against
//! `size_of::<CHARFORMAT2W>()` four times, so every A or CHARFORMAT1 request returned 0, and
//! Wine's editor suite failed 1544 tests against the C's 83. It type-checks, it links, and
//! rustc says nothing.
//!
//! An operand that CALLS something (other than `size_of::<T>()`, `.is_null()`) is skipped: a
//! call may have side effects, so `chop_blank(&str) || chop_blank(&str)` (cmd's strtoclr.c,
//! skip a blank then the word after it) repeats on purpose.
//!
//! Only comparisons are considered (`==`, `!=`, `<`, `>`, `<=`, `>=`), and only chains with a
//! single connective at their top level: `a && b || a && c` legitimately repeats `a`.
use crate::{Corpus, Rule, SourceSet};
use std::collections::BTreeMap;

pub struct DuplicateConditions;
const INPUTS: &[SourceSet] =
    &[
        SourceSet::tree("duplicate-conditions-rust", &["sdk/lib/rust"], &["rs"], &[])
            .with_pruning(&["target", ".responses"])
            .with_inputs(),
    ];

/// Comments (and, when `strings`, string literal contents) blanked to spaces; newlines kept,
/// so byte offsets and line numbers still match the file. Structure is read from the full
/// mask; operand IDENTITY from the comments-only one, or `b"foo"` and `b"bar"` would compare
/// equal.
fn mask(text: &str, strings: bool) -> Vec<u8> {
    let b = text.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for c in &mut out[from..to] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    while i < b.len() {
        if b[i..].starts_with(b"//") {
            let end = b[i..]
                .iter()
                .position(|&c| c == b'\n')
                .map_or(b.len(), |n| i + n);
            blank(&mut out, i, end);
            i = end;
        } else if b[i..].starts_with(b"/*") {
            let (mut j, mut depth) = (i + 2, 1);
            while j < b.len() && depth > 0 {
                if b[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if b[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank(&mut out, i, j);
            i = j;
        } else if b[i] == b'"' {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            if strings {
                blank(&mut out, i + 1, j.min(b.len()));
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The condition after the `if`/`while` keyword at `at` (exclusive of the keyword): up to the
/// `{` that opens its block at bracket depth 0.
fn condition(m: &[u8], at: usize) -> Option<&[u8]> {
    let mut depth = 0i32;
    for (k, &c) in m[at..].iter().enumerate() {
        match c {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'{' if depth == 0 => return Some(&m[at..at + k]),
            b';' | b'}' if depth <= 0 => return None,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    None
}

/// Split `cond` at its top-level `&&` / `||`. None when both connectives appear at the top
/// level (a mixed chain may repeat an operand on purpose).
fn operands(cond: &[u8], ident: &[u8]) -> Option<Vec<(String, bool)>> {
    let mut parts = vec![];
    let (mut depth, mut start, mut i) = (0i32, 0, 0);
    let (mut and, mut or) = (false, false);
    while i < cond.len() {
        match cond[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'&' | b'|' if depth == 0 && cond.get(i + 1) == Some(&cond[i]) => {
                if cond[i] == b'&' {
                    and = true
                } else {
                    or = true
                }
                parts.push(start..i);
                i += 2;
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(start..cond.len());
    if and && or || parts.len() < 2 {
        return None;
    }
    Some(
        parts
            .into_iter()
            .map(|r| {
                let cmp = is_comparison(&String::from_utf8_lossy(&cond[r.clone()]));
                let s: String = String::from_utf8_lossy(&ident[r])
                    .split_whitespace()
                    .collect();
                let mut s = s.as_str();
                while s.starts_with('(') && s.ends_with(')') && balanced(&s[1..s.len() - 1]) {
                    s = &s[1..s.len() - 1];
                }
                (s.to_owned(), cmp)
            })
            .collect(),
    )
}

fn balanced(s: &str) -> bool {
    let mut d = 0i32;
    for c in s.bytes() {
        match c {
            b'(' => d += 1,
            b')' => {
                d -= 1;
                if d < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    d == 0
}

/// A relational operator, on the operand's RAW text: `==`, `!=`, `<=`, `>=`, or a `<` / `>`
/// with whitespace on both sides (a binary operator as written; `size_of::<T>()` and `->`
/// never are).
fn calls(op: &str) -> bool {
    let pure = op.replace(".is_null()", "");
    let b = pure.as_bytes();
    (1..b.len()).any(|i| b[i] == b'(' && (is_word(b[i - 1]) || b[i - 1] == b'!'))
}

fn is_comparison(raw: &str) -> bool {
    ["==", "!=", "<=", ">=", " < ", " > "]
        .iter()
        .any(|t| raw.contains(t))
}

pub fn findings(text: &str) -> Vec<(usize, String)> {
    let m = mask(text, true);
    let idm = mask(text, false);
    let mut out = vec![];
    for kw in [&b"if"[..], &b"while"[..]] {
        let mut i = 0;
        while let Some(p) = m[i..].windows(kw.len()).position(|w| w == kw) {
            let at = i + p;
            i = at + kw.len();
            let before = if at > 0 { m[at - 1] } else { b' ' };
            let after = m.get(i).copied().unwrap_or(b' ');
            if is_word(before) || before == b'#' || !after.is_ascii_whitespace() {
                continue;
            }
            let rest = &m[i..];
            let first = rest
                .iter()
                .position(|c| !c.is_ascii_whitespace())
                .unwrap_or(0);
            if rest[first..].starts_with(b"let")
                && rest.get(first + 3).is_some_and(|c| !is_word(*c))
            {
                continue;
            }
            let Some(cond) = condition(&m, i) else {
                continue;
            };
            let Some(ops) = operands(cond, &idm[i..i + cond.len()]) else {
                continue;
            };
            let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
            for (op, cmp) in &ops {
                if *cmp && !calls(op) {
                    *seen.entry(op.as_str()).or_default() += 1;
                }
            }
            let dup = seen.into_iter().find(|(_, n)| *n > 1);
            if let Some((op, n)) = dup {
                let line = text[..at].bytes().filter(|&c| c == b'\n').count() + 1;
                out.push((line, format!("`{op}` x{n}")));
            }
        }
    }
    out.sort();
    out
}

impl Rule for DuplicateConditions {
    fn name(&self) -> &'static str {
        "scan_duplicate_conditions"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if p.contains("/target/") || p.contains("/.responses/") {
                continue;
            }
            for (line, what) in findings(&f.text) {
                out.push(format!(
                    "{}:{}: [DUPLICATE_CONDITION] {what} in one `&&`/`||` chain -- redundant at best; \
                     a translation that collapsed DISTINCT C operands (riched20 EM_GETCHARFORMAT: \
                     four sizes became four CHARFORMAT2W) reads exactly like this. Check the C.",
                    f.path.display(),
                    line
                ));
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
    use super::findings;

    #[test]
    fn collapsed_size_chain_is_flagged() {
        let src = "fn f() {\n    if (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2W>() as usize\n        && (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2W>() as usize\n    {\n        return 0;\n    }\n}\n";
        let f = findings(src);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 2);
    }

    #[test]
    fn distinct_operands_and_mixed_chains_pass() {
        let src = "fn f() {\n    if a.x != size_of::<A>() && a.x != size_of::<W>() { }\n    if a == 1 && b || a == 1 && c { }\n    while i < n && i < n2 { }\n    if let Some(x) = y { }\n}\n";
        assert!(findings(src).is_empty(), "{:?}", findings(src));
    }

    #[test]
    fn non_comparisons_and_comments_are_ignored() {
        let src = "fn f() {\n    if s == b\"a\" || s == b\"b\" { }\n    // if a == 1 && a == 1 {\n    if ready() && ready() { }\n    if f(&mut s) != 0 || f(&mut s) != 0 { }\n    let s = \"if a == 1 && a == 1 {\";\n}\n";
        assert!(findings(src).is_empty(), "{:?}", findings(src));
    }

    #[test]
    fn while_and_parenthesised_duplicates_are_flagged() {
        let src = "fn f() {\n    while (x == 0) || x == 0 { }\n}\n";
        assert_eq!(findings(src).len(), 1);
    }
}
