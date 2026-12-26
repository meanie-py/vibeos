//! A change to C that Rust has replaced, without one to that Rust.
//!
//! The C of a flipped file stays on disk and compiles to nothing. winmm's MMDRV_GetNumRescan was
//! written into such C on 2026-12-08, by a branch on which it was still live; another branch had
//! translated the text before it. The two merged without a conflict, and until 2026-12-25 the
//! volume keys were dead though the roadmap called them fixed.
//!
//! So this judges commits, not files: a branch's commits (merge base with origin/master..HEAD,
//! and what is not committed yet) that change code in a C file whose `.rs`
//! tools/cohab-registry.json or tools/rust-notices.tsv names (the second only for C that no CMake
//! line compiles: some of what it lists still ships or runs on the host too). Each such commit
//! needs one to the `.rs` that has it as an ancestor, or is it. For a `.rs` the
//! branch adds, the commits to its C count that its own commit does not have, wherever they came
//! from: that is how the two branches above look once they meet, in either order.
//!
//! Left out: upstream's own commits (tools/flipped_upstream_drift.py counts those), and changes
//! to comments and blank lines. Where the Rust needs nothing, a commit of the branch says why:
//! `C-only: <path of the C> <reason>`, among the lines at the end of its message.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use vibeos_codegen::rust_notices::load;

pub struct RetiredCEdit;

