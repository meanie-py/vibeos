//! Census of the rustc warnings a build emitted, sorted by whether they can be a BUG (port
//! of tools/rust_warning_census.py; `tools/codegen warning-census`).
//!
//! Most warnings are translation noise -- dead helpers, FFI names that are not snake_case,
//! unused imports -- and a raw count buries the few that are not. Every site is sorted into
//! a RISK tier so the work starts at the top:
//!
//!   UB      undefined or miscompiled as written (`invalid_value`, `deref_nullptr`, a
//!           self-recursive body, an FFI type with no stable layout).
//!   LOGIC   plainly not what the author meant (a statement with no effect, a discarded
//!           comparison, a null check that cannot fire, a clashing extern).
//!   NOISE   style and dead code.
//!
//! A lint not classified here is UNCLASSIFIED, never folded into NOISE: a new rustc lint
//! arrives unranked, and defaulting it to "harmless" is how a real one would hide.
//!
//! PASS BUILD DIRS (`build-<arch>`), not logs. A warm build's log carries only what it
//! recompiled, and even a clean log can miss a crate. Cargo keeps every unit's rustc JSON
//! in `.fingerprint/<crate>-<hash>/output-lib-*` (cargo 1.100: `build/<crate>/<hash>/fingerprint/`),
//! and a unit counts only if it is FRESH
//! (vibeos_codegen::cargo_units, the deny gate's rule): a crate whose every unit is stale is
//! refused (exit 3; `--allow-stale` names it and reports the rest). Bodies a cell builds
//! privately are read from the shared `unit_dirs` list too. A body the ARTIFACT STORE served
//! never ran cargo in this lane; `--recheck-store-hits` reads the `diagnostics.jsonl` its
//! store action published, and `--cargo-recheck` re-derives an older action with `cargo
//! check` and the action's exact argv/RUSTFLAGS (into a target dir NO gate reads).
//!
//! FROM LOGS the lint name is INFERRED: rustc names a lint on its first occurrence per
//! crate only, so every annotated block teaches its message TEMPLATE (backticks and numbers
//! blanked) and an unannotated one takes what its template was taught. Ambiguous templates
//! teach nothing; an untaught template is UNATTRIBUTED.
//!
//! `--lint` asks each toolchain whose units were read whether it KNOWS the lint (a count of
//! a nightly-only lint over stable units is a vacuous 0, which once shipped as a verified
//! result) and refuses when none does.
use crate::cargo_units::{self, coverage, package_dirs, unit_dirs, CANON};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

pub const UB: &[&str] = &[
    "invalid_value",
    "deref_nullptr",
    "unconditional_recursion",
    "invalid_reference_casting",
    "dangling_pointers_from_temporaries",
    "dangling_pointers_from_locals",
    "improper_ctypes",
    "improper_ctypes_definitions",
    "static_mut_refs",
    "invalid_null_arguments",
    "ptr_to_integer_transmute_in_consts",
    "integer_to_ptr_transmutes",
    "invalid_from_utf8",
    "uninhabited_static",
    "undefined_naked_function_abi",
];
pub const LOGIC: &[&str] = &[
    // `transmute(f as usize)` into a callback slot: rustc never compares the signature or
    // ABI with the slot's type. An ABI smell, not style.
    "function_casts_as_integer",
    "path_statements",
    "shadowed_label", // no lint name from rustc; see UNNAMED
    // A sub-register operand formatted as the full register: classpnp's `lock cmpxchg`
    // with an i32 became an 8-byte store into a 4-byte LONG on amd64 (2026-11-29). Kept
    // out of UB, which is the set the rust_ub_deny ratchet keys on.
    "asm_sub_register",
    // stdcall/fastcall on a target without that ABI: "fastcall" off x86 means something else.
    "unsupported_calling_conventions",
    "unused_comparisons",
    "unused_must_use",
    "useless_ptr_null_checks",
    "unreachable_code",
    "unreachable_patterns",
    "clashing_extern_declarations",
    // An unknown cfg is always false, so its branch silently never compiles (cdfs's
    // `cfg!(not(reactos))`, desk's `feature = "unicode"`, 2026-10-17).
    "unexpected_cfgs",
    "unpredictable_function_pointer_comparisons",
    "ambiguous_wide_pointer_comparisons",
    "overflowing_literals",
    "unused_assignments",
    "dropping_references",
    "dropping_copy_types",
    "forgetting_references",
    "forgetting_copy_types",
    "invalid_nan_comparisons",
    "let_underscore_drop",
    "while_true",
    "irrefutable_let_patterns",
    "bindings_with_variant_name",
    "no_mangle_generic_items",
    "overlapping_range_endpoints",
    "non_contiguous_range_endpoints",
    "unused_results",
    "arithmetic_overflow",
    "unconditional_panic",
];
pub const NOISE: &[&str] = &[
    "dead_code",
    "unused_imports",
    "unused_variables",
    "unused_mut",
    "unused_labels",
    "unused_macros",
    "unused_doc_comments",
    "unused_unsafe",
    "unused_parens",
    "unused_braces",
    "unused_attributes",
    "unused_features",
    "unused_allocation",
    "unused_macro_rules",
    "non_snake_case",
    "non_camel_case_types",
    "non_upper_case_globals",
    "bad_asm_style",
    "unnecessary_transmutes",
    "private_interfaces",
    "private_bounds",
    "hidden_glob_reexports",
    "ambiguous_glob_reexports",
    "special_module_name",
    "redundant_semicolons",
    "ellipsis_inclusive_range_patterns",
    "deprecated",
    "unstable_name_collisions",
    "non_local_definitions",
    "renamed_and_removed_lints",
    "unknown_lints",
    "stable_features",
    "unused_qualifications",
    "repr_transparent_external_private_fields",
    "missing_abi",
    "uncommon_codepoints",
    "confusable_idents",
    "mixed_script_confusables",
];
pub const TIERS: &[&str] = &["UB", "LOGIC", "NOISE", "UNCLASSIFIED"];

pub fn tier_of(lint: &str) -> &'static str {
    if UB.contains(&lint) {
        "UB"
    } else if LOGIC.contains(&lint) {
        "LOGIC"
    } else if NOISE.contains(&lint) {
        "NOISE"
    } else {
        "UNCLASSIFIED"
    }
}

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}
static HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"^warning: (?P<msg>.+)$"));
static SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^warning: `(?P<crate>[^`]+)` \((?P<kind>[^)]+)\) generated (?P<n>\d+) warnings?")
});
static LOC: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*--> (?P<path>[^:\s]+):(?P<line>\d+):(?P<col>\d+)"));
static NOTE: LazyLock<Regex> = LazyLock::new(|| re(r"#\[warn\((?P<lint>[a-z0-9_]+)\)\]"));
static BACKTICK: LazyLock<Regex> = LazyLock::new(|| re(r"`[^`]*`"));
static NUM: LazyLock<Regex> = LazyLock::new(|| re(r"\b\d+\b"));
static LIST: LazyLock<Regex> = LazyLock::new(|| re(r"`_`(?:(?:, | and |, and | or |, or )`_`)+"));
static PLURAL: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\b(import|variant|field|function|method|constant|associated item|macro|label)s\b")
});

/// The message with its specifics blanked: `unused imports: `A`, `B`, and `C`` and
/// `unused import: `D`` are one shape, so a list collapses and a plural folds.
pub fn template(msg: &str) -> String {
    let t = NUM
        .replace_all(&BACKTICK.replace_all(msg, "`_`"), "N")
        .into_owned();
    py_strip(&PLURAL.replace_all(&LIST.replace_all(&t, "`_`"), "$1")).to_string()
}

/// Consulted ONLY when no annotated block taught the template: a taught template always
/// wins, so this cannot override what rustc itself said.
static FALLBACK: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"^unused imports?: ", "unused_imports"),
        (r" is never read$", "unused_assignments"),
        (
            r"should have an upper camel case name$",
            "non_camel_case_types",
        ),
        (r"should have a snake case name$", "non_snake_case"),
        (r"should have an upper case name$", "non_upper_case_globals"),
        (r" (is|are) never (used|constructed|read)", "dead_code"),
        (r"^unnecessary parentheses", "unused_parens"),
        (r"^unnecessary braces", "unused_braces"),
        (r"^unused variables?: ", "unused_variables"),
        (r"^variable does not need to be mutable$", "unused_mut"),
        (r"^unnecessary `unsafe` block$", "unused_unsafe"),
        (r"^unused label$", "unused_labels"),
        (r"^unnecessary transmute$", "unnecessary_transmutes"),
    ]
    .into_iter()
    .map(|(r, l)| (re(r), l))
    .collect()
});

