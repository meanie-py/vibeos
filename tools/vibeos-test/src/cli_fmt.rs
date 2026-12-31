//! `vibeos-cli fmt`: rustfmt exactly the changed .rs files, nothing else.
//!
//! `cargo fmt -- <file>` ignores the path and formats the whole package (it reformatted 51
//! files of one crate on 2026-12-11), and `rustfmt <file>` formats every out-of-line `mod`
//! child too (`skip_children` is nightly-only). So each file goes through rustfmt's stdin with
//! its directory as cwd: exactly that file's text is formatted, and a `rustfmt.toml` above it
//! is still found. The edition comes from the file's own crate (Cargo.toml `edition`, or
//! `edition.workspace = true` resolved to `[workspace.package]`), never a hardcoded one.
//!
//! "Changed" is against the merge base with origin/master, so what a lane has committed counts;
//! generated files (their header says so) are never formatted. One rustfmt runs at a time, in
//! `MEMORY`. Hand-rolled `rustfmt --check <crate>/src/lib.rs` loops followed the modules into
//! the generated types files, 17.9G for one crate, and starved the host (2026-12-23).
//!
//! `--parse` answers another question, after a scripted edit: does every .rs file still parse?
//! It prints only the errors, and over the whole tree it runs under the host broker.
//!
//! Only the formatter's hunks that touch lines this change edited are applied:
//! many files are not rustfmt-clean on master, so formatting a whole changed file turned a
//! 3-line edit of cli_front.rs into +136 (`--file-lines` is nightly-only). `--whole-file`
//! formats everything in the selected files.
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::ops::Range;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};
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

/// What a change is measured from: the merge base with origin/master. HEAD without one, or in
/// the middle of a merge, whose other side is not this lane's change.
fn change_base(repo: &Path) -> String {
    let git = |args: &[&str]| {
        git_names(repo, args)
            .ok()
            .and_then(|l| l.into_iter().next())
    };
    if git(&["rev-parse", "--verify", "--quiet", "MERGE_HEAD"]).is_some() {
        return "HEAD".into();
    }
    git(&["merge-base", "HEAD", "origin/master"]).unwrap_or_else(|| "HEAD".into())
}

/// A generator owns this file: rustfmt's opinion of it is noise, and megabytes of it.
fn generated(text: &str) -> bool {
    let end = text.char_indices().nth(2048).map_or(text.len(), |(i, _)| i);
    let head = text[..end].to_ascii_lowercase();
    [
        "@generated",
        "automatically generated by rust-bindgen",
        "do not edit by hand",
    ]
    .iter()
    .any(|m| head.contains(m))
}

/// The files to format: the given paths, or the changed ones (+ untracked).
fn selected(repo: &Path, args: &Value, base: &str) -> Result<Vec<PathBuf>> {
    let given: Vec<String> = args["paths"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p.as_str().map(str::to_owned))
        .collect();
    let mut names = Vec::new();
    if given.is_empty() {
        // Staged and unstaged alike: the working tree against the base.
        names.extend(git_names(
            repo,
            &["diff", "--name-only", "--diff-filter=ACMR", base],
        )?);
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

/// Address space for one rustfmt: a 3 MB source on stdin takes 107 MB.
const MEMORY: u64 = 4 << 30;

fn run_rustfmt(
    repo: &Path,
    file: &Path,
    edition: &str,
    config: &[&str],
    source: &[u8],
) -> Result<Output> {
    let mut command = Command::new("rustfmt");
    command.args(config);
    // SAFETY: setrlimit is async-signal-safe and touches only the child.
    unsafe {
        command.pre_exec(|| {
            let limit = libc::rlimit {
                rlim_cur: MEMORY,
                rlim_max: MEMORY,
            };
            match libc::setrlimit(libc::RLIMIT_AS, &limit) {
                0 => Ok(()),
                _ => Err(std::io::Error::last_os_error()),
            }
        });
    }
    let mut child = command
        // The worktree's pinned toolchain: rustup reads rust-toolchain.toml from the cwd up.
        .current_dir(file.parent().unwrap_or(repo))
        .args(["--edition", edition, "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("rustfmt: {e}")))?;
    // Written beside the read: rustfmt may answer before it has read everything.
    let mut stdin = child.stdin.take().unwrap();
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(source));
        let out = child.wait_with_output()?;
        match writer.join().expect("writer") {
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e.into()),
            _ => Ok(out),
        }
    })
}

