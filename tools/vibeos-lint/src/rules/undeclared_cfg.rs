//! A `cfg!(x)` / `#[cfg(x)]` / `cfg_attr(x, ..)` naming a cfg or feature its crate never
//! declares is ALWAYS FALSE, so the arm it guards is silently dead.
//!
//! The shape: a C `#ifdef __REACTOS__` translated as `cfg!(__reactos__)` or
//! `cfg!(feature = "__reactos__")`. Neither is ever set, so the Rust takes the C's `#else` arm
//! at run time. windowscodecs shipped two of these (scaler.c, stream.c: the non-ReactOS
//! `InitializeCriticalSectionEx`), and a third body ran BOTH arms. rustc's `unexpected_cfgs`
//! warns about each one, and nobody reads warnings, so this makes it a gate.
//!
//! A name is declared when it is a builtin cfg, a feature (or optional dependency) of the
//! crate, a cfg its build.rs emits (`rustc-cfg=` / `rustc-check-cfg=`), or listed in a
//! `check-cfg` of the crate or workspace manifest. Deliberately never-set cfgs (`not_reactos`,
//! `kani`) are declared that way, which says on purpose what this rule cannot infer.
//! The fix for a C `#ifdef __REACTOS__` is the live arm unconditionally, with the dead
//! `#else` under `#[cfg(any())]`.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub struct UndeclaredCfg;
const INPUTS: &[SourceSet] = &[
    SourceSet::tree("undeclared-cfg-rust", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".responses"])
        .with_inputs(),
    SourceSet::tree(
        "undeclared-cfg-cargo",
        &["sdk/lib/rust"],
        &[],
        &["Cargo.toml", "build.rs"],
    )
    .with_inputs(),
];
const BUILTIN: &[&str] = &[
    "any", "all", "not", "feature", "target_arch", "target_os", "target_family", "target_env",
    "target_abi", "target_endian", "target_pointer_width", "target_vendor", "target_feature",
    "target_has_atomic", "panic", "unix", "windows", "test", "debug_assertions", "doc",
    "doctest", "miri", "overflow_checks", "proc_macro", "relocation_model", "ub_checks",
    "fmt_debug", "contract_checks", "rustfmt", "clippy",
    // set by the Kani model checker (`cargo kani`), never by a build
    "kani",
];
static START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\bcfg!\s*\(|#!?\[\s*cfg\s*\(|\bcfg_attr\s*\()").unwrap());
static TERM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"([A-Za-z_]\w*)\s*(?:=\s*"([^"]*)")?"#).unwrap());
static CHECK_CFG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?:check-cfg=|["'])\s*cfg\(\s*([A-Za-z_]\w*)"#).unwrap());
static EMITTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rustc-(?:check-)?cfg=(?:cfg\()?([A-Za-z_]\w*)").unwrap());
static FEATURE_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)^\s*"?([\w-]+)"?\s*="#).unwrap());
static OPTIONAL_DEP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^\s*"?([\w-]+)"?\s*=\s*\{[^}\n]*\boptional\s*=\s*true"#).unwrap()
});

#[derive(Default)]
struct Declared {
    cfgs: BTreeSet<String>,
    features: BTreeSet<String>,
}

/// The `[features]` table's keys and the optional dependencies (implicit features).
fn manifest_features(toml: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_features = false;
    for line in toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_features = t == "[features]";
            continue;
        }
        if in_features {
            if let Some(m) = FEATURE_KEY.captures(line) {
                out.insert(m[1].to_owned());
            }
        }
    }
    out.extend(OPTIONAL_DEP.captures_iter(toml).map(|m| m[1].to_owned()));
    out
}

/// Each `cfg` predicate in `code` (comments already stripped), with its byte offset.
fn predicates(code: &str) -> Vec<(usize, String)> {
    let mut out = vec![];
    for m in START.find_iter(code) {
        let is_attr = m.as_str().starts_with("cfg_attr");
        let (mut depth, mut end) = (1usize, None);
        for (i, ch) in code[m.end()..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(m.end() + i);
                        break;
                    }
                }
                ',' if is_attr && depth == 1 => {
                    end = Some(m.end() + i);
                    break;
                }
                _ => {}
            }
        }
        if let Some(e) = end {
            out.push((m.start(), code[m.end()..e].to_owned()));
        }
    }
    out
}

