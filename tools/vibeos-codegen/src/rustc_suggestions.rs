//! Apply rustc's machine-applicable fixes for NOISE lints, read from cargo's cache (port
//! of tools/apply_rustc_suggestions.py; `tools/codegen apply-rustc-suggestions`).
//!
//! ```text
//! tools/codegen apply-rustc-suggestions build-i386 build-amd64 build-arm64 \
//!     --lint unused_mut --lint unused_parens [--skip-crate GLOB] [--dry-run]
//! ```
//!
//! Each fresh unit's `.fingerprint/*/output-lib-*` holds rustc's JSON diagnostics (a
//! stale build dir is refused: vibeos_codegen::cargo_units decides freshness exactly as
//! the warnings gate does). A `MachineApplicable` suggestion is applied only when:
//!
//!   * EVERY arch whose build compiled that file made the identical suggestion. A `mut`
//!     unused on amd64 can be needed by an i386-only `#[cfg]` arm rustc on amd64 never saw.
//!     A file compiled for one arch only (a types_i386.rs) needs only that arch.
//!   * the diagnostic is not inside a macro expansion: a fix to a `macro_rules!` body
//!     applies to every expansion, and the warning only proved one of them.
//!   * no two accepted edits overlap.
//!   * the fix compiles on every target: rustc's float `from_bits`/`to_bits` rewrite does
//!     not on the i386 no-SSE cell, so it is refused.
//!   * the file is not generated (`@generated` / rust-bindgen header): a regen reverts
//!     hand edits, so those are counted and left for the generator.
//!
//! `cargo fix` cannot be used: the cargo-linked crates build under the CMake build at the
//! canonical path, per arch, and it would apply one arch's view of a cfg-split file.
use crate::cargo_units::{
    self, coverage, dep_info, dep_paths, normalize_path, package_dirs, CANON,
};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// (byte_start, byte_end, replacement). A DERIVED edit's replacement is `\0<lint>`.
pub type Edit = (usize, usize, String);

/// rustc offers `f64::from_bits(x)` for a `transmute::<u64, f64>` without checking the
/// target: on the i386 no-SSE cell any fn passing an f64 by value is a hard error.
static REFUSED_REPLACEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bf(32|64)::(from|to)_bits\b").unwrap());

/// NOISE lints rustc reports with no fix, though the fix is a pure deletion at the
/// primary span: an unused `'label:` and the `unsafe` keyword of an unnecessary block.
/// Each is settled against the file's own bytes in `derive`.
pub const DERIVED: &[&str] = &["unused_labels", "unused_unsafe"];

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
fn blanks(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}

/// A derived edit's real byte range, or None when the span is not that lint's shape.
pub fn derive(b: &[u8], e: &Edit) -> Option<Edit> {
    let (s, end, rep) = e;
    let Some(lint) = rep.strip_prefix('\0') else {
        return Some(e.clone());
    };
    let head = b.get(*s..(*end).min(b.len())).filter(|_| s <= end)?;
    let head_ok = match lint {
        // '\w+ (bytes regex: ASCII word characters)
        "unused_labels" => {
            head.len() >= 2 && head[0] == b'\'' && head[1..].iter().all(|&c| is_word(c))
        }
        "unused_unsafe" => head == b"unsafe",
        _ => false,
    };
    if !head_ok || *end > b.len() {
        return None;
    }
    let stop = match lint {
        // [ \t]*:[ \t]*
        "unused_labels" => {
            let i = blanks(b, *end);
            if b.get(i) != Some(&b':') {
                return None;
            }
            blanks(b, i + 1)
        }
        // [ \t]*(?={)
        _ => {
            let i = blanks(b, *end);
            if b.get(i) != Some(&b'{') {
                return None;
            }
            i
        }
    };
    Some((*s, stop, String::new()))
}

