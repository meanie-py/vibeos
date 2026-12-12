//! `vibeos-cli fmt`: rustfmt exactly the changed .rs files, nothing else.
//!
//! `cargo fmt -- <file>` ignores the path and formats the whole package (it reformatted 51
//! files of one crate on 2026-12-11), and `rustfmt <file>` formats every out-of-line `mod`
//! child too (`skip_children` is nightly-only). So each file goes through rustfmt's stdin with
//! its directory as cwd: exactly that file's text is formatted, and a `rustfmt.toml` above it
//! is still found. The edition comes from the file's own crate (Cargo.toml `edition`, or
//! `edition.workspace = true` resolved to `[workspace.package]`), never a hardcoded one.
//!
//! Only the formatter's hunks that touch lines this change edited (vs HEAD) are applied:
//! many files are not rustfmt-clean on master, so formatting a whole changed file turned a
//! 3-line edit of cli_front.rs into +136 (`--file-lines` is nightly-only). `--whole-file`
//! formats everything in the selected files.
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use vibeos_build::{build_policy::Environment, Error, Result};

fn git_names(repo: &Path, args: &[&str]) -> Result<Vec<String>> {
    let out = Command::new("git").current_dir(repo).args(args).output()?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect())
}

/// The value of `key = "..."` in `section` of a Cargo.toml, or whether the key is
/// `key.workspace = true` / `key = { workspace = true }` there (`Err(())`).
fn toml_key(text: &str, section: &str, key: &str) -> Option<std::result::Result<String, ()>> {
    let mut current = String::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') {
            current = line
                .trim_matches(|c| c == '[' || c == ']')
                .trim()
                .to_owned();
            continue;
        }
        if current != section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if k == format!("{key}.workspace") && v == "true" {
            return Some(Err(()));
        }
        if k == key {
            if v.starts_with('{') && v.replace(' ', "").contains("workspace=true") {
                return Some(Err(()));
            }
            return Some(Ok(v.trim_matches('"').to_owned()));
        }
    }
    None
}

/// The edition of the crate that owns `file`: the nearest Cargo.toml with a `[package]`,
/// inheriting from the nearest `[workspace.package]` above it when it says so.
pub fn edition_of(repo: &Path, file: &Path) -> Result<String> {
    let mut dir = file.parent();
    while let Some(d) = dir.filter(|d| d.starts_with(repo)) {
        let manifest = d.join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            if text.lines().any(|l| l.trim() == "[package]") {
                return match toml_key(&text, "package", "edition") {
                    Some(Ok(e)) => Ok(e),
                    Some(Err(())) => workspace_edition(repo, d, &manifest),
                    // Cargo's default when a manifest names none.
                    None => Ok("2015".into()),
                };
            }
        }
        dir = d.parent();
    }
    Err(Error::new(format!(
        "{}: no Cargo.toml [package] above it in this worktree, so no edition to format with",
        file.display()
    )))
}

fn workspace_edition(repo: &Path, from: &Path, manifest: &Path) -> Result<String> {
    let mut dir = from.parent();
    while let Some(d) = dir.filter(|d| d.starts_with(repo)) {
        if let Ok(text) = std::fs::read_to_string(d.join("Cargo.toml")) {
            if let Some(Ok(e)) = toml_key(&text, "workspace.package", "edition") {
                return Ok(e);
            }
        }
        dir = d.parent();
    }
    Err(Error::new(format!(
        "{}: edition.workspace = true, but no [workspace.package] edition above it",
        manifest.display()
    )))
}

/// The files to format: the given paths, or the unstaged changes (+ staged, + untracked).
fn selected(repo: &Path, args: &Value) -> Result<Vec<PathBuf>> {
    let given: Vec<String> = args["paths"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p.as_str().map(str::to_owned))
        .collect();
    let mut names = Vec::new();
    if given.is_empty() {
        names.extend(git_names(
            repo,
            &["diff", "--name-only", "--diff-filter=ACMR"],
        )?);
        if args["staged"].as_bool() == Some(true) {
            names.extend(git_names(
                repo,
                &["diff", "--cached", "--name-only", "--diff-filter=ACMR"],
            )?);
        }
        if args["untracked"].as_bool() == Some(true) {
            names.extend(git_names(
                repo,
                &["ls-files", "--others", "--exclude-standard"],
            )?);
        }
    }
    let cwd = std::env::current_dir()?;
    let mut files = Vec::new();
    for (name, base) in given
        .iter()
        .map(|n| (n, cwd.as_path()))
        .chain(names.iter().map(|n| (n, repo)))
    {
        let path = base.join(name);
        let real = std::fs::canonicalize(&path)
            .map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
        if !real.starts_with(repo) {
            return Err(Error::new(format!(
                "{name}: outside this worktree ({}); fmt formats only its own tree",
                repo.display()
            )));
        }
        if real.extension().is_some_and(|e| e == "rs") && !files.contains(&real) {
            files.push(real);
        }
    }
    files.sort();
    Ok(files)
}

