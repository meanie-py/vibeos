//! `tools/test-infra batch`: the integrator's pre-check and batch assembly as a command,
//! so the steps cannot slip the way a remembered loop did (git's output sent to
//! /dev/null hid a rerere replay; a resolution that failed a test replayed silently).
//!
//! ```text
//! batch check <sha> [--queued <sha>]... [--supersedes <old>] [--deleted-rs <list>]
//! batch assemble <sha>... [--branch integration] [--deleted-rs <list>]
//! batch assemble --continue [--deleted-rs <list>]
//! ```
//!
//! A `.rs` that nothing uses may go (AGENTS.md), and the merge request names it with its
//! reason. `<list>` holds those, one `<path> <reason>` a line. Every deleted `.rs` is shown
//! either way; one without a reason fails the check.
//!
//! `check` is steps 1-4 of the integrator's pre-check: the object exists, a claimed
//! supersede really descends, the stat, the content check (`vibeos-lint --diff-check`,
//! so its patterns live in ONE place the lint binary owns), and `git merge-tree`
//! conflicts against origin/master and every queued tip.
//!
//! `assemble` resets the branch to origin/master and merges each tip in order. It STOPS
//! on a conflict or on ANY "using previous resolution" line from the shared rerere cache,
//! showing the hunks; after you resolve and commit, `--continue` resumes at the next tip.
//! When the last tip is in, it re-runs the content check on origin/master..HEAD, requires
//! a clean tree, and prints the stat. Every invocation writes a summary.json whose
//! `extra.batch` holds the tips, order, each merge's outcome and the findings.
use crate::cli_run::{Run, Stage};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use vibeos_build::{Error, Result};

fn git(repo: &Path, args: &[&str]) -> Result<(i32, String, String)> {
    let out = Command::new("git")
        .current_dir(repo)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Error::new(format!("git {}: {e}", args.join(" "))))?;
    Ok((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}
fn git_ok(repo: &Path, args: &[&str]) -> Result<String> {
    let (rc, out, err) = git(repo, args)?;
    if rc != 0 {
        return Err(Error::new(format!("git {}: {}", args.join(" "), err.trim())));
    }
    Ok(out)
}

/// git's own announcements that it replayed a recorded resolution.
pub fn rerere_lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| {
            (l.contains("Resolved '") || l.contains("Staged '"))
                && l.contains("using previous resolution")
        })
        .map(|l| l.trim().to_owned())
        .collect()
}

fn head_lines(text: &str, n: usize) -> Vec<String> {
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut out: Vec<String> = lines.iter().take(n).cloned().collect();
    if lines.len() > n {
        out.push(format!("… {} more lines", lines.len() - n));
    }
    out
}

/// The content check, by the vibeos-lint binary built from this checkout.
/// VIBEOS_LINT_BIN names a binary instead (a check from a tree whose own vibeos-lint
/// predates `--diff-check`, or a pinned copy).
/// The content check, with how its binary was obtained: provisioning REBUILDS vibeos-lint
/// when a merged tip changed its sources, which took 6 of 261's 7.4-minute --continue and
/// was invisible (every stage said 0.0 s). The gate's own check then reuses that build.
fn content_check(repo: &Path, range: &str, patch_tree: Option<&str>) -> Result<Value> {
    let started = std::time::Instant::now();
    let wall = std::time::SystemTime::now();
    let (runner, how) = lint_binary(repo)?;
    let provision = started.elapsed().as_secs_f64();
    let rebuilt = how == "provisioned"
        && fs::metadata(&runner).and_then(|m| m.modified()).is_ok_and(|t| t >= wall);
    let checked = std::time::Instant::now();
    let mut v = run_check(&runner, repo, range, patch_tree)?;
    v["_lint"] = json!({"binary": runner, "how": how, "rebuilt": rebuilt,
                        "provision_seconds": provision, "check_seconds": checked.elapsed().as_secs_f64()});
    Ok(v)
}
fn lint_binary(repo: &Path) -> Result<(String, &'static str)> {
    if let Some(bin) = std::env::var_os("VIBEOS_LINT_BIN") {
        return Ok((bin.to_string_lossy().into_owned(), "VIBEOS_LINT_BIN"));
    }
    // The same build, under the same key, as rustlints.ensure (cli_check::lint_binary).
    let runner = crate::cli_check::lint_binary(repo)
        .map_err(|e| Error::new(format!("vibeos-lint provisioning failed: {}", e.message)))?;
    Ok((runner.display().to_string(), "provisioned"))
}
fn run_check(runner: &str, repo: &Path, range: &str, patch_tree: Option<&str>) -> Result<Value> {
    let out = Command::new(runner)
        .arg("--root")
        .arg(repo)
        .args(["--diff-check", range])
        .args(patch_tree.map(|t| ["--patch-tree", t]).into_iter().flatten())
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Error::new(format!("{runner}: {e}")))?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "vibeos-lint --diff-check {range}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