fn rustfmt(repo: &Path, file: &Path, edition: &str, source: &[u8]) -> Result<Vec<u8>> {
    let out = run_rustfmt(repo, file, edition, &[], source)?;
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

/// Lines of the text, the lines the formatter makes of them, and whether to take those.
type Unit = (Range<usize>, Range<usize>, bool);

/// The units that drop or add a bracket, each with the one that does so with its partner. rustfmt
/// makes `f(x, || {` / `'done: {` to `f(x, || 'done: {` and drops the `}` many lines below: only
/// the first half of that no longer parses (services' database.rs, 2026-12-27).
fn bracket_pairs(units: &[Unit], old: &[String], new: &[String]) -> Vec<Vec<usize>> {
    let mut pairs = Vec::new();
    for (open, close) in [('(', ')'), ('[', ']'), ('{', '}')] {
        let depth = |lines: &[String]| -> i32 {
            lines.iter().flat_map(|l| l.chars()).map(|c| i32::from(c == open) - i32::from(c == close)).sum()
        };
        // One entry for each bracket whose partner has not come yet.
        let mut waiting: Vec<(usize, i32)> = Vec::new();
        for (n, (a, b, _)) in units.iter().enumerate() {
            let change = depth(&new[b.clone()]) - depth(&old[a.clone()]);
            for _ in 0..change.abs() {
                match waiting.last() {
                    Some((first, sign)) if *sign == -change.signum() => {
                        pairs.push(vec![*first, n]);
                        waiting.pop();
                    }
                    _ => waiting.push((n, change.signum())),
                }
            }
        }
    }
    pairs
}

/// `cur` with only those of `formatted`'s hunks that overlap (or, for a pure insertion, border)
/// a touched line; returns the text and (applied, skipped) hunk counts.
fn merge(cur: &str, formatted: &str, touched: &[bool], wide: bool) -> (String, usize, usize) {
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
    // Each unit is replaced or kept whole.
    let mut units: Vec<Unit> = Vec::new();
    for op in similar::capture_diff_slices(similar::Algorithm::Myers, &ka, &kb) {
        let (old, new) = (op.old_range(), op.new_range());
        // Equal keys (a whitespace-only rewrite, or none): each line was rewritten in place, so
        // decide per line. A reflow stays one unit.
        if op.tag() == similar::DiffTag::Equal {
            units.extend(old.zip(new).map(|(i, j)| (i..i + 1, j..j + 1, hit(i))));
            continue;
        }
        // A same-length replacement too, but only where the text up to the cut is the same: rustfmt
        // moves a trailing `||` to the next line, and half of that move made `(a) ||` / `|| (b)` /
        // `(c)`, which parses, as a closure (2026-12-26).
        if op.tag() == similar::DiffTag::Replace && old.len() == new.len() {
            let text = |k: &[String]| k.concat().replace(',', "");
            let mut from = 0;
            for n in 1..=old.len() {
                let (i, j) = (
                    old.start + from..old.start + n,
                    new.start + from..new.start + n,
                );
                if n == old.len() || text(&ka[i.clone()]) == text(&kb[j.clone()]) {
                    let take = i.clone().any(hit);
                    units.push((i, j, take));
                    from = n;
                }
            }
            continue;
        }
        let take = if old.is_empty() {
            hit(old.start.wrapping_sub(1)) || hit(old.start)
        } else {
            old.clone().any(hit)
        };
        units.push((old, new, take));
    }
    // rustfmt sorts imports, so a line may leave one unit and turn up in another. Taking only
    // the first loses the line (it ate a `use`, 2026-12-23), only the second doubles it: units
    // that trade a line go together. Not for lines of punctuation, which are everywhere, nor,
    // unless `wide`, for one that several units lose or gain, like `core::ptr::null_mut(),`: such
    // lines tied 52 untouched hunks of userenv's profile.rs to one edit.
    let mut gone: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut came: HashMap<&str, Vec<usize>> = HashMap::new();
    for (n, (old, new, _)) in units.iter().enumerate() {
        let (from, to) = (&ka[old.clone()], &kb[new.clone()]);
        for (lines, others, map) in [(from, to, &mut gone), (to, from, &mut came)] {
            for k in lines.iter().filter(|k| !others.contains(k)) {
                if k.contains(char::is_alphanumeric) {
                    map.entry(k.as_str()).or_default().push(n);
                }
            }
        }
    }
    let mut trades: Vec<Vec<usize>> = gone
        .iter()
        .filter_map(|(k, from)| {
            let to = came.get(k)?;
            (wide || (from.len() == 1 && to.len() == 1)).then(|| [&from[..], &to[..]].concat())
        })
        .collect();
    trades.extend(bracket_pairs(&units, &ka, &kb));
    let settle = |units: &mut Vec<Unit>| {
        let mut settled = false;
        while !settled {
            settled = true;
            for trade in &trades {
                let taken = trade.iter().filter(|n| units[**n].2).count();
                if taken > 0 && taken < trade.len() {
                    trade.iter().for_each(|n| units[*n].2 = true);
                    settled = false;
                }
            }
        }
    };
    settle(&mut units);
    // A long import that rustfmt sorts and wraps at once shares no whole line with its new form
    // (config-rust's ntapi.rs, 2026-12-26). The last resort goes by words: while one appears more or
    // less often than before, every unit that changes its count goes along.
    while wide {
        let mut text = String::new();
        for (old, new, take) in &units {
            text.extend(if *take { &b[new.clone()] } else { &a[old.clone()] }.iter().copied());
        }
        let Some(token) = changed_token(cur, &text) else { break };
        let mut more = false;
        for (old, new, take) in units.iter_mut().filter(|u| !u.2) {
            if occurrences(&a[old.clone()], &token) != occurrences(&b[new.clone()], &token) {
                (*take, more) = (true, true);
            }
        }
        if !more {
            break;
        }
        settle(&mut units);
    }
    let (mut out, mut applied, mut skipped) = (String::new(), 0, 0);
    for (old, new, take) in units {
        if a[old.clone()] == b[new.clone()] {
            out.extend(a[old].iter().copied());
        } else if take {
            applied += 1;
            out.extend(b[new].iter().copied());
        } else {
            skipped += 1;
            out.extend(a[old].iter().copied());
        }
    }
    (out, applied, skipped)
}

/// Why `file` does not parse, or None. A failed rustfmt is not that by itself: it also fails on
/// a line it could not format (`error[internal]`).
fn parse_error(repo: &Path, file: &Path) -> Result<Option<String>> {
    let source = std::fs::read(file)?;
    // A file outside any crate still parses as something: the tree's usual edition.
    let edition = edition_of(repo, file).unwrap_or_else(|_| "2021".into());
    // Unsorted: rustfmt 1.8.0 panics while it sorts some files' imports, long after it has
    // parsed them (11 of this tree's 12134 files, 2026-12-23).
    let unsorted = ["--config", "reorder_imports=false,reorder_modules=false"];
    let out = run_rustfmt(repo, file, &edition, &unsorted, &source)?;
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.starts_with("error") && !l.starts_with("error[internal]"));
    Ok(match first {
        Some(at) => Some(
            lines[at..]
                .iter()
                .take(4)
                .copied()
                .collect::<Vec<_>>()
                .join("\n    "),
        ),
        None if out.status.code().is_none() => Some(format!("rustfmt died: {}", out.status)),
        // Failed, said nothing we know: never call that a file that parses.
        None if !out.status.success() && !text.contains("error[internal]") => {
            Some(format!("rustfmt: {}: {}", out.status, text.trim()))
        }
        None => None,
    })
}

