//! A string/memory comparison whose EQUAL test the translation turned into NOT-EQUAL.
//!
//! `strcmp`/`memcmp` and friends return 0 on a match, so C spells "equal" `!cmp(a, b)`. Two
//! wrong Rust spellings ship, both compile cleanly:
//!
//! * `cmp(a, b) != 0` for the C's `!cmp(a, b)`. advpack's `file_in_list` did this, so
//!   ExtractFiles extracted exactly the files NOT in the caller's list (advpack `files` winetest,
//!   17 failures the C build does not have). The first tree scan found it in 12 functions
//!   across 9 modules, among them d2d1 dropping every new path vertex and wininet zeroing the
//!   Content-Length of every non-HEAD request.
//! * `!cmp(a, b)` kept verbatim. Rust's `!` on an integer is BITWISE not, so `!0 == -1` and
//!   `!1 == -2` are both nonzero (TRUE): mapi32's FEqualNames called almost any two names equal.
//!
//! `scan_strcmp_polarity_vs_c` covers this class only where an argument is a NARROW string
//! literal; it saw none of those 12 functions, which compare identifiers, wide literals (ported
//! as `RUSTCONV_WSTR_*` statics) and memory. This rule is the complement.
//!
//! The first form is flagged per call site against the same-module C twin, keyed on the callee
//! and its first argument's last identifier: every C use of that key in the twin is an equality
//! test (`!cmp(` or `cmp(..) == 0`, but not `!!cmp(`), both sides call it equally often, and a
//! Rust use is `!= 0` that is not negated back (`!(cmp(..) != 0)`, `(cmp(..) != 0) as BOOL ^ 1`)
//! and does not open an empty then-arm of an inverted `if .. {} else`, or is `== 0` negated
//! back (`!(cmp(..) == 0)`). The second form needs no
//! twin. `// nolint: cmp-polarity-vs-c (why)` on the call's line suppresses.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct CmpPolarityVsC;
impl Rule for CmpPolarityVsC {
    fn name(&self) -> &'static str {
        "scan_cmp_polarity_vs_c"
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
                scan(&f.text, &f.path, index)
                    .into_iter()
                    .map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

const CMP: &str = r"(?:lstrcmpn?i?[AW]?|_?strn?i?cmp|_?stri?cmp|_?wcsn?i?cmp|_?mbsn?i?cmp|memcmp|_?memicmp|wmemcmp|StrCmp[NI]*[AW]?)";
static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
static CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"\b({CMP})\s*\(")).unwrap());
static RUST_NOT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"!\s*({CMP})\s*\(")).unwrap());
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bcmp-polarity-vs-c\b").unwrap());
static IDENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_]\w*").unwrap());
static EQ_ZERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:as\s+\w+\s*)?\)?\s*==\s*\(?\s*0\b").unwrap());
static NE_ZERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:as\s+\w+\s*)?\)?\s*!=\s*\(?\s*0\b").unwrap());
static NE_THEN_XOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*(?:as\s+\w+\s*)?\)?\s*!=\s*\(?\s*0(?:\s*as\s+\w+)?\s*\)\s*(?:as\s+\w+\s*)?\^\s*1\b",
    )
    .unwrap()
});
static NE_EMPTY_THEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:as\s+\w+\s*)?\)?\s*!=\s*\(?\s*0\b[^{;]*\{\s*\}\s*else\b").unwrap()
});
/// Words that are casts, paths and pointer plumbing, never the operand's name.
const NOISE: &[&str] = &[
    "as",
    "mut",
    "const",
    "core",
    "ptr",
    "addr_of",
    "addr_of_mut",
    "raw",
    "offset",
    "add",
    "isize",
    "usize",
    "i8",
    "u8",
    "i16",
    "u16",
    "i32",
    "u32",
    "ffi",
    "c_void",
    "c_char",
    "wchar_t",
    "WCHAR",
    "CHAR",
    "LPCWSTR",
    "LPCSTR",
    "LPWSTR",
    "LPSTR",
    "PCWSTR",
    "PCSTR",
    "PVOID",
    "LPCVOID",
    "LPVOID",
    "void",
    "char",
    "struct",
    "BYTE",
];

