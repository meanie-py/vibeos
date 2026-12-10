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
//! times with different EQ/NE counts is reported. A sealed wide literal (`--seal-wide` turns
//! C's `L"xml"` into `RUSTCONV_WSTR_<hex>.as_ptr()`) keys by the text its same-file
//! `static RUSTCONV_WSTR_<hex>: [u16; N] = [..]` spells: xmllite's writer shipped
//! `wcscmp(prefix, RUSTCONV_WSTR_..) != 0` for the C's `!wcscmp(prefix, L"xml")` (e04de8bac9a)
//! and this rule, reading only literals, never saw it. `// nolint: strcmp-polarity-vs-c (why)` on the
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
/// The rest of an `if` condition, then a body that is only `continue;`/`break;` -- labelled
/// too: a translated do-while spells C's `continue` as `break 'body;` (tree's HasSubFolder).
static GUARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[^;{}]*\{?\s*(?:continue|break)(?:\s+'\w+)?\s*;").unwrap());
static SEALED_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(RUSTCONV_WSTR_[0-9A-Fa-f]+)\b").unwrap());
static SEALED_DEF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)\bstatic\s+(RUSTCONV_WSTR_[0-9A-Fa-f]+)\s*:\s*\[u16;\s*\d+\]\s*=\s*\[([^\]]*)\]").unwrap()
});