/// rustc warnings that carry no lint name, given one so they can be ranked. A shadowed
/// label is a C `goto` target a translation re-opened as an inner labelled block (imm32's
/// `break 'FINALIZE` fell through to a second WM_IME_REPORT send, 2026-11-29).
static UNNAMED: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![(
        "shadowed_label",
        re(r"^label name `[^`]+` shadows a label name"),
    )]
});

#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub path: String,
    pub line: u64,
    pub col: u64,
    pub msg: String,
    pub lint: Option<String>,
    pub snippet: String,
    pub arches: BTreeSet<String>,
}
impl Site {
    fn new(
        path: &str,
        line: u64,
        col: u64,
        msg: &str,
        lint: Option<String>,
        snippet: &str,
    ) -> Self {
        Site {
            path: path.into(),
            line,
            col,
            msg: msg.into(),
            lint,
            snippet: snippet.into(),
            arches: BTreeSet::new(),
        }
    }
    pub fn krate(&self) -> &str {
        self.path.split('/').next().unwrap_or("")
    }
    fn key(&self) -> (String, u64, u64, String) {
        (self.path.clone(), self.line, self.col, template(&self.msg))
    }
}

pub const PY_WS: &[char] = &[
    ' ', '\t', '\n', '\r', '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\x1f', '\u{85}', '\u{a0}',
    '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}',
    '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}',
    '\u{3000}',
];
pub fn py_strip(s: &str) -> &str {
    s.trim_matches(PY_WS)
}
pub fn first_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
/// Python's `str.splitlines()`.
pub fn python_lines(s: &str) -> Vec<&str> {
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

/// (warning sites in order, {crate: warnings rustc says it generated}) from a build log.
pub fn parse_log(text: &str) -> (Vec<Site>, BTreeMap<String, u64>) {
    let mut sites: Vec<Site> = vec![];
    let mut claimed = BTreeMap::new();
    // `cur`: the open block; `Some(Some(i))` once its location made it sites[i].
    let mut cur: Option<(Site, Option<usize>)> = None;
    let mut want_snippet = false;
    for raw in python_lines(text) {
        let line = raw.trim_end_matches(PY_WS);
        if let Some(m) = SUMMARY.captures(line) {
            cur = None;
            // One claim per cargo invocation that builds the crate: keep the largest.
            let n: u64 = m["n"].parse().unwrap_or(0);
            let e = claimed.entry(m["crate"].to_string()).or_insert(0);
            *e = (*e).max(n);
            continue;
        }
        if let Some(m) = HEAD.captures(line) {
            cur = Some((Site::new("", 0, 0, &m["msg"], None, ""), None));
            want_snippet = false;
            continue;
        }
        if line.starts_with("error") {
            cur = None;
            continue;
        }
        let Some((open, idx)) = cur.as_mut() else {
            continue;
        };
        let Some(i) = *idx else {
            if let Some(m) = LOC.captures(line) {
                open.path = m["path"].to_string();
                open.line = m["line"].parse().unwrap_or(0);
                open.col = m["col"].parse().unwrap_or(0);
                sites.push(open.clone());
                *idx = Some(sites.len() - 1);
                want_snippet = true;
            }
            continue;
        };
        let s = &mut sites[i];
        if want_snippet {
            let snip = Regex::new(&format!(r"^\s*{}\s+\|\s?(.*)$", s.line)).unwrap();
            if let Some(m) = snip.captures(line) {
                s.snippet = first_chars(py_strip(&m[1]), 160);
                want_snippet = false;
            }
        }
        if s.lint.is_none() {
            if let Some(m) = NOTE.captures(line) {
                s.lint = Some(m["lint"].to_string());
            }
        }
    }
    (sites, claimed)
}

/// Fill each unannotated site's lint from the template an annotated one taught. A template
/// taught two DIFFERENT lints teaches nothing: guessing would be a confident wrong answer.
pub fn attribute(sites: &mut [Site]) {
    let mut taught: HashMap<String, BTreeSet<String>> = HashMap::new();
    for s in sites.iter() {
        if let Some(l) = &s.lint {
            taught
                .entry(template(&s.msg))
                .or_default()
                .insert(l.clone());
        }
    }
    for s in sites.iter_mut().filter(|s| s.lint.is_none()) {
        match taught.get(&template(&s.msg)) {
            Some(l) if l.len() == 1 => s.lint = l.iter().next().cloned(),
            Some(l) if !l.is_empty() => {}
            _ => {
                s.lint = FALLBACK
                    .iter()
                    .find(|(r, _)| r.is_match(&s.msg))
                    .map(|(_, l)| l.to_string())
            }
        }
    }
}

/// arch -> its sites, in first-insertion order (the order merge's ties keep).
pub type PerArch = Vec<(String, Vec<Site>)>;
pub fn per_arch_slot<'a>(p: &'a mut PerArch, arch: &str) -> &'a mut Vec<Site> {
    let i = match p.iter().position(|(a, _)| a == arch) {
        Some(i) => i,
        None => {
            p.push((arch.to_string(), vec![]));
            p.len() - 1
        }
    };
    &mut p[i].1
}

pub fn merge(per_arch: &PerArch) -> Vec<Site> {
    let mut out: Vec<Site> = vec![];
    let mut index: HashMap<(String, u64, u64, String), usize> = HashMap::new();
    for (arch, sites) in per_arch {
        for s in sites {
            let i = *index.entry(s.key()).or_insert_with(|| {
                out.push(Site::new(
                    &s.path,
                    s.line,
                    s.col,
                    &s.msg,
                    s.lint.clone(),
                    &s.snippet,
                ));
                out.len() - 1
            });
            if out[i].lint.is_none() && s.lint.is_some() {
                out[i].lint = s.lint.clone();
            }
            out[i].arches.insert(arch.clone());
        }
    }
    out.sort_by(|a, b| (&a.path, a.line, a.col).cmp(&(&b.path, b.line, b.col)));
    out
}

/// Python's `posixpath.normpath`. Unlike cargo_units::normalize_path it keeps backslashes
/// (a rustc-internal `\\library\\core` path is two sites to the census, not one) and a
/// leading `//`.
pub fn posix_normpath(path: &str) -> String {
    if path.is_empty() {
        return ".".into();
    }
    let lead = if path.starts_with("//") && !path.starts_with("///") {
        2
    } else {
        usize::from(path.starts_with('/'))
    };
    let mut parts: Vec<&str> = vec![];
    for c in path.split('/') {
        match c {
            "" | "." => {}
            ".." if lead == 0 && (parts.is_empty() || parts.last() == Some(&"..")) => {
                parts.push("..")
            }
            ".." => {
                parts.pop();
            }
            _ => parts.push(c),
        }
    }
    let out = format!("{}{}", "/".repeat(lead), parts.join("/"));
    if out.is_empty() {
        ".".into()
    } else {
        out
    }
}

fn unnamed_lint(message: &str) -> Option<String> {
    UNNAMED
        .iter()
        .find(|(_, r)| r.is_match(message))
        .map(|(n, _)| n.to_string())
}

