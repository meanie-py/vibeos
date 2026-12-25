//! `tools/codegen vendored`: the vendor registry's writers and reports.
//!
//! - `--emit` prints the registry table: path, probed version, licence, LOC, `translate`,
//!   then the `ours:` complement, unwelcome / behind-upstream / needs-review trees.
//! - `--notices [PATH]` generates THIRD-PARTY-NOTICES.md (stdout by default); it refuses
//!   while the registry cannot name a grant for some tree.
//! - `--write-stamps` regenerates each tree's VENDORED marker and removes generated stamps
//!   a tree no longer claims (sdk/lib/strmbase moved to `ours:` on 2026-09-19 and still
//!   said "NOT A TRANSLATION TARGET" in December).
//! - `--write-crates` regenerates tools/rust-crates.yaml from `cargo metadata` (needs cargo
//!   and the registry cache).
//! - `--licences`, `--grants`, `--declared`, `--suspects` are the four ratchets' reports,
//!   exit 1 while each has findings. The audit itself is `./vibeos-cli check`
//!   (rule `vendored_registry`); both share vibeos_codegen::vendor_audit.
//!
//! Ported from tools/vendored.py (now a facade) and proven byte-identical against it.

use crate::vendor_audit::{self as audit, AuditSnapshot};
use crate::vendor_registry::{Registry, Tree};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const STAMP: &str = "VENDORED";
const CRATES_PATH: &str = "tools/rust-crates.yaml";
const SRC_SUFFIXES: &[&str] = &[".c", ".cpp", ".cxx", ".cc", ".h", ".hpp", ".hxx"];
const BODY_SUFFIXES: &[&str] = &[".c", ".cpp", ".cxx", ".cc"];
const TRANSLATE_VALUES: [&str; 4] = ["planned", "keep", "undecided", "retired"];
/// Workspace members that are build/test helpers, not product: see `crates_snapshot`.
const HOST_ONLY_MEMBERS: [&str; 2] = ["reactos-link", "slist-loom"];

