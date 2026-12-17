//! C's `case A|B:` translated as the Rust pattern `(A | B)`.
//!
//! In C, `case BF_RIGHT|BF_LEFT:` is ONE label, the bitwise OR (5). In a Rust match arm,
//! `(BF_RIGHT | BF_LEFT)` is an or-pattern, "BF_RIGHT or BF_LEFT" (4 or 1). The combined
//! value then reaches the next arm that matches it, usually `_ => {}`. uxtheme's
//! draw_diag_edge had 17 of them across two switches, so diagonal edges with combined flags
//! drew no endpoints and filled no polygon. rustc noticed only the alternatives that repeated
//! an earlier arm (14 unreachable_patterns, under a crate-wide allow), never the lost values
//! (scan_bind_all_matches, 2026-12-13).
//!
//! The parentheses are the fingerprint: as one alternative of an arm, `(A | B)` means
//! exactly `A | B`, so Rust never needs them, and a translation that wrote them was
//! transcribing C's expression. Found: an alternative of a match-arm pattern that is a bare
//! parenthesized `|`-group of paths. Fix: name the value, `const A_B: T = A | B;`, and match
//! that (Rust has no stable bitwise OR in patterns). Reported by `scan_case_bitor_pattern`,
//! whose C-label cross-check reads only unparenthesized arms (`A | B =>`) and so missed
//! uxtheme; this half needs no C.
use crate::twins::{blank_rust, match_brace};
use regex::Regex;
use std::sync::LazyLock;

static MATCH_KW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bmatch\b").unwrap());
static GROUP: LazyLock<Regex> = LazyLock::new(|| {
    let path = r"[A-Za-z_]\w*(?:\s*::\s*[A-Za-z_]\w*)*";
    Regex::new(&format!(r"^\(\s*{path}(?:\s*\|\s*{path})+\s*\)$")).unwrap()
});

/// (line, text) of every parenthesized or-group alternative in `text`'s match arms.
pub fn sites(text: &str) -> Vec<(usize, String)> {
    let blank = blank_rust(text);
    let b = blank.as_bytes();
    let line_of = |at: usize| text[..at].bytes().filter(|&c| c == b'\n').count() + 1;
    let mut out = Vec::new();
    for m in MATCH_KW.find_iter(&blank) {
        let Some(open) = scrutinee_end(b, m.end()) else {
            continue;
        };
        let Some(close) = match_brace(&blank, open) else {
            continue;
        };
        for (lo, hi) in arm_heads(b, open + 1, close - 1) {
            for (alo, ahi) in alternatives(b, lo, hi) {
                let alt = blank[alo..ahi].trim();
                if GROUP.is_match(alt) {
                    let at = alo + (blank[alo..ahi].len() - blank[alo..ahi].trim_start().len());
                    let shown: String = text[at..at + alt.len()]
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push((line_of(at), shown));
                }
            }
        }
    }
    out
}

/// The `{` opening the match body: the first one outside brackets after the scrutinee.
fn scrutinee_end(b: &[u8], from: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &c) in b.iter().enumerate().skip(from) {
        match c {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'{' if depth == 0 => return Some(i),
            b';' | b'}' if depth == 0 => return None,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    None
}

/// Each arm's pattern span (attributes and guard removed) in the body `lo..hi`.
fn arm_heads(b: &[u8], lo: usize, hi: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = lo;
    while i < hi {
        while i < hi && (b[i].is_ascii_whitespace() || b[i] == b',') {
            i += 1;
        }
        // Outer attributes on the arm.
        while i + 1 < hi && b[i] == b'#' && b[i + 1] == b'[' {
            let mut depth = 0i32;
            while i < hi {
                match b[i] {
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            while i < hi && b[i].is_ascii_whitespace() {
                i += 1;
            }
        }
        if i >= hi {
            break;
        }
        let start = i;
        let mut depth = 0i32;
        let mut arrow = None;
        let mut guard = None;
        while i + 1 < hi + 1 && i < hi {
            match b[i] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b'=' if depth == 0 && b.get(i + 1) == Some(&b'>') => {
                    arrow = Some(i);
                    break;
                }
                b'i' if depth == 0
                    && guard.is_none()
                    && b.get(i + 1) == Some(&b'f')
                    && i > start
                    && b[i - 1].is_ascii_whitespace()
                    && b.get(i + 2)
                        .is_some_and(|c| !(c.is_ascii_alphanumeric() || *c == b'_')) =>
                {
                    guard = Some(i);
                }
                _ => {}
            }
            i += 1;
        }
        let Some(arrow) = arrow else { break };
        out.push((start, guard.unwrap_or(arrow)));
        // Skip the arm's body: a block, or an expression up to the next top-level `,`.
        i = arrow + 2;
        while i < hi && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < hi && b[i] == b'{' {
            let text = std::str::from_utf8(b).unwrap_or("");
            i = match_brace(text, i).unwrap_or(hi);
        } else {
            let mut depth = 0i32;
            while i < hi {
                match b[i] {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => depth -= 1,
                    b',' if depth == 0 => break,
                    _ => {}
                }
                i += 1;
            }
        }
    }
    out
}

/// The `|`-separated alternatives of the pattern `lo..hi` (top level only).
fn alternatives(b: &[u8], lo: usize, hi: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, lo);
    for i in lo..hi {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'|' if depth == 0 => {
                out.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push((start, hi));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<usize> {
        sites(text).into_iter().map(|s| s.0).collect()
    }

    #[test]
    fn a_c_case_or_written_as_a_parenthesized_or_pattern_is_reported() {
        // uxtheme's draw_diag_edge, before the fix.
        let text = "fn f(u: u32) {\n    match u & BF_RECT {\n        0 | BF_LEFT => {}\n        \
                    BF_TOP | BF_RIGHT\n        | (BF_RIGHT | BF_LEFT)\n        | BF_RECT => {}\n        \
                    (BF_DIAGONAL | ffi::BF_TOP) if u > 2 => g(),\n        _ => {}\n    }\n}\n";
        assert_eq!(lines(text), vec![5, 7]);
        assert_eq!(sites(text)[0].1, "(BF_RIGHT | BF_LEFT)");
    }

    #[test]
    fn ordinary_or_patterns_and_expressions_are_not() {
        for text in [
            "fn f(u: u32) { match u { A | B => {} _ => {} } }",
            // An expression argument spanning lines (listview's SWP flags).
            "fn f() { g(1,\n    (SWP_DRAWFRAME | SWP_NOMOVE)\n); }",
            // Inside a tuple-struct or tuple pattern the parens belong to it.
            "fn f(x: Option<u8>) { match x { Some(A | B) => {} (C | D, E) => {} _ => {} } }",
            // A bitwise OR in an arm BODY or guard is an expression.
            "fn f(u: u32) { match u { X => g(A | B), Y if u == (A | B) => {}, _ => { (A | B); } } }",
            // A tuple scrutinee.
            "fn f() { match (A | B) { _ => {} } }",
        ] {
            assert!(sites(text).is_empty(), "{text}: {:?}", sites(text));
        }
    }

    #[test]
    fn nested_matches_and_arm_attributes_are_walked() {
        let text = "fn f(u: u32) {\n    match u {\n        #[cfg(x)]\n        (A | B) => {}\n        \
                    _ => match u {\n            (C | D) => {}\n            _ => {}\n        },\n    }\n}\n";
        assert_eq!(lines(text), vec![4, 6]);
    }
}