/// Content-check findings as stages: anything that must not merge fails; what a human
/// should look at (from_raw_parts, vendored paths) warns.
/// Why the oversized-blob guard did NOT run, when it did not: a vibeos-lint binary older than
/// the check answers without the key, and that must not read as "checked, nothing found".
fn oversized_unchecked(c: &Value) -> Option<String> {
    (!c["oversized"].is_array()).then(|| {
        "NOT CHECKED: this vibeos-lint answered without `oversized` (a binary older than the \
         blob guard); rebuild it, or nothing here says the batch has no blob over the cap"
            .to_owned()
    })
}

/// The reasons in a `--deleted-rs` list, by path. Blank lines and `#` lines don't count.
fn reasons(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(char::is_whitespace))
        .map(|(path, why)| (path.to_owned(), why.trim().to_owned()))
        .collect()
}
fn read_reasons(list: Option<&str>) -> Result<BTreeMap<String, String>> {
    let Some(list) = list else { return Ok(BTreeMap::new()) };
    let text = fs::read_to_string(list).map_err(|e| Error::new(format!("--deleted-rs {list}: {e}")))?;
    Ok(reasons(&text))
}
/// The deleted `.rs` the merge request explains, each with its reason.
fn explained_deletions(c: &Value, reasons: &BTreeMap<String, String>) -> Vec<String> {
    strs(&c["deleted_rs"])
        .iter()
        .filter_map(|p| reasons.get(p).map(|why| format!("{p}: {why}")))
        .collect()
}
/// The `.rs` that moved, for the landing text: nothing to explain.
fn moved_rs(c: &Value) -> Vec<String> {
    c["moved_rs"].as_array().into_iter().flatten().map(|m| format!("{} -> {}", s(m, "from"), s(m, "to"))).collect()
}