/// Python `str.splitlines()`.
fn splitlines(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && it.peek().is_some_and(|&(_, n)| n == '\n') {
                it.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Python `str.isspace()` per char, for `strip()` / `split()`.
fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

fn strip(s: &str) -> &str {
    s.trim_matches(py_space)
}

/// Python `repr()` of a str (the licence field of a crate row).
fn py_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::from(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || (0x7f..0xa0).contains(&(c as u32)) => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// `read_text(errors="replace")` with universal newlines: what every Python reader here
/// sees, and what `inventory` is handed.
fn read_text(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).replace("\r\n", "\n").replace('\r', "\n"))
}

/// `read_text(..).count("\n")`, universal newlines included, without decoding.
fn newlines(path: &Path) -> Option<u64> {
    let b = std::fs::read(path).ok()?;
    let lf = b.iter().filter(|&&c| c == b'\n').count();
    let cr = b.iter().filter(|&&c| c == b'\r').count();
    let crlf = b.windows(2).filter(|w| w == b"\r\n").count();
    Some((lf + cr - crlf) as u64)
}

/// Python `Path.suffix.lower()`: the last dot-part of a name that is not all leading dot.
fn suffix(name: &str) -> String {
    let stem = name.trim_start_matches('.');
    match stem.rfind('.') {
        Some(i) if i + 1 < stem.len() => stem[i..].to_lowercase(),
        _ => String::new(),
    }
}

/// `Registry.loc_path`: source lines under one directory (Python 3.12 `rglob("*")`: symlinked
/// directories are listed but not descended; `is_file()` follows a symlinked file), or in
/// one registered file.
fn loc_path(repo: &Path, rel: &str, suffixes: &[&str]) -> u64 {
    fn walk(d: &Path, suffixes: &[&str], total: &mut u64) {
        let Ok(entries) = std::fs::read_dir(d) else { return };
        for e in entries.flatten() {
            let Ok(kind) = e.file_type() else { continue };
            let p = e.path();
            if kind.is_dir() {
                walk(&p, suffixes, total);
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            if suffixes.contains(&suffix(&name).as_str()) && p.is_file() {
                *total += newlines(&p).unwrap_or(0);
            }
        }
    }
    let root = repo.join(rel);
    if root.is_file() {
        return newlines(&root).unwrap_or(0);
    }
    if !root.is_dir() {
        return 0;
    }
    let mut total = 0;
    walk(&root, suffixes, &mut total);
    total
}

fn commas(n: u64) -> String {
    crate::port_audit::commas(n)
}

/// Python truthiness of an optional string field.
fn text_field(raw: &Value, k: &str) -> Option<String> {
    match raw.get(k) {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

/// `t.version` is falsy (None or an empty mapping).
fn no_version(t: &Tree) -> bool {
    match &t.version {
        None | Some(Value::Null) => true,
        Some(Value::Object(m)) => m.is_empty(),
        Some(_) => false,
    }
}

fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn emit(reg: &Registry, raw: &Value, s: &AuditSnapshot, repo: &Path) {
    let raw_trees = raw["trees"].as_array().cloned().unwrap_or_default();
    let rows: Vec<(String, String, String, u64, String)> = reg
        .trees
        .iter()
        .map(|t| {
            let version = audit::version(t, s).unwrap_or_else(|_| "PROBE FAILED".into());
            (t.path.clone(), version, t.license.clone(), loc_path(repo, &t.path, SRC_SUFFIXES), t.translate.clone())
        })
        .collect();
    let w = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    println!("{} vendored trees registered in vendor.yaml\n", rows.len());
    println!("  {:<w$}  {:<22} {:<22} {:>9}  translate", "path", "version", "licence", "LOC");
    println!("  {}  {} {} {}  {}", "-".repeat(w), "-".repeat(22), "-".repeat(22), "-".repeat(9), "-".repeat(9));
    let mut total = 0;
    for (path, version, lic, loc, translate) in &rows {
        total += loc;
        println!("  {path:<w$}  {:<22} {:<22} {:>9}  {translate}", head(version, 22), head(lic, 22), commas(*loc));
    }
    println!("  {}  {:<22} {:<22} {:>9}", " ".repeat(w), "", "TOTAL", commas(total));
    for value in TRANSLATE_VALUES {
        let picked: Vec<_> = rows.iter().filter(|r| r.4 == value).collect();
        println!(
            "  translate={value}: {} tree(s), {} lines",
            picked.len(),
            commas(picked.iter().map(|r| r.3).sum())
        );
    }
    for (t, r) in reg.trees.iter().zip(&raw_trees) {
        if let Some(note) = text_field(r, "translate_note") {
            let words: Vec<&str> = note.split(py_space).filter(|w| !w.is_empty()).collect();
            println!("  note — {}: {}", t.name, words.join(" "));
        }
    }
    let block = |title: String, items: Vec<(String, String)>, indent: &str| {
        println!("{title}");
        for (line, body) in items {
            println!("{line}");
            for l in splitlines(strip(&body)) {
                println!("{indent}{}", strip(l));
            }
        }
    };
    let trees = reg.trees.iter().map(|t| (&t.name, &t.path, &t.unwelcome));
    let ours = reg
        .ours
        .iter()
        .map(|o| (&o.name, &o.paths[0], &o.unwelcome));
    let unwanted: Vec<(String, String)> = trees
        .chain(ours)
        .filter_map(|(name, path, u)| u.clone().map(|u| (format!("  {name} ({path})"), u)))
        .collect();
    if !unwanted.is_empty() {
        let n = unwanted.len();
        block(format!("\n{n} tree(s) flagged UNWELCOME — carried, but we want them gone:"), unwanted, "      ");
    }
    if !reg.ours.is_empty() {
        let raw_ours = raw["ours"].as_array().cloned().unwrap_or_default();
        let orows: Vec<(String, String, u64, u64)> = reg
            .ours
            .iter()
            .zip(&raw_ours)
            .map(|(o, r)| {
                let path = if o.paths.len() == 1 {
                    o.paths[0].clone()
                } else {
                    format!("{} (+{} more)", o.paths[0], o.paths.len() - 1)
                };
                let tier = text_field(r, "tier").unwrap_or_else(|| "-".into());
                let bodies = o.paths.iter().map(|p| loc_path(repo, p, BODY_SUFFIXES)).sum();
                let loc = o.paths.iter().map(|p| loc_path(repo, p, SRC_SUFFIXES)).sum();
                (path, tier, bodies, loc)
            })
            .collect();
        let ow = orows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
        println!("\n{} foreign-copyright trees classified as OURS to translate", orows.len());
        println!("  (the complement of the table above; `bodies` is what enters the denominator)\n");
        println!("  {:<ow$}  {:<22} {:>9} {:>11}", "path", "roadmap", "bodies", "w/ headers");
        println!("  {}  {} {} {}", "-".repeat(ow), "-".repeat(22), "-".repeat(9), "-".repeat(11));
        for (path, tier, bodies, loc) in &orows {
            println!("  {path:<ow$}  {:<22} {:>9} {:>11}", head(tier, 22), commas(*bodies), commas(*loc));
        }
        println!(
            "  {}  {:<22} {:>9} {:>11}",
            " ".repeat(ow),
            "TOTAL",
            commas(orows.iter().map(|r| r.2).sum()),
            commas(orows.iter().map(|r| r.3).sum())
        );
    }
    let unknown: Vec<&str> = reg.trees.iter().filter(|t| no_version(t)).map(|t| t.name.as_str()).collect();
    if !unknown.is_empty() {
        println!("\n  no version probe ({}): {}", unknown.len(), unknown.join(", "));
    }
    let stale: Vec<(String, String)> = reg
        .trees
        .iter()
        .zip(&raw_trees)
        .filter_map(|(t, r)| {
            text_field(r, "staleness").map(|st| {
                let v = audit::version(t, s).unwrap_or_else(|_| "?".into());
                (format!("    {} — ours {v}", t.name), st)
            })
        })
        .collect();
    if !stale.is_empty() {
        let n = stale.len();
        block(format!("\n{n} tree(s) recorded as BEHIND UPSTREAM (dated audit, not live):"), stale, "        ");
    }
    let flagged: Vec<(String, String)> = reg
        .trees
        .iter()
        .zip(&raw_trees)
        .filter_map(|(t, r)| text_field(r, "review").map(|v| (format!("    {} ({})", t.name, t.path), v)))
        .collect();
    if !flagged.is_empty() {
        let n = flagged.len();
        block(format!("\n  NEEDS REVIEW ({n}) — classification not settled:"), flagged, "        ");
    }
}

/// Generated VENDORED stamps in a directory no registered tree claims: the TRACKED ones in
/// a checkout (and git must answer -- a held index.lock is an error, never a reason to fall
/// back to the disk), every one on disk outside a checkout, pruning nested checkouts.
fn orphan_stamps(reg: &Registry, repo: &Path) -> Result<Vec<String>, String> {
    let rels: Vec<String> = if !repo.join(".git").exists() {
        fn walk(repo: &Path, d: &Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(d) else { return };
            let mut dirs = vec![];
            let mut files = vec![];
            for e in entries.flatten() {
                if e.path().is_dir() {
                    dirs.push(e.path());
                } else {
                    files.push(e.file_name());
                }
            }
            if files.iter().any(|f| f == STAMP) {
                let rel = d.join(STAMP);
                out.push(rel.strip_prefix(repo).unwrap_or(&rel).to_string_lossy().into_owned());
            }
            for sub in dirs {
                // os.walk(followlinks=False) lists a symlinked dir but never descends it.
                if !sub.join(".git").exists() && !sub.is_symlink() {
                    walk(repo, &sub, out);
                }
            }
        }
        let mut out = vec![];
        walk(repo, repo, &mut out);
        out
    } else {
        let run = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["ls-files", "-z", &format!("*{STAMP}")])
            .output()
            .map_err(|e| format!("orphan_stamps: cannot run git: {e}"))?;
        if !run.status.success() {
            return Err(format!(
                "orphan_stamps: git ls-files in {} failed ({}): {}",
                repo.display(),
                run.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&run.stderr).trim()
            ));
        }
        String::from_utf8_lossy(&run.stdout).split('\0').filter(|r| !r.is_empty()).map(str::to_owned).collect()
    };
    let claimed: BTreeSet<&str> = reg.trees.iter().map(|t| t.path.trim_end_matches('/')).collect();
    let mut orphans = vec![];
    for rel in rels {
        let path = repo.join(&rel);
        if !rel.ends_with(&format!("/{STAMP}")) || !path.is_file() {
            continue;
        }
        let parent = &rel[..rel.len() - STAMP.len() - 1];
        if claimed.contains(parent) {
            continue;
        }
        if read_text(&path).is_ok_and(|t| t.contains("@generated by tools/vendored.py")) {
            orphans.push(rel);
        }
    }
    Ok(orphans)
}

fn write_stamps(reg: &Registry, repo: &Path) -> Result<Vec<String>, String> {
    let mut written = vec![];
    for t in &reg.trees {
        let root = repo.join(&t.path);
        if !root.is_dir() {
            continue;
        }
        let dest = root.join(STAMP);
        std::fs::write(&dest, audit::stamp(t)).map_err(|e| format!("{}: {e}", dest.display()))?;
        written.push(format!("{}/{STAMP}", t.path.trim_end_matches('/')));
    }
    for stamp in orphan_stamps(reg, repo)? {
        std::fs::remove_file(repo.join(&stamp)).map_err(|e| format!("{stamp}: {e}"))?;
        written.push(format!("removed {stamp}"));
    }
    Ok(written)
}

/// Regenerate the crate snapshot from `cargo metadata`.
///
/// WHY A SNAPSHOT AND NOT A LIVE QUERY: `vibeos-cli check` must work without a populated
/// ~/.cargo registry, and licences only come from cargo metadata. So the licences are
/// frozen here and `check` verifies the cheap half -- that the set of (name, version)
/// still matches Cargo.lock.
///
/// THE SHIPPED/HOST SPLIT IS BEST-EFFORT AND SAYS SO. Cargo's dependency graph cannot answer
/// it in this tree: `netstack-cargo` does not depend on `netstack-rust` in cargo terms at
/// all -- it pulls only panic-common and the link helper, and CMake links the real crate in
/// afterwards. So walking edges from the crates `add_cargo_module` builds reaches zero
/// external crates, which is obviously wrong. What CAN be established mechanically is the
/// negative: a proc-macro crate runs in the compiler and never ships, and a crate reachable
/// only from a `-difftest` harness or from HOST_ONLY_MEMBERS is host-only too. Everything
/// else is listed as shipping, which is the safe direction for a notices file.
fn crates_snapshot(repo: &Path) -> Result<(String, usize, usize), String> {
    let run = std::process::Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--offline"])
        .current_dir(repo.join("sdk/lib/rust"))
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !run.status.success() {
        return Err(format!(
            "cargo metadata failed ({}): {}",
            run.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&run.stderr).trim()
        ));
    }
    let meta: Value = serde_json::from_slice(&run.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    let pkgs: Vec<&Value> = meta["packages"].as_array().into_iter().flatten().collect();
    let by_id = |id: &str| pkgs.iter().find(|p| p["id"] == id).copied();
    let nodes: std::collections::HashMap<&str, &Value> = meta["resolve"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| Some((n["id"].as_str()?, n)))
        .collect();
    let name = |id: &str| by_id(id).and_then(|p| p["name"].as_str()).unwrap_or("").to_owned();
    let proc_macro: BTreeSet<&str> = pkgs
        .iter()
        .filter(|p| {
            p["targets"].as_array().into_iter().flatten().any(|t| {
                t["kind"].as_array().into_iter().flatten().any(|k| k == "proc-macro")
            })
        })
        .filter_map(|p| p["id"].as_str())
        .collect();
    let mut stack: Vec<String> = meta["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|i| {
            let n = name(i);
            !n.ends_with("-difftest") && !HOST_ONLY_MEMBERS.contains(&n.as_str())
        })
        .map(str::to_owned)
        .collect();
    let mut seen = BTreeSet::<String>::new();
    while let Some(cur) = stack.pop() {
        if !seen.insert(cur.clone()) {
            continue;
        }
        // A proc-macro's dependencies are the compiler's, not the product's; a host-only
        // member's are the build's. Skipping them as ROOTS is not enough -- reactos-link is
        // also a plain dependency of other members, and descending through it dragged cc,
        // shlex and find-msvc-tools in.
        if proc_macro.contains(cur.as_str()) || HOST_ONLY_MEMBERS.contains(&name(&cur).as_str()) {
            continue;
        }
        for d in nodes.get(cur.as_str()).map(|n| &n["deps"]).and_then(Value::as_array).into_iter().flatten() {
            let normal = d["dep_kinds"].as_array().into_iter().flatten().any(|k| k.get("kind").is_none_or(Value::is_null));
            if normal {
                if let Some(p) = d["pkg"].as_str() {
                    stack.push(p.to_owned());
                }
            }
        }
    }
    let mut rows: Vec<(String, String, String, bool, &str)> = pkgs
        .iter()
        .filter(|p| p.get("source").is_some_and(|s| !s.is_null() && s != ""))
        .map(|p| {
            let id = p["id"].as_str().unwrap_or("");
            let pm = proc_macro.contains(id);
            let ships = seen.contains(id) && !pm;
            let why = if ships { "" } else if pm { "proc-macro" } else { "build/test only" };
            let lic = match p.get("license") {
                Some(Value::String(l)) if !l.is_empty() => l.clone(),
                _ => "SEE LICENSE FILE".into(),
            };
            (
                p["name"].as_str().unwrap_or("").to_owned(),
                p["version"].as_str().unwrap_or("").to_owned(),
                lic,
                ships,
                why,
            )
        })
        .collect();
    rows.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    let mut out: Vec<String> = [
        "# GENERATED by tools/vendored.py --write-crates. Do not hand-edit.",
        "#",
        "# The Rust half of the vendor registry: every crates.io dependency that enters",
        "# this tree, with the licence cargo reports for it. vendor.yaml covers vendored",
        "# C; this covers what `cargo` brings in, which nothing tracked until 2026-09-20",
        "# — smoltcp, the TCP/IP stack, among them.",
        "#",
        "# `ships:` is BEST-EFFORT and errs toward true. Cargo's graph cannot settle it",
        "# here (see crates_snapshot() in tools/vendored.py): a crate is marked false only",
        "# when it is provably host-only — a proc-macro, or reachable only from a",
        "# -difftest harness or a build helper. Treat false as certain and true as",
        "# 'assume it ships'.",
        "#",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    out.push(format!("# Regenerate with: tools/vendored.py --write-crates   ({} crates)", rows.len()));
    out.push("crates:".into());
    for (name, ver, lic, ships, why) in &rows {
        out.push(format!("  - name: {name}"));
        out.push(format!("    version: {ver}"));
        if lic.contains('\'') || lic.contains('"') {
            out.push(format!("    license: {}", py_repr(lic)));
        } else {
            out.push(format!("    license: {lic}"));
        }
        out.push(format!("    ships: {ships}"));
        if !why.is_empty() {
            out.push(format!("    host_only_because: {why}"));
        }
    }
    let shipping = rows.iter().filter(|r| r.3).count();
    Ok((out.join("\n") + "\n", rows.len(), shipping))
}

const USAGE: &str = "usage: vendored [-h] [--emit] [--write-stamps] [--declared] [--write-crates]\n                [--grants] [--suspects] [--licences] [--notices [PATH]]\n                [--repo REPO]";

#[derive(Default, Debug)]
struct Args {
    emit: bool,
    write_stamps: bool,
    declared: bool,
    write_crates: bool,
    grants: bool,
    suspects: bool,
    licences: bool,
    notices: Option<String>,
    repo: Option<PathBuf>,
}

/// argparse, including its unique-prefix abbreviations and `--notices [PATH]`.
fn parse(args: &[String]) -> Result<Option<Args>, String> {
    const LONG: [&str; 10] = [
        "--emit",
        "--write-stamps",
        "--declared",
        "--write-crates",
        "--grants",
        "--suspects",
        "--licences",
        "--notices",
        "--repo",
        "--help",
    ];
    let mut a = Args::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        i += 1;
        if arg == "-h" {
            return Ok(None);
        }
        let (flag, value) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_owned())),
            _ => (arg.as_str(), None),
        };
        if !flag.starts_with("--") || flag.len() < 3 {
            return Err(format!("unrecognized arguments: {arg}"));
        }
        let hits: Vec<&str> = if LONG.contains(&flag) {
            vec![flag]
        } else {
            LONG.into_iter().filter(|o| o.starts_with(flag)).collect()
        };
        let opt = match hits.as_slice() {
            [one] => *one,
            [] => return Err(format!("unrecognized arguments: {arg}")),
            many => {
                return Err(format!("ambiguous option: {flag} could match {}", many.join(", ")));
            }
        };
        let flagged = |b: &mut bool| -> Result<(), String> {
            if value.is_some() {
                return Err(format!("argument {}: ignored explicit argument '{}'", opt, value.as_deref().unwrap_or("")));
            }
            *b = true;
            Ok(())
        };
        match opt {
            "--help" => return Ok(None),
            "--emit" => flagged(&mut a.emit)?,
            "--write-stamps" => flagged(&mut a.write_stamps)?,
            "--declared" => flagged(&mut a.declared)?,
            "--write-crates" => flagged(&mut a.write_crates)?,
            "--grants" => flagged(&mut a.grants)?,
            "--suspects" => flagged(&mut a.suspects)?,
            "--licences" => flagged(&mut a.licences)?,
            "--notices" => {
                a.notices = Some(match value {
                    Some(v) => v,
                    None if i < args.len() && !args[i].starts_with('-') => {
                        i += 1;
                        args[i - 1].clone()
                    }
                    None => "-".into(),
                })
            }
            "--repo" => {
                let v = match value {
                    Some(v) => v,
                    None if i < args.len() && !args[i].starts_with('-') => {
                        i += 1;
                        args[i - 1].clone()
                    }
                    None => return Err("argument --repo: expected one argument".into()),
                };
                a.repo = Some(PathBuf::from(v));
            }
            _ => unreachable!(),
        }
    }
    Ok(Some(a))
}

