//! A string compare whose equality test is inverted against the C twin's.
//!
//! tftpd's processRequest picks text or binary mode with
//! `if (!strcasecmp(req.mode, "netascii") || !strcasecmp(req.mode, "ascii"))`; the translation
//! wrote `_stricmp(.., "netascii") != 0 || _stricmp(.., "ascii") != 0`, true for EVERY mode. So
//! octet transfers opened files "rt", stopped at the first 0x1A and rewrote CRLF -- found by the
//! modrun tftpd suite, never by smoke. The comparison compiles and reads plausibly either way.
//!
//! Per function, against the same-module C function of the same name: every call of a
//! string-compare function (`strcmp`, `_stricmp`, `lstrcmpi`, `wcscmp`, ...) whose arguments hold
//! a narrow string literal, keyed by that literal and classed EQ (`!f(..)`, `f(..) == 0`) or NE
//! (`f(..) != 0`, a bare truthy `f(..)` in a condition). Calls used any other way (assigned,
//! ordered with `<`/`>`) are not classed. A literal the two sides compare the same number of
//! times with different EQ/NE counts is reported. `// nolint: strcmp-polarity-vs-c (why)` on the
//! `fn` line suppresses. Baseline EMPTY.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub struct StrcmpPolarityVsC;
impl Rule for StrcmpPolarityVsC {
    fn name(&self) -> &'static str {
        "scan_strcmp_polarity_vs_c"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let index = c.c_twins();
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| CALL.is_match(&f.text))
            .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path, index, c)
                    .into_iter()
                    .map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
/// A string-compare call's name, up to its `(`.
static CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:_?str(?:case|n|ncase)?cmp|_?str(?:n)?i(?:cmp)|_?mbs(?:n)?i?cmp|_?wcs(?:n)?i?cmp|lstrcmpi?[AW]?|_?stricmp|_?strnicmp|_?wcsicmp|_?wcsnicmp|CompareStringA?)\s*\(").unwrap()
});
static LITERAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"b?"((?:\\.|[^"\\])*)""#).unwrap());
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bstrcmp-polarity-vs-c\b").unwrap());
static EQ_ZERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\)*\s*(?:as\s+[\w:]+\s*)*(==|!=)\s*0\b").unwrap());
static ORDERED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\)*\s*(?:as\s+[\w:]+\s*)*(?:<|>)").unwrap());
/// What may precede a bare truthy call in a C condition: `if (`, `while (`, `&&`, `||`, `?`.
static TRUTHY_BEFORE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\b(?:if|while)\s*\(|&&|\|\||\?)\s*\(*\s*$").unwrap());
static TRUTHY_AFTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\)*\s*(?:&&|\|\||\)|\?)").unwrap());

#[derive(Default, Clone, Copy, PartialEq, Debug)]
struct Tally {
    eq: usize,
    ne: usize,
}

/// The literal (NUL stripped) of each classed compare call in `raw`, with its polarity.
/// `blanked` is `raw` with strings and comments blanked (same byte offsets), used to find calls
/// and parentheses outside literals.
fn polarities(raw: &str, blanked: &str, c: bool) -> BTreeMap<String, Tally> {
    let mut out: BTreeMap<String, Tally> = BTreeMap::new();
    for m in CALL.find_iter(blanked) {
        let open = m.end() - 1;
        let Some(close) = match_paren(blanked, open) else {
            continue;
        };
        let Some(lit) = LITERAL.captures(&raw[open..close]) else {
            continue;
        };
        let lit = lit[1].trim_end_matches("\\0").to_owned();
        if lit.is_empty() {
            continue;
        }
        let before = &blanked[..m.start()];
        let after = &blanked[close + 1..];
        let negated = before.trim_end().ends_with('!') && !before.trim_end().ends_with("!=");
        let eq = if negated {
            Some(true)
        } else if let Some(z) = EQ_ZERO.captures(after) {
            Some(&z[1] == "==")
        } else if ORDERED.is_match(after) {
            None
        } else if c && TRUTHY_BEFORE.is_match(before) && TRUTHY_AFTER.is_match(after) {
            Some(false)
        } else {
            None
        };
        if let Some(eq) = eq {
            let t = out.entry(lit).or_default();
            if eq {
                t.eq += 1;
            } else {
                t.ne += 1;
            }
        }
    }
    out
}