/// Every blocking finding in a `vibeos-lint --diff-check` answer, one line each.
fn content_findings(c: &Value, reasons: &BTreeMap<String, String>) -> Vec<String> {
    let mut bad: Vec<String> = c["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| format!("{}:{}: [{}] {}", s(f, "file"), f["line"], s(f, "kind"), s(f, "text")))
        .collect();
    bad.extend(
        strs(&c["deleted_rs"])
            .into_iter()
            .filter(|p| !reasons.contains_key(p))
            .map(|p| format!("deleted .rs without a reason (the merge request names it, --deleted-rs lists it): {p}")),
    );
    bad.extend(strs(&c["stale_patches"]));
    // The pre-commit hook's size guard, re-applied here because a hook can be skipped silently.
    // A MISSING key is no finding here (fail-open), and that is safe only because the lint
    // binary is provisioned from this checkout and batch assemble REBUILDS it whenever a tip
    // changes its sources, so a binary without the key is stale, not a clean answer.
    // `content_stages` therefore says so out loud (`oversized_unchecked`), never silently.
    bad.extend(c["oversized"].as_array().into_iter().flatten().map(|f| match s(f, "kind") {
        "runaway_growth" => format!(
            "{}: grew {} -> {} bytes (>20x): a runaway edit?",
            s(f, "path"), f["old_bytes"], f["bytes"]
        ),
        _ => format!(
            "{}: blob {} is {} MB (limit {} MB; GitHub refuses 100 MB at push)",
            s(f, "path"),
            s(f, "blob").get(..12).unwrap_or(""),
            f["bytes"].as_u64().unwrap_or(0) / 1_048_576,
            f["limit_bytes"].as_u64().unwrap_or(0) / 1_048_576
        ),
    }));
    bad
}
fn content_stages(run: &mut Run, c: &Value, reasons: &BTreeMap<String, String>) {
    let lint = &c["_lint"];
    let provision = lint["provision_seconds"].as_f64().unwrap_or(0.0);
    let mut stage = Stage::new(
        "lint-binary",
        "ok",
        if lint["rebuilt"] == true {
            format!("REBUILT vibeos-lint ({provision:.0}s): a merged tip changed its sources; the gate's check reuses it")
        } else {
            format!("{} ({provision:.1}s)", lint["how"].as_str().unwrap_or("?"))
        },
    );
    stage.seconds = provision;
    run.add(stage);
    let bad = content_findings(c, reasons);
    let mut stage = if bad.is_empty() {
        Stage::new(
            "content",
            "ok",
            "no nightly, markers, mem bodies, unexplained deleted .rs, stale patches or oversized blobs",
        )
    } else {
        Stage::new("content", "fail", format!("{} finding(s)", bad.len())).salient(head_lines(&bad.join("\n"), 12))
    };
    stage.seconds = lint["check_seconds"].as_f64().unwrap_or(0.0);
    run.add(stage);
    let (explained, moved) = (explained_deletions(c, reasons), moved_rs(c));
    if !explained.is_empty() || !moved.is_empty() {
        let detail = format!("{} deleted .rs with a reason, {} moved", explained.len(), moved.len());
        run.add(Stage::new("deleted-rs", "ok", detail).salient([explained, moved].concat()));
    }
    let raw = c["from_raw_parts_added"].as_u64().unwrap_or(0);
    let vendored = strs(&c["vendored"]);
    if raw > 0 || !vendored.is_empty() {
        let mut lines = vec![format!("{raw} added from_raw_parts to inspect")];
        lines.extend(vendored.iter().take(8).map(|p| format!("vendored: {p}")));
        run.add(Stage::new("inspect", "warn", format!("{raw} from_raw_parts, {} vendored path(s)", vendored.len())).salient(lines));
    }
    if let Some(why) = oversized_unchecked(c) {
        run.add(Stage::new("oversized", "warn", why));
    }
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_owned)).collect()
}

/// The files `git merge-tree` reports conflicting between `a` and `b`.
fn merge_tree_conflicts(repo: &Path, a: &str, b: &str) -> Result<Vec<String>> {
    let (rc, out, err) = git(repo, &["merge-tree", "--write-tree", "--name-only", "--no-messages", a, b])?;
    match rc {
        0 => Ok(vec![]),
        // Exit 1: conflicts. The first line is the tree id; the rest are the files.
        1 => Ok(out.lines().skip(1).filter(|l| !l.is_empty()).map(str::to_owned).collect()),
        _ => Err(Error::new(format!("git merge-tree {a} {b}: {}", err.trim()))),
    }
}

