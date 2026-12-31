//! Read-only port of `tools/vendored.py`'s default `--check` audit.
//!
//! YAML decoding and filesystem inventory are intentionally outside this module. The
//! loader supplies parsed YAML values plus one immutable snapshot. Snapshot paths are
//! repo-relative, `/` separated paths; `files` contains decoded file text (replacement
//! semantics matching Python `errors="replace"`), `directories` contains every
//! descended directory, and `markers` contains marker paths encountered before their
//! directories were pruned (`.git`, `.rustc_info.json`, and `CACHEDIR.TAG`). This is the
//! data needed to preserve the oracle's nested-checkout/build-output walk boundaries.
use regex::{Regex, RegexBuilder};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

const SRC: &[&str] = &[".c", ".cpp", ".cxx", ".cc", ".h", ".hpp", ".hxx"];
const SUSPECT_SKIP: &[&str] = &[
    ".git",
    ".claude",
    ".cache",
    "build-i386",
    "build-amd64",
    "build-arm64",
];
const COLLECTION_ROOTS: &[&str] = &[
    "",
    "modules/rosapps",
    "modules/rostests",
    "sdk/include/psdk",
    "sdk/include/vcruntime",
];
const STAMP_NAME: &str = "VENDORED";
const NOTICES_PATH: &str = "THIRD-PARTY-NOTICES.md";
const CRATES_PATH: &str = "tools/rust-crates.yaml";
const CARGO_LOCK: &str = "sdk/lib/rust/Cargo.lock";
/// `retired`: replaced by our own code, built by nothing, kept only as a test oracle.
/// What marks MS-PL text: its names and its opening sentence.
const MSPL: &str =
    "microsoft public license|\\bms-?pl\\b|this license governs use of the accompanying software";
/// Files that name the licence only to talk about it.
const MSPL_TALK: &[&str] = &[
    "docs",
    "media/doc",
    "vendor.yaml",
    "tools/test_vendored.py",
    "tools/vibeos-codegen/src/vendor_audit.rs",
    // The licence's text on the media, which these name as a file.
    "boot/bootdata/CMakeLists.txt",
    "boot/media/amd64.json",
    "boot/media/arm64.json",
    "boot/media/i386.json",
];
const TRANSLATE: &[&str] = &["planned", "keep", "undecided", "retired"];

/// Files and directories read by a single `vendored.py --check` execution.
///
/// `files` must contain every source-suffix file under the repo (for the four full-tree
/// ratchets), all directories (including empty directories), all registry-selected
/// license/version/patch/header paths, `vendor.yaml`, Cargo.lock, rust-crates.yaml,
/// THIRD-PARTY-NOTICES.md, and every VENDORED stamp. `markers` records entries encountered
/// before descent was pruned, so a `.git` directory or file, `.rustc_info.json`, or
/// `CACHEDIR.TAG` prevents walking that subtree exactly as `_is_unwalked` does.
#[derive(Clone, Debug, Default)]
pub struct AuditSnapshot {
    pub files: BTreeMap<String, String>,
    pub directories: BTreeSet<String>,
    pub markers: BTreeSet<String>,
    /// Native os.walk file visitation order, not lexical path order.
    pub ordered_files: Vec<String>,
    /// Native os.walk directory visitation order, not lexical path order.
    pub ordered_directories: Vec<String>,
    /// True only when the loader has established that this is the canonical
    /// project checkout. Python reconciles `_GRANTS_ACCEPTED` only for REPO.
    pub is_project_repo: bool,
    /// Files with the text or the name of the Microsoft Public License (`mspl_files`).
    pub mspl: BTreeSet<String>,
}
impl AuditSnapshot {
    pub fn file(&self, path: &str) -> Option<&str> {
        self.files.get(&norm(path)).map(String::as_str)
    }
    pub fn exists(&self, path: &str) -> bool {
        let p = norm(path);
        self.files.contains_key(&p) || self.directories.contains(&p) || self.markers.contains(&p)
    }
    pub fn is_file(&self, path: &str) -> bool {
        self.files.contains_key(&norm(path))
    }
    pub fn is_dir(&self, path: &str) -> bool {
        self.directories.contains(&norm(path))
    }
}
fn child(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.into()
    } else {
        format!("{parent}/{name}")
    }
}
use crate::vendor_registry::{json_str, norm, within, Registry, Tree};
static FOREIGN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)Copyright\s*(?:\(c\)|\u{a9}|&copy;)?\s*(?:[0-9]{4}\s*(?:[-,/ ]\s*[0-9]{4})?[\s,]*)*(Microsoft|Intel|Apple|Oracle|IBM|Sun Microsystems|Nvidia|Adobe|Silicon Graphics|Hewlett-Packard|Digital Equipment)|Copyright[^\n]{0,60}?\bfor (CodeWeavers)|Copyright[^\n]{0,60}?\b(The Wine Project)").unwrap()
});
static ANY_COPYRIGHT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)copyright\s+(?:\(c\)|\u{a9}|[0-9]{4})").unwrap());
static SPDX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"SPDX-License-Identifier:[ \t]*([^\n]+)").unwrap());
static ROS_LICENSE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*[*#/]*\s*LICENSE:\s*([^\n(]+)").unwrap());
static LICENSE_DECL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)LICEN[CS]E:\s*([^\n*]{0,90})").unwrap());
static INLINE_GRANT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)Redistribution and use|Permission is hereby granted|Permission to use, copy|is free software|you (can|may) redistribute|Licensed under the|SPDX-License-Identifier|(placed|released|dedicated).{0,20}public domain|GNU (General|Lesser|Library) Public License").unwrap()
});
static KNOWN_LICENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(GPL|LGPL|MIT|BSD|0BSD|Zlib|Apache|ISC|CC0|CC-BY|HPND|Unlicense|X11|libpng|IJG|FDLIBM|SGI-B|MPL|Boost|PSF|Public\s+Domain|SPDX)\b").unwrap()
});
static POINTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\bsee\s+(?:the\s+)?(?:file\s+)?([A-Za-z0-9._-]*(?:COPYING|LICEN[CS]E|LGPL|GPL)[A-Za-z0-9._-]*|[A-Za-z0-9._-]+\.txt)").unwrap()
});
static LICENCE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)copying|licen[cs]e|gpl|cddl|artistic|apache|mozilla|mpl|bsd\b|zlib|\bmit\b")
        .unwrap()
});
static LICENCE_BASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(copying|licen[cs]e)([0-9]|[._-][a-z0-9._-]+)?$").unwrap());
static FLOSS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)GPL|General Public|Lesser|MIT|BSD|Apache|Zlib|zlib|ISC|Public\s*Domain|CC0|CC-BY|MPL|Mozilla|Unlicense|WTFPL|X11|Boost|SGI|Info-ZIP|IJG|FDLIBM|STLport|see COPYING|Dual-licensed").unwrap()
});
static JOINED_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\S[ \t]{2,}((?:path|paths|name|upstream|license|license_file|license_ref|license_extra|modified|headers|version|reason|review|unwelcome|origin|tier|translations|license_note|staleness|translate|translate_note):)").unwrap()
});
static REF_LEAD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(/\*+|\*+/|\*+|//+)\s?").unwrap());

fn py_regex(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(false)
        .build()
        .map_err(|e| format!("unsupported registry regex /{pattern}/: {e}"))
}
pub fn version(t: &Tree, s: &AuditSnapshot) -> Result<String, String> {
    let Some(v) = &t.version else {
        return Ok("unknown".into());
    };
    if let Some(l) = v.get("literal") {
        return Ok(l
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| l.to_string()));
    }
    let Some(path) = v.get("file").and_then(Value::as_str) else {
        return Err(format!(
            "{}: version probe has neither `literal` nor `file`",
            t.name
        ));
    };
    let Some(text) = s.file(path) else {
        return Err(format!("{}: version probe file is missing: {path}", t.name));
    };
    let pats = v
        .get("patterns")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>())
        .filter(|x| !x.is_empty())
        .or_else(|| v.get("pattern").and_then(Value::as_str).map(|p| vec![p]))
        .ok_or_else(|| format!("{}: version probe names no `pattern`/`patterns`", t.name))?;
    let mut got = Vec::new();
    for p in pats {
        let re = py_regex(p)?;
        let Some(m) = re.captures(text) else {
            return Err(format!(
                "{}: version probe found no match for /{p}/ in {path}",
                t.name
            ));
        };
        got.push(
            m.get(1)
                .ok_or_else(|| format!("{}: version pattern /{p}/ has no capture group 1", t.name))?
                .as_str(),
        );
    }
    Ok(got.join(v.get("join").and_then(Value::as_str).unwrap_or("")))
}
pub fn stamp(t: &Tree) -> String {
    format!("{} — VENDORED THIRD-PARTY CODE. NOT A TRANSLATION TARGET.\n\nThis tree is foreign code carried by the project. It is deliberately NOT part of the\nC -> Rust effort and does not count toward translation progress.\n\n  upstream: {}\n  licence:  {}\n\nRegistered in vendor.yaml; see that file for the reason and tools/vendored.py for the\nchecks. Do not translate, and do not \"clean up\" this tree — local edits make the next\nre-vendor a merge instead of a copy.\n\n@generated by tools/vendored.py --write-stamps — do not hand-edit.\n",t.name,t.upstream,t.license)
}
/// The grant gate, both directions: a finding nobody accepted, and an accepted one that
/// has quietly gone away.
fn grant_problems(found: &BTreeSet<String>, accepted: &BTreeSet<&str>) -> Vec<String> {
    let mut problems = vec![];
    for k in found.difference(&accepted.iter().map(|s| s.to_string()).collect()) {
        problems.push(format!("NEW licence-grant finding `{k}` — code that claims a copyright and never says what you may do with it, or a licence text it points at that does not ship. Establish the terms (see tools/vendored.py --grants), then either fix it or add it to _GRANTS_ACCEPTED with the argument for tolerating it."));
    }
    for k in accepted {
        if !found.contains(*k) {
            problems.push(format!("`{k}` is listed in _GRANTS_ACCEPTED but --grants no longer reports it. If it was resolved, delete the entry; a tolerated finding that has quietly gone away is one nobody will re-read."));
        }
    }
    problems
}

