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
//!
//! A wide literal sealed by `rustconv translate --seal-wide` reaches the Rust as a
//! `RUSTCONV_WSTR_<hash>` static (`[u16; N]` code units), not as text. Its name is
//! content-addressed, so the corpus-wide map from name to decoded text is exact, and such an
//! argument is keyed by that text -- the same key as the C's `L"..."`. dxdiagn shipped
//! `!lstrcmpW(L"conf.exe", name)` as `lstrcmpW(RUSTCONV_WSTR_.., name) != 0` (NetMeeting
//! "running" whenever any other process was), past this rule, because only narrow literals
//! were keys.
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
        let wide = sealed_wide(c.rust_files().map(|f| f.text.as_str()));
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| CALL.is_match(&f.text))
            .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path, index, c, &wide)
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
/// A sealed wide literal used as an argument.
static SEALED_USE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bRUSTCONV_WSTR_([0-9A-Fa-f]+)\b").unwrap());
/// A sealed wide literal's definition: `static RUSTCONV_WSTR_<hash>: [u16; N] = [0x0063u16, ..];`
static SEALED_DEF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"static\s+RUSTCONV_WSTR_([0-9A-Fa-f]+)\s*:\s*\[u16;\s*\d+\]\s*=\s*\[([^\]]*)\]").unwrap()
});
static CODE_UNIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"0x([0-9A-Fa-f]+)(?:u16)?").unwrap());

/// Hash -> text of every sealed wide literal defined in `texts` (the trailing NUL dropped). A
/// definition that is not plain hex code units is left out, so its uses stay unkeyed.
fn sealed_wide<'a>(texts: impl Iterator<Item = &'a str>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for text in texts.filter(|t| t.contains("RUSTCONV_WSTR_")) {
        for d in SEALED_DEF.captures_iter(text) {
            let units: Option<Vec<u16>> = d[2]
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| {
                    CODE_UNIT
                        .captures(s)
                        .filter(|m| m.get(0).is_some_and(|m| m.as_str() == s))
                        .and_then(|m| u16::from_str_radix(&m[1], 16).ok())
                })
                .collect();
            let Some(mut units) = units else { continue };
            while units.last() == Some(&0) {
                units.pop();
            }
            if let Ok(s) = String::from_utf16(&units) {
                out.insert(d[1].to_ascii_uppercase(), s);
            }
        }
    }
    out
}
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

impl Tally {
    fn add(&mut self, eq: bool) {
        if eq {
            self.eq += 1;
        } else {
            self.ne += 1;
        }
    }
}

/// One literal's classed compares: as written (`raw`), with a `continue`/`break` guard counted
/// inverted (`norm`), and whether any went through a `!(f(..) == 0)` (`wrapped`).
#[derive(Default, Clone, Copy, PartialEq, Debug)]
struct Seen {
    raw: Tally,
    norm: Tally,
    wrapped: bool,
}