pub fn check(repo: &Path, args: &[String]) -> Result<u8> {
    let mut sha = None;
    let mut queued = Vec::new();
    let mut supersedes = None;
    let mut list = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--queued" => queued.push(it.next().ok_or("--queued needs a sha")?.clone()),
            "--supersedes" => supersedes = Some(it.next().ok_or("--supersedes needs a sha")?.clone()),
            "--deleted-rs" => list = Some(it.next().ok_or("--deleted-rs needs a file")?.clone()),
            s if !s.starts_with('-') && sha.is_none() => sha = Some(s.to_owned()),
            other => return Err(Error::new(format!("batch check: unexpected {other:?}"))),
        }
    }
    let sha = sha.ok_or("usage: batch check <sha> [--queued <sha>]... [--supersedes <old>] [--deleted-rs <list>]")?;
    let reasons = read_reasons(list.as_deref())?;
    let mut run = Run::new("batch-check", &sha[..sha.len().min(12)])?;
    let (rc, kind, _) = git(repo, &["cat-file", "-t", &sha])?;
    if rc != 0 || kind.trim() != "commit" {
        run.add(Stage::new("object", "fail", format!("{sha} is not a commit here (fetch it?)")));
        return run.finalize(repo);
    }
    let full = git_ok(repo, &["rev-parse", &sha])?.trim().to_owned();
    run.add(Stage::new("object", "ok", format!("commit {}", &full[..12])));
    if let Some(old) = &supersedes {
        let (rc, _, _) = git(repo, &["merge-base", "--is-ancestor", old, &full])?;
        let log = git_ok(repo, &["log", "--oneline", &format!("{old}..{full}")]).unwrap_or_default();
        run.add(if rc == 0 {
            Stage::new("supersedes", "ok", format!("descends from {old}")).salient(head_lines(&log, 8))
        } else {
            Stage::new("supersedes", "fail", format!("does NOT descend from {old}: not a superseding tip"))
        });
    }
    let range = format!("origin/master...{full}");
    let stat = git_ok(repo, &["diff", "--stat", &range])?;
    let summary = stat.lines().last().unwrap_or("").trim().to_owned();
    run.add(Stage::new("stat", "ok", summary.clone()).salient(head_lines(&stat, 6)));
    // Vendored patches are judged on what would LAND, the merge with master: a tip behind
    // master still carries patches master has since fixed. merge-tree writes that tree even
    // when it conflicts (only the conflicted files carry markers), so a conflict elsewhere
    // does not send the check back to the tip's stale tree; a conflicted VENDORED file
    // shows up in both stages, which is right, as it is genuinely unresolved.
    let merged = git(repo, &["merge-tree", "--write-tree", "origin/master", &full])?;
    let patch_tree = matches!(merged.0, 0 | 1).then(|| merged.1.lines().next().unwrap_or("").to_owned());
    let content = content_check(repo, &range, patch_tree.as_deref().filter(|t| !t.is_empty()))?;
    content_stages(&mut run, &content, &reasons);
    let mut conflicts = json!({});
    for other in std::iter::once("origin/master".to_owned()).chain(queued.iter().cloned()) {
        let files = merge_tree_conflicts(repo, &other, &full)?;
        conflicts[&other] = json!(files);
        if !files.is_empty() {
            let label = if other.len() == 40 && other.bytes().all(|b| b.is_ascii_hexdigit()) { &other[..12] } else { other.as_str() };
            run.add(Stage::new(&format!("conflicts:{label}"), "warn", format!("{} file(s)", files.len())).salient(head_lines(&files.join("\n"), 8)));
        }
    }
    let commits = git_ok(repo, &["rev-list", "--count", &format!("origin/master..{full}")])?;
    run.extra["batch_check"] = json!({"sha": full, "commits": commits.trim().parse::<u64>().ok(),
        "stat": summary, "content": content, "conflicts": conflicts, "supersedes": supersedes,
        "queued": queued});
    run.finalize(repo)
}

fn state_path(repo: &Path) -> Result<PathBuf> {
    let dir = git_ok(repo, &["rev-parse", "--absolute-git-dir"])?;
    Ok(PathBuf::from(dir.trim()).join("vibeos-batch.json"))
}