/// The files under `root` with MS-PL text: the tracked ones in a checkout, all that the walk
/// saw outside one.
fn mspl_files(root: &Path, walked: &[String]) -> Result<BTreeSet<String>, String> {
    let mut found: BTreeSet<String> = if root.join(".git").exists() {
        let run = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["grep", "-lzIiE", MSPL])
            .output()
            .map_err(|e| format!("git grep: {e}"))?;
        // 1: no file has it.
        if !matches!(run.status.code(), Some(0 | 1)) {
            let why = String::from_utf8_lossy(&run.stderr);
            return Err(format!("git grep for MS-PL text: {}", why.trim()));
        }
        let names = String::from_utf8_lossy(&run.stdout);
        let names = names.split('\0').filter(|n| !n.is_empty());
        names.map(str::to_owned).collect()
    } else {
        let text = Regex::new(&format!("(?i){MSPL}")).unwrap();
        let has = |p: &&String| {
            fs::read(root.join(p)).is_ok_and(|b| text.is_match(&String::from_utf8_lossy(&b)))
        };
        walked.iter().filter(has).cloned().collect()
    };
    found.retain(|p| p != CRATES_PATH && !MSPL_TALK.iter().any(|t| within(p, t)));
    Ok(found)
}

/// MS-PL code that vendor.yaml does not list as such, and listed code that no longer is.
fn mspl_problems(reg: &Registry, crates: &Value, s: &AuditSnapshot) -> Vec<String> {
    const NEW: &str = "new MS-PL code: the owner decided on 2026-12-25 that MS-PL is unwelcome; \
                       do not add it";
    struct Entry<'a> {
        name: &'a str,
        paths: Vec<String>,
        translations: &'a [String],
        accepted: bool,
    }
    let trees = reg
        .trees
        .iter()
        .map(|t| (&t.license, &t.unwelcome, &t.name, t.prefixes(), &[][..]));
    let ours = reg.ours.iter().map(|o| {
        (
            &o.license,
            &o.unwelcome,
            &o.name,
            o.paths.clone(),
            &o.translations[..],
        )
    });
    let entries: Vec<_> = trees
        .chain(ours)
        .filter(|e| e.0.eq_ignore_ascii_case("MS-PL"))
        .map(|(_, unwelcome, name, paths, translations)| Entry {
            name,
            paths,
            translations,
            accepted: unwelcome.is_some(),
        })
        .collect();
    let under = |path: &str, dirs: &[String]| dirs.iter().any(|d| within(path, d));
    let mut problems = vec![];
    for file in &s.mspl {
        let listed =
            |e: &Entry| e.accepted && (under(file, &e.paths) || under(file, e.translations));
        if !entries.iter().any(listed) {
            problems.push(format!("{file}: {NEW}"));
        }
    }
    // Every translated file and the C it came from.
    let mut translated = BTreeMap::new();
    if let Some(map) = s.file(crate::rust_notices::MAP) {
        match crate::rust_notices::parse_map(map) {
            Ok(map) => {
                for row in &map.rows {
                    let dir = row.rs.split('/').take(4).collect::<Vec<_>>().join("/");
                    for source in &row.sources {
                        let c = crate::rust_notices::source_path(source);
                        let from = |e: &&Entry| under(c, &e.paths);
                        if let Some(e) = entries.iter().find(from) {
                            if !(e.accepted && under(&row.rs, e.translations)) {
                                translated
                                    .entry((dir.clone(), e.name))
                                    .or_insert(row.rs.clone());
                            }
                        }
                    }
                }
            }
            Err(e) => problems.push(e),
        }
    }
    for ((dir, name), rs) in translated {
        problems.push(format!(
            "{dir}: {NEW}. It holds code translated from `{name}` ({rs}) and is not in that \
             entry's `translations:`"
        ));
    }
    for (name, version, license, _) in crate_rows(crates) {
        if license.to_ascii_uppercase().contains("MS-PL") {
            problems.push(format!("{CRATES_PATH}: {name} {version}: {NEW}"));
        }
    }
    for e in entries.iter().filter(|e| e.accepted) {
        if !s.mspl.iter().any(|f| under(f, &e.paths)) {
            problems.push(format!(
                "{}: listed as MS-PL, but no file there has the licence's text any more. \
                 Resolved? Remove the entry's MS-PL fields in vendor.yaml. If only the licence \
                 file is gone, put it back",
                e.name
            ));
        }
        for dir in e.translations.iter().filter(|d| !s.is_dir(d)) {
            problems.push(format!(
                "{}: `translations:` path does not exist: {dir}",
                e.name
            ));
        }
    }
    problems
}