/// (file, edit) pairs of one diagnostic's machine-applicable fix, or none if it has none
/// or touches a macro expansion.
pub fn suggestions(diag: &Value) -> Vec<(String, Edit)> {
    let spans = |v: &Value| v["spans"].as_array().cloned().unwrap_or_default();
    let truthy = |v: &Value| !(v.is_null() || v == &Value::Bool(false));
    if spans(diag).iter().any(|sp| truthy(&sp["expansion"])) {
        return vec![];
    }
    let code = diag["code"]["code"].as_str().unwrap_or("");
    let num = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    if DERIVED.contains(&code) {
        let prim: Vec<Value> = spans(diag)
            .into_iter()
            .filter(|sp| truthy(&sp["is_primary"]))
            .collect();
        if prim.len() != 1 {
            return vec![];
        }
        let sp = &prim[0];
        let file = sp["file_name"].as_str().unwrap_or("").to_string();
        return vec![(
            file,
            (
                num(&sp["byte_start"]),
                num(&sp["byte_end"]),
                format!("\0{code}"),
            ),
        )];
    }
    let mut out = vec![];
    let mut stack: Vec<Value> = diag["children"].as_array().cloned().unwrap_or_default();
    while let Some(ch) = stack.pop() {
        stack.extend(ch["children"].as_array().cloned().unwrap_or_default());
        for sp in spans(&ch) {
            if sp["suggestion_applicability"].as_str() != Some("MachineApplicable") {
                continue;
            }
            let Some(rep) = sp["suggested_replacement"].as_str() else {
                return vec![];
            };
            if truthy(&sp["expansion"]) || REFUSED_REPLACEMENT.is_match(rep) {
                return vec![];
            }
            let file = sp["file_name"].as_str().unwrap_or("").to_string();
            out.push((
                file,
                (
                    num(&sp["byte_start"]),
                    num(&sp["byte_end"]),
                    rep.to_string(),
                ),
            ));
        }
    }
    out
}

/// One spelling per file (menuband compiles shell32's island as
/// `menuband-rust/src/../../shell32-rust/src/island_amd64.rs`; two spellings would apply
/// the same byte-offset edit twice).
pub fn norm(path: &str) -> String {
    let p = path.strip_prefix(CANON).unwrap_or(path);
    let p = p.strip_prefix("sdk/lib/rust/").unwrap_or(p);
    let n = normalize_path(p);
    if n.is_empty() {
        ".".into()
    } else {
        n
    }
}

const GENERATED: &[&[u8]] = &[b"@generated", b"automatically generated by rust-bindgen"];

/// A regenerated file loses hand edits; fix its generator instead.
pub fn generated(p: &Path) -> Result<bool, String> {
    use std::io::Read;
    let mut head = vec![0u8; 512];
    let mut f = std::fs::File::open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let n = f
        .read(&mut head)
        .map_err(|e| format!("{}: {e}", p.display()))?;
    let head = &head[..n];
    Ok(GENERATED
        .iter()
        .any(|t| head.windows(t.len()).any(|w| w == *t)))
}

fn arch_of_build_dir(d: &Path) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"build-(i386|amd64|arm64)$").unwrap());
    let full = d.canonicalize().unwrap_or_else(|_| d.to_path_buf());
    R.captures(&full.to_string_lossy())
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| {
            d.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
}

/// arch -> file -> edits it suggested.
pub type Suggested = BTreeMap<String, BTreeMap<String, BTreeSet<Edit>>>;

/// (suggestions, arch -> files compiled, in build-dir order; "arch:crate" -> why stale).
pub fn collect(
    build_dirs: &[PathBuf],
    lints: &BTreeSet<String>,
) -> Result<
    (
        Suggested,
        Vec<(String, BTreeSet<String>)>,
        BTreeMap<String, String>,
    ),
    String,
> {
    let mut sugg = Suggested::new();
    let mut compiled: Vec<(String, BTreeSet<String>)> = vec![];
    let mut stale_all = BTreeMap::new();
    for bd in build_dirs {
        let full = bd
            .canonicalize()
            .map_err(|e| format!("{}: {e}", bd.display()))?;
        let repo = full.parent().unwrap_or(&full).to_path_buf();
        let arch = arch_of_build_dir(bd);
        let units = cargo_units::read_units(bd, &repo, &package_dirs(&repo))?;
        let (_, stale) = coverage(&units);
        stale_all.extend(
            stale
                .into_iter()
                .map(|(c, why)| (format!("{arch}:{c}"), why)),
        );
        let slot = match compiled.iter().position(|(a, _)| *a == arch) {
            Some(i) => i,
            None => {
                compiled.push((arch.clone(), BTreeSet::new()));
                compiled.len() - 1
            }
        };
        for u in units.iter().filter(|u| u.stale.is_empty()) {
            let name = u
                .fpdir
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let m = cargo_units::regexes()
                .0
                .captures(&name)
                .ok_or("unit without a hash")?;
            let dfile = dep_info(&u.fpdir, &m["crate"], &m["hash"]);
            compiled[slot]
                .1
                .extend(dep_paths(&dfile)?.iter().map(|d| norm(d)));
            let Ok(rd) = std::fs::read_dir(&u.fpdir) else {
                continue;
            };
            for out in rd
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with("output-lib-"))
            {
                let bytes = std::fs::read(out.path()).map_err(|e| e.to_string())?;
                for line in python_lines(&String::from_utf8_lossy(&bytes)) {
                    let Ok(diag) = serde_json::from_str::<Value>(line) else {
                        continue;
                    };
                    if !diag["code"]["code"]
                        .as_str()
                        .is_some_and(|c| lints.contains(c))
                    {
                        continue;
                    }
                    for (f, e) in suggestions(&diag) {
                        sugg.entry(arch.clone())
                            .or_default()
                            .entry(norm(&f))
                            .or_default()
                            .insert(e);
                    }
                }
            }
        }
    }
    Ok((sugg, compiled, stale_all))
}