/// After a stopped merge was resolved and committed: every file that conflicted or was
/// replayed, diffed against each side into `resolved-<tip>.diff`, and the lines a side
/// ADDED since the merge base (non-blank, counted with multiplicity) that HEAD no longer
/// has. A legitimate resolution can drop lines (two sides adding the same entry), hence
/// the explicit --accept-drops; a silent loss is what this exists to stop.
fn review_resolution(repo: &Path, dir: &Path, outcome: &Value) -> Result<Value> {
    use std::collections::HashMap;
    let tip = outcome["tip"].as_str().unwrap_or("");
    let ours = match outcome["ours"].as_str() {
        Some(o) => o.to_owned(),
        None => git_ok(repo, &["rev-parse", "HEAD^1"])?.trim().to_owned(), // older state file
    };
    let base = git_ok(repo, &["merge-base", &ours, tip])?.trim().to_owned();
    let mut files: Vec<String> = strs(&outcome["conflicts"]);
    for l in strs(&outcome["rerere"]) {
        if let Some(f) = l.split('\'').nth(1) {
            if !files.iter().any(|x| x == f) {
                files.push(f.to_owned());
            }
        }
    }
    let short = &tip[..tip.len().min(12)];
    let mut text = String::new();
    let mut dropped = Vec::new();
    for f in &files {
        let result = git(repo, &["show", &format!("HEAD:{f}")])?.1;
        let mut have: HashMap<&str, usize> = HashMap::new();
        for l in result.lines().filter(|l| !l.trim().is_empty()) {
            *have.entry(l).or_default() += 1;
        }
        for (side, name) in [(ours.as_str(), "ours"), (tip, "tip")] {
            text.push_str(&format!("### {f}: resolution vs {name} ({})\n", &side[..side.len().min(12)]));
            text.push_str(&git(repo, &["diff", side, "HEAD", "--", f])?.1);
            let added = git(repo, &["diff", "-U0", &base, side, "--", f])?.1;
            let mut need: HashMap<&str, usize> = HashMap::new();
            for l in added.lines().filter(|l| l.starts_with('+') && !l.starts_with("+++")) {
                let l = &l[1..];
                if !l.trim().is_empty() {
                    *need.entry(l).or_default() += 1;
                }
            }
            let mut lost: Vec<(&str, usize)> = need
                .into_iter()
                .filter_map(|(l, n)| {
                    let h = have.get(l).copied().unwrap_or(0);
                    (n > h).then_some((l, n - h))
                })
                .collect();
            lost.sort();
            for (l, n) in lost {
                let times = if n > 1 { format!(" (x{n})") } else { String::new() };
                dropped.push(format!("{f} [{name}]{times}: {l}"));
            }
        }
    }
    let path = dir.join(format!("resolved-{short}.diff"));
    fs::write(&path, &text)?;
    Ok(json!({"files": files, "diff": path, "dropped": dropped}))
}