/// `(name, Some(feature))` for each term the crate does not declare.
fn undeclared(pred: &str, d: &Declared) -> Vec<String> {
    let mut out = vec![];
    for t in TERM.captures_iter(pred) {
        let name = &t[1];
        match (name, t.get(2)) {
            ("feature", Some(v)) if !d.features.contains(v.as_str()) => {
                out.push(format!("feature = \"{}\"", v.as_str()))
            }
            ("feature", _) => {}
            (n, _) if BUILTIN.contains(&n) || d.cfgs.contains(n) => {}
            (n, _) => out.push(n.to_owned()),
        }
    }
    out
}

/// Code with `//` comments and string literals blanked, byte offsets preserved.
fn strip(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut in_str, mut in_line, mut in_block) = (0, false, false, 0usize);
    while i < b.len() {
        let c = b[i] as char;
        let next = b.get(i + 1).copied().unwrap_or(0) as char;
        if in_line {
            if c == '\n' {
                in_line = false;
                out.push('\n');
            } else {
                out.push(' ');
            }
        } else if in_block > 0 {
            if c == '*' && next == '/' {
                in_block -= 1;
                out.push_str("  ");
                i += 1;
            } else {
                out.push(if c == '\n' { '\n' } else { ' ' });
            }
        } else if in_str {
            if c == '\\' {
                out.push_str("  ");
                i += 1;
            } else {
                if c == '"' {
                    in_str = false;
                }
                out.push(if c == '\n' { '\n' } else if c == '"' { '"' } else { ' ' });
            }
        } else if c == '/' && next == '/' {
            in_line = true;
            out.push(' ');
        } else if c == '/' && next == '*' {
            in_block += 1;
            out.push_str("  ");
            i += 1;
        } else if c == '\'' && next == '"' && b.get(i + 2) == Some(&b'\'') {
            out.push_str("   "); // a `'"'` char literal is not a string opener
            i += 2;
        } else if c == '"' {
            in_str = true;
            out.push('"');
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// The `feature = "x"` VALUES must survive stripping, so read predicates from the raw text at
/// the offsets the stripped text found.
fn findings(text: &str, d: &Declared) -> Vec<(usize, String)> {
    let code = strip(text);
    let mut out = vec![];
    for (off, _) in predicates(&code) {
        // re-take the predicate from the raw text so string values are intact
        if let Some((_, raw)) = predicates(&text[off..]).into_iter().next() {
            for name in undeclared(&raw, d) {
                out.push((text[..off].matches('\n').count() + 1, name));
            }
        }
    }
    out
}

impl Rule for UndeclaredCfg {
    fn name(&self) -> &'static str {
        "scan_undeclared_cfg"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let manifests: BTreeMap<PathBuf, &str> = c
            .files
            .iter()
            .filter(|f| f.path.file_name().is_some_and(|n| n == "Cargo.toml"))
            .map(|f| (f.path.parent().unwrap_or(Path::new("")).to_path_buf(), f.text.as_str()))
            .collect();
        let builds: BTreeMap<PathBuf, &str> = c
            .files
            .iter()
            .filter(|f| f.path.file_name().is_some_and(|n| n == "build.rs"))
            .map(|f| (f.path.parent().unwrap_or(Path::new("")).to_path_buf(), f.text.as_str()))
            .collect();
        let workspace: BTreeSet<String> = manifests
            .get(Path::new("sdk/lib/rust"))
            .map(|t| CHECK_CFG.captures_iter(t).map(|m| m[1].to_owned()).collect())
            .unwrap_or_default();
        let mut cache: BTreeMap<PathBuf, Declared> = BTreeMap::new();
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if p.contains("/target/") || p.contains("/.responses/") {
                continue;
            }
            let Some(dir) = f.path.ancestors().skip(1).find(|a| manifests.contains_key(*a)) else {
                continue;
            };
            // Source under no `[package]` (only the workspace manifest above it) is compiled by
            // no crate, so it has no cfg set to be wrong against.
            if !manifests[dir].contains("[package]") {
                continue;
            }
            let d = cache.entry(dir.to_path_buf()).or_insert_with(|| {
                let toml = manifests[dir];
                let mut cfgs = workspace.clone();
                cfgs.extend(CHECK_CFG.captures_iter(toml).map(|m| m[1].to_owned()));
                if let Some(b) = builds.get(dir) {
                    cfgs.extend(EMITTED.captures_iter(b).map(|m| m[1].to_owned()));
                }
                Declared { cfgs, features: manifest_features(toml) }
            });
            for (line, name) in findings(&f.text, d) {
                out.push(format!(
                    "{}:{}: [UNDECLARED_CFG] `{}` is never set for this crate, so this arm is always \
                     dead -- a C `#ifdef __REACTOS__` is simply true here (dead `#else` arm: \
                     `#[cfg(any())]`); if the cfg is deliberate, declare it (feature / check-cfg)",
                    f.path.display(),
                    line,
                    name
                ));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn decl(cfgs: &[&str], features: &[&str]) -> Declared {
        Declared {
            cfgs: cfgs.iter().map(|s| s.to_string()).collect(),
            features: features.iter().map(|s| s.to_string()).collect(),
        }
    }
    #[test]
    fn a_translated_reactos_ifdef_fires_both_spellings() {
        let d = decl(&[], &[]);
        let src = "fn f() {\n    if cfg!(__reactos__) { a() }\n    if cfg!(feature = \"__reactos__\") { b() }\n}\n";
        let got = findings(src, &d);
        assert_eq!(got, vec![(2, "__reactos__".into()), (3, "feature = \"__reactos__\"".into())]);
    }
    #[test]
    fn builtins_declared_cfgs_and_real_features_are_quiet() {
        let d = decl(&["not_reactos"], &["reactos"]);
        let src = "#[cfg(target_arch = \"x86_64\")]\nfn a() {}\n#[cfg(any())]\nfn b() {}\n\
                   #[cfg(not(not_reactos))]\nfn c() {}\n#[cfg(feature = \"reactos\")]\nfn d() {}\n\
                   #[cfg_attr(test, derive(Debug))]\nstruct S;\n";
        assert!(findings(src, &d).is_empty());
    }
    #[test]
    fn cfg_attr_reads_only_its_predicate() {
        let d = decl(&[], &[]);
        assert!(findings("#[cfg_attr(windows, link(name = \"x\"))]\nextern {}\n", &d).is_empty());
    }
    #[test]
    fn comments_and_strings_are_not_code() {
        let d = decl(&[], &[]);
        let src = "// if cfg!(__reactos__)\nlet s = \"cfg!(bogus)\";\n/* #[cfg(bogus)] */\n";
        assert!(findings(src, &d).is_empty());
    }
    #[test]
    fn manifest_features_include_optional_deps() {
        let t = "[package]\nname = \"x\"\n[dependencies]\nfoo = { path = \"../foo\", optional = true }\n\
                 [features]\ndefault = [\"reactos\"]\nreactos = []\n";
        let f = manifest_features(t);
        assert!(f.contains("reactos") && f.contains("foo") && f.contains("default"));
    }
    #[test]
    fn check_cfg_and_build_rs_names_are_declared() {
        let t = "[lints.rust]\nunexpected_cfgs = { level = \"warn\", check-cfg = ['cfg(kani)', \"cfg(ntddi_ge_win7)\"] }\n";
        let got: Vec<String> = CHECK_CFG.captures_iter(t).map(|m| m[1].to_owned()).collect();
        assert_eq!(got, vec!["kani", "ntddi_ge_win7"]);
        let b = "println!(\"cargo::rustc-check-cfg=cfg(smp)\");\nprintln!(\"cargo:rustc-cfg=mp\");\n";
        let got: Vec<String> = EMITTED.captures_iter(b).map(|m| m[1].to_owned()).collect();
        assert_eq!(got, vec!["smp", "mp"]);
    }
}