/// `test-infra fmt-parse [files]`: every tracked .rs file (or those), on as many threads as the
/// broker granted. Prints the errors and a count. In the whole tree only a file this change
/// touched fails the run: master holds three `.rs` files that are not Rust we build (two Shift-JIS
/// ones from upstream, a kept raw draft), and a check that always fails is one nobody reads.
pub fn parse_worker(repo: &Path, given: &[String]) -> Result<u8> {
    let repo = &std::fs::canonicalize(repo)?;
    let files: Vec<PathBuf> = if given.is_empty() {
        let mut names = git_names(repo, &["ls-files", "*.rs"])?;
        names.extend(git_names(
            repo,
            &["ls-files", "--others", "--exclude-standard", "*.rs"],
        )?);
        // Deleted in the working tree, but still in the index.
        names
            .iter()
            .map(|n| repo.join(n))
            .filter(|p| p.is_file())
            .collect()
    } else {
        given.iter().map(PathBuf::from).collect()
    };
    let old: HashSet<String> = if given.is_empty() {
        let mut old: HashSet<String> = git_names(repo, &["ls-files", "*.rs"])?
            .into_iter()
            .collect();
        for changed in git_names(repo, &["diff", "--name-only", &change_base(repo)])? {
            old.remove(&changed);
        }
        old
    } else {
        HashSet::new()
    };
    let width = std::env::var("VIBEOS_HOST_JOB_CPUS")
        .ok()
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, files.len().max(1));
    let (next, bad) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..width {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let why = match parse_error(repo, file) {
                        Ok(None) => continue,
                        Ok(Some(why)) => why,
                        Err(e) => e.message,
                    };
                    let rel = file
                        .strip_prefix(repo)
                        .unwrap_or(file)
                        .display()
                        .to_string();
                    bad.lock().unwrap().push((rel, why));
                }
            });
        }
    });
    let mut bad = bad.into_inner().unwrap();
    bad.sort();
    let mut ours = 0;
    for (rel, why) in &bad {
        let theirs = old.contains(rel);
        ours += usize::from(!theirs);
        println!(
            "{rel}{}: {why}",
            if theirs {
                " (not touched by this change)"
            } else {
                ""
            }
        );
    }
    println!(
        "fmt --parse: {} of {} .rs file(s) do not parse, {ours} of them touched by this change or named",
        bad.len(),
        files.len()
    );
    Ok(u8::from(ours > 0))
}