const MAINLINE: &str = "origin/master";
const REGISTRY: &str = "tools/cohab-registry.json";

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn is_ancestor(root: &Path, a: &str, b: &str) -> Result<bool, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["merge-base", "--is-ancestor", a, b])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "git merge-base: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// Does this diff (of one file, without context) change anything but comments and blank lines?
fn changes_code(diff: &str) -> bool {
    static COMMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*(?://|/\*|\*|\*/)|^\s*$").unwrap());
    diff.lines()
        .filter(|l| !l.starts_with("+++") && !l.starts_with("---"))
        .filter_map(|l| l.strip_prefix(['+', '-']))
        .any(|l| !COMMENT.is_match(l))
}

/// The commits of a `git log --format=@%H --name-status`, newest first.
fn commits(log: &str) -> Vec<(String, Vec<(char, String)>)> {
    let mut out: Vec<(String, Vec<(char, String)>)> = vec![];
    for line in log.lines() {
        if let Some(hash) = line.strip_prefix('@') {
            out.push((hash.to_owned(), vec![]));
        } else if let (Some((status, path)), Some(last)) = (line.split_once('\t'), out.last_mut()) {
            last.1
                .push((status.chars().next().unwrap_or('?'), path.to_owned()));
        }
    }
    out
}

/// Does a CMake line outside a comment compile this file? The oracles' `c_oracle.cmake` does not
/// count: what they build ships nowhere. A path behind another variable goes by its file name.
fn is_live(root: &Path, c: &str) -> Result<bool, String> {
    let (dir, name) = c.rsplit_once('/').unwrap_or(("", c));
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "grep",
            "-F",
            "-e",
            name,
            "--",
            "*CMakeLists.txt",
            "*.cmake",
            ":!*c_oracle.cmake",
        ])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !matches!(out.status.code(), Some(0 | 1)) {
        return Err(format!(
            "git grep: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .lines()
        .filter_map(|l| l.split_once(':'))
        .any(|(cmake, line)| {
            let at = cmake.rsplit_once('/').map_or("", |(d, _)| d);
            let code = line.split('#').next().unwrap_or_default();
            code.split(|ch: char| ch.is_whitespace() || "()\"".contains(ch))
                .any(|word| {
                    let Some(path) = word.strip_suffix(name) else {
                        return false;
                    };
                    match path.strip_prefix("${REACTOS_SOURCE_DIR}/") {
                        Some(path) => path.trim_end_matches('/') == dir,
                        None if path.starts_with("${CMAKE_CURRENT_SOURCE_DIR}/")
                            || !path.contains('$') =>
                        {
                            let rel = path.trim_start_matches("${CMAKE_CURRENT_SOURCE_DIR}/");
                            (path.is_empty() || path.ends_with('/'))
                                && [at, rel.trim_end_matches('/')]
                                    .iter()
                                    .filter(|p| !p.is_empty())
                                    .copied()
                                    .collect::<Vec<_>>()
                                    .join("/")
                                    == dir
                        }
                        None => path.ends_with('/'),
                    }
                })
        }))
}

/// Each translated C file's `.rs`, and the C that only rust-notices.tsv names.
#[derive(Default)]
struct Twins {
    rust_of: BTreeMap<String, Vec<String>>,
    unregistered: BTreeSet<String>,
    /// Retired C for which neither list names a `.rs` that exists.
    unmapped: BTreeSet<String>,
}

fn findings(root: &Path, mainline: &str, twins: &Twins) -> Result<Vec<String>, String> {
    let rust_of = &twins.rust_of;
    let base = git(root, &["merge-base", "HEAD", mainline])?
        .trim()
        .to_owned();
    let range = format!("{base}..HEAD");
    const LOG: [&str; 5] = [
        "log",
        "--no-merges",
        "--no-renames",
        "--name-status",
        "--format=@%H",
    ];
    let log = |range: &str| git(root, &[&LOG[..], &[range]].concat()).map(|t| commits(&t));
    let branch = log(&range)?;
    let mut c_of: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (c, rs) in rust_of {
        for r in rs {
            c_of.entry(r).or_default().push(c);
        }
    }

    // Commits per `.rs`, and those to check per C file.
    let mut ports: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut edits: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut added: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (hash, files) in &branch {
        for (status, path) in files {
            if rust_of.contains_key(path) && *status == 'M' {
                edits.entry(path.clone()).or_default().insert(hash.clone());
            }
            if let Some(cs) = c_of.get(path.as_str()) {
                ports.entry(path).or_default().insert(hash);
                if *status == 'A' {
                    added.entry(hash).or_default().extend(cs);
                }
            }
        }
    }
    for (port, cs) in &added {
        for (hash, files) in log(&format!("{port}..HEAD"))? {
            for (status, path) in files {
                if status == 'M' && cs.contains(path.as_str()) {
                    edits.entry(path).or_default().insert(hash.clone());
                }
            }
        }
    }
    let dirty: BTreeSet<String> = git(root, &["diff", "--name-only", "--no-renames", "HEAD"])?
        .lines()
        .map(str::to_owned)
        .collect();
    let dirty_c = dirty
        .iter()
        .filter(|p| rust_of.contains_key(*p) && root.join(p).is_file());
    if edits.is_empty() && dirty_c.clone().next().is_none() {
        return Ok(vec![]);
    }

    let excuses = git(
        root,
        &[
            "log",
            "--no-merges",
            "--format=%(trailers:key=C-only,valueonly)",
            &range,
        ],
    )?;
    let excused: BTreeSet<&str> = excuses
        .lines()
        .filter_map(|l| l.trim().split_once(char::is_whitespace))
        .filter(|(_, why)| !why.trim().is_empty())
        .map(|(c, _)| c)
        .collect();
    let upstream = git(
        root,
        &["rev-parse", "--verify", "--quiet", "upstream/master"],
    )
    .ok();
    let mut out = vec![];
    let mut report = |c: &str, what: &str| {
        out.push(format!(
            "{c}: {what} changes it, but Rust has replaced this C and nothing compiles it: make \
             the change in {} too. If the Rust needs nothing, end a commit message of this branch \
             with the line `C-only: {c} <reason>`",
            rust_of[c].join(", ")
        ));
    };
    for (c, hashes) in &edits {
        if excused.contains(c.as_str()) || rust_of[c].iter().any(|r| dirty.contains(r)) {
            continue;
        }
        'commits: for hash in hashes {
            for port in rust_of[c]
                .iter()
                .filter_map(|r| ports.get(r.as_str()))
                .flatten()
            {
                if hash == port || is_ancestor(root, hash, port)? {
                    continue 'commits;
                }
            }
            if let Some(u) = &upstream {
                if is_ancestor(root, hash, u.trim())? {
                    continue;
                }
            }
            let show = [
                "show",
                "-w",
                "--ignore-blank-lines",
                "--format=",
                "-U0",
                hash,
                "--",
                c,
            ];
            if changes_code(&git(root, &show)?)
                && !(twins.unregistered.contains(c) && is_live(root, c)?)
            {
                let name = git(root, &["show", "-s", "--format=%h (%s)", hash])?;
                report(c, name.trim());
            }
        }
    }
    for c in dirty_c {
        if excused.contains(c.as_str()) || rust_of[c].iter().any(|r| dirty.contains(r)) {
            continue;
        }
        let diff = ["diff", "-w", "--ignore-blank-lines", "-U0", "HEAD", "--", c];
        if changes_code(&git(root, &diff)?)
            && !(twins.unregistered.contains(c) && is_live(root, c)?)
        {
            report(c, "an uncommitted edit");
        }
    }
    Ok(out)
}