fn structural(text: &str) -> Vec<String> {
    text.lines().enumerate().filter_map(|(i,l)|JOINED_FIELD.captures(l).map(|m|format!("vendor.yaml:{}: `{}` is not at the start of a line — it was absorbed into the value above it, and has stopped being a field. Line: {}",i+1,m[1].trim(),l.trim().chars().take(90).collect::<String>()))).collect()
}
fn read_head<'a>(s: &'a AuditSnapshot, p: &str, n: usize) -> Option<&'a str> {
    s.file(p)
        .map(|x| &x[..x.char_indices().nth(n).map_or(x.len(), |(i, _)| i)])
}
fn suffix(p: &str, allowed: &[&str]) -> bool {
    let low = p.to_ascii_lowercase();
    allowed.iter().any(|s| low.ends_with(s))
}
/// Run all branches of the registered default `vendored.py --check` audit.
/// `registry` is `yaml.safe_load(vendor.yaml)` serialized to JSON. `crate_snapshot` is
/// the parsed `tools/rust-crates.yaml` value plus the Cargo.lock (see `crate_rows` and
/// `lock_pairs` below); it is intentionally supplied by the central snapshot loader.
pub fn audit(
    registry: &Value,
    crate_snapshot: &Value,
    snapshot: &AuditSnapshot,
) -> Result<Vec<String>, String> {
    let reg = Registry::parse(registry)?;
    let mut problems = Vec::<String>::new();
    let registered: BTreeSet<_> = reg.trees.iter().map(|t| t.path.as_str()).collect();
    for t in &reg.trees {
        if !snapshot.exists(&t.path) {
            problems.push(format!(
                "{}: registered path does not exist: {}",
                t.name, t.path
            ));
        }
        if !TRANSLATE.contains(&t.translate.as_str()) {
            problems.push(format!(
                "{}: translate: '{}' is not one of planned, keep, undecided",
                t.name, t.translate
            ));
        }
        for (key, label) in [
            (t.license_file.as_deref(), "license_file"),
            (t.license_ref.as_deref(), "license_ref"),
        ] {
            if let Some(p) = key {
                if !snapshot.is_file(p) {
                    problems.push(format!("{}: {label} does not exist: {p}", t.name));
                }
            }
        }
        if t.license != "unknown"
            && t.license_file.is_none()
            && t.license_ref.is_none()
            && t.license_note.is_none()
        {
            problems.push(format!("{}: records licence `{}` but has no `license_file`, no `license_ref` and no `license_note` — nothing for --notices to quote. Point at the grant, or state in `license_note` why the tree does not carry one.",t.name,t.license));
        }
        if let Some(p) = &t.patch {
            if !snapshot.is_file(p) {
                problems.push(format!("{}: patch does not exist: {p}", t.name));
            } else if snapshot.file(p).unwrap().trim().is_empty() {
                problems.push(format!("{}: patch is empty: {p}", t.name));
            }
        }
        for h in &t.headers {
            if !snapshot.exists(h) {
                problems.push(format!("{}: header path does not exist: {h}", t.name));
            }
        }
        if let Err(e) = version(t, snapshot) {
            problems.push(e);
        }
        if snapshot.is_file(&t.path) {
            continue;
        }
        let sp = child(&t.path, STAMP_NAME);
        match snapshot.file(&sp) {
            None => problems.push(format!(
                "{}: missing {t_path}/{STAMP_NAME} — run --write-stamps",
                t.name,
                t_path = t.path
            )),
            Some(txt) if txt != stamp(t) => {
                problems.push(format!("{}: {sp} is STALE — run --write-stamps", t.name))
            }
            _ => {}
        }
    }
    for container in &reg.containers {
        if !snapshot.is_dir(container) {
            problems.push(format!("container does not exist: {container}"));
            continue;
        }
        let mut children = snapshot
            .directories
            .iter()
            .filter(|d| {
                Path::new(d.as_str())
                    .parent()
                    .is_some_and(|p| p == Path::new(container))
            })
            .cloned()
            .collect::<Vec<_>>();
        children.sort();
        for rel in children {
            if !registered.contains(rel.as_str()) {
                problems.push(format!("UNREGISTERED vendored tree: {rel}\n    Add an entry to vendor.yaml (or, if this is OUR code, move it out of {container}/)."));
            }
        }
    }
    for o in &reg.ours {
        for p in &o.paths {
            if !snapshot.is_dir(p) {
                problems.push(format!("{}: `ours:` path does not exist: {p}", o.name));
            }
        }
        if let Some(p) = o.license_file.as_deref().filter(|p| !snapshot.is_file(p)) {
            problems.push(format!("{}: license_file does not exist: {p}", o.name));
        }
    }
    for (d, n) in suspects(&reg, snapshot) {
        problems.push(format!("UNCLASSIFIED foreign-copyright code: {d} ({n} files)\n    Decide, and record it in vendor.yaml: a `trees:` entry if it is\n    vendored and upstream-tracked, an `ours:` entry if it is a translation\n    target. Do not answer this by copyright grep — see tools/vendored.py."));
    }
    if let Some(yaml) = snapshot.file("vendor.yaml") {
        problems.extend(structural(yaml));
    } else {
        return Err("vendor.yaml text missing from audit snapshot".into());
    }
    for (path, recorded, un) in license_drift(&reg, snapshot) {
        let listed = un
            .iter()
            .map(|(l, n)| format!("{l} x{n}"))
            .collect::<Vec<_>>()
            .join(", ");
        problems.push(format!("UNDECLARED LICENCE in {path}: recorded `{recorded}`, but its own files\n    declare: {listed}\n    Record them in `license_extra:` with a reason, or move those files out\n    of the tree if they are ours. A notices file built from the headline\n    licence alone would be wrong about this tree."));
    }
    for (value, example, n) in declared_licences(&reg, snapshot) {
        problems.push(format!("NON-FLOSS LICENCE DECLARED by {n} file(s): `{value}`\n    e.g. {example}\n    A ReactOS `LICENSE:` header naming terms that are not a FLOSS licence.\n    Settle it: delete the code, correct the header if it is wrong, or add a\n    vendor.yaml entry recording what the terms actually are and why we ship it."));
    }
    let (no_grant, dangling) = grant_gaps(&reg, snapshot);
    let grants: Value = serde_json::from_str(include_str!("../../vendor-grants.json"))
        .map_err(|e| format!("invalid vendor-grants.json: {e}"))?;
    let accepted: BTreeSet<&str> = if snapshot.is_project_repo {
        grants
            .as_object()
            .ok_or("vendor-grants.json must be a mapping")?
            .keys()
            .map(String::as_str)
            .collect()
    } else {
        BTreeSet::new()
    };
    let found: BTreeSet<String> = no_grant
        .iter()
        .map(|(d, _, _)| format!("dir:{d}"))
        .chain(dangling.keys().map(|k| format!("ptr:{k}")))
        .collect();
    problems.extend(grant_problems(&found, &accepted));
    problems.extend(mspl_problems(&reg, crate_snapshot, snapshot));
    crate_drift(crate_snapshot, snapshot, &mut problems);
    if let Some(current) = snapshot.file(NOTICES_PATH) {
        if !problems.iter().any(|p| p.contains("--notices to quote")) {
            let generated = notices(&reg, snapshot, crate_snapshot)?;
            if current != generated {
                problems.push(format!("{NOTICES_PATH} is STALE — vendor.yaml or a licence file changed since it was generated. Regenerate: tools/vendored.py --notices {NOTICES_PATH}"));
            }
        }
    }
    Ok(problems)
}

fn walkable_dirs(s: &AuditSnapshot, root: &str) -> Vec<String> {
    let ordered = if s.ordered_directories.is_empty() {
        s.directories.iter().cloned().collect()
    } else {
        s.ordered_directories.clone()
    };
    ordered
        .into_iter()
        .filter(|d| root.is_empty() || within(d, root))
        .filter(|d| !blocked(s, d))
        .collect()
}
#[cfg(test)]
fn unwalked(s: &AuditSnapshot, d: &str) -> bool {
    s.markers.contains(&child(d, ".git"))
        || s.markers.contains(&child(d, ".rustc_info.json"))
        || s.markers.contains(&child(d, "CACHEDIR.TAG"))
        || s.files.contains_key(&child(d, ".git"))
        || s.directories.contains(&child(d, ".git"))
}
fn blocked(s: &AuditSnapshot, d: &str) -> bool {
    let mut cur = String::new();
    for part in d.split('/').filter(|p| !p.is_empty()) {
        cur = child(&cur, part);
        if part == ".git"
            || s.markers.contains(&child(&cur, ".git"))
            || s.markers.contains(&child(&cur, ".rustc_info.json"))
            || s.markers.contains(&child(&cur, "CACHEDIR.TAG"))
        {
            return true;
        }
    }
    false
}
fn skip_suspect(d: &str) -> bool {
    SUSPECT_SKIP.contains(&d)
}
fn file_names_by_dir(s: &AuditSnapshot) -> BTreeMap<&Path, BTreeSet<String>> {
    let mut grouped = BTreeMap::<&Path, BTreeSet<String>>::new();
    for p in s.files.keys() {
        let path = Path::new(p.as_str());
        if let Some(parent) = path.parent() {
            grouped.entry(parent).or_default().insert(
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            );
        }
    }
    grouped
}

pub fn suspects(reg: &Registry, s: &AuditSnapshot) -> Vec<(String, usize)> {
    let mut counts = BTreeMap::<String, usize>::new();
    let mut dir_order = Vec::<String>::new();
    let order = if s.ordered_files.is_empty() {
        s.files.keys().cloned().collect()
    } else {
        s.ordered_files.clone()
    };
    for p in order {
        let Some(text) = s.file(&p) else { continue };
        let d = Path::new(&p)
            .parent()
            .and_then(Path::to_str)
            .unwrap_or("")
            .replace('\\', "/");
        let root_dir = d.split('/').next().unwrap_or("");
        if skip_suspect(root_dir) || !suffix(&p, SRC) || blocked(s, &d) || reg.classified(&p) {
            continue;
        }
        let head = read_head(s, &p, 4000).unwrap_or(text);
        if FOREIGN.is_match(head) {
            if !counts.contains_key(&d) {
                dir_order.push(d.clone());
            }
            *counts.entry(d).or_default() += 1;
        }
    }
    let mut out: Vec<_> = dir_order
        .into_iter()
        .filter_map(|d| counts.get(&d).copied().filter(|n| *n >= 5).map(|n| (d, n)))
        .collect();
    out.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    out
}

