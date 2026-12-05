//! `ptr::copy_nonoverlapping(a, b, n)` / `ptr::copy(a, b, n)` whose operands are the C's
//! `memcpy(a, b, n)` in the C's order.
//!
//! C's memcpy/memmove/CopyMemory/RtlCopyMemory take the DESTINATION first; Rust's
//! `copy`/`copy_nonoverlapping` take the SOURCE first. A translation that keeps the C order
//! copies the wrong way, type-checks, and is silent: riched20's ME_ApplyStyle kept
//! `CopyMemory(fmt.szFaceName, mod->szFaceName, ..)` (inside COPY_STYLE_ITEM_MEMCPY) as
//! `copy_nonoverlapping(&raw mut fmt.szFaceName, &raw mut (*mod_0).szFaceName, ..)`, so the
//! old face was copied back over the caller's request and no font change ever took.
//! Both operands were `&raw mut`, so no mutability heuristic can see it: the order comes
//! from the C.
//!
//! The anchor: every C copy call in the tree (single-line and backslash-continued
//! function-like macros expanded, which is where riched20's hid) gives a normalised
//! (dest, src) pair of place paths. A Rust copy whose (src, dst) equals a C pair's
//! (dest, src), with no C call copying the other way, is flagged.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub struct CopyArgOrder;
const INPUTS: &[SourceSet] = &[
    SourceSet::tracked("copy-arg-order-c", &["c", "cpp", "h"], &[]),
    SourceSet::tree("copy-arg-order-rust", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".responses"])
        .with_inputs(),
];

fn re(p: &str) -> Regex {
    Regex::new(p).expect("copy_arg_order regex")
}
static CALL_RS: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:copy_nonoverlapping|copy)\s*(?:::<[^>()]*>)?\s*\("));
static CALL_C: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\b(?:memcpy|memmove|CopyMemory|RtlCopyMemory|MoveMemory|RtlMoveMemory)\s*\(")
});
static DEFINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*#[ \t]*define[ \t]+(\w+)\(([\w\s,]*)\)[ \t]+(.+)$"));
static CONT: LazyLock<Regex> = LazyLock::new(|| re(r"\\\r?\n"));
static RS_PTR_CAST: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bas\s+\*(?:mut|const)\s+[\w:<>\[\]; ]+"));
static RS_CAST: LazyLock<Regex> = LazyLock::new(|| re(r"\bas\s+[\w:]+"));
static RS_REF: LazyLock<Regex> = LazyLock::new(|| {
    re(r"&raw\s+(?:mut|const)\s+|&mut\s+|&|(?:::)?(?:core::ptr::|ptr::)?addr_of(?:_mut)?!")
});
static RS_DEREF: LazyLock<Regex> = LazyLock::new(|| re(r"\(\s*\*\s*([\w.]+)\s*\)\s*\."));
static RS_ASPTR: LazyLock<Regex> = LazyLock::new(|| re(r"\.as_(?:mut_)?ptr\(\)"));
static SPACE_PARENS: LazyLock<Regex> = LazyLock::new(|| re(r"[\s()]"));
static RS_SUFFIX0: LazyLock<Regex> = LazyLock::new(|| re(r"\b(\w+?)_0\b"));
static C_CAST: LazyLock<Regex> =
    LazyLock::new(|| re(r"\(\s*(?:const\s+)?\w+\s*\*+\s*(?:const\s*)?\)"));

/// The comma-separated arguments of the call whose `(` ends at `open` (exclusive). A
/// trailing empty argument (rustfmt's trailing comma) is dropped.
fn args(s: &str, open: usize) -> Option<Vec<&str>> {
    let b = s.as_bytes();
    let (mut depth, mut start, mut out) = (0i32, open, vec![]);
    for (k, &c) in b[open..].iter().enumerate() {
        let i = open + k;
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                if depth == 0 {
                    out.push(&s[start..i]);
                    if out.len() > 1 && out.last().is_some_and(|a| a.trim().is_empty()) {
                        out.pop();
                    }
                    return Some(out);
                }
                depth -= 1;
            }
            b',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    None
}

/// `&raw mut (*mod_0).szFaceName as *mut WCHAR` -> `mod->szFaceName`.
fn norm_rs(a: &str) -> String {
    let a = RS_PTR_CAST.replace_all(a, "");
    let a = RS_CAST.replace_all(&a, "");
    let a = RS_REF.replace_all(&a, "");
    let a = RS_DEREF.replace_all(&a, "$1->");
    let a = RS_ASPTR.replace_all(&a, "");
    let a = SPACE_PARENS.replace_all(&a, "");
    RS_SUFFIX0.replace_all(&a, "$1").into_owned()
}

/// `(LPWSTR)&mod->szFaceName` -> `mod->szFaceName`.
fn norm_c(a: &str) -> String {
    let a = C_CAST.replace_all(a, "");
    SPACE_PARENS
        .replace_all(&a.replace('&', ""), "")
        .into_owned()
}