fn twins(root: &Path) -> Result<Twins, String> {
    let text =
        std::fs::read_to_string(root.join(REGISTRY)).map_err(|e| format!("{REGISTRY}: {e}"))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{REGISTRY}: {e}"))?;
    let rows = json
        .as_object()
        .ok_or("cohab-registry.json is not a mapping")?;
    let mut out = Twins::default();
    for (c, row) in rows {
        for rs in row["rust_files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| r.as_str())
        {
            // A table split over several files is `<name>/mod.rs` now.
            let split = format!("{}/mod.rs", rs.trim_end_matches(".rs"));
            let rs = if root.join(rs).is_file() || !root.join(&split).is_file() {
                rs
            } else {
                &split
            };
            out.rust_of
                .entry(c.clone())
                .or_default()
                .push(rs.to_owned());
        }
    }
    out.unmapped.extend(rows.keys().cloned());
    for row in load(root)?.rows {
        for c in row
            .sources
            .iter()
            .filter(|c| !c.contains(':') && !c.ends_with(".h"))
        {
            if !rows.contains_key(c) {
                out.unregistered.insert(c.clone());
            }
            let known = out.rust_of.entry(c.clone()).or_default();
            if !known.contains(&row.rs) {
                known.push(row.rs.clone());
            }
        }
    }
    let has_rust = |c: &String| {
        out.rust_of
            .get(c)
            .is_some_and(|rs| rs.iter().any(|r| root.join(r).is_file()))
    };
    let unmapped = out
        .unmapped
        .iter()
        .filter(|c| !has_rust(c))
        .cloned()
        .collect();
    out.unmapped = unmapped;
    Ok(out)
}

/// A line per file of `unmapped` that the branch changes: a note, for nothing says which Rust to
/// look at.
fn notes(root: &Path, mainline: &str, twins: &Twins) -> Result<Vec<String>, String> {
    let base = git(root, &["merge-base", "HEAD", mainline])?
        .trim()
        .to_owned();
    let touched = git(
        root,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            "--diff-filter=M",
            &base,
        ],
    )?;
    Ok(touched
        .lines()
        .filter(|c| twins.unmapped.contains(*c))
        .map(|c| {
            format!(
                "{c} changes, and no list says which Rust replaced it. If it has some, check that \
                 it has the change, and add the pair: `tools/codegen rust-notices --add <rs> {c}`"
            )
        })
        .collect())
}

impl Rule for RetiredCEdit {
    fn name(&self) -> &'static str {
        "scan_retired_c_edit"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let twins = twins(&c.root)?;
        for note in notes(&c.root, MAINLINE, &twins)? {
            eprintln!("note: scan_retired_c_edit: {note}");
        }
        findings(&c.root, MAINLINE, &twins)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: &str = "dll/m/a.c";
    const RS: &str = "sdk/lib/rust/m-rust/src/a.rs";

    struct Repo(vibeos_codegen::resources::TempDir);
    impl Repo {
        /// A mainline with live C, and the branch `work` checked out.
        fn new() -> Self {
            let r = Self(vibeos_codegen::resources::TempDir::new().unwrap());
            for a in [
                &["init", "-q", "-b", "main"][..],
                &["config", "user.name", "t"],
                &["config", "user.email", "t@t"],
                &["config", "commit.gpgsign", "false"],
                &["config", "core.hooksPath", "/dev/null"],
            ] {
                r.git(a);
            }
            r.commit("start", &[(C, "int f(void)\n{\n    return 1;\n}\n")]);
            r.git(&["checkout", "-q", "-b", "work"]);
            r
        }
        fn git(&self, a: &[&str]) -> String {
            super::git(self.0.path(), a).unwrap()
        }
        fn write(&self, path: &str, text: &str) {
            let p = self.0.path().join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        fn commit(&self, message: &str, files: &[(&str, &str)]) {
            for (p, t) in files {
                self.write(p, t);
            }
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        }
        fn found(&self) -> Vec<String> {
            let rust_of = BTreeMap::from([(C.to_owned(), vec![RS.to_owned()])]);
            findings(
                self.0.path(),
                "main",
                &Twins {
                    rust_of,
                    ..Twins::default()
                },
            )
            .unwrap()
        }
    }
    const FIXED: (&str, &str) = (C, "int f(void)\n{\n    return 2;\n}\n");

    #[test]
    fn a_fix_in_the_c_needs_one_in_the_rust() {
        let r = Repo::new();
        r.git(&["checkout", "-q", "main"]);
        r.commit("flip", &[(RS, "fn f() -> i32 { 1 }\n")]);
        r.git(&["checkout", "-q", "work"]);
        r.git(&["merge", "-q", "main"]);
        assert!(r.found().is_empty());
        r.write(FIXED.0, FIXED.1);
        assert!(
            r.found()[0].contains("an uncommitted edit"),
            "{:?}",
            r.found()
        );
        r.commit("fix f", &[]);
        assert!(r.found()[0].contains("(fix f)"), "{:?}", r.found());
        r.commit("port it", &[(RS, "fn f() -> i32 { 2 }\n")]);
        assert!(r.found().is_empty(), "{:?}", r.found());
    }

