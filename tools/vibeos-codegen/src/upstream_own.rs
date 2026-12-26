//! `tools/codegen upstream own <dir>`: our own changes to a module's Rust, for a sync to keep.
//!
//! A sync of Rust replaces whole functions, and a fix of ours inside one goes with them: nothing
//! fails, the fix is just not there any more. Before a sync, list the commits. After it, `--base
//! <the commit before the sync>` names every line that a commit of ours had written and that the
//! file no longer holds anywhere. The commit that added the file is not one of them: what it wrote
//! is the translation, which the sync is there to replace. Comments don't count.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "core.quotePath=false"])
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(format!("git {} failed: {why}", args.join(" ")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The lines a `-U0` diff removes, as `git blame -L` ranges of the old file.
fn removed_ranges(diff: &str) -> Vec<String> {
    let hunks = diff.lines().filter_map(|l| l.strip_prefix("@@ -"));
    hunks
        .filter_map(|h| {
            let old = h.split(' ').next()?;
            let (at, n) = old.split_once(',').unwrap_or((old, "1"));
            (n != "0").then(|| format!("-L{at},+{n}"))
        })
        .collect()
}

/// `(commit, line number, text)` for each line of `git blame --line-porcelain`.
fn blamed(porcelain: &str) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    let mut at = (String::new(), 0);
    for l in porcelain.lines() {
        if let Some(text) = l.strip_prefix('\t') {
            out.push((at.0.clone(), at.1, text.to_owned()));
        } else if let [commit, _, line, ..] = l.split(' ').collect::<Vec<_>>()[..] {
            if commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()) {
                at = (commit.to_owned(), line.parse().unwrap_or(0));
            }
        }
    }
    out
}

/// The commits that changed `dir`'s `.rs` files up to `to`, newest first, without those that only
/// added files.
pub fn commits(root: &Path, dir: &str, since: Option<&str>, to: &str) -> Result<String, String> {
    let range = since.map_or(to.to_owned(), |s| format!("{s}..{to}"));
    let spec = format!(":(glob){}/**/*.rs", dir.trim_end_matches('/'));
    git(
        root,
        &[
            "log",
            "--no-merges",
            "--diff-filter=MRT",
            "--date=short",
            "--format=%h %cd %s",
            &range,
            "--",
            &spec,
        ],
    )
}

/// Lines of ours at `base` that today's files don't hold: file -> commit -> (line, text).
type Lost = BTreeMap<String, BTreeMap<String, Vec<(usize, String)>>>;

pub fn lost(root: &Path, dir: &str, since: Option<&str>, base: &str) -> Result<Lost, String> {
    let recent: Option<BTreeSet<String>> = match since {
        Some(s) => Some(
            git(root, &["rev-list", &format!("{s}..{base}")])?
                .lines()
                .map(String::from)
                .collect(),
        ),
        None => None,
    };
    let mut out = Lost::new();
    for f in git(
        root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            "--full-tree",
            base,
            "--",
            dir,
        ],
    )?
    .lines()
    {
        if !f.ends_with(".rs") {
            continue;
        }
        let ranges = removed_ranges(&git(
            root,
            &[
                "diff",
                "-U0",
                "--no-ext-diff",
                "--no-renames",
                base,
                "--",
                f,
            ],
        )?);
        if ranges.is_empty() {
            continue;
        }
        let now = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        let lines: BTreeSet<String> = now.lines().map(squeeze).collect();
        // A line may have been joined to another or split since.
        let now = squeeze(&now);
        // --follow for a file that moved; without it for one it takes for a copy of another.
        let mut added = git(
            root,
            &[
                "log",
                "--follow",
                "--diff-filter=A",
                "--format=%H",
                base,
                "--",
                f,
            ],
        )?;
        added += &git(
            root,
            &["log", "--diff-filter=A", "--format=%H", base, "--", f],
        )?;
        let mut args = vec!["blame", "--line-porcelain"];
        args.extend(ranges.iter().map(String::as_str));
        args.extend([base, "--", f]);
        for (commit, line, text) in blamed(&git(root, &args)?) {
            let bare = squeeze(&text);
            if bare.len() < 6
                || bare.starts_with("//")
                || added.contains(&commit)
                || recent.as_ref().is_some_and(|r| !r.contains(&commit))
                || lines.contains(&bare)
                || now.contains(&bare)
            {
                continue;
            }
            out.entry(f.to_owned())
                .or_default()
                .entry(commit)
                .or_default()
                .push((line, text));
        }
    }
    Ok(out)
}

pub fn run(root: &Path, dir: &str, since: Option<&str>, base: Option<&str>) -> Result<u8, String> {
    if !root.join(dir).is_dir() {
        return Err(format!(
            "{dir} is no directory here: name the module's Rust, sdk/lib/rust/<crate>/src"
        ));
    }
    let Some(base) = base else {
        let list = commits(root, dir, since, "HEAD")?;
        print!("{list}");
        println!(
            "{} commits. After the sync: the same command with --base {}",
            list.lines().count(),
            git(root, &["rev-parse", "--short", "HEAD"])?.trim()
        );
        return Ok(0);
    };
    let lost = lost(root, dir, since, base)?;
    let mut n = 0;
    for (f, by) in &lost {
        println!("{f}");
        for (commit, lines) in by {
            println!(
                "  {}",
                git(
                    root,
                    &["show", "-s", "--date=short", "--format=%h %cd %s", commit]
                )?
                .trim()
            );
            for (at, text) in lines {
                println!("    {at}: {}", text.trim());
            }
            n += lines.len();
        }
    }
    println!("{n} lines of our own commits at {base} are gone: put each fix back, or know why it isn't needed");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fix_the_sync_replaced_is_named_and_a_kept_one_is_not() {
        let dir = std::env::temp_dir().join(format!("upstream-own-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.as_path();
        let run = |args: &[&str]| git(root, args).unwrap().trim().to_owned();
        let commit = |text: &str, msg: &str| {
            std::fs::create_dir_all(root.join("m/src")).unwrap();
            std::fs::write(root.join("m/src/a.rs"), text).unwrap();
            run(&["add", "-A"]);
            run(&[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                msg,
            ]);
            run(&["rev-parse", "HEAD"])
        };
        run(&["init", "-q"]);
        let first = commit(
            "fn a() {\n    old_body();\n}\nfn b() {\n    other();\n}\n",
            "translate",
        );
        let fix = commit(
            "fn a() {\n    // why\n    check_stage();\n    old_body();\n}\nfn b() {\n    kept_fix();\n    other();\n}\n",
            "two fixes",
        );
        // Not committed: the check runs on the sync as it stands.
        std::fs::write(
            root.join("m/src/a.rs"),
            "fn b() {\n  kept_fix( );\n}\nfn a() {\n    new_body();\n}\n",
        )
        .unwrap();
        let got = lost(root, "m/src", None, &fix).unwrap();
        assert_eq!(
            got["m/src/a.rs"],
            BTreeMap::from([(fix.clone(), vec![(3, "    check_stage();".to_owned())])])
        );
        assert!(lost(root, "m/src", Some(&fix), &fix).unwrap().is_empty());
        let list = commits(root, "m/src", None, "HEAD").unwrap();
        assert!(
            list.contains("two fixes") && !list.contains("translate"),
            "{list}"
        );
        assert!(commits(root, "m/src", Some(&first), "HEAD")
            .unwrap()
            .contains("two fixes"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