/// `tools/codegen vendored [--emit|--notices [PATH]|--write-crates|--write-stamps|--licences|
/// --grants|--declared|--suspects] [--repo DIR]`; `default_repo` is this checkout.
pub fn cli(default_repo: &Path, args: &[String]) -> Result<u8, String> {
    let usage = |msg: &str| {
        eprintln!("{USAGE}\nvendored: error: {msg}");
        Ok(2)
    };
    let a = match parse(args) {
        Ok(Some(a)) => a,
        Ok(None) => {
            println!("{USAGE}\n\nThe vendor registry's writers and reports (vibeos_codegen::vendored_cli).");
            return Ok(0);
        }
        Err(e) => return usage(&e),
    };
    let repo = a.repo.clone().unwrap_or_else(|| default_repo.to_path_buf());
    let fail = |e: String| {
        eprintln!("[vendored] REGISTRY ERROR: {e}");
        Ok(2)
    };
    let yaml_path = repo.join("vendor.yaml");
    if !yaml_path.is_file() {
        return fail(format!("vendor.yaml not found at {}", yaml_path.display()));
    }
    let text = std::fs::read_to_string(&yaml_path).map_err(|e| format!("{}: {e}", yaml_path.display()))?;
    let mut raw = crate::yaml::parse(&text)?;
    if raw.is_null() || raw == Value::Bool(false) || raw == Value::from(0) || raw.as_str() == Some("") {
        raw = Value::Object(Default::default()); // `yaml.safe_load(..) or {}`
    }
    let reg = match Registry::parse(&raw) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let snapshot = || audit::inventory(&repo, &raw, &|p| read_text(&repo.join(p)).map_err(|e| format!("{p}: {e}")));
    let crates = |s: &AuditSnapshot| -> Result<Value, String> {
        s.file(CRATES_PATH).map(crate::yaml::parse).transpose().map(|v| v.unwrap_or(Value::Null))
    };

    if let Some(dest) = &a.notices {
        // A registry that cannot name a grant cannot produce honest notices, so this
        // refuses rather than emitting a document with a hole in it.
        let s = snapshot()?;
        let crates = crates(&s)?;
        let blocking: Vec<String> = audit::audit(&raw, &crates, &s)?
            .into_iter()
            .filter(|p| p.contains("--notices to quote"))
            .collect();
        if !blocking.is_empty() {
            eprintln!("[vendored] cannot generate notices:");
            for b in blocking {
                eprintln!("  - {b}");
            }
            return Ok(1);
        }
        let text = audit::notices(&reg, &s, &crates)?;
        if dest == "-" {
            println!("{text}");
        } else {
            std::fs::write(dest, &text).map_err(|e| format!("{dest}: {e}"))?;
            println!("  wrote {dest} ({} lines, {} components)", splitlines(&text).len(), reg.trees.len());
        }
        return Ok(0);
    }
    if a.emit {
        emit(&reg, &raw, &snapshot()?, &repo);
        return Ok(0);
    }
    if a.write_crates {
        let path = repo.join(CRATES_PATH);
        let (text, n, shipping) = crates_snapshot(&repo)?;
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("  wrote {} ({n} crates, {shipping} of them shipping)", path.display());
        return Ok(0);
    }
    if a.write_stamps {
        for p in write_stamps(&reg, &repo)? {
            if p.starts_with("removed ") {
                println!("  {p}");
            } else {
                println!("  wrote {p}");
            }
        }
        return Ok(0);
    }
    if a.licences {
        let drift = audit::license_drift(&reg, &snapshot()?);
        if drift.is_empty() {
            println!("every declared licence in every vendored tree is accounted for");
            return Ok(0);
        }
        println!("{} tree(s) declare a licence their registry entry does not record:\n", drift.len());
        for (path, recorded, un) in drift {
            let listed: Vec<String> = un.iter().map(|(l, n)| format!("{l} x{n}")).collect();
            println!("  {path}\n      recorded: {recorded}\n      in-tree:  {}", listed.join(", "));
        }
        println!(
            "\nRecord each in `license_extra:` with a reason, or move the files out if they\nare ours. `--check` fails until then."
        );
        return Ok(1);
    }
    if a.grants {
        let (no_grant, dangling) = audit::grant_gaps_ordered(&reg, &snapshot()?);
        if no_grant.is_empty() && dangling.is_empty() {
            println!("no grant gaps — every claimed body says what you may do with it");
            return Ok(0);
        }
        if !dangling.is_empty() {
            println!("{} DANGLING licence pointer(s) — the text is not shipped:\n", dangling.len());
            let mut d = dangling;
            d.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n)); // stable: Python's sorted(-count)
            for (name, (count, example)) in d {
                println!("  {count:>4} refs -> {name:<24} e.g. {example}");
            }
            println!();
        }
        if !no_grant.is_empty() {
            println!("{} dir(s) claiming copyright with NO grant anywhere:\n", no_grant.len());
            let w = no_grant.iter().map(|(d, _, _)| d.chars().count()).max().unwrap_or(0);
            for (d, n, ex) in &no_grant {
                println!("  {d:<w$}  {n:>4} files  e.g. {ex}");
            }
        }
        println!(
            "\nA disclaimer is not a grant and a pointer is not a licence. Each of these\nis either owed a licence text in the tree, a corrected reference, or a\nvendor.yaml entry recording what the terms actually are."
        );
        return Ok(1);
    }
    if a.declared {
        let rows = audit::declared_licences(&reg, &snapshot()?);
        if rows.is_empty() {
            println!("no file declares a non-FLOSS licence outside the registry");
            return Ok(0);
        }
        println!("{} non-FLOSS licence declaration(s):\n", rows.len());
        for (value, example, n) in &rows {
            println!("  {n:4} file(s)  `{value}`\n           e.g. {example}");
        }
        println!(
            "\nA ReactOS `LICENSE:` header is the code naming its own terms. Delete it,\ncorrect it, or record it in vendor.yaml. `--check` fails until then."
        );
        return Ok(1);
    }
    if a.suspects {
        let found = audit::suspects(&reg, &snapshot()?);
        if found.is_empty() {
            println!("no unclassified foreign-copyright directories — every one is decided");
            return Ok(0);
        }
        println!("{} UNCLASSIFIED dir(s) with >=5 foreign-copyright files:\n", found.len());
        let w = found.iter().map(|(d, _)| d.chars().count()).max().unwrap_or(0);
        for (d, n) in &found {
            println!("  {d:<w$}  {n:>4} files");
        }
        println!(
            "\nThese are QUESTIONS, and `--check` now fails until each is answered. Each\nis either (a) a vendored tree owed a `trees:` entry, or (b) foreign-derived\ncode that IS a translation target and belongs in `ours:`, staying in the\ndenominator. Decide per tree; do not bulk-add, and do not decide by grep."
        );
        return Ok(1);
    }
    usage("registry audit moved to ./vibeos-cli check (Rust rule: vendored_registry)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitlines_is_pythons() {
        assert_eq!(splitlines("a\nb\r\nc\rd\x0ce\u{2028}f\n"), ["a", "b", "c", "d", "e", "f"]);
        assert_eq!(splitlines(""), Vec::<&str>::new());
        assert_eq!(splitlines("x\n\n"), ["x", ""]);
    }

    #[test]
    fn suffix_is_path_suffix() {
        assert_eq!(suffix("a.C"), ".c");
        assert_eq!(suffix(".c"), "");
        assert_eq!(suffix("x."), "");
        assert_eq!(suffix("a.tar.H"), ".h");
    }

    #[test]
    fn newlines_count_universal_newlines() {
        let p = std::env::temp_dir().join(format!("vendored-newlines-{}.c", std::process::id()));
        std::fs::write(&p, b"a\r\nb\rc\nd").unwrap();
        let n = newlines(&p);
        std::fs::remove_file(&p).unwrap();
        assert_eq!(n, Some(3));
    }

    #[test]
    fn notices_takes_an_optional_path_and_flags_abbreviate() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let a = parse(&s(&["--notices"])).unwrap().unwrap();
        assert_eq!(a.notices.as_deref(), Some("-"));
        let a = parse(&s(&["--not", "out.md", "--rep", "/r"])).unwrap().unwrap();
        assert_eq!(a.notices.as_deref(), Some("out.md"));
        assert_eq!(a.repo.as_deref(), Some(Path::new("/r")));
        assert!(parse(&s(&["--write"])).unwrap_err().contains("ambiguous"));
        assert!(parse(&s(&["--emit", "x"])).unwrap_err().contains("unrecognized"));
    }
}