/// Edits every arch that compiled the file suggested, without overlaps.
pub fn agreed(
    sugg: &Suggested,
    compiled: &[(String, BTreeSet<String>)],
) -> BTreeMap<String, Vec<Edit>> {
    let files: BTreeSet<&String> = sugg.values().flat_map(|per| per.keys()).collect();
    let mut out = BTreeMap::new();
    let none = BTreeSet::new();
    for f in files {
        let arches: Vec<&str> = compiled
            .iter()
            .filter(|(_, c)| c.contains(f))
            .map(|(a, _)| a.as_str())
            .collect();
        if arches.is_empty() {
            continue;
        }
        let of = |a: &str| sugg.get(a).and_then(|per| per.get(f)).unwrap_or(&none);
        let common: BTreeSet<&Edit> = of(arches[0])
            .iter()
            .filter(|e| arches[1..].iter().all(|a| of(a).contains(*e)))
            .collect();
        let mut kept: Vec<Edit> = vec![];
        for e in common {
            if kept.last().is_some_and(|k| e.0 < k.1) {
                continue; // overlaps the previous edit
            }
            kept.push(e.clone());
        }
        if !kept.is_empty() {
            out.insert(f.clone(), kept);
        }
    }
    out
}

/// Apply non-overlapping edits back to front. A deletion that would leave a line ending
/// in spaces (`(x == 0) as i32 ` after `unused_parens` drops a trailing `)`) takes them too.
pub fn apply_edits(mut b: Vec<u8>, edits: &[Edit]) -> Vec<u8> {
    for (s, e, rep) in edits.iter().rev() {
        let (mut s, e) = ((*s).min(b.len()), (*e).min(b.len()));
        if rep.is_empty() && matches!(b.get(e), Some(b'\n' | b'\r')) {
            while s > 0 && matches!(b[s - 1], b' ' | b'\t') {
                s -= 1;
            }
        }
        let e = e.max(s);
        b.splice(s..e, rep.bytes());
    }
    b
}

/// Python's `fnmatch.fnmatchcase`.
pub fn fnmatchcase(name: &str, pat: &str) -> bool {
    let mut re = String::from("^");
    let p: Vec<char> = pat.chars().collect();
    let mut i = 0;
    while i < p.len() {
        match p[i] {
            '*' => re.push_str(".*"),
            '?' => re.push('.'),
            '[' => {
                let mut j = i + 1;
                if j < p.len() && p[j] == '!' {
                    j += 1;
                }
                if j < p.len() && p[j] == ']' {
                    j += 1;
                }
                while j < p.len() && p[j] != ']' {
                    j += 1;
                }
                if j >= p.len() {
                    re.push_str("\\[");
                } else {
                    let body: String = p[i + 1..j].iter().collect();
                    let body = body.replace('\\', "\\\\");
                    let body = match body.strip_prefix('!') {
                        Some(rest) => format!("^{rest}"),
                        None if body.starts_with('^') => format!("\\{body}"),
                        None => body,
                    };
                    re.push_str(&format!("[{body}]"));
                    i = j;
                }
            }
            c => re.push_str(&regex::escape(&c.to_string())),
        }
        i += 1;
    }
    re.push('$');
    Regex::new(&format!("(?s){re}")).is_ok_and(|r| r.is_match(name))
}