    #[test]
    fn two_branches_that_cross_are_found_in_either_order() {
        for fix_lands_first in [true, false] {
            let r = Repo::new();
            r.commit("fix f", &[FIXED]);
            r.git(&["checkout", "-q", "-b", "flip", "main"]);
            r.commit("translate and flip", &[(RS, "fn f() -> i32 { 1 }\n")]);
            let (first, second) = if fix_lands_first {
                ("work", "flip")
            } else {
                ("flip", "work")
            };
            r.git(&["checkout", "-q", "main"]);
            r.git(&["merge", "-q", first]);
            r.git(&["checkout", "-q", second]);
            r.git(&["merge", "-q", "-m", "merge", "main"]);
            assert_eq!(r.found().len(), 1, "{fix_lands_first}: {:?}", r.found());
        }
    }

    #[test]
    fn both_at_once_in_an_integrators_batch() {
        let r = Repo::new();
        r.commit("fix f", &[FIXED]);
        r.git(&["checkout", "-q", "-b", "flip", "main"]);
        r.commit("translate and flip", &[(RS, "fn f() -> i32 { 1 }\n")]);
        r.git(&["merge", "-q", "-m", "batch", "work"]);
        assert_eq!(r.found().len(), 1, "{:?}", r.found());
    }

    #[test]
    fn comments_and_a_stated_reason_pass() {
        let r = Repo::new();
        r.git(&["checkout", "-q", "main"]);
        r.commit("flip", &[(RS, "fn f() -> i32 { 2 }\n")]);
        r.git(&["checkout", "-q", "work"]);
        r.git(&["merge", "-q", "main"]);
        r.commit(
            "note",
            &[(C, "/* Ours. */\nint f(void)\n{\n    return 1;\n}\n")],
        );
        assert!(r.found().is_empty(), "{:?}", r.found());
        r.commit(
            "the C says 2 like its Rust\n\nC-only: dll/m/a.c\n",
            &[FIXED],
        );
        assert_eq!(r.found().len(), 1, "a reason is needed");
        r.commit(
            "why\n\nC-only: dll/m/a.c the Rust has it already\nCo-Authored-By: x <x@x>\n",
            &[],
        );
        assert!(r.found().is_empty(), "{:?}", r.found());
    }

    #[test]
    fn c_that_a_cmake_line_compiles_is_live() {
        let r = Repo::new();
        let live = |cmake: &str, text: &str| {
            r.commit("cmake", &[(cmake, text)]);
            let live = is_live(r.0.path(), C).unwrap();
            r.git(&["rm", "-q", cmake]);
            live
        };
        assert!(live(
            "dll/m/CMakeLists.txt",
            "add_library(m\n    a.c\n    b.c)\n"
        ));
        assert!(live("dll/CMakeLists.txt", "add_library(m m/a.c)\n"));
        assert!(live(
            "x/x.cmake",
            "list(APPEND S \"${REACTOS_SOURCE_DIR}/dll/m/a.c\")\n"
        ));
        assert!(live("x/x.cmake", "list(APPEND S ${M_DIR}/a.c)\n"));
        assert!(!live(
            "dll/m/CMakeLists.txt",
            "    # a.c  # replaced by Rust\n    aa.c data.c\n"
        ));
        assert!(!live("dll/n/CMakeLists.txt", "add_library(n a.c)\n"));
        assert!(!live("dll/m/c_oracle.cmake", "add_library(m_c a.c)\n"));
    }

    #[test]
    fn a_change_to_c_without_a_known_rust_is_a_note() {
        let r = Repo::new();
        let twins = Twins {
            unmapped: BTreeSet::from([C.to_owned()]),
            ..Twins::default()
        };
        r.git(&["checkout", "-q", "-b", "side"]);
        assert!(notes(r.0.path(), "main", &twins).unwrap().is_empty());
        r.commit("fix", &[(C, "int a(void) { return 9; }\n")]);
        assert_eq!(notes(r.0.path(), "main", &twins).unwrap().len(), 1);
        assert!(findings(r.0.path(), "main", &twins).unwrap().is_empty());
    }

    #[test]
    fn a_translation_with_its_flip_is_no_finding() {
        let r = Repo::new();
        r.commit("fix f first", &[FIXED]);
        r.commit("translate and flip", &[(RS, "fn f() -> i32 { 2 }\n")]);
        assert!(r.found().is_empty(), "{:?}", r.found());
    }
}