pub fn license_drift(
    reg: &Registry,
    s: &AuditSnapshot,
) -> Vec<(String, String, BTreeMap<String, usize>)> {
    let mut out = Vec::new();
    for t in &reg.trees {
        let mut found = BTreeMap::<String, usize>::new();
        let mut prose = BTreeMap::<String, usize>::new();
        for (p, text) in s
            .files
            .iter()
            .filter(|(p, _)| within(p, &t.path) && suffix(p, SRC))
        {
            let head = read_head(s, p, 3000).unwrap_or(text);
            let mut declared = false;
            for re in [&*SPDX, &*ROS_LICENSE] {
                if let Some(m) = re.captures(head) {
                    let lic = m
                        .get(1)
                        .unwrap()
                        .as_str()
                        .trim()
                        .trim_end_matches("*/")
                        .trim()
                        .trim_end_matches('.')
                        .trim();
                    if !lic.is_empty() {
                        *found.entry(lic.to_string()).or_default() += 1;
                        declared = true;
                    }
                }
            }
            if declared {
                continue;
            }
            if let Some(family) = prose_license(head) {
                *prose.entry(format!("{family} (prose)")).or_default() += 1;
            }
        }
        let mut un = BTreeMap::new();
        for (l, n) in found {
            if !t.license.to_lowercase().contains(&l.to_lowercase())
                && !t.license_extra.contains_key(&l)
            {
                un.insert(l, n);
            }
        }
        for (l, n) in prose {
            let fam = l.strip_suffix(" (prose)").unwrap();
            if !prose_accounted(
                fam,
                &format!(
                    "{} {}",
                    t.license,
                    t.license_extra
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
            ) {
                un.insert(l, n);
            }
        }
        if !un.is_empty() {
            out.push((t.path.clone(), t.license.clone(), un));
        }
    }
    out
}
static PROSE_LICENSES: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    let pats: [(&str, &str); 10] = [
        (
            "SGI-B-1.1",
            r"(?i)SGI\s+Free\s+Software\s+License\s+B,?\s*Version\s*1\.1",
        ),
        (
            "SGI-B-2.0",
            r"(?i)SGI\s+Free\s+Software\s+License\s+B,?\s*Version\s*2\.0",
        ),
        ("Info-ZIP", r"(?i)\bInfo-ZIP\s+licen[cs]e\b"),
        (
            "LGPL",
            r"(?i)GNU\s+(?:Lesser|Library)\s+General\s+Public\s+Licen[cs]e",
        ),
        ("GPL", r"(?i)GNU\s+General\s+Public\s+Licen[cs]e"),
        ("Apache", r"(?i)Apache\s+Licen[cs]e"),
        ("MPL", r"(?i)Mozilla\s+Public\s+Licen[cs]e"),
        (
            "CDDL",
            r"(?i)Common\s+Development\s+and\s+Distribution\s+Licen[cs]e",
        ),
        ("BSL", r"(?i)Boost\s+Software\s+Licen[cs]e"),
        ("EPL", r"(?i)Eclipse\s+Public\s+Licen[cs]e"),
    ];
    pats.into_iter()
        .map(|(f, p)| (f, Regex::new(p).unwrap()))
        .collect()
});
fn prose_license(s: &str) -> Option<&'static str> {
    PROSE_LICENSES
        .iter()
        .find_map(|(family, pattern)| pattern.is_match(s).then_some(*family))
}
fn prose_accounted(f: &str, s: &str) -> bool {
    let p = match f {
        "SGI-B-1.1" => r"(?i)SGI-B-1\.1",
        "SGI-B-2.0" => r"(?i)SGI-B-2\.0",
        "Info-ZIP" => r"(?i)Info-ZIP",
        "LGPL" => r"(?i)LGPL|Lesser|Library General",
        "GPL" => r"(?i)(^|[^A-Za-z])GPL",
        "Apache" => r"(?i)Apache",
        "MPL" => r"(?i)MPL|Mozilla",
        "CDDL" => r"(?i)CDDL",
        "BSL" => r"(?i)BSL|Boost",
        "EPL" => r"(?i)EPL|Eclipse",
        _ => return false,
    };
    thread_local!(static CACHE: std::cell::RefCell<BTreeMap<&'static str, Regex>> = Default::default());
    CACHE.with(|c| c.borrow_mut().entry(p).or_insert_with(|| Regex::new(p).unwrap()).is_match(s))
}

// License declarations and grant gaps use the same path-local, marker-pruned snapshot.
/// `LICENSE: See end of file for license information.` (bcdec.h, the stb-style single-file
/// libraries) names no terms: it points at a licence block at the END of the file, which is
/// what has to be judged. The last `LICENSE:` in the file opens that block; its next ~800
/// characters must name a FLOSS licence (bcdec.h: "ALTERNATIVE A - MIT License").
fn licence_at_end_is_floss(v: &str, text: &str) -> bool {
    static POINTER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:see|at)\b.*\bend of (?:this |the )?file\b").unwrap());
    if !POINTER.is_match(v) {
        return false;
    }
    let Some(at) = text.rfind("LICENSE:") else { return false };
    let block = &text[at + "LICENSE:".len()..];
    let end = block.char_indices().nth(800).map_or(block.len(), |(i, _)| i);
    let block = &block[..end];
    !POINTER.is_match(block.lines().next().unwrap_or("")) && FLOSS.is_match(block)
}

pub fn declared_licences(reg: &Registry, s: &AuditSnapshot) -> Vec<(String, String, usize)> {
    // Python uses each Tree.path and Our.path (the singular field only), then
    // `rel_dir.startswith(registered)`, which is a raw string-prefix test.
    let prefixes: Vec<String> = reg
        .trees
        .iter()
        .map(|t| t.path.clone())
        .chain(reg.ours.iter().filter_map(|o| o.paths.first().cloned()))
        .collect();
    let order = if s.ordered_files.is_empty() {
        s.files.keys().cloned().collect()
    } else {
        s.ordered_files.clone()
    };
    let mut counts = Vec::<(String, String, usize, String)>::new();
    let mut index = BTreeMap::<String, usize>::new();
    for p in order {
        let Some(text) = s.file(&p) else { continue };
        let dir = Path::new(&p).parent().and_then(Path::to_str).unwrap_or("");
        if !SRC.iter().any(|ext| p.ends_with(ext))
            || prefixes.iter().any(|x| dir.starts_with(x))
            || dir
                .split('/')
                .any(|part| part.starts_with('.') || part.starts_with("build-"))
            || blocked(s, dir)
        {
            continue;
        }
        let Some(m) = ROS_LICENSE.captures(read_head(s, &p, 2000).unwrap_or(text)) else {
            continue;
        };
        let v = m[1].trim().trim_end_matches("*/").trim();
        if FLOSS.is_match(v) || licence_at_end_is_floss(v, text) {
            continue;
        }
        let key = v.to_lowercase();
        if let Some(i) = index.get(&key).copied() {
            counts[i].2 += 1;
        } else {
            index.insert(key.clone(), counts.len());
            counts.push((key, v.into(), 1, p));
        }
    }
    let mut out: Vec<_> = counts.into_iter().map(|(_, v, n, p)| (v, p, n)).collect();
    out.sort_by_key(|(_, _, n)| std::cmp::Reverse(*n));
    out
}
pub fn grant_gaps(
    reg: &Registry,
    s: &AuditSnapshot,
) -> (
    Vec<(String, usize, String)>,
    BTreeMap<String, (usize, String)>,
) {
    let (no, dangling) = grant_gaps_ordered(reg, s);
    (no, dangling.into_iter().collect())
}