/// One rustc JSON diagnostic as a Site, or None (not a warning, no primary span, or a
/// malformed span -- the Python skipped those on KeyError).
pub fn site_of(diag: &Value) -> Option<Site> {
    if diag.get("level").and_then(Value::as_str) != Some("warning") {
        return None;
    }
    let truthy = |v: &Value| !(v.is_null() || v == &Value::Bool(false));
    let span = diag
        .get("spans")?
        .as_array()?
        .iter()
        .find(|sp| sp.get("is_primary").is_some_and(truthy))?;
    let raw = span.get("file_name")?.as_str()?;
    let path = raw.strip_prefix(CANON).unwrap_or(raw);
    // One spelling per file (menuband reaches shell32's island through `../../`).
    let path = posix_normpath(path.strip_prefix("sdk/lib/rust/").unwrap_or(path));
    let message = diag.get("message")?.as_str()?;
    let snippet = span
        .get("text")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
        .and_then(|a| a[0].get("text"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let lint = diag
        .get("code")
        .and_then(|c| c.get("code"))
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .or_else(|| unnamed_lint(message));
    Some(Site::new(
        &path,
        span.get("line_start")?.as_u64()?,
        span.get("column_start")?.as_u64()?,
        message,
        lint,
        &first_chars(py_strip(snippet), 160),
    ))
}

/// A unit with its cached warnings.
pub struct Unit {
    pub unit: cargo_units::Unit,
    pub sites: Vec<Site>,
}

/// Every library unit cargo built under `build_dir`, with its cached warnings.
pub fn read_build_dir(
    build_dir: &Path,
    repo: &Path,
    packages: &BTreeMap<String, PathBuf>,
) -> Result<Vec<Unit>, String> {
    let mut out = vec![];
    for unit in cargo_units::read_units(build_dir, repo, packages)? {
        let mut sites = vec![];
        if let Ok(rd) = std::fs::read_dir(&unit.fpdir) {
            for e in rd
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with("output-lib-"))
            {
                let Ok(b) = std::fs::read(e.path()) else {
                    continue;
                };
                for line in python_lines(&String::from_utf8_lossy(&b)) {
                    if let Ok(v) = serde_json::from_str::<Value>(line) {
                        sites.extend(site_of(&v));
                    }
                }
            }
        }
        out.push(Unit { unit, sites });
    }
    Ok(out)
}

// --- crates the artifact store served ---------------------------------------------------
//
// A body the store already holds is linked from its archive and cargo never runs for it in
// the lane, so its fingerprint is whatever the last private compile left. The census
// re-derives its diagnostics from the store action (published diagnostics.jsonl), or with
// `cargo check` using the action's EXACT argv and RUSTFLAGS into
// sdk/lib/rust/target/census-check-<arch> -- deliberately NOT a dir rust_ub_deny reads: a
// gate whose verdict changed with whether someone ran the census would not be a gate. An
// unreadable ref or action is a hard error, never a fallback to default features.

pub const TRIPLE_ARCH: &[(&str, &str)] = &[
    ("i686-pc-windows-gnu", "i386"),
    ("x86_64-pc-windows-gnu", "amd64"),
    ("aarch64-pc-windows-gnullvm", "arm64"),
];
const LIB_KINDS: &[&str] = &["lib", "rlib", "staticlib", "cdylib", "dylib"];

pub fn store_root() -> PathBuf {
    match std::env::var_os("VIBEOS_ARTIFACT_STORE_ROOT") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join("vibeos-artifact-store"),
    }
}

fn read_json(p: &Path, what: &str) -> Result<Value, String> {
    let t = std::fs::read_to_string(p)
        .map_err(|e| format!("unreadable {what} {}: {e}", p.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("unreadable {what} {}: {e}", p.display()))
}

/// {(arch, body): {action key}} for the refs this lane's builds recorded.
pub fn lane_actions(
    store: &Path,
    lane: &Path,
) -> Result<BTreeMap<(String, String), BTreeSet<String>>, String> {
    static CELL: LazyLock<Regex> = LazyLock::new(|| re(r"/cell-link-v1-(i386|amd64|arm64)-\d+/"));
    let refs = store.join("v1/refs");
    if !refs.is_dir() {
        return Err(format!("no artifact store refs at {}", refs.display()));
    }
    let lane_s = lane
        .canonicalize()
        .unwrap_or_else(|_| lane.to_path_buf())
        .to_string_lossy()
        .into_owned();
    let mut out: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for e in std::fs::read_dir(&refs)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let f = e.path();
        if f.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let r = match read_json(&f, "store ref") {
            // Another lane dropped it after the listing.
            Err(_) if matches!(f.try_exists(), Ok(false)) => continue,
            r => r?,
        };
        if r.get("lane").and_then(Value::as_str) != Some(lane_s.as_str()) {
            continue;
        }
        let consumer = match r.get("consumer") {
            Some(Value::String(s)) => s.clone(),
            Some(v) if !v.is_null() => v.to_string(),
            _ => String::new(),
        };
        let fields: Vec<&str> = consumer.split('|').collect();
        let key = r
            .get("action_key")
            .and_then(Value::as_str)
            .filter(|k| !k.is_empty());
        let (true, Some(key)) = (fields.len() >= 3, key) else {
            return Err(format!("malformed store ref {}: {r}", f.display()));
        };
        // The consuming CELL's arch: its triple is no use (a kernel cell once linked on
        // `i686-kernel` while the store built the body on the builtin triple).
        let Some(m) = CELL.captures(fields[1]) else {
            return Err(format!(
                "store ref {} names no cell-link arch dir: {}",
                f.display(),
                fields[1]
            ));
        };
        out.entry((m[1].to_string(), fields[2].to_string()))
            .or_default()
            .insert(key.to_string());
    }
    Ok(out)
}

/// The action's recorded `cargo build` argv as a `cargo check` emitting rustc JSON, and its
/// recorded RUSTFLAGS. Only the verb, the manifest path, the output format and the worker's
/// `-vv --jobs 1` change.
pub fn check_command(action: &Value, manifest: &Path) -> Result<(Vec<String>, String), String> {
    let key = action
        .get("action_key")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "None".into());
    let argv: Vec<String> = action
        .pointer("/descriptor/context/effective_config/argv")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .ok_or_else(|| format!("action {key} has no argv/RUSTFLAGS"))?;
    let flags = action
        .pointer("/configuration/environment/RUSTFLAGS")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("action {key} has no argv/RUSTFLAGS"))?
        .to_string();
    if argv.len() < 2 || !argv[0].ends_with("cargo") || argv[1] != "build" {
        return Err(format!("action {key} is not a cargo build: {argv:?}"));
    }
    let mut out = vec!["cargo".to_string(), "check".to_string()];
    let mut rest = argv[2..].iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--manifest-path" => {
                rest.next();
                out.extend([
                    "--manifest-path".to_string(),
                    manifest.display().to_string(),
                ]);
            }
            "--jobs" => {
                rest.next();
            }
            "-vv" => {}
            _ => out.push(a.clone()),
        }
    }
    if !out.iter().any(|a| a == "--manifest-path") {
        return Err(format!("action {key} argv has no --manifest-path"));
    }
    out.push("--message-format=json".into());
    Ok((out, flags))
}

/// "path+file:///…/acpi-rust#0.1.0" or "…#acpi-rust@0.1.0" -> the package name.
pub fn pkg_name(package_id: &str) -> String {
    let (head, tail) = package_id.rsplit_once('#').unwrap_or(("", package_id));
    if let Some((name, _)) = tail.split_once('@') {
        return name.to_string();
    }
    let base = if package_id.contains('#') {
        head
    } else {
        package_id
    };
    base.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

type Found = BTreeMap<String, Vec<Site>>;

/// `cargo check --message-format=json` lines -> ({crate: sites}, {crates compiled}), for
/// `wanted` (None: every workspace -- `path+file` -- package).
pub fn parse_check_output(
    stdout: &str,
    wanted: Option<&BTreeSet<String>>,
) -> (Found, BTreeSet<String>) {
    let (mut found, mut compiled) = (Found::new(), BTreeSet::new());
    for line in python_lines(stdout) {
        let Ok(msg) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let pkg = match msg.get("package_id") {
            Some(Value::String(s)) => s.clone(),
            Some(v) if !v.is_null() => v.to_string(),
            _ => String::new(),
        };
        let name = pkg_name(&pkg);
        match wanted {
            None if !pkg.starts_with("path+file://") => continue,
            Some(w) if !w.contains(&name) => continue,
            _ => {}
        }
        let kinds: Vec<&str> = msg
            .pointer("/target/kind")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let reason = msg.get("reason").and_then(Value::as_str);
        if reason == Some("compiler-artifact") && kinds.iter().any(|k| LIB_KINDS.contains(k)) {
            compiled.insert(name);
        } else if reason == Some("compiler-message") {
            if let Some(s) = msg.get("message").and_then(site_of) {
                found.entry(name).or_default().push(s);
            }
        }
    }
    (found, compiled)
}

fn arch_action_keys(store: &Path, repo: &Path, arch: &str) -> Result<Vec<String>, String> {
    let actions = lane_actions(store, repo)?;
    let keys: BTreeSet<String> = actions
        .iter()
        .filter(|((a, _), _)| a == arch)
        .flat_map(|(_, ks)| ks.iter().cloned())
        .collect();
    Ok(keys.into_iter().collect())
}

/// Re-derive every store-served body of `arch` (and its workspace dependencies) with
/// `cargo check`, for crates `covered` (fresh locally) does not account for.
pub fn recheck(
    build_dir: &Path,
    repo: &Path,
    arch: &str,
    covered: &BTreeSet<String>,
    store: &Path,
) -> Result<(Found, usize), String> {
    let keys = arch_action_keys(store, repo, arch)?;
    let target = repo.join(format!("sdk/lib/rust/target/census-check-{arch}"));
    let manifest = repo.join("sdk/lib/rust/Cargo.toml");
    let (mut found, mut compiled) = (Found::new(), BTreeSet::new());
    for key in &keys {
        let action = read_json(
            &store.join(format!("v1/actions/{key}.json")),
            "store action",
        )?;
        let (argv, flags) = check_command(&action, &manifest)?;
        // cwd = the build dir: inside the worktree (its rust-toolchain.toml pins rustc) but
        // outside sdk/lib/rust, whose .cargo/config.toml the store's worker never read.
        let out = Command::new(&argv[0])
            .args(&argv[1..])
            .current_dir(build_dir)
            .env("RUSTFLAGS", flags)
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_INCREMENTAL", "0")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .output()
            .map_err(|e| format!("cargo check for store action {key}: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let lines: Vec<&str> = python_lines(&err);
            let tail = lines[lines.len().saturating_sub(15)..].join("\n");
            return Err(format!(
                "cargo check for store action {key} failed (rc={}):\n{tail}",
                out.status.code().unwrap_or(-1)
            ));
        }
        let (c_found, c_compiled) = parse_check_output(&String::from_utf8_lossy(&out.stdout), None);
        compiled.extend(c_compiled.into_iter().filter(|c| !covered.contains(c)));
        for (c, s) in c_found {
            found.entry(c).or_default().extend(s);
        }
    }
    Ok((
        compiled
            .into_iter()
            .map(|c| {
                let s = found.remove(&c).unwrap_or_default();
                (c, s)
            })
            .collect(),
        keys.len(),
    ))
}

/// Every path package's NAME under sdk/lib/rust (names, not dirs: 3 of 1333 differ).
pub fn workspace_packages(repo: &Path) -> Result<BTreeSet<String>, String> {
    static NAME: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^\s*name\s*=\s*"([^"]+)""#));
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["ls-files", "-z", "--", "sdk/lib/rust/*Cargo.toml"])
        .output()
        .map_err(|e| format!("cannot list workspace manifests: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cannot list workspace manifests: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let mut names = BTreeSet::new();
    for rel in String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|s| !s.is_empty())
    {
        let Ok(b) = std::fs::read(repo.join(rel)) else {
            continue;
        };
        let text = String::from_utf8_lossy(&b);
        if let Some((_, table)) = text.split_once("[package]") {
            let table = table.split("\n[").next().unwrap_or("");
            if let Some(m) = NAME.captures(table) {
                names.insert(m[1].to_string());
            }
        }
    }
    Ok(names)
}