fn python_lines(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let (mut start, mut it) = (0, s.char_indices().peekable());
    while let Some((i, c)) = it.next() {
        let next = match c {
            '\r' => match it.peek() {
                Some((_, '\n')) => {
                    it.next();
                    i + 2
                }
                _ => i + 1,
            },
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => i + c.len_utf8(),
            _ => continue,
        };
        out.push(&s[start..i]);
        start = next;
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// The command. `root` is THIS checkout (files are edited under its sdk/lib/rust), as the
/// Python's REPO was; build dirs are read for their own repo's freshness.
pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    let (mut dirs, mut lints, mut skip, mut dry) = (vec![], BTreeSet::new(), vec![], false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--lint" => {
                lints.insert(it.next().ok_or("--lint requires a name")?.clone());
            }
            "--skip-crate" => skip.push(it.next().ok_or("--skip-crate requires a GLOB")?.clone()),
            "--dry-run" => dry = true,
            _ if a.starts_with('-') => {
                return Err(format!("unexpected apply-rustc-suggestions argument: {a}"))
            }
            _ => dirs.push(PathBuf::from(a)),
        }
    }
    if dirs.is_empty() || lints.is_empty() {
        return Err("usage: apply-rustc-suggestions BUILD_DIR... --lint LINT [--lint ...] [--skip-crate GLOB] [--dry-run]".into());
    }
    let (sugg, compiled, stale) = collect(&dirs, &lints)?;
    // A crate this run will not touch needs no fresh diagnostics.
    let crate_of = |k: &str| k.split_once(':').map_or("", |(_, c)| c).to_string();
    let stale: BTreeMap<_, _> = stale
        .into_iter()
        .filter(|(k, _)| !skip.iter().any(|g| fnmatchcase(&crate_of(k), g)))
        .collect();
    if !stale.is_empty() {
        eprintln!(
            "STALE: {} crate(s) edited since their build; rebuild first:",
            stale.len()
        );
        for (c, why) in &stale {
            eprintln!("   {c}: {why}");
        }
        return Ok(3);
    }
    let rust = root.join("sdk/lib/rust");
    let (mut n, mut gen_skipped, mut crate_skipped) = (0, 0, 0);
    for (f, edits) in agreed(&sugg, &compiled) {
        let top = f.split('/').next().unwrap_or("");
        if skip.iter().any(|g| fnmatchcase(top, g)) {
            crate_skipped += edits.len();
            continue;
        }
        let p = rust.join(&f);
        if generated(&p)? {
            gen_skipped += edits.len();
            continue;
        }
        let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let edits: Vec<Edit> = edits.iter().filter_map(|e| derive(&b, e)).collect();
        let b = apply_edits(b, &edits);
        n += edits.len();
        println!("{f}: {} edit(s)", edits.len());
        if !dry {
            std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    let offered: usize = sugg
        .values()
        .flat_map(|per| per.values())
        .map(BTreeSet::len)
        .sum();
    eprintln!(
        "{n} edit(s); {gen_skipped} left in generated files; {crate_skipped} in --skip-crate crates; {offered} arch-suggestions read"
    );
    Ok(0)
}

/// tools/test_apply_rustc_suggestions.py's cases, verbatim (the Python suite retired with it).
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const MUT: (usize, usize, &str) = (10, 14, "");
    fn e(t: (usize, usize, &str)) -> Edit {
        (t.0, t.1, t.2.to_string())
    }
    fn sugg(v: &[(&str, &str, &[Edit])]) -> Suggested {
        let mut s = Suggested::new();
        for (a, f, edits) in v {
            s.entry(a.to_string())
                .or_default()
                .insert(f.to_string(), edits.iter().cloned().collect());
        }
        s
    }
    fn compiled(v: &[(&str, &[&str])]) -> Vec<(String, BTreeSet<String>)> {
        v.iter()
            .map(|(a, fs)| (a.to_string(), fs.iter().map(|f| f.to_string()).collect()))
            .collect()
    }

    #[test]
    fn an_edit_needs_every_arch_that_compiled_the_file() {
        // amd64 says the `mut` is unused; i386 compiled the same file and did not (a cfg arm).
        let s = sugg(&[("amd64", "x.rs", &[e(MUT)]), ("i386", "x.rs", &[])]);
        assert!(agreed(&s, &compiled(&[("amd64", &["x.rs"]), ("i386", &["x.rs"])])).is_empty());
    }

    #[test]
    fn a_file_one_arch_compiles_needs_only_that_arch() {
        let s = sugg(&[("i386", "types_i386.rs", &[e(MUT)])]);
        let got = agreed(
            &s,
            &compiled(&[("i386", &["types_i386.rs"]), ("amd64", &["other.rs"])]),
        );
        assert_eq!(
            got,
            BTreeMap::from([("types_i386.rs".to_string(), vec![e(MUT)])])
        );
    }

    #[test]
    fn overlapping_edits_keep_the_first() {
        let s = sugg(&[("amd64", "x.rs", &[e((10, 20, "")), e((15, 25, ""))])]);
        let got = agreed(&s, &compiled(&[("amd64", &["x.rs"])]));
        assert_eq!(
            got,
            BTreeMap::from([("x.rs".to_string(), vec![e((10, 20, ""))])])
        );
    }

    fn diag(expansion: Value) -> Value {
        json!({
            "spans": [{"expansion": expansion}],
            "children": [{"spans": [{"suggestion_applicability": "MachineApplicable",
                "suggested_replacement": "", "file_name": "x.rs", "byte_start": 1,
                "byte_end": 5, "expansion": null}], "children": []}],
        })
    }

    #[test]
    fn a_diagnostic_inside_a_macro_expansion_is_never_fixed() {
        assert_eq!(
            suggestions(&diag(Value::Null)),
            vec![("x.rs".to_string(), e((1, 5, "")))]
        );
        assert!(suggestions(&diag(json!({"macro_decl_name": "m!"}))).is_empty());
    }

    #[test]
    fn a_float_from_bits_rewrite_is_refused() {
        let mut d = diag(Value::Null);
        d["children"][0]["spans"][0]["suggested_replacement"] = json!("f64::from_bits(bits)");
        assert!(suggestions(&d).is_empty());
    }

    #[test]
    fn a_deletion_at_line_end_leaves_no_trailing_space() {
        let src = b"    (x == 0) as i32 )\n".to_vec();
        let end = src.windows(2).position(|w| w == b")\n").unwrap();
        assert_eq!(
            apply_edits(src, &[(end, end + 1, String::new())]),
            b"    (x == 0) as i32\n"
        );
    }

    #[test]
    fn an_unused_label_and_an_unnecessary_unsafe_are_derived_deletions() {
        let src = b"    'outer: loop {\n        let x = unsafe { f() };\n    }\n".to_vec();
        let find = |n: &[u8]| src.windows(n.len()).position(|w| w == n).unwrap();
        let (lab, uns) = (find(b"'outer"), find(b"unsafe"));
        let edits = vec![
            derive(&src, &(lab, lab + 6, "\0unused_labels".into())).unwrap(),
            derive(&src, &(uns, uns + 6, "\0unused_unsafe".into())).unwrap(),
        ];
        assert_eq!(
            apply_edits(src.clone(), &edits),
            b"    loop {\n        let x = { f() };\n    }\n"
        );
        // The span holding anything else (a stale cache, a shifted file) yields no edit.
        assert_eq!(
            derive(&src, &(lab + 1, lab + 7, "\0unused_labels".into())),
            None
        );
        assert_eq!(
            derive(b"unsafe fn f() {}", &(0, 6, "\0unused_unsafe".into())),
            None
        );
    }

    #[test]
    fn a_derived_lint_takes_its_primary_span() {
        let d = json!({"code": {"code": "unused_labels"},
            "spans": [{"is_primary": true, "file_name": "x.rs", "byte_start": 4, "byte_end": 10}],
            "children": []});
        assert_eq!(
            suggestions(&d),
            vec![("x.rs".to_string(), (4, 10, "\0unused_labels".to_string()))]
        );
    }

    #[test]
    fn fnmatch_and_norm_as_python() {
        assert!(fnmatchcase("shell32-rust", "shell32-*"));
        assert!(fnmatchcase("a", "[!b]"));
        assert!(!fnmatchcase("b", "[!b]"));
        assert!(fnmatchcase("x.rs", "?.rs"));
        assert!(!fnmatchcase("X", "x"));
        assert_eq!(
            norm("/tmp/vibeos/sdk/lib/rust/menuband-rust/src/../../shell32-rust/src/i.rs"),
            "shell32-rust/src/i.rs"
        );
        assert_eq!(norm("a/./b//c"), "a/b/c");
    }
}