fn rustfmt(repo: &Path, file: &Path, edition: &str, source: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new("rustfmt")
        // The worktree's pinned toolchain: rustup reads rust-toolchain.toml from the cwd up.
        .current_dir(file.parent().unwrap_or(repo))
        .args(["--edition", edition, "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("rustfmt: {e}")))?;
    child.stdin.take().unwrap().write_all(source)?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "rustfmt refused {}: {}",
            file.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

/// The lines of `cur` (by index) that differ from `base`; a deletion marks its neighbours.
fn touched_lines(base: &str, cur: &str) -> Vec<bool> {
    let (a, b): (Vec<&str>, Vec<&str>) = (
        base.split_inclusive('\n').collect(),
        cur.split_inclusive('\n').collect(),
    );
    let mut touched = vec![false; b.len()];
    for op in similar::capture_diff_slices(similar::Algorithm::Myers, &a, &b) {
        let new = op.new_range();
        match op.tag() {
            similar::DiffTag::Equal => {}
            _ if new.is_empty() => {
                for i in [new.start.wrapping_sub(1), new.start] {
                    if let Some(t) = touched.get_mut(i) {
                        *t = true;
                    }
                }
            }
            _ => touched[new].iter_mut().for_each(|t| *t = true),
        }
    }
    touched
}

/// `cur` with only those of `formatted`'s hunks that overlap (or, for a pure insertion, border)
/// a touched line; returns the text and (applied, skipped) hunk counts.
fn merge(cur: &str, formatted: &str, touched: &[bool]) -> (String, usize, usize) {
    let (a, b): (Vec<&str>, Vec<&str>) = (
        cur.split_inclusive('\n').collect(),
        formatted.split_inclusive('\n').collect(),
    );
    let hit = |i: usize| touched.get(i).copied().unwrap_or(false);
    // Aligned on the lines with all whitespace removed: rustfmt's commonest rewrite is
    // spacing within a line, and such lines pair one-to-one and are decided one by one.
    // Myers on the raw lines joined `fn  a(){}` (untouched) to a neighbouring touched
    // reflow as one hunk.
    let key = |l: &&str| l.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (ka, kb): (Vec<String>, Vec<String>) =
        (a.iter().map(key).collect(), b.iter().map(key).collect());
    let (mut out, mut applied, mut skipped) = (String::new(), 0, 0);
    for op in similar::capture_diff_slices(similar::Algorithm::Myers, &ka, &kb) {
        let (old, new) = (op.old_range(), op.new_range());
        // Equal keys (a whitespace-only rewrite, or none) and same-length replacements:
        // each line was rewritten in place, so decide per line. A reflow stays one unit.
        let paired = op.tag() == similar::DiffTag::Equal
            || (op.tag() == similar::DiffTag::Replace && old.len() == new.len());
        if paired {
            for (i, j) in old.zip(new) {
                if a[i] == b[j] {
                    out.push_str(a[i]);
                    continue;
                }
                if hit(i) {
                    applied += 1;
                    out.push_str(b[j]);
                } else {
                    skipped += 1;
                    out.push_str(a[i]);
                }
            }
            continue;
        }
        let take = if old.is_empty() {
            hit(old.start.wrapping_sub(1)) || hit(old.start)
        } else {
            old.clone().any(hit)
        };
        if take {
            applied += 1;
            out.extend(b[new].iter().copied());
        } else {
            skipped += 1;
            out.extend(a[old].iter().copied());
        }
    }
    (out, applied, skipped)
}

/// What this file looked like at HEAD; None when untracked (every line is the change).
fn at_head(repo: &Path, file: &Path) -> Option<String> {
    let rel = file.strip_prefix(repo).ok()?;
    let out = Command::new("git")
        .current_dir(repo)
        .arg("show")
        .arg(format!("HEAD:{}", rel.display()))
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn fmt(repo: &Path, _env: &Environment, args: &Value) -> Result<u8> {
    let repo = &std::fs::canonicalize(repo)?;
    let check = args["check"].as_bool() == Some(true);
    let whole = args["whole_file"].as_bool() == Some(true);
    let files = selected(repo, args)?;
    if files.is_empty() {
        println!("fmt: no changed .rs files");
        return Ok(0);
    }
    let (mut touched_files, mut failed) = (0, 0);
    for file in &files {
        let rel = file.strip_prefix(repo).unwrap_or(file).display();
        let step = || -> Result<Option<String>> {
            let edition = edition_of(repo, file)?;
            let cur = std::fs::read_to_string(file)?;
            let formatted =
                String::from_utf8_lossy(&rustfmt(repo, file, &edition, cur.as_bytes())?)
                    .into_owned();
            let (text, applied, skipped) = if whole {
                (formatted.clone(), usize::from(formatted != cur), 0)
            } else {
                let base = at_head(repo, file);
                let touched = match &base {
                    Some(base) => touched_lines(base, &cur),
                    None => vec![true; cur.split_inclusive('\n').count()],
                };
                merge(&cur, &formatted, &touched)
            };
            if text == cur {
                return Ok(None);
            }
            // Fail loud on a merge that no longer parses, rather than write it.
            rustfmt(repo, file, &edition, text.as_bytes())?;
            if !check {
                std::fs::write(file, &text)?;
            }
            let left = if skipped > 0 {
                format!("; {skipped} left alone: outside this change")
            } else {
                String::new()
            };
            Ok(Some(format!(
                "(edition {edition}, {applied} hunk(s){left})"
            )))
        };
        match step() {
            Ok(None) => {}
            Ok(Some(what)) => {
                touched_files += 1;
                println!(
                    "{} {rel} {what}",
                    if check { "would format" } else { "formatted" }
                );
            }
            Err(e) => {
                failed += 1;
                println!("FAILED {rel}: {}", e.message);
            }
        }
    }
    println!(
        "fmt: {} {touched_files} of {} selected .rs file(s){}",
        if check { "would format" } else { "formatted" },
        files.len(),
        if failed > 0 {
            format!("; {failed} FAILED")
        } else {
            String::new()
        }
    );
    Ok(if failed > 0 {
        2
    } else if check && touched_files > 0 {
        1
    } else {
        0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_formatter_hunks_inside_the_change_are_applied() {
        let base = "fn  a(){}\nfn b() {}\nfn  c(){}\n";
        // The change edits only line 2; lines 1 and 3 were badly formatted before it.
        let cur = "fn  a(){}\nfn   b2( ){}\nfn  c(){}\n";
        let formatted = "fn a() {}\nfn b2() {}\nfn c() {}\n";
        let touched = touched_lines(base, cur);
        assert_eq!(touched, vec![false, true, false]);
        let (text, applied, skipped) = merge(cur, formatted, &touched);
        assert_eq!(text, "fn  a(){}\nfn b2() {}\nfn  c(){}\n");
        assert_eq!((applied, skipped), (1, 2));
        // A reflow that joins changed lines is one hunk, taken whole.
        let cur = "fn  a(){}\nfn f(\n x: u8,\n) {}\n";
        let formatted = "fn a() {}\nfn f(x: u8) {}\n";
        let touched = touched_lines("fn  a(){}\n", cur);
        assert_eq!(
            merge(cur, formatted, &touched).0,
            "fn  a(){}\nfn f(x: u8) {}\n"
        );
    }

    #[test]
    fn the_edition_is_the_crates_own_or_its_workspaces() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let w = |p: &str, s: &str| {
            let p = root.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        };
        w(
            "Cargo.toml",
            "[workspace]\nmembers=[\"a\",\"b\"]\n[workspace.package]\nedition = \"2018\"\n",
        );
        w(
            "a/Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2021\" # pinned\n",
        );
        w("a/src/deep/x.rs", "");
        w(
            "b/Cargo.toml",
            "[package]\nname = \"b\"\nedition.workspace = true\n",
        );
        w("b/src/y.rs", "");
        w(
            "c/Cargo.toml",
            "[package]\nname = \"c\"\n[dependencies]\nedition = \"x\"\n",
        );
        w("c/src/z.rs", "");
        w("loose.rs", "");
        assert_eq!(
            edition_of(root, &root.join("a/src/deep/x.rs")).unwrap(),
            "2021"
        );
        assert_eq!(edition_of(root, &root.join("b/src/y.rs")).unwrap(), "2018");
        assert_eq!(
            edition_of(root, &root.join("c/src/z.rs")).unwrap(),
            "2015",
            "cargo's default, not [dependencies]'s key"
        );
        assert!(
            edition_of(root, &root.join("loose.rs")).is_err(),
            "no crate, no guess"
        );
    }
}