/// The rest of an `if` condition, then a body that is only `continue;`/`break;` -- labelled
/// too: a translated do-while spells C's `continue` as `break 'body;` (tree's HasSubFolder).
static GUARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^;{}]*\{?\s*(?:continue|break)(?:\s+'\w+)?\s*;").unwrap());

/// The literal (NUL stripped) of each classed compare call in `raw`, with its polarity.
/// `blanked` is `raw` with strings and comments blanked (same byte offsets), used to find calls
/// and parentheses outside literals.
fn polarities(
    raw: &str,
    blanked: &str,
    c: bool,
    wide: &BTreeMap<String, String>,
) -> BTreeMap<String, Seen> {
    let mut out: BTreeMap<String, Seen> = BTreeMap::new();
    for m in CALL.find_iter(blanked) {
        let open = m.end() - 1;
        let Some(close) = match_paren(blanked, open) else {
            continue;
        };
        let args = &raw[open..close];
        let lit = if let Some(l) = LITERAL.captures(args) {
            l[1].trim_end_matches("\\0").to_owned()
        } else if let Some(text) = (!c)
            .then(|| SEALED_USE.captures(args))
            .flatten()
            .and_then(|h| wide.get(&h[1].to_ascii_uppercase()))
        {
            text.clone()
        } else {
            continue;
        };
        if lit.is_empty() {
            continue;
        }
        let before = &blanked[..m.start()];
        let after = &blanked[close + 1..];
        let negated = before.trim_end().ends_with('!') && !before.trim_end().ends_with("!=");
        // A zero test wrapped in a negated group, `!(f(..) == 0)`, is classed with the `!`
        // applied. It is either a negated test (wbemprox's eval_boolcmp writes
        // `!wcsicmp(v, L"True")` as `!(wcsicmp(..) != 0)`) or c2rust's inverted branch (quartz
        // lowers `if (!wcscmp(k, L"Extensions")) continue;` to `if !(wcscmp(..) == 0) { rest }`).
        // The guard normalization below tells those apart; leaving the shape unclassed instead
        // hid a real inversion, fusion's `!(strcmp(v, "v4.0.30319") == 0)` for the C's `!strcmp`.
        let wrapped = {
            let b = before.trim_end();
            b.ends_with("!(") && !b.ends_with("!=(")
        };
        let mut wrapped_exactly = false;
        let eq = if negated {
            Some(true)
        } else if let Some(z) = EQ_ZERO.captures(after) {
            let closes = after[z.get(0).map_or(0, |m| m.end())..].trim_start().starts_with(')');
            wrapped_exactly = wrapped && closes;
            Some((&z[1] == "==") != wrapped_exactly)
        } else if ORDERED.is_match(after) {
            None
        } else if c && TRUTHY_BEFORE.is_match(before) && TRUTHY_AFTER.is_match(after) {
            Some(false)
        } else {
            None
        };
        // A guard (`if (!wcscmp(..)) continue;`) is the same control flow as a body on the
        // opposite test (`if !(wcscmp(..) == 0) { .. }`), so `norm` counts a guard inverted.
        // Only a literal compared through the `!(` is judged on `norm` (quartz get_media_type,
        // usetup InitializeFileSystemList): guard-ness hangs on spelling, and judging every
        // literal on it misread a dozen dot-dir skips and whoami.
        if let Some(eq) = eq {
            let seen = out.entry(lit).or_default();
            seen.raw.add(eq);
            seen.norm.add(eq != GUARD.is_match(after));
            seen.wrapped |= wrapped_exactly;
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

fn scan(
    text: &str,
    path: &std::path::Path,
    index: &twins::CIndex,
    corpus: &Corpus,
    wide: &BTreeMap<String, String>,
) -> Vec<String> {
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
        let rust = polarities(raw, &fun.body, false, wide);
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
        let c = polarities(c_raw, &twin.body, true, wide);
        for (lit, rs) in &rust {
            let Some(cs) = c.get(lit) else { continue };
            let (r, ct) = if rs.wrapped { (rs.norm, cs.norm) } else { (rs.raw, cs.raw) };
            if r.eq + r.ne == ct.eq + ct.ne && r != ct {
                out.push(format!(
                    "{}: [STRCMP_POLARITY] {}: \"{lit}\" compared equal {}x / not-equal {}x, the C ({}:{}) equal {}x / not-equal {}x -- an inverted `!strcmp`{}",
                    fun.line,
                    fun.name,
                    r.eq,
                    r.ne,
                    twin.path.display(),
                    twin.line,
                    ct.eq,
                    ct.ne,
                    if rs.wrapped { " (a `continue`/`break` guard counted inverted)" } else { "" }
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(raw: &str, c: bool, wide: &BTreeMap<String, String>) -> BTreeMap<String, Seen> {
        let blanked = if c {
            twins::blank_c(raw)
        } else {
            twins::blank_rust(raw)
        };
        polarities(raw, &blanked, c, wide)
    }
    fn pol(raw: &str, c: bool) -> BTreeMap<String, Tally> {
        seen(raw, c, &BTreeMap::new()).into_iter().map(|(k, v)| (k, v.raw)).collect()
    }
    fn norm(raw: &str, c: bool) -> BTreeMap<String, Tally> {
        seen(raw, c, &BTreeMap::new()).into_iter().map(|(k, v)| (k, v.norm)).collect()
    }

    #[test]
    fn a_sealed_wide_literal_is_keyed_by_its_text() {
        // dxdiagn's is_netmeeting_running, as shipped and as fixed.
        let def = "pub static RUSTCONV_WSTR_12405FF30F2B: [u16; 9] = [0x0063u16, 0x006F, 0x006E, 0x0066, 0x002E, 0x0065, 0x0078, 0x0065, 0x0000];";
        let wide = sealed_wide([def].into_iter());
        assert_eq!(wide["12405FF30F2B"], "conf.exe");
        let c = r#"if (get(pid) && !lstrcmpW(L"conf.exe", process_name)) return TRUE;"#;
        let bad = "if get(pid) != 0 && lstrcmpW(RUSTCONV_WSTR_12405FF30F2B.as_ptr(), name) != 0 { return 1; }";
        let good = bad.replace(") != 0 {", ") == 0 {");
        let p = |raw: &str, c: bool| -> BTreeMap<String, Tally> {
            seen(raw, c, &wide).into_iter().map(|(k, v)| (k, v.raw)).collect()
        };
        let ct = p(c, true)["conf.exe"];
        assert_eq!(ct, Tally { eq: 1, ne: 0 });
        assert_ne!(p(bad, false)["conf.exe"], ct);
        assert_eq!(p(&good, false)["conf.exe"], ct);
        // `!(f(..) != 0)` is a negated test: EQUAL, as wbemprox's eval_boolcmp means it.
        let neg = "lval = if !(wcsicmp(v, RUSTCONV_WSTR_12405FF30F2B.as_ptr()) != 0) { -1 } else { 0 };";
        assert_eq!(p(neg, false)["conf.exe"], Tally { eq: 1, ne: 0 });
        let s = seen(neg, false, &wide);
        assert!(s["conf.exe"].wrapped);
        // A sealed name with no definition in the corpus is not keyed at all.
        let unknown = "if lstrcmpW(RUSTCONV_WSTR_DEADBEEF.as_ptr(), n) != 0 { f(); }";
        assert!(p(unknown, false).is_empty());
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

    #[test]
    fn a_guard_and_a_body_on_the_opposite_test_agree() {
        // quartz: C guards, the Rust wraps the rest in the opposite test.
        let c = norm(r#"if (!wcscmp(t, L"Extensions")) continue; open(t);"#, true);
        let r = norm(r#"if !(wcscmp(t, w!("Extensions")) == 0) { open(t); }"#, false);
        assert_eq!(c["Extensions"], r["Extensions"]);
        // usetup: the reverse.
        let c = norm(r#"if (_wcsicmp(n, L"FAT") == 0) { fat = 1; break; }"#, true);
        let r = norm(r#"if !(_wcsicmp(n, w!("FAT")) == 0) { continue; } fat = 1; break;"#, false);
        assert_eq!(c["FAT"], r["FAT"]);
        // fusion's real inversion: the same body under the opposite test still differs.
        let c = norm(r#"if (!strcmp(v, "v4.0.30319")) { a(); }"#, true);
        let r = norm(r#"if !(strcmp(v, b"v4.0.30319\0".as_ptr()) == 0) { a(); }"#, false);
        assert_ne!(c["v4.0.30319"], r["v4.0.30319"]);
        let w = |r: &str| seen(r, false, &BTreeMap::new())["x"].wrapped;
        assert!(w(r#"if !(strcmp(v, b"x\0".as_ptr()) == 0) {}"#));
        assert!(!w(r#"if strcmp(v, b"x\0".as_ptr()) != 0 {}"#));
        assert!(!w(r#"if !(a && strcmp(v, b"x\0".as_ptr()) == 0) {}"#), "not exactly wrapped");
    }

    #[test]
    fn a_dot_dot_skip_is_a_guard_in_either_spelling() {
        let c = norm(r#"if (!wcscmp(n, L".") || !wcscmp(n, L"..")) continue;"#, true);
        for r in [
            r#"if wcscmp(n, w!(".")) == 0 || wcscmp(n, w!("..")) == 0 { continue; }"#,
            r#"if wcscmp(n, w!(".")) == 0 || wcscmp(n, w!("..")) == 0 { break 'body; }"#,
        ] {
            let r = norm(r, false);
            assert_eq!(c["."], r["."]);
            assert_eq!(c[".."], r[".."]);
        }
    }
}