/// The same selection as `recheck`, read from each action's published diagnostics.jsonl.
/// An action with no diagnostics record is a hard error, never "0 warnings".
pub fn store_diagnostics(
    repo: &Path,
    arch: &str,
    covered: &BTreeSet<String>,
    store: &Path,
) -> Result<(Found, usize), String> {
    static UNIT_HASH: LazyLock<Regex> = LazyLock::new(|| re(r"^(?P<crate>.+)-[0-9a-f]{16}$"));
    let keys = arch_action_keys(store, repo, arch)?;
    let workspace = workspace_packages(repo)?;
    let (mut found, mut compiled) = (Found::new(), BTreeSet::new());
    for key in &keys {
        let action = read_json(
            &store.join(format!("v1/actions/{key}.json")),
            "store action",
        )?;
        let record = action
            .get("outputs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|o| o.get("role").and_then(Value::as_str) == Some("diagnostics"));
        let sha = record
            .and_then(|r| r.get("sha256"))
            .filter(|s| !s.is_null() && s.as_str() != Some(""));
        let Some(sha) = sha else {
            return Err(format!("store action {key} has no diagnostics record (published before the store kept them): rebuild this lane so the store re-publishes it, or pass --cargo-recheck to re-derive it with `cargo check`"));
        };
        let sha = sha
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| sha.to_string());
        let blob = store
            .join("v1/blobs/sha256")
            .join(&sha[..2.min(sha.len())])
            .join(&sha);
        let text = std::fs::read_to_string(&blob)
            .map_err(|e| format!("unreadable store diagnostics {}: {e}", blob.display()))?;
        for line in python_lines(&text)
            .into_iter()
            .filter(|l| !py_strip(l).is_empty())
        {
            let row: Value = serde_json::from_str(line)
                .map_err(|e| format!("unreadable store diagnostics {}: {e}", blob.display()))?;
            let unit = match row.get("unit") {
                Some(Value::String(s)) => s.clone(),
                Some(v) if !v.is_null() => v.to_string(),
                _ => String::new(),
            };
            let krate = UNIT_HASH
                .captures(&unit)
                .map(|m| m["crate"].to_string())
                .unwrap_or_default();
            if krate.is_empty() || covered.contains(&krate) || !workspace.contains(&krate) {
                continue;
            }
            compiled.insert(krate.clone());
            for msg in row
                .get("messages")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(s) = site_of(msg) {
                    found.entry(krate.clone()).or_default().push(s);
                }
            }
        }
    }
    Ok((
        compiled
            .into_iter()
            .map(|c| {
                let s = found.remove(&c).unwrap_or_default();
                (c, s)
            })
            .collect(),
        keys.len(),
    ))
}

// --- which rustc could have emitted a lint ---------------------------------------------

/// {"stable": <rust-toolchain.toml channel>, "nightly": <.rust-nightly>} for this tree; the second only
/// in one from before i386 user mode moved to the stable pin.
pub fn toolchain_names(repo: &Path) -> BTreeMap<String, String> {
    static CH: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^channel\s*=\s*"([^"]+)""#));
    let mut out = BTreeMap::new();
    if let Ok(t) = std::fs::read_to_string(repo.join("rust-toolchain.toml")) {
        if let Some(m) = CH.captures(&t) {
            out.insert("stable".into(), m[1].to_string());
        }
    }
    if let Ok(n) = std::fs::read_to_string(repo.join(".rust-nightly")) {
        if !py_strip(&n).is_empty() {
            out.insert("nightly".into(), py_strip(&n).to_string());
        }
    }
    out
}

/// `nightly` for a unit built on a custom target JSON (only the build-std kernel cells),
/// `stable` otherwise.
pub fn unit_toolchain(fpdir: &Path) -> &'static str {
    static CUSTOM: LazyLock<Regex> = LazyLock::new(|| re(r"^(i686|x86_64|aarch64)-"));
    // <triple>/release/.fingerprint/<unit> (cargo 1.92) or
    // <triple>/release/build/<crate>/<hash>/fingerprint (cargo 1.100's build-dir layout).
    let depth = if fpdir.file_name().is_some_and(|n| n == "fingerprint") { 5 } else { 3 };
    let triple = fpdir
        .ancestors()
        .nth(depth)
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let builtin = TRIPLE_ARCH.iter().any(|(t, _)| *t == triple)
        || ["x86_64-unknown-linux-gnu", "i686-unknown-linux-gnu"].contains(&triple.as_str());
    if !builtin && CUSTOM.is_match(&triple) {
        "nightly"
    } else {
        "stable"
    }
}

/// The lint names `rustc -W help` lists under RUSTUP_TOOLCHAIN=<toolchain>.
pub fn known_lints(toolchain: &str) -> Result<BTreeSet<String>, String> {
    static ROW: LazyLock<Regex> =
        LazyLock::new(|| re(r"^\s+([a-z0-9][a-z0-9-]*)\s+(allow|warn|deny|forbid)\s"));
    let out = Command::new("rustc")
        .args(["-W", "help"])
        .env("RUSTUP_TOOLCHAIN", toolchain)
        .output()
        .map_err(|e| format!("rustc for {toolchain}: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let names: BTreeSet<String> = python_lines(&stdout)
        .iter()
        .filter_map(|l| ROW.captures(l))
        .map(|m| m[1].replace('-', "_"))
        .collect();
    if !out.status.success() || names.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: String = err
            .chars()
            .rev()
            .take(300)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        return Err(format!(
            "`rustc -W help` under {toolchain} failed (rc={}): {tail}",
            out.status.code().unwrap_or(-1)
        ));
    }
    Ok(names)
}

fn arch_of_build_dir(d: &Path) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| re(r"build-(i386|amd64|arm64)$"));
    let full = d.canonicalize().unwrap_or_else(|_| d.to_path_buf());
    R.captures(&full.to_string_lossy())
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| {
            d.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
}
pub fn arch_of(log: &Path) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| re(r"-build-(i386|amd64|arm64)"));
    R.captures(&log.to_string_lossy())
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| {
            log.parent()
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
}

