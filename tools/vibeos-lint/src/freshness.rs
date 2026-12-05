//! When did the CONTENT of some tracked paths last change in this tree? The question every
//! artifact check must ask before judging a built file against the source it was built from.
//!
//! Not mtime: `git merge` and `git checkout` rewrite mtimes without changing a byte, so in the
//! integration tree every source looks "just modified" on every batch. Not plain `git log -1`
//! either: a merge brings commits dated before the merge, so the merged commit's own time is
//! not when the change reached this tree (batch 270: a 05:23 archive passed as fresh against
//! a 05:48 merge whose commit said 00:08, and the check reported a phantom missing export).
//! `--first-parent` answers with the commit on this tree's own line that changed the paths,
//! which for a merge is the merge itself. Dirty files have no commit, so their mtime is exact.
use std::path::Path;
use std::process::Command;

/// `(unix seconds, what)` of the last content change to `paths` (repo-relative) in `root`, or
/// None if git cannot answer or nothing under them was ever committed or modified.
pub fn content_changed_at(root: &Path, paths: &[String]) -> Option<(f64, String)> {
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .arg("--")
            .args(paths)
            .output()
            .ok()
            .filter(|o| o.status.success())
    };
    let committed = git(&["log", "-1", "--first-parent", "--format=%ct %h %ci"])?;
    let status = git(&["status", "--porcelain"])?;
    let head = String::from_utf8_lossy(&committed.stdout).trim().to_owned();
    let (secs, commit) = head.split_once(' ').unwrap_or((head.as_str(), ""));
    let mut best = secs.parse::<f64>().unwrap_or(0.0);
    let mut what = format!("commit {commit}, the last change to them on this tree");
    for line in String::from_utf8_lossy(&status.stdout).lines() {
        let rel = line.get(3..).unwrap_or("").trim().trim_matches('"');
        let t = std::fs::metadata(root.join(rel))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs_f64());
        if let Some(t) = t.filter(|t| *t > best) {
            best = t;
            what = format!("uncommitted {rel}");
        }
    }
    (best > 0.0).then_some((best, what))
}

/// What changed in `paths` after `artifact` was written, or None if it is current (or either
/// side cannot be read, in which case the caller judges as it always did).
pub fn newer_than(root: &Path, paths: &[String], artifact: &Path) -> Option<String> {
    let built = std::fs::metadata(artifact)
        .and_then(|m| m.modified())
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    let (when, what) = content_changed_at(root, paths)?;
    (when > built).then_some(what)
}