pub fn assemble(repo: &Path, args: &[String]) -> Result<u8> {
    let path = state_path(repo)?;
    let resume = args.iter().any(|a| a == "--continue");
    let accept_drops = args.iter().any(|a| a == "--accept-drops");
    let mut branch = "integration".to_owned();
    let mut tips = Vec::new();
    let mut list = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--continue" | "--accept-drops" => {}
            "--branch" => branch = it.next().ok_or("--branch needs a name")?.clone(),
            "--deleted-rs" => list = Some(it.next().ok_or("--deleted-rs needs a file")?.clone()),
            s if !s.starts_with('-') => tips.push(s.to_owned()),
            other => return Err(Error::new(format!("batch assemble: unexpected {other:?}"))),
        }
    }
    // Before any merge, so that a wrong path doesn't show up after the last one.
    read_reasons(list.as_deref())?;
    let mut run = Run::new("batch-assemble", if resume { "continue" } else { &branch })?;
    let mut state = if resume {
        let text = fs::read_to_string(&path)
            .map_err(|_| Error::new(format!("no batch in progress ({} missing)", path.display())))?;
        let state: Value = serde_json::from_str(&text)?;
        let next = state["next"].as_u64().unwrap_or(0) as usize;
        let tip = state["tips"][next].as_str().unwrap_or("").to_owned();
        if repo.join(".git").is_file() || repo.join(".git").is_dir() {
            let merging = git(repo, &["rev-parse", "-q", "--verify", "MERGE_HEAD"])?.0 == 0;
            if merging {
                run.add(Stage::new("continue", "fail", "a merge is still in progress: resolve, `git commit`, then --continue"));
                run.extra["batch"] = state;
                return run.finalize(repo);
            }
        }
        if git(repo, &["merge-base", "--is-ancestor", &tip, "HEAD"])?.0 != 0 {
            run.add(Stage::new("continue", "fail", format!("HEAD does not contain {} yet; commit the resolved merge first", &tip[..tip.len().min(12)])));
            run.extra["batch"] = state;
            return run.finalize(repo);
        }
        // The resolution is a human's edit and markers are only the crudest check: on 259
        // a roadmap entry's body was detached from its header, --continue accepted it, and
        // rerere then shared the bad postimage. Show the resolution against each side, and
        // refuse a result that LOST a line either side added (as a multiset).
        let mut state = state;
        let review = review_resolution(repo, &run.dir, &state["outcomes"][next])?;
        state["outcomes"][next]["review"] = review.clone();
        let dropped = review["dropped"].as_array().map_or(0, Vec::len);
        let diff = review["diff"].as_str().unwrap_or("").to_owned();
        run.add(Stage::new("resolution", "ok", format!("vs each side: {diff}")));
        if dropped > 0 {
            let salient: Vec<String> = review["dropped"].as_array().into_iter().flatten()
                .filter_map(|v| v.as_str().map(str::to_owned)).take(20).collect();
            if !accept_drops {
                run.add(Stage::new("dropped-lines", "fail", format!("{dropped} line(s) a side added are not in the result; fix the resolution and amend, or --continue --accept-drops if dropping them is the resolution")).salient(salient));
                run.extra["batch"] = state;
                return run.finalize(repo);
            }
            run.add(Stage::new("dropped-lines", "warn", format!("{dropped} line(s) dropped, accepted with --accept-drops")).salient(salient));
            state["outcomes"][next]["accepted_drops"] = json!(dropped);
        }
        state["outcomes"][next]["resolved_by"] = json!(git_ok(repo, &["rev-parse", "HEAD"])?.trim());
        state["next"] = json!(next + 1);
        let total = state["tips"].as_array().map_or(0, Vec::len);
        let after = if next + 1 < total { format!("resuming at {}/{total}", next + 2) } else { "that was the last tip; finishing".to_owned() };
        run.add(Stage::new("continue", "ok", format!("resolved {}; {after}", &tip[..tip.len().min(12)])));
        state
    } else {
        if tips.is_empty() {
            return Err(Error::new("usage: batch assemble <sha>... [--branch NAME] | --continue"));
        }
        if path.exists() {
            run.add(Stage::new("start", "fail", format!("a batch is already in progress ({}); --continue it, or delete that file to abandon it", path.display())));
            return run.finalize(repo);
        }
        let dirty = git_ok(repo, &["status", "--porcelain", "--untracked-files=no"])?;
        if !dirty.trim().is_empty() {
            run.add(Stage::new("start", "fail", "tracked files are modified; commit or stash first").salient(head_lines(&dirty, 6)));
            return run.finalize(repo);
        }
        git_ok(repo, &["fetch", "-q", "origin"])?;
        let base = git_ok(repo, &["rev-parse", "origin/master"])?.trim().to_owned();
        let mut full = Vec::new();
        for t in &tips {
            full.push(git_ok(repo, &["rev-parse", &format!("{t}^{{commit}}")])?.trim().to_owned());
        }
        git_ok(repo, &["checkout", "-q", "-B", &branch, &base])?;
        run.add(Stage::new("start", "ok", format!("{branch} = origin/master {}; {} tip(s)", &base[..12], full.len())));
        json!({"branch": branch, "base": base, "tips": full, "next": 0,
               "outcomes": full.iter().map(|t| json!({"tip": t})).collect::<Vec<_>>()})
    };
    // A stop keeps the list for --continue, as the whole path: the next call may start elsewhere.
    if let Some(list) = &list {
        state["deleted_rs_list"] = json!(fs::canonicalize(list)?);
    }
    let tips: Vec<String> = strs(&state["tips"]);
    let mut next = state["next"].as_u64().unwrap_or(0) as usize;
    while next < tips.len() {
        let tip = &tips[next];
        let short = &tip[..tip.len().min(12)];
        state["outcomes"][next]["ours"] = json!(git_ok(repo, &["rev-parse", "HEAD"])?.trim());
        let merge_started = std::time::Instant::now();
        // Always a true merge. A tip that already contains origin/master would otherwise
        // fast-forward, and the batch's first-parent line becomes the lane's own: its "merge
        // origin/master" commit then reads as a change to every path master moved, and the
        // freshness rules (vibeos-lint freshness.rs, dated by `log --first-parent`) call
        // unchanged archives stale (batch 352: verify_ucrtbase_cohab x3). With --no-ff the
        // first-parent line is master's plus this batch's merges, which is what they assume.
        let (rc, out, err) = git(repo, &["merge", "--no-ff", "--no-edit", tip])?;
        let merge_seconds = merge_started.elapsed().as_secs_f64();
        let text = format!("{out}{err}");
        run.log(&text, Some(&format!("git merge {short}")))?;
        let replayed = rerere_lines(&text);
        let unmerged: Vec<String> = git_ok(repo, &["diff", "--name-only", "--diff-filter=U"])?
            .lines().map(str::to_owned).collect();
        state["outcomes"][next]["rerere"] = json!(replayed);
        state["outcomes"][next]["conflicts"] = json!(unmerged);
        if rc == 0 && replayed.is_empty() {
            state["outcomes"][next]["outcome"] = json!("clean");
            let mut stage = Stage::new(&format!("merge:{short}"), "ok", "clean");
            stage.seconds = merge_seconds;
            run.add(stage);
            next += 1;
            state["next"] = json!(next);
            continue;
        }
        // Stop for a human: a conflict, or a resolution replayed from the shared cache.
        let replayed_names: Vec<String> = replayed
            .iter()
            .filter_map(|l| l.split('\'').nth(1).map(str::to_owned))
            .collect();
        let mut files = replayed_names.clone();
        for u in &unmerged {
            if !files.contains(u) {
                files.push(u.clone());
            }
        }
        let mut whole = String::new();
        for f in &files {
            whole.push_str(&git(repo, &["diff", "HEAD", "--", f]).map(|x| x.1).unwrap_or_default());
        }
        let hunks = run.dir.join(format!("merge-{short}.diff"));
        fs::write(&hunks, &whole)?;
        let mut show = vec![format!("hunks: {}", hunks.display())];
        show.extend(head_lines(&whole, 60));
        // rerere leaves a replayed file unmerged in the index unless rerere.autoupdate is
        // set, so "every unmerged file was replayed" is the rerere case, not a conflict.
        let what = if !unmerged.iter().all(|u| replayed_names.contains(u)) {
            "conflict"
        } else if rc == 0 {
            "rerere-committed"
        } else {
            "rerere"
        };
        state["outcomes"][next]["outcome"] = json!(what);
        let detail = format!(
            "{what}: {}; review, `git commit` (or amend), then `tools/test-infra batch assemble --continue`",
            files.join(", ")
        );
        let mut salient = replayed.clone();
        salient.extend(show.into_iter().take(61));
        run.add(Stage::new(&format!("merge:{short}"), "fail", detail).salient(salient));
        fs::write(&path, serde_json::to_vec_pretty(&state)?)?;
        run.classification = "MERGE_STOPPED".into();
        run.extra["batch"] = state;
        return run.finalize(repo);
    }
    // All tips in: the same content check on what is about to be gated, a clean tree, the stat.
    let base = s(&state, "base").to_owned();
    let range = format!("{base}..HEAD");
    let content = content_check(repo, &range, None)?;
    content_stages(&mut run, &content, &read_reasons(state["deleted_rs_list"].as_str())?);
    let dirty = git_ok(repo, &["status", "--porcelain", "--untracked-files=no"])?;
    run.add(if dirty.trim().is_empty() {
        Stage::new("tree", "ok", "clean")
    } else {
        Stage::new("tree", "fail", "tracked files modified after assembly").salient(head_lines(&dirty, 6))
    });
    let stat = git_ok(repo, &["diff", "--stat", &range])?;
    run.add(Stage::new("stat", "ok", stat.lines().last().unwrap_or("").trim().to_owned()).salient(head_lines(&stat, 6)));
    state["head"] = json!(git_ok(repo, &["rev-parse", "HEAD"])?.trim());
    state["content"] = content;
    let _ = fs::remove_file(&path);
    run.extra["batch"] = state;
    run.finalize(repo)
}