/// Every (dest, src) a C copy call in `text` names, function-like macros expanded.
fn c_pairs(text: &str, out: &mut BTreeSet<(String, String)>) {
    let joined = CONT.replace_all(text, " ");
    let mut texts = vec![joined.to_string()];
    for d in DEFINE.captures_iter(&joined) {
        let body = &d[3];
        if !CALL_C.is_match(body) {
            continue;
        }
        let params: Vec<&str> = d[2].split(',').map(str::trim).collect();
        let name = Regex::new(&format!(r"\b{}\s*\(", regex::escape(&d[1]))).ok();
        let Some(name) = name else { continue };
        for inv in name.find_iter(&joined) {
            // the #define line itself
            if joined[..inv.start()].trim_end().ends_with("define") {
                continue;
            }
            let Some(vals) = args(&joined, inv.end()) else {
                continue;
            };
            if vals.len() != params.len() {
                continue;
            }
            let mut b = body.to_owned();
            for (p, v) in params.iter().zip(&vals) {
                if p.is_empty() {
                    continue;
                }
                let pat = format!(r"##\s*{p}\b|\b{p}\s*##|\b{p}\b", p = regex::escape(p));
                if let Ok(r) = Regex::new(&pat) {
                    b = r.replace_all(&b, regex::NoExpand(v.trim())).into_owned();
                }
            }
            texts.push(b);
        }
    }
    for t in &texts {
        for m in CALL_C.find_iter(t) {
            let Some(a) = args(t, m.end()) else { continue };
            if a.len() != 3 {
                continue;
            }
            let (d, s) = (norm_c(a[0]), norm_c(a[1]));
            if !d.is_empty() && !s.is_empty() && d != s {
                out.insert((d, s));
            }
        }
    }
}

/// (line, src, dst) of each Rust copy whose operands are a C pair in the C's order.
pub fn findings(rust: &str, pairs: &BTreeSet<(String, String)>) -> Vec<(usize, String, String)> {
    let mut out = vec![];
    for m in CALL_RS.find_iter(rust) {
        let Some(a) = args(rust, m.end()) else {
            continue;
        };
        if a.len() != 3 {
            continue;
        }
        let (src, dst) = (norm_rs(a[0]), norm_rs(a[1]));
        if src.is_empty() || dst.is_empty() || src == dst {
            continue;
        }
        let key = (src.clone(), dst.clone());
        if pairs.contains(&key) && !pairs.contains(&(dst.clone(), src.clone())) {
            let line = rust[..m.start()].bytes().filter(|&c| c == b'\n').count() + 1;
            out.push((line, src, dst));
        }
    }
    out
}

impl Rule for CopyArgOrder {
    fn name(&self) -> &'static str {
        "scan_copy_arg_order"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut pairs = BTreeSet::new();
        for f in c.sources("copy-arg-order-c") {
            if CALL_C.is_match(&f.text) {
                c_pairs(&f.text, &mut pairs);
            }
        }
        let mut out = BTreeMap::new();
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if p.contains("/target/") || p.contains("/.responses/") {
                continue;
            }
            for (line, src, dst) in findings(&f.text, &pairs) {
                out.insert(
                    (f.path.display().to_string(), line),
                    format!(
                        "{}:{}: [COPY_ARG_ORDER] copy(src={src}, dst={dst}) keeps the C order: the C \
                         copies INTO {src} FROM {dst} (memcpy is dest-first, ptr::copy* is \
                         source-first). riched20's face name was copied back over the request \
                         this way. Swap the first two arguments.",
                        f.path.display(),
                        line
                    ),
                );
            }
        }
        Ok(out.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLE_C: &str = "#define COPY_STYLE_ITEM_MEMCPY(mask, member) \\\n  if (mod->dwMask & mask) { \\\n    fmt.dwMask |= mask;\\\n    CopyMemory(fmt.member, mod->member, sizeof(mod->member));\\\n  }\nvoid f(void) {\n  COPY_STYLE_ITEM_MEMCPY(CFM_FACE, szFaceName);\n  memcpy(&a->x, (BYTE *)b, 4);\n}\n";

    fn pairs() -> BTreeSet<(String, String)> {
        let mut p = BTreeSet::new();
        c_pairs(STYLE_C, &mut p);
        p
    }

    #[test]
    fn macro_expanded_pair_in_c_order_is_flagged() {
        assert!(pairs().contains(&("fmt.szFaceName".into(), "mod->szFaceName".into())));
        let rs = "fn f() {\n    core::ptr::copy_nonoverlapping(\n        &raw mut fmt.szFaceName as *mut WCHAR,\n        &raw mut (*mod_0).szFaceName as *mut WCHAR,\n        32,\n    );\n}\n";
        let f = findings(rs, &pairs());
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 2);
    }

    #[test]
    fn source_first_and_unrelated_copies_pass() {
        let rs = "fn f() {\n    core::ptr::copy_nonoverlapping(&raw const (*mod_0).szFaceName as *const WCHAR, &raw mut fmt.szFaceName as *mut WCHAR, 32);\n    ptr::copy(b as *const u8, addr_of_mut!((*a).x) as *mut u8, 4);\n    copy_nonoverlapping(p, q, 4);\n}\n";
        assert!(
            findings(rs, &pairs()).is_empty(),
            "{:?}",
            findings(rs, &pairs())
        );
    }

    #[test]
    fn plain_call_with_casts_is_flagged() {
        let rs = "fn f() { ptr::copy(addr_of_mut!((*a).x) as *mut u8, b as *const u8, 4); }\n";
        assert_eq!(findings(rs, &pairs()).len(), 1);
    }
}