/// `json.dump(rows, indent=1)` of the --json rows, Python's field order and ASCII escapes.
fn json_rows(sites: &[Site]) -> String {
    let s = |x: &str| vibeos_build::json::dumps(&Value::String(x.into()), false);
    if sites.is_empty() {
        return "[]".into();
    }
    let mut out = String::from("[\n");
    for (i, site) in sites.iter().enumerate() {
        let lint = site.lint.as_deref().map_or("null".to_string(), s);
        let tier = site.lint.as_deref().map_or("UNCLASSIFIED", tier_of);
        let arches = if site.arches.is_empty() {
            "[]".to_string()
        } else {
            format!(
                "[\n{}\n  ]",
                site.arches
                    .iter()
                    .map(|a| format!("   {}", s(a)))
                    .collect::<Vec<_>>()
                    .join(",\n")
            )
        };
        out.push_str(&format!(
            " {{\n  \"path\": {},\n  \"line\": {},\n  \"col\": {},\n  \"lint\": {lint},\n  \"tier\": {},\n  \"msg\": {},\n  \"snippet\": {},\n  \"arches\": {arches}\n }}",
            s(&site.path), site.line, site.col, s(tier), s(&site.msg), s(&site.snippet)
        ));
        out.push_str(if i + 1 < sites.len() { ",\n" } else { "\n" });
    }
    out.push(']');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::TempDir;
    use serde_json::json;

    // The real shape, from a vibeos-cli build log: only the FIRST occurrence of a lint in a
    // crate carries its `#[warn(..)]` note.
    const LOG: &str = "   Compiling kernel32-rust v0.1.0 (/tmp/vibeos/sdk/lib/rust/kernel32-rust)
warning: comparison is useless due to type limits
    --> kernel32-rust/src/client/path.rs:1606:28
     |
1606 |                         if Result > 0xFFFFFFFF {
     |                            ^^^^^^^^^^^^^^^^^^^
     |
     = note: `#[warn(unused_comparisons)]` on by default

warning: comparison is useless due to type limits
    --> kernel32-rust/src/client/path.rs:1669:32
     |
1669 | ...                   if Result > 0xFFFFFFFF {
     |                          ^^^^^^^^^^^^^^^^^^^

warning: path statement with no effect
   --> kernel32-rust/src/client/loader.rs:141:5
    |
141 |     UNIMPLEMENTED;
    |     ^^^^^^^^^^^^^^
    |
    = note: `#[warn(path_statements)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `FOO`
 --> kernel32-rust/src/a.rs:1:5
  |
1 | use x::FOO;
  |     ^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused imports: `BAR`, `BAZ`, and `QUX`
 --> kernel32-rust/src/b.rs:2:5
  |
2 | use x::{BAR, BAZ, QUX};
  |         ^^^

warning: `kernel32-rust` (lib) generated 5 warnings
";

    fn sites(text: &str) -> Vec<Site> {
        let (mut s, _) = parse_log(text);
        attribute(&mut s);
        s
    }

    #[test]
    fn an_unannotated_block_takes_the_lint_its_template_was_taught() {
        let s = sites(LOG);
        assert!(s.iter().any(|s| s.path.ends_with("path.rs")
            && s.line == 1669
            && s.lint.as_deref() == Some("unused_comparisons")));
        assert_eq!(s[0].snippet, "if Result > 0xFFFFFFFF {");
    }

    #[test]
    fn a_group_note_names_the_specific_lint_not_the_group() {
        let s = sites(LOG).into_iter().find(|s| s.line == 141).unwrap();
        assert_eq!(s.lint.as_deref(), Some("path_statements"));
        assert_eq!(tier_of("path_statements"), "LOGIC");
    }

    #[test]
    fn a_list_and_a_plural_fold_into_one_template() {
        let s = sites(LOG)
            .into_iter()
            .find(|s| s.path.ends_with("b.rs"))
            .unwrap();
        assert_eq!(s.lint.as_deref(), Some("unused_imports"));
        assert_eq!(
            template("unused imports: `A`, `B`, and `C`"),
            template("unused import: `D`")
        );
    }

    #[test]
    fn the_crate_summary_is_a_claim_not_a_site() {
        let (s, claimed) = parse_log(LOG);
        assert_eq!(claimed, BTreeMap::from([("kernel32-rust".to_string(), 5)]));
        assert!(s.iter().all(|s| !s.msg.contains("generated")));
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn a_template_taught_two_lints_attributes_neither() {
        let log = "warning: same words\n --> a-rust/src/x.rs:1:1\n  |\n  = note: `#[warn(dead_code)]` on by default\n\nwarning: same words\n --> b-rust/src/x.rs:1:1\n  |\n  = note: `#[warn(invalid_value)]` on by default\n\nwarning: same words\n --> c-rust/src/x.rs:1:1\n  |\n";
        assert_eq!(
            sites(log)
                .into_iter()
                .find(|s| s.path.starts_with("c-rust"))
                .unwrap()
                .lint,
            None
        );
    }

    #[test]
    fn an_unknown_lint_is_unclassified_and_the_tiers_are_disjoint() {
        assert_eq!(tier_of("some_lint_from_rustc_2027"), "UNCLASSIFIED");
        for l in UB.iter().chain(LOGIC).chain(NOISE) {
            assert_eq!(
                [UB, LOGIC, NOISE].iter().filter(|t| t.contains(l)).count(),
                1,
                "{l}"
            );
        }
    }

    #[test]
    fn the_same_site_on_two_arches_is_one_site_seen_twice() {
        let a = sites(LOG);
        let merged = merge(&vec![
            ("i386".into(), a.clone()),
            ("arm64".into(), a.clone()),
        ]);
        assert_eq!(merged.len(), a.len());
        assert!(merged
            .iter()
            .all(|s| s.arches == BTreeSet::from(["i386".to_string(), "arm64".to_string()])));
        assert_eq!(
            arch_of(Path::new(
                "/tmp/vibeos-cli/20261008-011558-ngiwyrng-build-arm64/full.log"
            )),
            "arm64"
        );
    }

    #[test]
    fn normpath_matches_posixpath() {
        for (i, o) in [
            ("", "."),
            ("a/../..", ".."),
            ("/a/../..", "/"),
            ("//a/./b", "//a/b"),
            ("///a", "/a"),
            ("x\\y/../z", "z"),
            ("../../shell32-rust/src/a.rs", "../../shell32-rust/src/a.rs"),
            ("a/b/", "a/b"),
        ] {
            assert_eq!(posix_normpath(i), o, "{i}");
        }
    }

    fn diag(path: &str, line: u64, lint: &str, msg: &str) -> Value {
        json!({"$message_type": "diagnostic", "message": msg, "code": {"code": lint, "explanation": null},
            "level": "warning", "children": [],
            "spans": [{"file_name": path, "line_start": line, "column_start": 5, "is_primary": true, "text": [{"text": "    x = 0;"}]}]})
    }

    fn touch(p: &Path, secs: u64) {
        std::fs::File::options()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
    }

    fn unit(
        target: &Path,
        krate: &str,
        h: &str,
        deps: &[&str],
        output: Option<&[Value]>,
    ) -> PathBuf {
        let fp = target.join(".fingerprint").join(format!("{krate}-{h}"));
        std::fs::create_dir_all(&fp).unwrap();
        let lib = krate.replace('-', "_");
        std::fs::write(fp.join(format!("lib-{lib}.json")), "{}").unwrap();
        if let Some(o) = output {
            let lines: Vec<String> = o.iter().map(Value::to_string).collect();
            std::fs::write(
                fp.join(format!("output-lib-{lib}")),
                lines.join("\n") + "\n",
            )
            .unwrap();
        }
        std::fs::create_dir_all(target.join("deps")).unwrap();
        std::fs::write(
            target.join(format!("deps/{lib}-{h}.d")),
            format!(
                "/tmp/vibeos/build-i386/x/deps/{lib}-{h}.d: {}\n\n",
                deps.join(" ")
            ),
        )
        .unwrap();
        std::fs::write(fp.join("invoked.timestamp"), "").unwrap();
        touch(&fp.join("invoked.timestamp"), 2000);
        fp
    }

    #[test]
    fn a_build_dir_reports_fresh_units_and_refuses_edited_ones() {
        let t = TempDir::new().unwrap();
        let repo = t.path().join("repo");
        let src = repo.join("sdk/lib/rust");
        for f in [
            "good-rust/src/lib.rs",
            "clean-rust/src/lib.rs",
            "edited-rust/src/lib.rs",
        ] {
            std::fs::create_dir_all(src.join(f).parent().unwrap()).unwrap();
            std::fs::write(src.join(f), "").unwrap();
            touch(&src.join(f), 1000);
        }
        let target = repo.join("build-i386/t/i686/release");
        unit(
            &target,
            "good-rust",
            &"0".repeat(16),
            &["good-rust/src/lib.rs"],
            Some(&[diag(
                "good-rust/src/lib.rs",
                7,
                "unused_assignments",
                "value assigned to `x` is never read",
            )]),
        );
        unit(
            &target,
            "clean-rust",
            &"1".repeat(16),
            &["clean-rust/src/lib.rs"],
            None,
        );
        unit(
            &target,
            "edited-rust",
            &"2".repeat(16),
            &["edited-rust/src/lib.rs"],
            Some(&[]),
        );
        touch(&src.join("edited-rust/src/lib.rs"), 3000); // edited after its build
        let units = read_build_dir(&repo.join("build-i386"), &repo, &BTreeMap::new()).unwrap();
        let by: BTreeMap<&str, &Unit> = units
            .iter()
            .map(|u| (u.unit.crate_name.as_str(), u))
            .collect();
        let good: Vec<_> = by["good-rust"]
            .sites
            .iter()
            .map(|s| (s.path.as_str(), s.line, s.lint.as_deref()))
            .collect();
        assert_eq!(
            good,
            [("good-rust/src/lib.rs", 7, Some("unused_assignments"))]
        );
        assert!(by["clean-rust"].sites.is_empty() && by["clean-rust"].unit.stale.is_empty());
        let (fresh, stale) = coverage(units.iter().map(|u| &u.unit));
        assert_eq!(
            fresh,
            BTreeSet::from(["good-rust".to_string(), "clean-rust".to_string()])
        );
        assert!(stale["edited-rust"].contains("changed since the build"));
        let arg = vec![repo.join("build-i386").display().to_string()];
        assert_eq!(cli(&arg).unwrap(), 3); // refuses a total missing a crate
        touch(&src.join("edited-rust/src/lib.rs"), 1000);
        assert_eq!(cli(&arg).unwrap(), 0);
    }

    fn action() -> Value {
        json!({"action_key": "ab".repeat(32),
            "configuration": {"environment": {"RUSTFLAGS": "-C force-frame-pointers=yes -C dlltool=/native-tools/bin/llvm-dlltool"}},
            "descriptor": {"context": {"effective_config": {"argv": ["/toolchain/bin/cargo", "build", "--release", "--target",
                "x86_64-pc-windows-gnu", "-p", "acpi-rust", "--manifest-path", "/tmp/vibeos/sdk/lib/rust/Cargo.toml", "--lib",
                "--locked", "--offline", "--jobs", "1", "-vv", "--features", "smp", "--no-default-features"]}}}})
    }

    #[test]
    fn the_recheck_runs_the_actions_own_argv_as_a_check() {
        let (argv, flags) = check_command(&action(), Path::new("/m/Cargo.toml")).unwrap();
        assert_eq!(
            argv,
            [
                "cargo",
                "check",
                "--release",
                "--target",
                "x86_64-pc-windows-gnu",
                "-p",
                "acpi-rust",
                "--manifest-path",
                "/m/Cargo.toml",
                "--lib",
                "--locked",
                "--offline",
                "--features",
                "smp",
                "--no-default-features",
                "--message-format=json"
            ]
        );
        assert_eq!(flags, action()["configuration"]["environment"]["RUSTFLAGS"]);
    }

    #[test]
    fn an_action_without_argv_is_refused_not_guessed() {
        assert!(check_command(
            &json!({"action_key": "x", "configuration": {}}),
            Path::new("/m")
        )
        .is_err());
        let mut bad = action();
        bad["descriptor"]["context"]["effective_config"]["argv"] = json!(["cargo", "test"]);
        assert!(check_command(&bad, Path::new("/m")).is_err());
    }

    #[test]
    fn lane_actions_read_the_arch_from_the_cell_dir_and_only_this_lane() {
        let t = TempDir::new().unwrap();
        let lane = t.path().join("lane");
        std::fs::create_dir_all(&lane).unwrap();
        let refs = t.path().join("store/v1/refs");
        std::fs::create_dir_all(&refs).unwrap();
        let lane_s = lane.canonicalize().unwrap();
        let rf = |name: &str, lane: &Path, out: &str, key: &str| {
            let consumer = format!("cargo:x-cargo|{out}|hid-rust|[]|true|false");
            std::fs::write(
                refs.join(name),
                json!({"lane": lane, "consumer": consumer, "action_key": key}).to_string(),
            )
            .unwrap();
        };
        // A kernel cell links on i686-kernel; the body is still the i386 one.
        rf(
            "a.json",
            &lane_s,
            "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-i386-15/i686-kernel/release/build/x/out",
            "k1",
        );
        rf("b.json", &lane_s, "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-14/x86_64-pc-windows-gnu/release/build/x/out", "k2");
        rf(
            "c.json",
            &t.path().join("other-lane"),
            "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-14/x/out",
            "k3",
        );
        let got = lane_actions(&t.path().join("store"), &lane).unwrap();
        let want = BTreeMap::from([
            (
                ("amd64".to_string(), "hid-rust".to_string()),
                BTreeSet::from(["k2".to_string()]),
            ),
            (
                ("i386".to_string(), "hid-rust".to_string()),
                BTreeSet::from(["k1".to_string()]),
            ),
        ]);
        assert_eq!(got, want);
        rf("d.json", &lane_s, "/somewhere/else/out", "k4");
        assert!(lane_actions(&t.path().join("store"), &lane).is_err());
    }

    #[test]
    fn store_hits_are_read_from_the_actions_published_diagnostics() {
        let t = TempDir::new().unwrap();
        let lane = t.path().join("lane");
        // a package whose NAME differs from its dir must still count as a workspace package
        for (rel, name) in [
            ("beep-rust", "beep-rust"),
            ("old-rust", "old-rust"),
            ("deps/hooks/dep", "dep-rust"),
        ] {
            let d = lane.join("sdk/lib/rust").join(rel);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[dependencies]\nname = \"x\"\n")).unwrap();
        }
        let git = |args: &[&str]| {
            assert!(Command::new("git")
                .arg("-C")
                .arg(&lane)
                .args(args)
                .status()
                .unwrap()
                .success())
        };
        git(&["init", "-q"]);
        git(&["add", "sdk"]);
        assert_eq!(
            workspace_packages(&lane).unwrap(),
            BTreeSet::from(["beep-rust", "old-rust", "dep-rust"].map(String::from))
        );
        let store = t.path().join("store");
        for d in ["v1/refs", "v1/actions"] {
            std::fs::create_dir_all(store.join(d)).unwrap();
        }
        let lane_s = lane.canonicalize().unwrap();
        let out = "/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-3/x86_64-pc-windows-gnu/release/build/b/out";
        let serve = |name: &str, body: &str, key: &str, diagnostics: Option<Vec<Value>>| {
            let consumer = format!("cargo:beep-cargo|{out}|{body}|[]|true|false");
            std::fs::write(
                store.join("v1/refs").join(name),
                json!({"lane": lane_s, "consumer": consumer, "action_key": key}).to_string(),
            )
            .unwrap();
            let mut outputs =
                vec![json!({"name": "body.a", "role": "archive", "sha256": "0".repeat(64)})];
            if let Some(rows) = diagnostics {
                let sha = format!("ab{}", name.len().to_string().repeat(62));
                let blob = store.join("v1/blobs/sha256").join(&sha[..2]).join(&sha);
                std::fs::create_dir_all(blob.parent().unwrap()).unwrap();
                std::fs::write(
                    &blob,
                    rows.iter()
                        .map(|r| r.to_string() + "\n")
                        .collect::<String>(),
                )
                .unwrap();
                outputs.push(
                    json!({"name": "diagnostics.jsonl", "role": "diagnostics", "sha256": sha}),
                );
            }
            std::fs::write(
                store.join(format!("v1/actions/{key}.json")),
                json!({"outputs": outputs}).to_string(),
            )
            .unwrap();
        };
        let ub = diag(
            "beep-rust/src/lib.rs",
            7,
            "static_mut_refs",
            "creating a reference",
        );
        serve(
            "a.json",
            "beep-rust",
            "k1",
            Some(vec![
                json!({"unit": "beep-rust-0123456789abcdef", "messages": [ub]}),
                json!({"unit": "dep-rust-fedcba9876543210", "messages": []}),
                json!({"unit": "libc-0123456789abcdef", "messages": [ub]}), // registry: not ours
            ]),
        );
        // every served body AND its workspace deps count, minus what fresh local units cover
        let (found, n) = store_diagnostics(&lane, "amd64", &BTreeSet::new(), &store).unwrap();
        assert_eq!(n, 1);
        assert_eq!(found.keys().collect::<Vec<_>>(), ["beep-rust", "dep-rust"]); // a clean unit still counts as seen
        assert_eq!(
            found["beep-rust"]
                .iter()
                .map(|s| (s.lint.as_deref(), s.line))
                .collect::<Vec<_>>(),
            [(Some("static_mut_refs"), 7)]
        );
        assert!(found["dep-rust"].is_empty());
        let (found, _) = store_diagnostics(
            &lane,
            "amd64",
            &BTreeSet::from(["beep-rust".to_string()]),
            &store,
        )
        .unwrap();
        assert_eq!(found.keys().collect::<Vec<_>>(), ["dep-rust"]);
        // an action published before the store kept diagnostics fails loud, never "0 warnings"
        serve("bb.json", "old-rust", "k2", None);
        assert!(store_diagnostics(&lane, "amd64", &BTreeSet::new(), &store)
            .unwrap_err()
            .contains("no diagnostics record"));
    }

    #[test]
    fn check_output_counts_a_crate_only_when_cargo_compiled_it() {
        let art = |pkg: &str, kind: &str| {
            json!({"reason": "compiler-artifact", "package_id": pkg, "target": {"kind": [kind]}})
                .to_string()
        };
        let msg = json!({"reason": "compiler-message", "package_id": "path+file:///r/sdk/lib/rust/acpi-rust#0.1.0",
            "message": diag("acpi-rust/src/osl.rs", 3, "dead_code", "function `f` is never used")}).to_string();
        let out = [
            msg,
            art("path+file:///r/sdk/lib/rust/acpi-rust#0.1.0", "staticlib"),
            art(
                "path+file:///r/sdk/lib/rust/ntkrnl-sys#ntkrnl-sys@0.1.0",
                "lib",
            ),
            art(
                "path+file:///r/sdk/lib/rust/other-rust#0.1.0",
                "custom-build",
            ),
            "not json".into(),
        ]
        .join("\n");
        let wanted = BTreeSet::from(["acpi-rust", "ntkrnl-sys", "other-rust"].map(String::from));
        let (found, compiled) = parse_check_output(&out, Some(&wanted));
        assert_eq!(
            compiled,
            BTreeSet::from(["acpi-rust", "ntkrnl-sys"].map(String::from))
        ); // a build script is not the crate
        assert_eq!(
            found["acpi-rust"]
                .iter()
                .map(|s| (s.path.as_str(), s.lint.as_deref()))
                .collect::<Vec<_>>(),
            [("acpi-rust/src/osl.rs", Some("dead_code"))]
        );
        // None (the store recheck): every workspace crate, no registry one
        let out = [
            art("path+file:///r/sdk/lib/rust/kernel-rust#0.1.0", "lib"),
            art("path+file:///r/sdk/lib/rust/ntoskrnl-rust#0.1.0", "lib"),
            art(
                "registry+https://github.com/rust-lang/crates.io-index#bitflags@2.6.0",
                "lib",
            ),
        ]
        .join("\n");
        assert_eq!(
            parse_check_output(&out, None).1,
            BTreeSet::from(["kernel-rust", "ntoskrnl-rust"].map(String::from))
        );
    }

    #[test]
    fn unit_dirs_follow_the_deny_gates_list_and_skip_the_recheck_target() {
        let t = TempDir::new().unwrap();
        let target = t.path().join("sdk/lib/rust/target");
        for d in [
            "body-storage-v1-amd64-64ad-0-rustlib",
            "body-storage-v1-arm64-04a7-3-rustlib",
            "cell-link-v1-amd64-14",
            "cell-link-v1-amd64x-1",
            "release",
            "census-check-amd64",
        ] {
            std::fs::create_dir_all(target.join(d)).unwrap();
        }
        let names: Vec<String> = unit_dirs(t.path(), "amd64")
            .unwrap()
            .iter()
            .map(|d| d.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        // census-check-<arch> is in NO dir the gate reads, or its verdict would depend on whether the census ran
        assert_eq!(
            names,
            [
                "body-storage-v1-amd64-64ad-0-rustlib",
                "cell-link-v1-amd64-14"
            ]
        );
        assert!(unit_dirs(&t.path().join("empty"), "amd64")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn a_unit_on_a_custom_target_is_a_nightly_unit() {
        let fp = |p: &str| {
            PathBuf::from(format!(
                "/t/{p}/release/.fingerprint/x-rust-0000000000000000"
            ))
        };
        assert_eq!(
            unit_toolchain(&fp("body-storage-v1-i386-ab-1-rustlib/i686-kernel")),
            "nightly"
        );
        assert_eq!(
            unit_toolchain(&fp("body-storage-v1-i386-ab-1-rustlib/i686-pc-windows-gnu")),
            "stable"
        );
        assert_eq!(unit_toolchain(&fp("rust-shared-2-target")), "stable"); // host build
        // cargo 1.100's build-dir layout puts the unit two levels deeper.
        let fp100 = |p: &str| {
            PathBuf::from(format!(
                "/t/{p}/release/build/x-rust/0000000000000000/fingerprint"
            ))
        };
        assert_eq!(
            unit_toolchain(&fp100("body-storage-v1-i386-ab-1-rustlib/i686-kernel")),
            "nightly"
        );
        assert_eq!(
            unit_toolchain(&fp100("body-storage-v1-i386-ab-1-rustlib/i686-pc-windows-gnu")),
            "stable"
        );
    }

    #[test]
    fn a_shadowed_label_has_no_rustc_lint_name_but_is_ranked_logic() {
        let mut d = diag("imm32-rust/src/imm32/win3.rs", 1637, "dead_code", "x");
        d["code"] = Value::Null;
        d["message"] =
            json!("label name `'FINALIZE` shadows a label name that is already in scope");
        assert_eq!(site_of(&d).unwrap().lint.as_deref(), Some("shadowed_label"));
        assert_eq!(tier_of("shadowed_label"), "LOGIC");
    }
}

#[derive(Default)]
pub struct Args {
    pub logs: Vec<PathBuf>,
    pub allow_stale: bool,
    pub recheck_store_hits: bool,
    pub cargo_recheck: bool,
    pub tier: Option<String>,
    pub lint: Option<String>,
    pub krate: Option<String>,
    pub json: bool,
}

pub fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let mut val = |f: &str| it.next().cloned().ok_or(format!("{f} requires a value"));
        match x.as_str() {
            "--allow-stale" => a.allow_stale = true,
            "--recheck-store-hits" => a.recheck_store_hits = true,
            "--cargo-recheck" => a.cargo_recheck = true,
            "--json" => a.json = true,
            "--tier" => {
                let t = val("--tier")?;
                if !TIERS.contains(&t.as_str()) {
                    return Err(format!(
                        "argument --tier: invalid choice: '{t}' (choose from {})",
                        TIERS
                            .iter()
                            .map(|t| format!("'{t}'"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                a.tier = Some(t);
            }
            "--lint" => a.lint = Some(val("--lint")?),
            "--crate" => a.krate = Some(val("--crate")?),
            "--deny" => {
                return Err(
                    "--deny moved to Rust: ./vibeos-cli lint --arch <arch> --rules rust_ub_deny"
                        .into(),
                )
            }
            _ if x.starts_with('-') => {
                return Err(format!("unexpected warning-census argument: {x}"))
            }
            _ => a.logs.push(PathBuf::from(x)),
        }
    }
    if a.logs.is_empty() {
        return Err("usage: warning-census BUILD_DIR_OR_LOG... [--allow-stale] [--recheck-store-hits [--cargo-recheck]] [--tier T | --lint L] [--crate C] [--json]".into());
    }
    Ok(a)
}

/// The command; returns the exit code (0 ok, 2 an unusable input, 3 stale refused).
pub fn cli(args: &[String]) -> Result<u8, String> {
    let a = parse_args(args)?;
    let mut per_arch: PerArch = vec![];
    let mut claimed_all: BTreeMap<String, u64> = BTreeMap::new();
    let mut stale_all: BTreeMap<String, String> = BTreeMap::new();
    let mut fresh_all: BTreeSet<String> = BTreeSet::new();
    let mut checked_all: BTreeSet<String> = BTreeSet::new();
    let mut actions_run = 0usize;
    let mut units_by_toolchain: BTreeMap<String, usize> = BTreeMap::new();
    let mut lint_repo: Option<PathBuf> = None;
    let mut from_logs = false;
    for log in &a.logs {
        if log.is_dir() {
            // build-<arch> sits at its worktree's root; its sources are that tree's.
            let full = log
                .canonicalize()
                .map_err(|e| format!("{}: {e}", log.display()))?;
            let repo = full.parent().unwrap_or(&full).to_path_buf();
            let arch = arch_of_build_dir(log);
            let packages = package_dirs(&repo);
            let mut units = read_build_dir(log, &repo, &packages)?;
            for extra in unit_dirs(&repo, &arch)? {
                units.extend(read_build_dir(&extra, &repo, &packages)?);
            }
            if units.is_empty() {
                eprintln!("NO CARGO UNITS under {}: not a build dir?", log.display());
                return Ok(2);
            }
            let (fresh, mut stale) = coverage(units.iter().map(|u| &u.unit));
            lint_repo = Some(repo.clone());
            for u in units.iter().filter(|u| u.unit.stale.is_empty()) {
                *units_by_toolchain
                    .entry(unit_toolchain(&u.unit.fpdir).into())
                    .or_default() += 1;
            }
            if a.recheck_store_hits {
                let got = if a.cargo_recheck {
                    recheck(log, &repo, &arch, &fresh, &store_root())
                } else {
                    store_diagnostics(&repo, &arch, &fresh, &store_root())
                };
                let (rechecked, n) = match got {
                    Ok(x) => x,
                    Err(e) => {
                        eprintln!("STORE RECHECK FAILED ({arch}): {e}");
                        return Ok(2);
                    }
                };
                actions_run += n;
                *units_by_toolchain.entry("stable".into()).or_default() += rechecked.len();
                for (krate, sites) in rechecked {
                    stale.remove(&krate);
                    checked_all.insert(format!("{arch}:{krate}"));
                    per_arch_slot(&mut per_arch, &arch).extend(sites);
                }
            }
            fresh_all.extend(fresh.iter().map(|c| format!("{arch}:{c}")));
            stale_all.extend(
                stale
                    .into_iter()
                    .map(|(c, why)| (format!("{arch}:{c}"), why)),
            );
            for u in units.into_iter().filter(|u| u.unit.stale.is_empty()) {
                per_arch_slot(&mut per_arch, &arch).extend(u.sites);
            }
            continue;
        }
        from_logs = true;
        if !log.is_file() {
            eprintln!("MISSING LOG: {}", log.display());
            return Ok(2);
        }
        let b = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
        let (mut sites, claimed) = parse_log(&String::from_utf8_lossy(&b));
        attribute(&mut sites);
        per_arch_slot(&mut per_arch, &arch_of(log)).extend(sites);
        for (c, n) in claimed {
            let e = claimed_all.entry(c).or_insert(0);
            *e = (*e).max(n);
        }
    }
    if !stale_all.is_empty() {
        eprintln!(
            "STALE: {} crate(s) edited since their build:",
            stale_all.len()
        );
        for (c, why) in &stale_all {
            eprintln!("   {c}: {why}");
        }
        if !a.allow_stale {
            eprintln!("refusing a total that would leave them out; rebuild (`./vibeos-cli build --arch <a>`) or pass --allow-stale");
            return Ok(3);
        }
    }
    let mut sites = merge(&per_arch);
    // Teach once more across arches: a template annotated only on amd64 still names the
    // lint of the same message on i386.
    attribute(&mut sites);
    if let Some(c) = &a.krate {
        sites.retain(|s| s.krate() == c);
    }
    let label = |s: &Site| s.lint.clone().unwrap_or_else(|| "UNATTRIBUTED".into());
    let tier = |s: &Site| s.lint.as_deref().map_or("UNCLASSIFIED", tier_of);
    if a.json {
        println!("{}", json_rows(&sites));
        return Ok(0);
    }
    if let (Some(lint), Some(repo)) = (&a.lint, &lint_repo) {
        let names = toolchain_names(repo);
        let mut knows: BTreeMap<String, bool> = BTreeMap::new();
        for tc in units_by_toolchain.keys() {
            match known_lints(names.get(tc).unwrap_or(tc)) {
                Ok(k) => {
                    knows.insert(tc.clone(), k.contains(lint));
                }
                Err(e) => {
                    eprintln!("LINT LIST FAILED: {e}");
                    return Ok(2);
                }
            }
        }
        let name_of = |tc: &String| names.get(tc).cloned().unwrap_or_else(|| tc.clone());
        if !knows.values().any(|&k| k) {
            let which: Vec<String> = knows
                .keys()
                .map(|tc| format!("{tc}={}", name_of(tc)))
                .collect();
            eprintln!("`{lint}` is unknown to every toolchain these units were built with ({}): any count would be a vacuous 0. Check the lint's name.", which.join(", "));
            return Ok(2);
        }
        for (tc, known) in &knows {
            if !known {
                println!("N/A (lint `{lint}` unknown to {tc} {}): its {} unit(s) cannot report it; the sites below are from the others only.", name_of(tc), units_by_toolchain[tc]);
            }
        }
    }
    if a.tier.is_some() || a.lint.is_some() {
        for s in &sites {
            if a.tier.as_deref().is_some_and(|t| t != tier(s))
                || a.lint.as_ref().is_some_and(|l| s.lint.as_ref() != Some(l))
            {
                continue;
            }
            let arches: Vec<&str> = s.arches.iter().map(String::as_str).collect();
            println!(
                "{}:{}:{}  [{}] [{}]  {}",
                s.path,
                s.line,
                s.col,
                label(s),
                arches.join(","),
                s.msg
            );
            if !s.snippet.is_empty() {
                println!("      | {}", s.snippet);
            }
        }
        return Ok(0);
    }
    let mut arches: Vec<&str> = per_arch.iter().map(|(a, _)| a.as_str()).collect();
    arches.sort();
    println!(
        "{} distinct warning sites across {}\n",
        sites.len(),
        arches.join(", ")
    );
    for t in TIERS {
        // lint -> sites, in first-seen order (the stable sort below keeps ties that way)
        let mut lints: Vec<(String, Vec<&Site>)> = vec![];
        for s in sites.iter().filter(|s| tier(s) == *t) {
            let l = label(s);
            match lints.iter_mut().find(|(n, _)| *n == l) {
                Some(e) => e.1.push(s),
                None => lints.push((l, vec![s])),
            }
        }
        let total: usize = lints.iter().map(|(_, v)| v.len()).sum();
        println!("== {t}: {total}");
        lints.sort_by(|x, y| y.1.len().cmp(&x.1.len()));
        for (lint, ss) in &lints {
            let crates: BTreeSet<&str> = ss.iter().map(|s| s.krate()).collect();
            let crates: Vec<&str> = crates.into_iter().collect();
            let more = if crates.len() > 4 {
                format!(" +{}", crates.len() - 4)
            } else {
                String::new()
            };
            let pad = lint.chars().count();
            let lint_col = if pad < 44 {
                format!("{lint}{}", " ".repeat(44 - pad))
            } else {
                lint.clone()
            };
            println!(
                "   {:6}  {lint_col} {}{more}",
                ss.len(),
                crates[..crates.len().min(4)].join(", ")
            );
        }
        println!();
    }
    if !checked_all.is_empty() && a.cargo_recheck {
        println!("GAP: {} arch:crate unit(s) were seen ONLY via --cargo-recheck (the artifact store served them before it published diagnostics). rust_ub_deny does not see these until this lane rebuilds and the store re-publishes them.", checked_all.len());
    }
    if !fresh_all.is_empty() {
        let mut line = format!(
            "coverage (cargo cache): {} fresh arch:crate unit(s) read",
            fresh_all.len()
        );
        if !checked_all.is_empty() {
            line += &if a.cargo_recheck {
                format!(", {} store-served unit(s) re-derived by `cargo check` ({actions_run} store action(s); codegen-time lints not covered)", checked_all.len())
            } else {
                format!(", {} store-served unit(s) read from the store's published diagnostics ({actions_run} store action(s))", checked_all.len())
            };
        }
        if !stale_all.is_empty() {
            line += &format!(", {} STALE and left out", stale_all.len());
        }
        eprintln!("{line}.");
    }
    if from_logs {
        let seen: BTreeSet<&str> = sites.iter().map(|s| s.krate()).collect();
        eprintln!("coverage (logs): {} crate(s) emitted warnings in these logs; {} crate summaries read. A crate absent here may simply not have been replayed -- pass the build-<arch> dirs for a verified census.", seen.len(), claimed_all.len());
    }
    Ok(0)
}