/// Offset of the `)` closing the `(` at `open`.
fn close_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, b) in text.bytes().enumerate().skip(open) {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The last meaningful identifier of the first argument: `(*ext).pszObjId as *const i8` and
/// `ext->pszObjId` are both `pszObjId`.
fn first_arg_key(args: &str) -> Option<String> {
    let mut depth = 0i32;
    let mut end = args.len();
    for (i, b) in args.bytes().enumerate() {
        match b {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b',' if depth == 0 => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    IDENT
        .find_iter(&args[..end])
        .map(|m| m.as_str())
        .filter(|w| !NOISE.contains(w))
        .last()
        .map(str::to_owned)
}

struct Site {
    key: (String, String),
    at: usize,
    eq: bool,
    ne: bool,
}

fn sites(body: &str, rust: bool) -> Vec<Site> {
    let mut out = Vec::new();
    for m in CALL.captures_iter(body) {
        let whole = m.get(0).unwrap();
        let open = whole.end() - 1;
        let Some(close) = close_paren(body, open) else {
            continue;
        };
        let Some(arg) = first_arg_key(&body[open + 1..close]) else {
            continue;
        };
        let after = &body[close + 1..];
        let before = body[..whole.start()].trim_end();
        let (eq, ne) = if rust {
            let negated_back =
                before.ends_with('(') && before[..before.len() - 1].trim_end().ends_with('!');
            // `!(cmp(..) == 0)` is NOT-equal too: dwrite's should_skip_transform skipped the
            // transform for every matrix BUT the identity, inetcomm's POP3 read `+OK` as failure.
            let eq0 = EQ_ZERO.is_match(after);
            let ne = (NE_ZERO.is_match(after)
                && !negated_back
                && !NE_THEN_XOR.is_match(after)
                && !NE_EMPTY_THEN.is_match(after))
                || (negated_back && eq0);
            (
                (eq0 && !negated_back) || (negated_back && NE_ZERO.is_match(after)),
                ne,
            )
        } else {
            let bang = before.ends_with('!') && !before.ends_with("!!");
            (bang || EQ_ZERO.is_match(after), false)
        };
        out.push(Site {
            key: (m[1].to_owned(), arg),
            at: whole.start(),
            eq,
            ne,
        });
    }
    out
}

fn scan(text: &str, path: &std::path::Path, index: &twins::CIndex) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let line_of = |at: usize| newlines.partition_point(|&nl| nl < at) + 1;
    let lines: Vec<&str> = text.lines().collect();
    let suppressed = |line: usize| lines.get(line - 1).is_some_and(|l| NOLINT.is_match(l));
    let mut out = Vec::new();
    for m in RUST_NOT.captures_iter(&blank) {
        let line = line_of(m.get(0).unwrap().start());
        // A local helper of the same name that returns `bool` (iomgr's `wcsncmp`, true when
        // equal) takes a logical `!`.
        let local_bool = Regex::new(&format!(r"\bfn\s+{}\s*\([^)]*\)\s*->\s*bool\b", &m[1]))
            .is_ok_and(|r| r.is_match(&blank));
        if !local_bool && !suppressed(line) {
            out.push(format!(
                "{line}: cmp-polarity-vs-c `!{}(..)` is a BITWISE not of an integer (TRUE for \
                 almost every result); C's `!cmp(..)` is `cmp(..) == 0`",
                &m[1]
            ));
        }
    }
    for fun in twins::rust_functions(&blank, path) {
        if !CALL.is_match(&fun.body) {
            continue;
        }
        let twin_sites: Vec<Site> = index
            .get(&fun.name)
            .iter()
            .filter(|t| twins::same_module(path, t))
            .flat_map(|t| sites(&t.body, false))
            .collect();
        if twin_sites.is_empty() {
            continue;
        }
        let mut c_calls: HashMap<&(String, String), (usize, usize)> = HashMap::new();
        for s in &twin_sites {
            let e = c_calls.entry(&s.key).or_default();
            e.0 += 1;
            e.1 += usize::from(s.eq);
        }
        let rust_sites = sites(&fun.body, true);
        let mut rust_calls: HashMap<&(String, String), usize> = HashMap::new();
        for s in &rust_sites {
            *rust_calls.entry(&s.key).or_default() += 1;
        }
        for s in &rust_sites {
            let Some(&(calls, eqs)) = c_calls.get(&s.key) else {
                continue;
            };
            if !s.ne || eqs != calls || rust_calls.get(&s.key) != Some(&calls) {
                continue;
            }
            let line = line_of(fun.body_start + s.at);
            if suppressed(line) {
                continue;
            }
            out.push(format!(
                "{line}: cmp-polarity-vs-c {}: `{}({}, ..) != 0` where the C twin tests \
                 `!{}({}, ..)` (equal)",
                fun.name, s.key.0, s.key.1, s.key.0, s.key.1
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;

    const C: &str = "static BOOL file_in_list(LPCSTR szFile, LPCSTR szFileList)\n{\n    while (*szFileList)\n    {\n        if (!lstrcmpiA(szFile, szFileList))\n            return TRUE;\n        szFileList += lstrlenA(szFileList) + 1;\n    }\n    return FALSE;\n}\n";

    fn run(c: &str, rust: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new("dll/win32/advpack/files.c".into(), c.into()),
                SourceFile::new(
                    "sdk/lib/rust/advpack-rust/src/advpack/files.rs".into(),
                    rust.into(),
                ),
            ],
        );
        CmpPolarityVsC.run(&corpus).unwrap()
    }

    fn body(test: &str) -> String {
        format!("unsafe extern \"C\" fn file_in_list(szFile: LPCSTR, szFileList: LPCSTR) -> BOOL {{\n    while *szFileList != 0 {{\n        if {test} {{\n            return TRUE;\n        }}\n    }}\n    FALSE\n}}\n")
    }

    #[test]
    fn the_shipped_inversion_is_flagged() {
        let got = run(C, &body("lstrcmpiA(szFile, szFileList) != 0"));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("files.rs:3: cmp-polarity-vs-c file_in_list"),
            "{got:?}"
        );
    }

    #[test]
    fn faithful_and_negated_back_spellings_pass() {
        assert!(run(C, &body("lstrcmpiA(szFile, szFileList) == 0")).is_empty());
        assert!(run(C, &body("lstrcmpiA(szFile, szFileList) == (0 as i32)")).is_empty());
        assert!(run(C, &body("!(lstrcmpiA(szFile, szFileList) != 0)")).is_empty());
        assert!(run(
            C,
            &body("(lstrcmpiA(szFile, szFileList) != 0) as BOOL ^ 1 != 0")
        )
        .is_empty());
    }

    #[test]
    fn a_negated_back_equal_test_is_flagged() {
        let got = run(C, &body("!(lstrcmpiA(szFile, szFileList) == 0)"));
        assert_eq!(got.len(), 1, "{got:?}");
    }

    #[test]
    fn inverted_if_with_empty_then_passes() {
        let rust = "unsafe extern \"C\" fn file_in_list(szFile: LPCSTR, szFileList: LPCSTR) -> BOOL {\n    if lstrcmpiA(szFile, szFileList) != 0 {\n    } else {\n        return TRUE;\n    }\n    FALSE\n}\n";
        assert!(run(C, rust).is_empty());
    }

    #[test]
    fn double_bang_and_mixed_polarity_in_the_c_pass() {
        let c = C.replace("(!lstrcmpiA(", "(!!lstrcmpiA(");
        assert!(run(&c, &body("lstrcmpiA(szFile, szFileList) != 0")).is_empty());
        let mixed = C.replace(
            "    return FALSE;",
            "    if (lstrcmpiA(szFile, \"x\")) return 2;\n    return FALSE;",
        );
        assert!(run(&mixed, &body("lstrcmpiA(szFile, szFileList) != 0")).is_empty());
    }

    #[test]
    fn a_local_bool_helper_takes_a_logical_not() {
        let rust = "fn f(p: *const u16) -> i32 {\n    fn wcsncmp(s1: *const u16, s2: &[u16], n: u32) -> bool {\n        true\n    }\n    if !wcsncmp(p, A, 3) {\n        return 1;\n    }\n    0\n}\n";
        assert!(run("", rust).is_empty());
    }

    #[test]
    fn bitwise_not_needs_no_twin_and_nolint_suppresses() {
        let rust =
            "fn FEqualNames(a: LPCWSTR, b: LPCWSTR) -> BOOL {\n    return !lstrcmpW(a, b);\n}\n";
        let got = run("", rust);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("files.rs:2: cmp-polarity-vs-c `!lstrcmpW(..)`"),
            "{got:?}"
        );
        let quiet = rust.replace("b);", "b); // nolint: cmp-polarity-vs-c (test)");
        assert!(run("", &quiet).is_empty());
    }
}