/// `grant_gaps` with the dangling pointers in first-seen order, which is the order
/// `vendored.py --grants` breaks its by-count ties in (a Python dict).
pub fn grant_gaps_ordered(
    reg: &Registry,
    s: &AuditSnapshot,
) -> (Vec<(String, usize, String)>, Vec<(String, (usize, String))>) {
    // Group every file by its parent in one pass. Rescanning the whole snapshot
    // once per walkable directory was quadratic in the tree and took this rule
    // past pytest's 300 s timeout.
    let grouped = file_names_by_dir(s);
    let mut by_dir = BTreeMap::<String, BTreeSet<String>>::new();
    by_dir.insert(
        String::new(),
        grouped.get(Path::new("")).cloned().unwrap_or_default(),
    );
    for d in walkable_dirs(s, "") {
        let root_dir = d.split('/').next().unwrap_or("");
        if skip_suspect(root_dir) || blocked(s, &d) {
            continue;
        }
        let names = grouped
            .get(Path::new(d.as_str()))
            .cloned()
            .unwrap_or_default();
        by_dir.insert(d, names);
    }
    fn resolve(name: &str, from: &str, by: &BTreeMap<String, BTreeSet<String>>, depth: u8) -> bool {
        if depth > 2 {
            return false;
        }
        let n = name.to_lowercase();
        for (a, b) in [
            ("lgpl.txt", "copying.lib"),
            ("gpl.txt", "copying"),
            ("minizip_info.txt", "minizip64_info.txt"),
        ] {
            if n == a && resolve(b, from, by, depth + 1) {
                return true;
            }
        }
        let loose = !n.contains('.');
        let mut d = from.to_string();
        loop {
            if let Some(here) = by.get(&d) {
                if here.contains(&n)
                    || loose && here.iter().any(|f| f.starts_with(&(n.clone() + ".")))
                {
                    return true;
                }
            }
            if d.is_empty() {
                return false;
            }
            d = d.rsplit_once('/').map_or(String::new(), |(p, _)| p.into());
        }
    }
    fn component_license(from: &str, by: &BTreeMap<String, BTreeSet<String>>) -> bool {
        let mut d = from.to_string();
        while !d.is_empty() {
            if !COLLECTION_ROOTS.contains(&d.as_str())
                && by
                    .get(&d)
                    .is_some_and(|names| names.iter().any(|n| LICENCE_BASE.is_match(n)))
            {
                return true;
            }
            d = d.rsplit_once('/').map_or(String::new(), |(p, _)| p.into());
        }
        false
    }
    let mut per = BTreeMap::<String, (usize, bool, String)>::new();
    let mut per_order = Vec::<String>::new();
    let mut dangling = BTreeMap::<String, (usize, String)>::new();
    let mut dangling_order = Vec::<String>::new();
    let order = if s.ordered_files.is_empty() {
        s.files.keys().cloned().collect()
    } else {
        s.ordered_files.clone()
    };
    for p in order {
        let Some(text) = s.file(&p) else { continue };
        if !suffix(&p, SRC) {
            continue;
        }
        let dir = Path::new(&p)
            .parent()
            .and_then(Path::to_str)
            .unwrap_or("")
            .replace('\\', "/");
        let root_dir = dir.split('/').next().unwrap_or("");
        if skip_suspect(root_dir) || blocked(s, &dir) {
            continue;
        }
        let head = read_head(s, &p, 4000).unwrap_or(text);
        for m in POINTER.captures_iter(head) {
            let mut name = m[1].trim_end_matches('.').to_string();
            if !name.contains('.') && !isupper(&name) {
                continue;
            }
            name = name.to_lowercase();
            if resolve(&name, &dir, &by_dir, 0) {
                continue;
            }
            if reg
                .owner(&p)
                .and_then(|t| t.license_file.as_deref())
                .is_some_and(|f| s.is_file(f))
            {
                continue;
            }
            if !dangling.contains_key(&name) {
                dangling_order.push(name.clone());
            }
            let e = dangling.entry(name).or_insert((0, p.clone()));
            e.0 += 1;
        }
        if reg.classified(&p) {
            continue;
        }
        if !per.contains_key(&dir) {
            per_order.push(dir.clone());
        }
        let st = per.entry(dir.clone()).or_insert((0, false, p.clone()));
        if ANY_COPYRIGHT.is_match(head) {
            st.0 += 1;
        }
        if INLINE_GRANT.is_match(head) {
            st.1 = true;
            continue;
        }
        if LICENSE_DECL
            .captures(head)
            .is_some_and(|m| KNOWN_LICENCE.is_match(m.get(1).unwrap().as_str()))
        {
            st.1 = true;
            continue;
        }
        for m in POINTER.captures_iter(head) {
            let nm = m[1].trim_end_matches('.');
            if !LICENCE_NAME.is_match(nm) {
                continue;
            }
            if (nm.contains('.') || isupper(nm)) && resolve(nm, &dir, &by_dir, 0) {
                st.1 = true;
                break;
            }
        }
        if !st.1 && component_license(&dir, &by_dir) {
            st.1 = true;
        }
    }
    let mut no = per_order
        .into_iter()
        .filter_map(|d| {
            per.get(&d)
                .filter(|(n, covered, _)| *n >= 3 && !*covered)
                .map(|(n, _, e)| (d, *n, e.clone()))
        })
        .collect::<Vec<_>>();
    no.sort_by_key(|(_, n, _)| std::cmp::Reverse(*n));
    let ordered = dangling_order
        .into_iter()
        .map(|k| {
            let v = dangling.remove(&k).unwrap();
            (k, v)
        })
        .collect();
    (no, ordered)
}
fn isupper(s: &str) -> bool {
    s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)
}
fn cargo_pairs(text: &str) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for b in text.split("[[package]]").skip(1) {
        let name = Regex::new(r#"(?m)^name = "(.+)""#).unwrap().captures(b);
        let ver = Regex::new(r#"(?m)^version = "(.+)""#).unwrap().captures(b);
        let src = Regex::new(r#"(?m)^source = "(.+)""#).unwrap().captures(b);
        if let (Some(n), Some(v), Some(_)) = (name, ver, src) {
            out.insert((n[1].into(), v[1].into()));
        }
    }
    out
}
pub fn crate_rows(v: &Value) -> Vec<(String, String, String, bool)> {
    v.get("crates")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some((
                json_str(r, "name")?.into(),
                json_str(r, "version").unwrap_or("?").into(),
                json_str(r, "license")
                    .unwrap_or("?")
                    .trim_matches(['\'', '\"'])
                    .into(),
                r.get("ships")
                    .and_then(Value::as_bool)
                    .or_else(|| json_str(r, "ships").map(|x| x == "true"))
                    .unwrap_or(false),
            ))
        })
        .collect()
}
fn crate_drift(v: &Value, s: &AuditSnapshot, out: &mut Vec<String>) {
    let Some(lock) = s.file(CARGO_LOCK) else {
        return;
    };
    let want = cargo_pairs(lock);
    let rows = crate_rows(v);
    let have: BTreeSet<_> = rows
        .iter()
        .map(|(n, ver, _, _)| (n.clone(), ver.clone()))
        .collect();
    if !s.exists(CRATES_PATH) {
        out.push(format!("{CRATES_PATH} is MISSING — the Rust half of the registry is not recorded. Generate: tools/vendored.py --write-crates"));
    } else if want != have {
        let add = want
            .difference(&have)
            .map(|(n, v)| format!("{n} {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        let gone = have
            .difference(&want)
            .map(|(n, v)| format!("{n} {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push(format!("{CRATES_PATH} is STALE against {CARGO_LOCK}.\n    in the lockfile but not recorded: {}\n    recorded but no longer in the lockfile: {}\n    Regenerate: tools/vendored.py --write-crates",if add.is_empty(){"none"}else{&add},if gone.is_empty(){"none"}else{&gone}));
    }
}
fn python_lines(text: &str) -> impl Iterator<Item = &str> {
    static BREAKS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\r\n|[\n\r\x0b\x0c\x1c-\x1e\x{85}\x{2028}\x{2029}]").unwrap()
    });
    BREAKS.split(text)
}
pub fn license_text(t: &Tree, s: &AuditSnapshot) -> Result<(String, String), String> {
    if let Some(p) = &t.license_file {
        let text = s
            .file(p)
            .ok_or_else(|| format!("{}: license_file is missing from snapshot: {p}", t.name))?;
        return Ok((
            p.clone(),
            python_lines(text)
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .into(),
        ));
    }
    if let Some(p) = &t.license_ref {
        let text = s
            .file(p)
            .ok_or_else(|| format!("{}: license_ref is missing from snapshot: {p}", t.name))?;
        let mut out = Vec::new();
        let mut in_block = false;
        for line in python_lines(text).take(200) {
            let stripped = line.trim();
            if in_block {
                out.push(REF_LEAD.replace(line, "").trim_end().to_string());
                if stripped.contains("*/") {
                    in_block = false;
                }
                continue;
            }
            if stripped.is_empty() {
                out.push(String::new());
                continue;
            }
            if stripped.starts_with("/*") {
                out.push(REF_LEAD.replace(line, "").trim_end().to_string());
                if !stripped[2..].contains("*/") {
                    in_block = true;
                }
                continue;
            }
            if stripped.starts_with("//") {
                out.push(REF_LEAD.replace(line, "").trim_end().to_string());
                continue;
            }
            break;
        }
        return Ok((
            format!("{p} (header comment)"),
            out.join("\n").trim().into(),
        ));
    }
    let note = t
        .license_note
        .as_deref()
        .ok_or_else(|| format!("{}: no license_file, license_ref or license_note", t.name))?;
    Ok(("NO GRANT IN TREE".into(), note.trim().into()))
}
fn anchor(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | ' '))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}
pub fn notices(r: &Registry, s: &AuditSnapshot, crates: &Value) -> Result<String, String> {
    let mut out=vec!["# Third-party notices".into(),String::new(),"This product includes third-party software. **This file is GENERATED** from `vendor.yaml` by `tools/vendored.py --notices` — edit the registry, not this file. Each entry reproduces the licence grant as it appears in the tree.".into(),String::new(),format!("{} vendored C/C++ components:",r.trees.len()),String::new()];
    let mut trees = r.trees.iter().collect::<Vec<_>>();
    trees.sort_by_key(|t| t.name.to_lowercase());
    for t in &trees {
        let ver = version(t, s).unwrap_or_else(|_| "unknown".into());
        out.push(format!(
            "- [{}](#{}) — {ver} — {}",
            t.name,
            anchor(&t.name),
            t.license
        ));
    }
    out.push(String::new());
    for t in &trees {
        let ver = version(t, s).unwrap_or_else(|_| "unknown".into());
        let (source, text) = license_text(t, s)?;
        out.extend([
            String::new(),
            format!("## {}", t.name),
            String::new(),
            format!("- Upstream: {}", t.upstream),
            format!("- Version: {ver}"),
            format!("- In this tree: `{}`", t.prefixes().join("`, `")),
            format!("- Licence: {}", t.license),
        ]);
        for (l, w) in &t.license_extra {
            out.push(format!("- Also contains: {l} — {w}"));
        }
        if let Some(p) = &t.patch {
            out.push(format!("- Modified by us: yes, see `{p}`"));
        }
        out.push(if source != "NO GRANT IN TREE" {
            format!("- Grant reproduced from: `{source}`")
        } else {
            "- Grant reproduced from: **the tree carries no licence grant**".into()
        });
        out.extend([String::new(), "```".into(), text, "```".into()]);
    }
    out.push(String::new());
    let rows = crate_rows(crates);
    if !rows.is_empty() {
        let ships = rows.iter().filter(|r| r.3).count();
        out.extend(["## Rust crates".into(),String::new(),format!("This product also links {ships} third-party Rust crates, out of {} that enter the build. Generated from `cargo metadata` into `tools/rust-crates.yaml`; see that file for the ones used only to build or test, and for why the shipped/host split errs toward listing more.",rows.len()),String::new(),"| crate | version | licence |".into(),"| --- | --- | --- |".into()]);
        for (n, v, l, _) in rows.into_iter().filter(|r| r.3) {
            out.push(format!("| {n} | {v} | {l} |"));
        }
        out.push(String::new());
    }
    Ok(out.join("\n"))
}