/// The index of the `)` matching the `(` at `open`.
fn match_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, b) in text.bytes().enumerate().skip(open) {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b';' | b'{' | b'}' => return None,
            _ => {}
        }
    }
    None
}

fn scan(text: &str, path: &std::path::Path, index: &twins::CIndex, corpus: &Corpus) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let twins_here: Vec<_> = index
            .get(&fun.name)
            .iter()
            .filter(|t| twins::same_module(path, t))
            .collect();
        let [twin] = twins_here.as_slice() else {
            continue;
        };
        if lines
            .get(fun.line.saturating_sub(1))
            .is_some_and(|l| NOLINT.is_match(l))
        {
            continue;
        }
        let end = fun.body_start + fun.body.len();
        let Some(raw) = text.get(fun.body_start..end) else {
            continue;
        };
        let rust = polarities(raw, &fun.body, false);
        if rust.is_empty() {
            continue;
        }
        // The index keeps C bodies BLANKED (literals gone); the literal is the key, so read the
        // raw text at the same span -- blanking preserves offsets.
        let Some(c_file) = corpus.file(&twin.path) else {
            continue;
        };
        let Some(c_raw) = c_file
            .text
            .get(twin.body_start..twin.body_start + twin.body.len())
        else {
            continue;
        };
        let c = polarities(c_raw, &twin.body, true);
        for (lit, r) in &rust {
            let Some(ct) = c.get(lit) else { continue };
            if r.eq + r.ne == ct.eq + ct.ne && r != ct {
                out.push(format!(
                    "{}: [STRCMP_POLARITY] {}: \"{lit}\" compared equal {}x / not-equal {}x, the C ({}:{}) equal {}x / not-equal {}x -- an inverted `!strcmp`",
                    fun.line,
                    fun.name,
                    r.eq,
                    r.ne,
                    twin.path.display(),
                    twin.line,
                    ct.eq,
                    ct.ne
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pol(raw: &str, c: bool) -> BTreeMap<String, Tally> {
        let blanked = if c {
            twins::blank_c(raw)
        } else {
            twins::blank_rust(raw)
        };
        polarities(raw, &blanked, c)
    }

    #[test]
    fn tftpds_inverted_mode_test_differs_from_its_c() {
        let c = r#"if (!strcasecmp(req.mode, "netascii") || !strcasecmp(req.mode, "ascii")) x();"#;
        let bad = r#"if _stricmp(req.mode, b"netascii\0".as_ptr() as *const i8) != 0 || _stricmp(req.mode, b"ascii\0".as_ptr() as *const i8) != 0 { x(); }"#;
        let good = bad.replace("!= 0", "== 0");
        let c = pol(c, true);
        assert_eq!(c["netascii"], Tally { eq: 1, ne: 0 });
        assert_ne!(pol(bad, false)["netascii"], c["netascii"]);
        assert_eq!(pol(&good, false)["netascii"], c["netascii"]);
        assert_eq!(pol(&good, false)["ascii"], c["ascii"]);
    }

    #[test]
    fn truthy_c_and_unclassed_uses() {
        let c = r#"if (strcmp(a, "x")) f(); n = strcmp(b, "y"); if (strcmp(c, "z") < 0) g();"#;
        let p = pol(c, true);
        assert_eq!(p["x"], Tally { eq: 0, ne: 1 });
        assert!(!p.contains_key("y") && !p.contains_key("z"));
        let r = r#"if lstrcmpiA(a, b"x\0".as_ptr()) != 0 { f(); }"#;
        assert_eq!(pol(r, false)["x"], Tally { eq: 0, ne: 1 });
    }
}