/// The whole tree is minutes of work, so it waits for its turn; a few named files do not.
fn parse(repo: &Path, files: &[PathBuf]) -> Result<u8> {
    let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    if !names.is_empty() {
        return parse_worker(repo, &names);
    }
    let broker = vibeos_build::cargo_orchestrate::ensure_host_jobs(repo)?;
    let status = Command::new(broker)
        .args(["--kind", "lint", "--cpus", "1-8", "--"])
        .arg(std::env::current_exe()?)
        .arg("--root")
        .arg(repo)
        .arg("fmt-parse")
        .current_dir(repo)
        .status()?;
    // Killed or refused is not "some files do not parse".
    Ok(status.code().map_or(2, |c| c.clamp(0, 255) as u8))
}

/// How often the word `token` stands in `lines`.
fn occurrences(lines: &[&str], token: &str) -> usize {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let whole = |l: &str, at: usize| {
        !word(token.chars().next()) || !(word(l[..at].chars().next_back()) || word(l[at + token.len()..].chars().next()))
    };
    lines.iter().map(|l| l.match_indices(token).filter(|(at, _)| whole(l, *at)).count()).sum()
}

/// A token `before` and `after` do not hold equally often, or None: the formatter moves code, it
/// drops and adds none. Left out is only what it does rewrite: whitespace, commas, semicolons
/// and brackets (`a::{b}` to `a::b`, a one-expression block), a leading `|` in a match arm, and
/// the `"C"` it writes into a bare `extern fn`.
///
/// It also shortens `use a::B as B`, and that is refused: name such a file's imports by hand
/// (one of 700 files sampled, 2026-12-23).
fn changed_token(before: &str, after: &str) -> Option<String> {
    let mut count: HashMap<String, i64> = HashMap::new();
    for (text, by) in [(before, 1), (after, -1)] {
        let mut rest = text;
        while let Some(c) = rest.chars().next() {
            let word = |c: char| c.is_alphanumeric() || c == '_';
            let end = if word(c) {
                rest.find(|c| !word(c)).unwrap_or(rest.len())
            } else {
                c.len_utf8()
            };
            if !c.is_whitespace() && !",;{}()".contains(c) {
                *count.entry(rest[..end].to_owned()).or_default() += by;
            }
            rest = &rest[end..];
        }
    }
    let of = |t: &str| count.get(t).copied().unwrap_or(0);
    let abi = -of("C");
    let mut changed: Vec<&String> = count
        .iter()
        .filter(|(token, n)| match token.as_str() {
            "C" => **n > 0,
            "\"" => **n != -2 * abi,
            "|" => **n < 0,
            _ => **n != 0,
        })
        .map(|(token, _)| token)
        .collect();
    // A word says more than a sign.
    changed.sort_by_key(|t| (!t.contains(char::is_alphanumeric), t.to_string()));
    changed.first().map(|t| t.to_string())
}

/// Is `text`, `cur` with a part of its formatting, still the same code? Counting tokens doesn't see
/// one that changed places. Either the code stands in the same order as before, or (where imports
/// were sorted) formatting the rest of it comes to what formatting `cur` came to.
fn same_code(cur: &str, text: &str, again: &str, formatted: &str) -> bool {
    let code = |t: &str| -> String {
        t.chars()
            .filter(|c| !c.is_whitespace() && *c != ',')
            .collect()
    };
    again == formatted || code(cur) == code(text)
}