/// Render from the same immutable inputs as the audit's freshness assertion.
pub fn render_notices(
    registry: &Value,
    snapshot: &AuditSnapshot,
    crates: &Value,
) -> Result<String, String> {
    notices(&Registry::parse(registry)?, snapshot, crates)
}

/// Every path a registry entry names (`path`, `license_file`, `license_ref`, `patch`, `file`).
pub fn named_inputs(value: &Value, paths: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                if matches!(
                    key.as_str(),
                    "path" | "license_file" | "license_ref" | "patch" | "file"
                ) {
                    if let Some(path) = value.as_str() {
                        paths.insert(path.into());
                    }
                }
                named_inputs(value, paths);
            }
        }
        Value::Array(values) => {
            for value in values {
                named_inputs(value, paths);
            }
        }
        _ => (),
    }
}
/// The audit's immutable snapshot of `root`: the walk `vendored.py` does, read through
/// `read` (repo-relative path -> text with `\r\n`/`\r` normalized to `\n`, decoded with
/// replacement), so the lint can serve files from its corpus and the writers from disk.
pub fn inventory(
    root: &Path,
    registry: &Value,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<AuditSnapshot, String> {
    let mut required: BTreeSet<String> = [
        "vendor.yaml",
        "tools/rust-crates.yaml",
        "sdk/lib/rust/Cargo.lock",
        "THIRD-PARTY-NOTICES.md",
        crate::rust_notices::MAP,
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    named_inputs(registry, &mut required);
    fn walk(
        root: &Path,
        read: &dyn Fn(&str) -> Result<String, String>,
        rel: &Path,
        required: &BTreeSet<String>,
        out: &mut AuditSnapshot,
    ) -> Result<(), String> {
        let name = rel.to_string_lossy().replace('\\', "/");
        if !rel.as_os_str().is_empty() {
            for marker in [".git", ".rustc_info.json", "CACHEDIR.TAG"] {
                if root.join(rel).join(marker).exists() {
                    out.markers.insert(format!("{name}/{marker}"));
                    return Ok(());
                }
            }
        }
        // Other tooling renames and removes entries while this walks (the gate's fex-media
        // step swaps qemu/fex's `.ramdisk-*` trees as the tooling stage audits; batch 479's
        // gate died on it). An entry that vanished between its listing and its read was never
        // part of the tree being audited, so it is left out; one that is still there and
        // cannot be read fails, and a required input is read below whatever the walk saw.
        let entries = match fs::read_dir(root.join(rel)) {
            Err(e) if gone(&e) && !rel.as_os_str().is_empty() => return Ok(()),
            r => r.map_err(|e| format!("vendor inventory {}: {e}", rel.display()))?,
        };
        out.directories.insert(name.clone());
        out.ordered_directories.push(name);
        let mut dirs = Vec::new();
        for entry in entries {
            let entry = match entry {
                Err(e) if gone(&e) => continue,
                r => r.map_err(|e| e.to_string())?,
            };
            let path = rel.join(entry.file_name());
            let name = path.to_string_lossy().replace('\\', "/");
            let kind = match entry.file_type() {
                Err(e) if gone(&e) => continue,
                r => r.map_err(|e| e.to_string())?,
            };
            // read_dir already supplies the file type on supported filesystems.
            // Only symlinks need a separate stat to preserve os.walk's treatment
            // of directory links (recorded, but never descended).
            if kind.is_dir() || (kind.is_symlink() && entry.path().is_dir()) {
                out.directories.insert(name.clone());
                // Root-relative exclusions only. Concurrent tooling creates
                // and removes scratch trees in .cache during this walk.
                if !kind.is_symlink() && !skip_suspect(&name) {
                    dirs.push(path);
                }
            } else {
                let source = path.extension().is_some_and(|ext| {
                    ["c", "cpp", "cxx", "cc", "h", "hpp", "hxx"]
                        .iter()
                        .any(|want| ext.to_string_lossy().eq_ignore_ascii_case(want))
                });
                let text = if source || required.contains(&name) || entry.file_name() == "VENDORED"
                {
                    match read(&name) {
                        Err(_) if !required.contains(&name) && !root.join(&path).exists() => {
                            continue
                        }
                        r => r?,
                    }
                } else {
                    String::new()
                };
                out.ordered_files.push(name.clone());
                out.files.insert(name, text);
            }
        }
        for dir in dirs {
            walk(root, read, &dir, required, out)?;
        }
        Ok(())
    }
    fn gone(e: &std::io::Error) -> bool {
        e.kind() == std::io::ErrorKind::NotFound
    }
    let mut out = AuditSnapshot {
        // Standalone --root registries do not inherit this project's tolerated
        // licence debts. A project checkout carries the canonical writer API.
        is_project_repo: root.join("tools/vendored.py").is_file(),
        ..Default::default()
    };
    walk(root, read, Path::new(""), &required, &mut out)?;
    // Registry-selected files can live below an otherwise pruned directory.
    for path in required {
        if root.join(&path).is_file() && !out.files.contains_key(&path) {
            out.files.insert(path.clone(), read(&path)?);
        }
    }
    out.mspl = mspl_files(root, &out.ordered_files)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(s: &mut AuditSnapshot, p: &str, text: &str) {
        s.files.insert(p.into(), text.into());
        s.ordered_files.push(p.into());
    }
    fn dir(s: &mut AuditSnapshot, p: &str) {
        s.directories.insert(p.into());
        s.ordered_directories.push(p.into());
    }
    fn base_registry() -> Value {
        serde_json::json!({"trees":[{"path":"vendor/a","name":"A","reason":"fixture","license":"MIT","license_note":"none","translate":"keep"}],"ours":[],"containers":[]})
    }

    #[test]
    fn inventory_skips_only_the_checkout_cache_and_keeps_named_inputs() {
        let temp = crate::resources::TempDir::new().unwrap();
        let root = temp.path();
        for name in [
            ".cache/suite-discovery-example/generated.c",
            ".cache/NOTICE",
            "vendor/.cache/source.c",
            ".cache-other/source.c",
        ] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        let registry = serde_json::json!({"license_file":".cache/NOTICE"});
        let snapshot = inventory(root, &registry, &|name| {
            fs::read_to_string(root.join(name)).map_err(|e| e.to_string())
        })
        .unwrap();
        assert!(!snapshot
            .directories
            .contains(".cache/suite-discovery-example"));
        for name in [
            ".cache/NOTICE",
            "vendor/.cache/source.c",
            ".cache-other/source.c",
        ] {
            assert_eq!(snapshot.file(name), Some(name));
        }
    }

    #[test]
    fn inventory_leaves_out_what_vanishes_mid_walk_and_still_fails_on_what_cannot_be_read() {
        let temp = crate::resources::TempDir::new().unwrap();
        let root = temp.path();
        for name in ["d/first.c", "d/vanish.c", "d/sub/inner.c", "vendor.yaml"] {
            let file = root.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        // Subdirectories are walked after their parent's files, so removing d/sub while
        // d/first.c is read makes its read_dir fail NotFound, as a swapped .ramdisk-* tree did.
        let read = |name: &str| -> Result<String, String> {
            match name {
                "d/first.c" => fs::remove_dir_all(root.join("d/sub")).unwrap(),
                "d/vanish.c" => {
                    fs::remove_file(root.join(name)).unwrap();
                    return Err("No such file or directory".into());
                }
                "d/broken.c" => return Err("Permission denied".into()),
                _ => {}
            }
            fs::read_to_string(root.join(name)).map_err(|e| e.to_string())
        };
        let snapshot = inventory(root, &serde_json::json!({}), &read).unwrap();
        assert_eq!(snapshot.file("d/first.c"), Some("d/first.c"));
        assert_eq!(snapshot.file("d/vanish.c"), None);
        assert!(!snapshot.files.contains_key("d/sub/inner.c"));
        assert!(!snapshot.ordered_directories.contains(&"d/sub".to_string()));
        fs::write(root.join("d/broken.c"), "x").unwrap();
        fs::create_dir_all(root.join("d/sub")).unwrap();
        let err = inventory(root, &serde_json::json!({}), &read).unwrap_err();
        assert!(err.contains("Permission denied"), "{err}");
    }

    #[test]
    fn directory_index_keeps_immediate_children_and_prefix_boundaries() {
        let mut s = AuditSnapshot::default();
        for p in [
            "COPYING",
            "src.c",
            "src/a.c",
            "src/sub/b.c",
            "src-other/c.c",
            "src0/d.c",
        ] {
            file(&mut s, p, "");
        }
        let grouped = file_names_by_dir(&s);
        let names = |d| {
            grouped
                .get(Path::new(d))
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(names(""), ["copying", "src.c"]);
        assert_eq!(names("src"), ["a.c"]);
        assert_eq!(names("src/sub"), ["b.c"]);
        assert!(names("missing").is_empty());
    }

    #[test]
    fn prose_patterns_keep_first_matching_family() {
        assert_eq!(
            prose_license("GNU General Public License; Apache License"),
            Some("GPL")
        );
        assert_eq!(
            prose_license("GNU Lesser General Public License"),
            Some("LGPL")
        );
        assert_eq!(
            prose_license("SGI Free Software License B, Version 1.1"),
            Some("SGI-B-1.1")
        );
        assert_eq!(prose_license("our own code"), None);
    }

    #[test]
    fn schema_requires_tree_fields_and_rejects_duplicate_or_overlapping_paths() {
        // As vendored.py: an absent `trees:` is an empty one; a non-list is its own error.
        assert!(Registry::parse(&serde_json::json!({}))
            .unwrap_err()
            .contains("registers no trees"));
        assert!(Registry::parse(&serde_json::json!({"trees": {}}))
            .unwrap_err()
            .contains("trees` is not a list"));
        assert!(
            Registry::parse(&serde_json::json!({"trees":[{"path":"x","name":"X"}]}))
                .unwrap_err()
                .contains("reason")
        );
        let dup = serde_json::json!({"trees":[{"path":"x","name":"X","reason":"r"},{"path":"x","name":"Y","reason":"r"}]});
        assert!(Registry::parse(&dup)
            .unwrap_err()
            .contains("duplicate path"));
        let overlap = serde_json::json!({"trees":[{"path":"vendor/x","name":"X","reason":"r"}],"ours":[{"path":"vendor/x/sub","name":"O","reason":"r"}]});
        assert!(Registry::parse(&overlap)
            .unwrap_err()
            .contains("also covered"));
    }

    #[test]
    fn exact_path_boundaries_and_owner_header_prefixes() {
        let r=Registry::parse(&serde_json::json!({"trees":[{"path":"vendor/x","headers":["sdk/include/x"],"name":"X","reason":"r"}]})).unwrap();
        assert!(r.is_vendored("vendor/x/a.c"));
        assert!(!r.is_vendored("vendor/xyz/a.c"));
        assert_eq!(r.owner("sdk/include/x/foo.h").unwrap().name, "X");
    }

    #[test]
    fn version_probe_literals_and_capture_groups_match_registry_contract() {
        let t=Registry::parse(&serde_json::json!({"trees":[{"path":"x","name":"X","reason":"r","version":{"file":"v.h","patterns":["#define A ([0-9]+)","#define B ([0-9]+)"],"join":"."}}]})).unwrap();
        let mut s = AuditSnapshot::default();
        file(&mut s, "v.h", "#define A 1\n#define B 2\n");
        assert_eq!(version(&t.trees[0], &s).unwrap(), "1.2");
        let err = py_regex("(?<=x)y").unwrap_err();
        assert!(err.contains("unsupported registry regex"));
    }

    #[test]
    fn license_drift_reports_machine_headers_but_spdx_suppresses_prose_fallback() {
        let r=Registry::parse(&serde_json::json!({"trees":[{"path":"vendor/a","name":"A","reason":"r","license":"MIT"}]})).unwrap();
        let mut s = AuditSnapshot::default();
        file(
            &mut s,
            "vendor/a/a.c",
            "/* SPDX-License-Identifier: GPL-2.0-only\n * GNU General Public License\n */\n",
        );
        file(&mut s, "vendor/a/b.h", "/* GNU General Public License */\n");
        let drift = license_drift(&r, &s);
        assert_eq!(drift.len(), 1);
        assert_eq!(drift[0].2.get("GPL-2.0-only"), Some(&1));
        assert_eq!(drift[0].2.get("GPL (prose)"), Some(&1));
    }

    #[test]
    fn licence_pointer_to_end_of_file_is_judged_there() {
        let mit = "/* x.h\n   LICENSE: See end of file for license information.\n*/\nint x;\n/* LICENSE:\nALTERNATIVE A - MIT License\n*/\n";
        assert!(licence_at_end_is_floss("See end of file for license information.", mit));
        let none = "/* LICENSE: See end of file for license information. */\nint x;\n/* LICENSE:\nAll rights reserved.\n*/\n";
        assert!(!licence_at_end_is_floss("See end of file for license information.", none));
        // Only a pointer is followed: a real non-FLOSS declaration stays a finding.
        assert!(!licence_at_end_is_floss("Proprietary", mit));
        // A file whose only LICENSE: is the pointer itself has no block to judge.
        let lone = "/* LICENSE: See end of file for license information. MIT elsewhere */\n";
        assert!(!licence_at_end_is_floss("See end of file for license information.", lone));
    }

    #[test]
    fn declared_license_uses_python_prefix_boundary_quirk_and_floss_filter() {
        let r=Registry::parse(&serde_json::json!({"trees":[{"path":"vendor/a","name":"A","reason":"r"}],"ours":[{"path":"ours/one","paths":["ours/two"],"name":"O","reason":"r"}]})).unwrap();
        let mut s = AuditSnapshot::default();
        file(&mut s, "vendor/ab/x.c", "/* LICENSE: Proprietary */\n");
        file(&mut s, "ours/two/x.c", "/* LICENSE: Proprietary */\n");
        file(&mut s, "sdk/x.c", "/* LICENSE: MIT */\n");
        let got = declared_licences(&r, &s);
        // Raw `rel_dir.startswith("vendor/a")` intentionally excludes vendor/ab.
        assert_eq!(got, vec![("Proprietary".into(), "ours/two/x.c".into(), 1)]);
    }

    #[test]
    fn grant_resolves_only_at_or_above_referring_directory_and_respects_markers() {
        let r = Registry::parse(
            &serde_json::json!({"trees":[{"path":"vendor/a","name":"A","reason":"r"}],"ours":[]}),
        )
        .unwrap();
        let mut s = AuditSnapshot::default();
        dir(&mut s, "src");
        dir(&mut s, "elsewhere");
        file(
            &mut s,
            "src/a.c",
            "/* COPYRIGHT: x\n * LICENSE: BSD - see COPYING.BSD in the top level directory\n */\n",
        );
        file(&mut s, "elsewhere/COPYING.BSD", "grant\n");
        let (no, dangling) = grant_gaps(&r, &s);
        assert!(dangling.contains_key("copying.bsd"));
        assert_eq!(no.len(), 0); // the local pointer is a coverage claim regardless of resolution only if it resolves
    }

    #[test]
    fn audit_reports_missing_registered_path_stamp_and_unregistered_children() {
        let mut s = AuditSnapshot::default();
        dir(&mut s, "vendor");
        dir(&mut s, "vendor/new");
        file(
            &mut s,
            "vendor.yaml",
            "trees:\n  - path: vendor/a\n    name: A\n    reason: r\n",
        );
        let mut registry = base_registry();
        registry["containers"] = serde_json::json!(["vendor"]);
        let got = audit(&registry, &serde_json::json!({"crates":[]}), &s).unwrap();
        assert!(got
            .iter()
            .any(|x| x.contains("registered path does not exist")));
        assert!(got.iter().any(|x| x.contains("missing vendor/a/VENDORED")));
        assert!(got
            .iter()
            .any(|x| x.contains("UNREGISTERED vendored tree: vendor/new")));
    }

    #[test]
    fn marker_is_recorded_as_existence_and_blocks_descendant_scans() {
        let mut s = AuditSnapshot::default();
        dir(&mut s, "nested");
        dir(&mut s, "nested/check");
        s.markers.insert("nested/check/.git".into());
        assert!(unwalked(&s, "nested/check"));
        assert!(blocked(&s, "nested/check/inner"));
        assert!(s.exists("nested/check/.git"));
    }

    #[test]
    fn notices_render_license_grant_and_shipped_crates() {
        let r=Registry::parse(&serde_json::json!({"trees":[{"path":"vendor/a","name":"A","reason":"r","upstream":"u","license":"MIT","license_file":"vendor/a/LICENSE"}]})).unwrap();
        let mut s = AuditSnapshot::default();
        file(&mut s, "vendor/a/LICENSE", "MIT grant\n\x0c\nTerms\n");
        let crates = serde_json::json!({"crates":[{"name":"x","version":"1.0","license":"MIT","ships":true},{"name":"build-x","version":"2","license":"MIT","ships":false}]});
        let text = notices(&r, &s, &crates).unwrap();
        assert!(text.contains("Grant reproduced from: `vendor/a/LICENSE`"));
        assert!(text.contains("MIT grant\n\n\nTerms"));
        assert!(!text.contains('\x0c'));
        assert!(text.contains("| x | 1.0 | MIT |"));
        assert!(!text.contains("| build-x |"));
    }

    #[test]
    fn scanner_control_detects_unregistered_container_child_and_accepts_registered_good_fixture() {
        const YAML_BAD: &str = "containers: [libs]\ntrees:\n  - path: libs/known\n    name: Known\n    upstream: http://example.invalid/\n    license: MIT\n    license_note: fixture tree; no grant shipped\n    reason: a registered vendored tree\n";
        const YAML_GOOD: &str = "containers: [libs]\ntrees:\n  - path: libs/known\n    name: Known\n    upstream: http://example.invalid/\n    license: MIT\n    license_note: fixture tree; no grant shipped\n    reason: a registered vendored tree\n  - path: libs/surprise\n    name: Surprise\n    upstream: http://example.invalid/\n    license: MIT\n    license_note: fixture tree; no grant shipped\n    reason: the library that used to arrive unnoticed\n";
        let make_registry = |extra: bool| {
            let mut trees = vec![
                serde_json::json!({"path":"libs/known","name":"Known","upstream":"http://example.invalid/","license":"MIT","license_note":"fixture tree; no grant shipped","reason":"a registered vendored tree"}),
            ];
            if extra {
                trees.push(serde_json::json!({"path":"libs/surprise","name":"Surprise","upstream":"http://example.invalid/","license":"MIT","license_note":"fixture tree; no grant shipped","reason":"the library that used to arrive unnoticed"}));
            }
            serde_json::json!({"containers":["libs"],"trees":trees})
        };
        let mut bad = AuditSnapshot::default();
        for d in ["libs", "libs/known", "libs/surprise"] {
            dir(&mut bad, d);
        }
        file(&mut bad, "vendor.yaml", YAML_BAD);
        file(
            &mut bad,
            "libs/known/VENDORED",
            &stamp(&Registry::parse(&make_registry(false)).unwrap().trees[0]),
        );
        file(&mut bad, "libs/known/a.c", "int a;\n");
        file(&mut bad, "libs/surprise/b.c", "int b;\n");
        let got = audit(&make_registry(false),
            &serde_json::json!({"crates":[]}),
            &bad,
        )
        .unwrap();
        assert!(got
            .iter()
            .any(|p| p.contains("UNREGISTERED vendored tree: libs/surprise")));

        let mut good = AuditSnapshot::default();
        for d in ["libs", "libs/known", "libs/surprise"] {
            dir(&mut good, d);
        }
        file(&mut good, "vendor.yaml", YAML_GOOD);
        let gr = Registry::parse(&make_registry(true)).unwrap();
        file(&mut good, "libs/known/VENDORED", &stamp(&gr.trees[0]));
        file(&mut good, "libs/surprise/VENDORED", &stamp(&gr.trees[1]));
        file(&mut good, "libs/known/a.c", "int a;\n");
        file(&mut good, "libs/surprise/b.c", "int b;\n");
        let got = audit(&make_registry(true),
            &serde_json::json!({"crates":[]}),
            &good,
        )
        .unwrap();
        assert!(got.is_empty(), "{got:#?}");
    }

    // Ported from tools/test_vendored.py.

    #[test]
    fn structural_check_catches_a_field_joined_onto_the_previous_value() {
        // `license: MIT    modified: yes` parses fine and `modified` silently stops being
        // a field. Broke vendor.yaml three times in one session this way.
        let p = structural("trees:\n  - path: a    modified: yes\n    name: A\n");
        assert!(p.len() == 1 && p[0].contains("modified:"), "{p:?}");
    }

    #[test]
    fn structural_check_catches_a_field_swallowed_by_a_block_scalar() {
        // A `>` block eats the next key because the inserted prose had no trailing newline.
        assert_eq!(structural("    review: >\n      some prose here.    reason: X\n").len(), 1);
    }

    #[test]
    fn structural_check_does_not_fire_on_ordinary_prose() {
        // Prose inside a block scalar routinely contains colons.
        let text = "trees:\n  - path: a\n    modified: yes\n    reason: fine\n    review: >\n      prose mentioning a colon: like this, and review of things\n";
        assert_eq!(structural(text), Vec::<String>::new());
    }

    fn ref_tree(rel: &str) -> Tree {
        Registry::parse(&serde_json::json!({"trees":[{"path":"libs/thing","name":"Thing","license":"MIT","license_ref":rel,"reason":"test"}]}))
            .unwrap()
            .trees
            .remove(0)
    }

    #[test]
    fn license_ref_extraction_stops_at_the_end_of_the_header_comment() {
        // Regression: `#` was treated as a comment lead, so extraction ran past the licence
        // and emitted the file's `#ifndef`/`#include` lines with hashes stripped.
        let mut s = AuditSnapshot::default();
        file(&mut s, "libs/thing/thing.h", "/*\n * Copyright (c) 1999 Somebody\n * Permission is hereby granted, free of charge.\n */\n\n#ifndef THING_H\n#define THING_H\n#include <stdio.h>\n#endif\n");
        let (_, text) = license_text(&ref_tree("libs/thing/thing.h"), &s).unwrap();
        assert!(text.contains("Permission is hereby granted"), "{text}");
        assert!(!text.contains("ifndef") && !text.contains("include"), "{text}");
    }

    #[test]
    fn license_ref_extraction_handles_line_comments() {
        let mut s = AuditSnapshot::default();
        file(&mut s, "libs/thing/thing.c", "// Copyright (c) 2001 Somebody\n// Redistribution is permitted.\n\nint main(void) { return 0; }\n");
        let (_, text) = license_text(&ref_tree("libs/thing/thing.c"), &s).unwrap();
        assert!(text.contains("Redistribution is permitted.") && !text.contains("int main"), "{text}");
    }

    #[test]
    fn the_grant_gate_runs_in_both_directions() {
        let found: BTreeSet<String> = ["ptr:copying.bsd".to_string(), "dir:drivers/mystery".into()].into();
        let accepted: BTreeSet<&str> = ["ptr:copying.bsd", "dir:drivers/does/not/exist"].into();
        let p = grant_problems(&found, &accepted);
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p.iter().any(|p| p.contains("NEW licence-grant finding `dir:drivers/mystery`")));
        // A tolerated finding that has quietly gone away is one nobody will re-read.
        assert!(p.iter().any(|p| p.contains("`dir:drivers/does/not/exist`") && p.contains("no longer reports it")));
        assert!(grant_problems(&["ptr:copying.bsd".to_string()].into(), &["ptr:copying.bsd"].into()).is_empty());
    }
}