pub fn main(repo: &Path, args: &[String]) -> Result<u8> {
    match args.first().map(String::as_str) {
        Some("check") => check(repo, &args[1..]),
        Some("assemble") => assemble(repo, &args[1..]),
        _ => {
            eprintln!("usage: tools/test-infra batch check <sha> [--queued <sha>]... [--supersedes <old>] [--deleted-rs <list>]\n       tools/test-infra batch assemble <sha>... [--branch NAME] [--deleted-rs <list>] | --continue");
            Ok(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_oversized_blob_or_runaway_growth_is_a_blocking_content_finding() {
        let c = json!({"findings": [], "deleted_rs": [], "stale_patches": [], "oversized": [
            {"kind": "oversized_blob", "path": "docs/roadmap.md", "blob": "0123456789abcdef",
             "bytes": 565u64 * 1_048_576, "limit_bytes": 50u64 * 1_048_576},
            {"kind": "runaway_growth", "path": "docs/x.md", "old_bytes": 70000, "bytes": 1500000}]});
        let bad = content_findings(&c, &BTreeMap::new());
        assert_eq!(bad.len(), 2, "{bad:?}");
        assert!(bad[0].contains("docs/roadmap.md") && bad[0].contains("565 MB"), "{bad:?}");
        assert!(bad[1].contains("70000 -> 1500000"), "{bad:?}");
        assert!(oversized_unchecked(&c).is_none());
        // An older vibeos-lint without the key: no blocking finding, but a loud warning
        // rather than a silent "clean".
        let old = json!({"findings": []});
        assert!(content_findings(&old, &BTreeMap::new()).is_empty());
        assert!(oversized_unchecked(&old).is_some_and(|w| w.starts_with("NOT CHECKED")));
    }
    #[test]
    fn a_deleted_rs_needs_a_reason_and_is_always_shown() {
        let c = json!({"findings": [], "deleted_rs": ["a/old.rs", "a/gone.rs", "a/bare.rs"],
            "moved_rs": [{"from": "a/x.rs", "to": "b/x.rs"}], "stale_patches": [], "oversized": []});
        let list = reasons("# 559\n\na/old.rs  nothing declares it; new.rs does its work\na/bare.rs\nb/other.rs not in this batch\n");
        let bad = content_findings(&c, &list);
        assert_eq!(bad.len(), 2, "{bad:?}");
        assert!(bad[0].ends_with(": a/gone.rs") && bad[1].ends_with(": a/bare.rs"), "{bad:?}");
        assert_eq!(explained_deletions(&c, &list), ["a/old.rs: nothing declares it; new.rs does its work"]);
        assert_eq!(moved_rs(&c), ["a/x.rs -> b/x.rs"]);
        assert_eq!(content_findings(&c, &BTreeMap::new()).len(), 3);
        assert!(read_reasons(Some("/nonexistent/list")).is_err());
    }
    #[test]
    fn rerere_lines_are_found_in_either_form() {
        let t = "Auto-merging a\nResolved 'a' using previous resolution.\nStaged 'b/c.rs' using previous resolution.\nCONFLICT (content): x\n";
        assert_eq!(rerere_lines(t).len(), 2);
        assert!(rerere_lines("Merge made by the 'ort' strategy.").is_empty());
    }
}