/// What this file looked like at `base`; None when it was not there (every line is the change).
fn at_base(repo: &Path, file: &Path, base: &str) -> Option<String> {
    let rel = file.strip_prefix(repo).ok()?;
    let out = Command::new("git")
        .current_dir(repo)
        .arg("show")
        .arg(format!("{base}:{}", rel.display()))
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
    let base = change_base(repo);
    if args["parse"].as_bool() == Some(true) {
        let named = args["paths"].as_array().is_some_and(|p| !p.is_empty());
        let files = if named {
            selected(repo, args, &base)?
        } else {
            vec![]
        };
        if named && files.is_empty() {
            return Err(Error::new("fmt --parse: none of these is a .rs file"));
        }
        return parse(repo, &files);
    }
    let files = selected(repo, args, &base)?;
    if files.is_empty() {
        println!("fmt: no changed .rs files");
        return Ok(0);
    }
    let (mut touched_files, mut failed, mut skipped_generated) = (0, 0, 0);
    for file in &files {
        let rel = file.strip_prefix(repo).unwrap_or(file).display();
        let mut step = || -> Result<Option<String>> {
            let edition = edition_of(repo, file)?;
            let cur = std::fs::read_to_string(file)?;
            if generated(&cur) {
                skipped_generated += 1;
                return Ok(None);
            }
            let formatted =
                String::from_utf8_lossy(&rustfmt(repo, file, &edition, cur.as_bytes())?)
                    .into_owned();
            let (text, applied, skipped) = if whole {
                (formatted.clone(), usize::from(formatted != cur), 0)
            } else {
                let base = at_base(repo, file, &base);
                let touched = match &base {
                    Some(base) => touched_lines(base, &cur),
                    None => vec![true; cur.split_inclusive('\n').count()],
                };
                let narrow = merge(&cur, &formatted, &touched, false);
                if changed_token(&cur, &narrow.0).is_some() {
                    merge(&cur, &formatted, &touched, true)
                } else {
                    narrow
                }
            };
            if text == cur {
                return Ok(None);
            }
            // Fail loud on a merge that lost or doubled code, or no longer parses, rather than
            // write it.
            if let Some(token) = changed_token(&cur, &text) {
                return Err(Error::new(format!(
                    "not written: formatting would change how often `{token}` appears"
                )));
            }
            let again = rustfmt(repo, file, &edition, text.as_bytes())?;
            if !whole && !same_code(&cur, &text, &String::from_utf8_lossy(&again), &formatted) {
                return Err(Error::new(
                    "not written: formatting only this change would alter the code; format the \
                     place by hand, or the whole file with --whole-file",
                ));
            }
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
        "fmt: {} {touched_files} of {} selected .rs file(s){}{}",
        if check { "would format" } else { "formatted" },
        files.len(),
        if skipped_generated > 0 {
            format!("; {skipped_generated} generated, left alone")
        } else {
            String::new()
        },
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
    fn a_line_added_inside_a_condition_never_splits_it() {
        // ke/dpc.rs, 2026-12-26: `||` stands at the end of each line, rustfmt moves it to the
        // front of the next. Whichever line is the change, no line goes without its neighbours.
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("lib.rs");
        let lines = [
            "fn f() {\n",
            "    if ((*Dpc).Importance == HighImportance as u8) ||\n",
            "        ((*Dpc).Importance == MediumHighImportance as u8) ||\n",
            "        ((*DpcData).DpcQueueDepth >= (*Prcb).MaximumDpcQueueDepth as _)\n",
            "    {\n",
            "        g();\n",
            "    }\n",
            "}\n",
        ];
        let cur = lines.concat();
        let fmt = |s: &str| String::from_utf8(rustfmt(t.path(), &file, "2021", s.as_bytes()).unwrap()).unwrap();
        let formatted = fmt(&cur);
        assert!(formatted.contains("\n        || ((*Dpc)"), "{formatted}");
        for changed in 1..4 {
            let touched: Vec<bool> = (0..lines.len()).map(|n| n == changed).collect();
            for wide in [false, true] {
                let (text, ..) = merge(&cur, &formatted, &touched, wide);
                assert!(text == cur || text == formatted, "line {changed}: {text}");
            }
        }
    }

    #[test]
    fn a_sorted_and_wrapped_import_passes_the_check_before_writing() {
        // The merge's last resort moves an import; `same_code` must accept that with the real
        // rustfmt, and still see a moved operator in the same file.
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("lib.rs");
        let names = (0..9).rev().map(|i| format!("CONSTANT_NUMBER_{i}")).collect::<Vec<_>>().join(", ");
        let base = format!("use z::{{one, two}};\nuse m::x;\nuse b::{{{names}}};\n\nconst K: u8 = 1;\n\nfn  a(){{ let q = 1+2 ; }}\n");
        let cur = base.replace("{one, two}", "one");
        let fmt = |s: &str| String::from_utf8(rustfmt(t.path(), &file, "2021", s.as_bytes()).unwrap()).unwrap();
        let formatted = fmt(&cur);
        assert!(formatted.starts_with("use b::{\n"), "sorted and wrapped: {formatted}");
        let (text, ..) = merge(&cur, &formatted, &touched_lines(&base, &cur), true);
        assert_eq!(changed_token(&cur, &text), None, "{text}");
        assert!(text.starts_with("use b::{\n") && text.ends_with("fn  a(){ let q = 1+2 ; }\n"), "{text}");
        assert!(same_code(&cur, &text, &fmt(&text), &formatted), "{text}");
        let bad = text.replace("1+2 ;", "12+ ;");
        assert!(!same_code(&cur, &bad, &bad, &formatted));
    }

    #[test]
    fn an_import_that_moves_and_is_wrapped_goes_whole() {
        // The first line is the edit. rustfmt sorts `b` up and wraps it, so no line of it stays.
        let base = "use z::{one, two};\nuse m::x;\nuse b::{MASK, LONG_NAME, OTHER};\nfn  a(){}\n";
        let cur = "use z::one;\nuse m::x;\nuse b::{MASK, LONG_NAME, OTHER};\nfn  a(){}\n";
        let formatted = "use b::{\n    LONG_NAME, MASK, OTHER,\n};\nuse m::x;\nuse z::one;\nfn a() {}\n";
        let touched = touched_lines(base, cur);
        // Whatever the lines alone lead to, the last resort loses and doubles nothing.
        let (text, ..) = merge(cur, formatted, &touched, true);
        assert_eq!(changed_token(cur, &text), None, "{text}");
        assert!(text.ends_with("use z::one;\nfn  a(){}\n"), "the function is not part of it: {text}");
        assert_eq!(occurrences(&["MASK MASKS A_MASK MASK;\n"], "MASK"), 2);
        assert_eq!(occurrences(&["a |b| c\n"], "|"), 2);
    }

    #[test]
    fn only_the_formatter_hunks_inside_the_change_are_applied() {
        let base = "fn  a(){}\nfn b() {}\nfn  c(){}\n";
        // The change edits only line 2; lines 1 and 3 were badly formatted before it.
        let cur = "fn  a(){}\nfn   b2( ){}\nfn  c(){}\n";
        let formatted = "fn a() {}\nfn b2() {}\nfn c() {}\n";
        let touched = touched_lines(base, cur);
        assert_eq!(touched, vec![false, true, false]);
        let (text, applied, skipped) = merge(cur, formatted, &touched, false);
        assert_eq!(text, "fn  a(){}\nfn b2() {}\nfn  c(){}\n");
        assert_eq!((applied, skipped), (1, 2));
        // A reflow that joins changed lines is one hunk, taken whole.
        let cur = "fn  a(){}\nfn f(\n x: u8,\n) {}\n";
        let formatted = "fn a() {}\nfn f(x: u8) {}\n";
        let touched = touched_lines("fn  a(){}\n", cur);
        assert_eq!(
            merge(cur, formatted, &touched, false).0,
            "fn  a(){}\nfn f(x: u8) {}\n"
        );
    }

    #[test]
    fn a_lanes_committed_changes_count_and_masters_do_not() {
        let tmp = tempfile::tempdir().unwrap();
        let root = &std::fs::canonicalize(tmp.path()).unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(root)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        let w = |p: &str, s: &str| std::fs::write(root.join(p), s).unwrap();
        git(&["init", "-q", "-b", "master"]);
        w(
            "Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2021\"\n",
        );
        for f in ["old.rs", "mine.rs", "types.rs", "staged.rs", "edited.rs"] {
            w(f, "fn  a(){}\n");
        }
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        git(&["update-ref", "refs/remotes/origin/master", "HEAD"]);
        w("mine.rs", "fn  a(){}\nfn  b(){}\n");
        w("types.rs", "// @generated by a tool\nfn  b(){}\n");
        git(&["commit", "-qam", "lane"]);
        w("staged.rs", "fn  a(){}\nfn  c(){}\n");
        git(&["add", "."]);
        w("edited.rs", "fn  a(){}\nfn  d(){}\n");
        let base = change_base(root);
        let names = |v: Vec<PathBuf>| -> Vec<String> {
            v.iter()
                .map(|p| p.strip_prefix(root).unwrap().display().to_string())
                .collect()
        };
        let changed = names(selected(root, &serde_json::json!({}), &base).unwrap());
        assert_eq!(changed, ["edited.rs", "mine.rs", "staged.rs", "types.rs"]);
        assert!(generated(
            &std::fs::read_to_string(root.join("types.rs")).unwrap()
        ));
        assert_eq!(
            at_base(root, &root.join("mine.rs"), &base).unwrap(),
            "fn  a(){}\n"
        );
        // Without origin/master a change is what HEAD does not have.
        git(&["update-ref", "-d", "refs/remotes/origin/master"]);
        assert_eq!(change_base(root), "HEAD");
    }

    /// Needs the pinned rustfmt, as the command does.
    #[test]
    fn parse_reports_the_files_that_do_not_and_follows_no_module() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let w = |p: &str, s: &str| {
            std::fs::write(root.join(p), s).unwrap();
            root.join(p)
        };
        // Badly formatted, with a module whose file is broken: it parses all the same.
        let ugly = w("ugly.rs", "mod broken;\nfn  a( ){   }\n");
        let broken = w("broken.rs", "fn b( {\n");
        assert_eq!(parse_error(root, &ugly).unwrap(), None);
        let why = parse_error(root, &broken).unwrap().expect("does not parse");
        assert!(why.starts_with("error"), "{why}");
        let run = |files: &[&PathBuf]| {
            let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
            parse_worker(root, &names).unwrap()
        };
        assert_eq!((run(&[&ugly]), run(&[&ugly, &broken])), (0, 1));
    }

    #[test]
    fn a_line_that_many_hunks_share_does_not_tie_them_together() {
        // The change adds line 1; the calls below it lose their `x,` lines to a reflow, too.
        let cur = "new(x, y);\nold(\n    x,\n);\nkeep();\nolder(\n    x,\n);\n";
        let formatted = "new(\n    x,\n    y,\n);\nold(x);\nkeep();\nolder(x);\n";
        let mut touched = vec![false; 8];
        touched[0] = true;
        let (text, applied, _) = merge(cur, formatted, &touched, false);
        assert!(text.ends_with("keep();\nolder(\n    x,\n);\n"), "{text}");
        assert_eq!(applied, 1);
    }

    #[test]
    fn a_brace_the_formatter_drops_goes_with_its_partner() {
        let cur = "fn f() {\n    with(lock, || {\n        'done: {\n            a( 1 );\n        }\n    });\n}\nfn  g(){}\n";
        let formatted = "fn f() {\n    with(lock, || 'done: {\n        a(1);\n    });\n}\nfn g() {}\n";
        // The line that opens the call, or the brace that goes.
        for changed in [1, 4] {
            let touched: Vec<bool> = (0..8).map(|i| i == changed).collect();
            let (text, _, skipped) = merge(cur, formatted, &touched, false);
            assert_eq!(text.matches('{').count(), text.matches('}').count(), "{text}");
            assert!(text.contains("|| 'done: {") && text.contains("fn  g(){}"), "{text}");
            assert!(skipped > 0);
        }
        // Nested ones pair from the inside, and a line without one is not drawn in.
        let lines = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (old, new) = (lines(&["a{{", "b{{", "x", "}}", "}}"]), lines(&["a{", "b{", "y", "}", "}"]));
        let units: Vec<Unit> = (0..5).map(|i| (i..i + 1, i..i + 1, false)).collect();
        assert_eq!(bracket_pairs(&units, &old, &new), [[1, 3], [0, 4]]);
    }
    #[test]
    fn an_operator_that_changes_lines_is_not_split_from_its_neighbours() {
        let base = "fn f() {\n    if (a) ||\n        (c)\n    {\n    }\n    x( 1 );\n}\n";
        let cur = base.replace("(a) ||\n", "(a) ||\n        (b) ||\n");
        let formatted =
            "fn f() {\n    if (a)\n        || (b)\n        || (c)\n    {\n    }\n    x(1);\n}\n";
        let touched = touched_lines(base, &cur);
        assert_eq!(touched.iter().filter(|t| **t).count(), 1);
        let (text, applied, skipped) = merge(&cur, formatted, &touched, false);
        assert_eq!(text, formatted.replace("x(1)", "x( 1 )"));
        assert_eq!((applied, skipped), (1, 1));
        // Lines that only gained a comma are still decided one by one.
        let (cur, new) = ("f(\n a\n b\n)\n", "f(\n a,\n b,\n)\n");
        let text = merge(cur, new, &[false, true, false, false], false).0;
        assert_eq!(text, "f(\n a,\n b\n)\n");
        // The second line of defence: as many tokens as before, in another order.
        let (cur, bad) = ("if (a) ||\n(b) ||\n(c)\n", "if (a) ||\n|| (b)\n(c)\n");
        assert_eq!(changed_token(cur, bad), None);
        assert!(!same_code(cur, bad, "other", "formatted"));
        let good = "if (a)\n|| (b)\n|| (c)\n";
        assert!(same_code(cur, good, "other", "formatted"));
        assert!(same_code(
            "use b;\nuse a;\n",
            "use a;\nuse b;\n",
            "same",
            "same"
        ));
    }

    #[test]
    fn a_lost_or_doubled_token_is_seen_and_reformatting_is_not() {
        let cur = "use b;\nuse a::{c};\nextern fn  f(x:u8,){ match x {|_=>g()} }\nmod t;\n";
        let ok = "use a::c;\nuse b;\nextern \"C\" fn f(x: u8) {\n    match x {\n        _ => g(),\n    }\n}\nmod t;\n";
        assert_eq!(changed_token(cur, ok), None);
        for (from, to, token) in [
            ("use b;\n", "", "b"),
            ("use b;\n", "use b;\nuse b;\n", "b"),
            ("mod t;\n", "", "mod"),
            ("=> g()", "= > !g()", "!"),
            ("\"C\"", "\"C", "\""),
        ] {
            assert_eq!(
                changed_token(cur, &ok.replace(from, to)).as_deref(),
                Some(token)
            );
        }
    }

    /// What rustfmt sorts elsewhere is neither lost nor doubled, whichever end was edited.
    #[test]
    fn a_line_the_formatter_moves_is_moved_whole() {
        let base = "use b;\nuse c;\nuse d;\n\nfn  a(){}\n";
        let formatted = "use a;\nuse b;\nuse c;\nuse d;\n\nfn a() {}\n";
        // The new import is far from where it belongs; the lines around neither end changed.
        for cur in [
            "use b;\nuse c;\nuse d;\nuse a;\n\nfn  a(){}\n",
            "use b;\nuse a;\nuse c;\nuse d;\n\nfn  a(){}\n",
        ] {
            let (text, applied, _) = merge(cur, formatted, &touched_lines(base, cur), false);
            assert_eq!(text, "use a;\nuse b;\nuse c;\nuse d;\n\nfn  a(){}\n");
            assert!(applied >= 1);
        }
        // Edited nowhere near: a badly sorted block stays as it was.
        let cur = "use d;\nuse b;\n\nfn   x( ){}\n";
        let sorted = "use b;\nuse d;\n\nfn x() {}\n";
        let touched = touched_lines("use d;\nuse b;\n\n", cur);
        assert_eq!(
            merge(cur, sorted, &touched, false).0,
            "use d;\nuse b;\n\nfn x() {}\n"
        );
        // Every edited subset of a sorted block keeps each line exactly once.
        let cur = "use e;\nuse a;\nuse d;\nuse b;\nuse c;\n";
        for bits in 0..32u32 {
            let touched: Vec<bool> = (0..5).map(|i| bits >> i & 1 == 1).collect();
            let text = merge(
                cur,
                "use a;\nuse b;\nuse c;\nuse d;\nuse e;\n",
                &touched,
                false,
            )
            .0;
            let mut lines: Vec<&str> = text.lines().collect();
            lines.sort();
            assert_eq!(
                lines,
                ["use a;", "use b;", "use c;", "use d;", "use e;"],
                "{bits:05b}"
            );
        }
    }

    #[test]
    fn the_whole_tree_fails_only_for_what_this_change_broke() {
        let tmp = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
            let mut c = Command::new("git");
            assert!(c
                .current_dir(tmp.path())
                .args(id)
                .args(args)
                .output()
                .unwrap()
                .status
                .success());
        };
        let put = |name: &str, text: &[u8]| std::fs::write(tmp.path().join(name), text).unwrap();
        git(&["init", "-q"]);
        put("draft.rs", b"fn a() { x.type; }\n");
        put("sjis.rs", b"// \x83\x65\n");
        put("good.rs", b"fn a() {}\n");
        git(&["add", "."]);
        git(&["commit", "-qm", "old"]);
        assert_eq!(parse_worker(tmp.path(), &[]).unwrap(), 0);
        // Named, a file is judged whoever wrote it.
        let named = tmp.path().join("draft.rs").display().to_string();
        assert_eq!(parse_worker(tmp.path(), &[named]).unwrap(), 1);
        put("good.rs", b"fn a() {\n");
        assert_eq!(parse_worker(tmp.path(), &[]).unwrap(), 1);
        put("good.rs", b"fn a() {}\n");
        put("new.rs", b"fn (\n");
        assert_eq!(parse_worker(tmp.path(), &[]).unwrap(), 1);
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