/// Each sealed wide literal `text` defines -> its text (up to the NUL), when every element
/// is a plain integer and the text is printable ASCII without `"`/`\\` (so it keys exactly
/// as the C literal's raw text does). Anything else is left out: unkeyed, never misread.
fn sealed_wides(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    'def: for d in SEALED_DEF.captures_iter(text) {
        let mut s = String::new();
        for el in d[2].split(',').map(str::trim).filter(|e| !e.is_empty()) {
            let digits = el.trim_end_matches("u16");
            let v = match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
                Some(h) => u16::from_str_radix(h, 16),
                None => digits.parse::<u16>(),
            };
            let Ok(v) = v else { continue 'def };
            if v == 0 {
                break;
            }
            match char::from_u32(u32::from(v)) {
                Some(ch) if (' '..='~').contains(&ch) && ch != '"' && ch != '\\' => s.push(ch),
                _ => continue 'def,
            }
        }
        out.insert(d[1].to_owned(), s);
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

/// One literal's classed compares: as written (`raw`), with a `continue`/`break` guard counted
/// inverted (`norm`), and whether any was a `!(f(..) == 0)` -- the shape a translation gives a
/// guard it turned into a body, or a body it turned into a guard.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
struct Seen {
    raw: Tally,
    norm: Tally,
    wrapped: bool,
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

/// The literal (NUL stripped) of each classed compare call in `raw`, with its polarity.
/// `blanked` is `raw` with strings and comments blanked (same byte offsets), used to find calls
/// and parentheses outside literals.
fn polarities(
    raw: &str,
    blanked: &str,
    c: bool,
    wides: &BTreeMap<String, String>,
) -> BTreeMap<String, Seen> {
    let mut out: BTreeMap<String, Seen> = BTreeMap::new();
    for m in CALL.find_iter(blanked) {
        let open = m.end() - 1;
        let Some(close) = match_paren(blanked, open) else {
            continue;
        };
        let args = &raw[open..close];
        let lit = match LITERAL.captures(args) {
            Some(l) => l[1].trim_end_matches("\\0").to_owned(),
            None => match SEALED_REF.captures(args).and_then(|r| wides.get(&r[1])) {
                Some(w) => w.clone(),
                None => continue,
            },
        };
        if lit.is_empty() {
            continue;
        }
        let before = &blanked[..m.start()];
        let after = &blanked[close + 1..];
        let negated = before.trim_end().ends_with('!') && !before.trim_end().ends_with("!=");
        let mut wrapped = false;
        let eq = if negated {
            Some(true)
        } else if let Some(z) = EQ_ZERO.captures(after) {
            // `!(f(..) != 0)` is EQUAL: a `!(` wrapping exactly the comparison flips it
            // (wbemprox's eval_boolcmp spells C's `!wcsicmp(..)` that way).
            let b = before.trim_end();
            let inner = b.strip_suffix('(').map(str::trim_end);
            let wrapped_not = inner.is_some_and(|i| i.ends_with('!') && !i.ends_with("!="))
                && after[z.get(0).unwrap().end()..].trim_start().starts_with(')');
            wrapped = wrapped_not;
            Some((&z[1] == "==") != wrapped_not)
        } else if ORDERED.is_match(after) {
            None
        } else if c && TRUTHY_BEFORE.is_match(before) && TRUTHY_AFTER.is_match(after) {
            Some(false)
        } else {
            None
        };
        // A guard (`if (!wcscmp(..)) continue;`) is the same control flow as a body on the
        // opposite test (`if !(wcscmp(..) == 0) { .. }`); translations make that swap and spell
        // it with the `!(`, so `norm` counts a guard inverted (quartz get_media_type, usetup
        // InitializeFileSystemList). Only a literal compared through the `!(` is judged on
        // `norm`: guard-ness hangs on spelling, and judging every literal on it misread whoami.
        if let Some(eq) = eq {
            let seen = out.entry(lit).or_default();
            seen.raw.add(eq);
            seen.norm.add(eq != GUARD.is_match(after));
            seen.wrapped |= wrapped;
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
    let wides = sealed_wides(text);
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
        let rust = polarities(raw, &fun.body, false, &wides);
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
        let c = polarities(c_raw, &twin.body, true, &BTreeMap::new());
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

    fn pol(raw: &str, c: bool) -> BTreeMap<String, Tally> {
        seen(raw, c).into_iter().map(|(k, v)| (k, v.raw)).collect()
    }
    fn norm(raw: &str, c: bool) -> BTreeMap<String, Tally> {
        seen(raw, c).into_iter().map(|(k, v)| (k, v.norm)).collect()
    }
    fn seen(raw: &str, c: bool) -> BTreeMap<String, Seen> {
        let blanked = if c {
            twins::blank_c(raw)
        } else {
            twins::blank_rust(raw)
        };
        polarities(raw, &blanked, c, &sealed_wides(raw))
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
    fn xmllites_inverted_sealed_wide_compare_differs_from_its_c() {
        let def = "pub static RUSTCONV_WSTR_415A7A584334: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];\n";
        let c = r#"if (prefix_len && !wcscmp(prefix, L"xml")) x();"#;
        let bad = format!("{def}if prefix_len != 0 && wcscmp(prefix, RUSTCONV_WSTR_415A7A584334.as_ptr()) != 0 {{ x(); }}");
        let good = bad.replace(") != 0 {", ") == 0 {");
        let c = pol(c, true);
        assert_eq!(c["xml"], Tally { eq: 1, ne: 0 });
        assert_eq!(pol(&bad, false)["xml"], Tally { eq: 0, ne: 1 });
        assert_eq!(pol(&good, false)["xml"], c["xml"]);
    }

    #[test]
    fn a_sealed_wide_it_cannot_spell_exactly_is_left_unkeyed() {
        let w = sealed_wides(
            "static RUSTCONV_WSTR_A1: [u16; 3] = [0x0061u16, 0x005C, 0];\n\
             static RUSTCONV_WSTR_B2: [u16; 3] = [0x00E9u16, 0x0061, 0];\n\
             static RUSTCONV_WSTR_C3: [u16; 3] = [104u16, 105, 0];\n",
        );
        assert!(!w.contains_key("RUSTCONV_WSTR_A1"), "a backslash keys differently in C");
        assert!(!w.contains_key("RUSTCONV_WSTR_B2"), "non-ASCII");
        assert_eq!(w["RUSTCONV_WSTR_C3"], "hi");
    }

    #[test]
    fn a_not_wrapping_the_comparison_flips_it() {
        let r = "if !(wcsicmp(v, RUSTCONV_WSTR_0B89D569C3F3.as_ptr()) != 0) { -1 } else { 0 }";
        let def = "static RUSTCONV_WSTR_0B89D569C3F3: [u16; 5] = [0x54u16, 0x72, 0x75, 0x65, 0];\n";
        assert_eq!(pol(&format!("{def}{r}"), false)["True"], Tally { eq: 1, ne: 0 });
        // Not exactly wrapping the comparison: `!(a && f(..) != 0)` stays not-equal.
        let r2 = "if !(a && wcscmp(v, b\"x\\0\".as_ptr()) != 0) {}";
        assert_eq!(pol(r2, false)["x"], Tally { eq: 0, ne: 1 });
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
        assert!(seen(r#"if !(strcmp(v, b"x\0".as_ptr()) == 0) {}"#, false)["x"].wrapped);
        assert!(!seen(r#"if strcmp(v, b"x\0".as_ptr()) != 0 {}"#, false)["x"].wrapped);
    }

    #[test]
    fn a_dot_dot_skip_is_a_guard_in_either_spelling() {
        let c = norm(r#"if (!wcscmp(n, L".") || !wcscmp(n, L"..")) continue;"#, true);
        let r = norm(r#"if wcscmp(n, w!(".")) == 0 || wcscmp(n, w!("..")) == 0 { continue; }"#, false);
        assert_eq!(c["."], r["."]);
        assert_eq!(c[".."], r[".."]);
        let r = norm(r#"if wcscmp(n, w!(".")) == 0 || wcscmp(n, w!("..")) == 0 { break 'body; }"#, false);
        assert_eq!(c["."], r["."]);
    }
}
