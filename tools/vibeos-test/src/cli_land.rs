//! `vibeos-cli land --direct`, natively: the integrator's landing. Merge origin/master into
//! THIS tree, gate it, push it, all under the fleet-wide land lock. A port of
//! `tests/qemu/cli/land.py`'s `_land_direct`; that module's docstring carries the design
//! (why the lock spans fetch → merge → gate → push, why push `HEAD:master` and never move the
//! local `master` ref, why every preflight fails OPEN and is never stricter than the gate).
//!
//! Same files, same protocol: the land lock and its FIFO queue are the ones the Python door
//! takes (`$VIBEOS_HOSTLOCK_DIR/land`, `queue-land/`), so a native and a Python lander
//! exclude each other.
use crate::cli_run::{Run, Stage};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vibeos_build::{build_policy::Environment, Error, Result};

const STAMP_MAX_AGE_S: f64 = 24.0 * 3600.0;
const LAND_LOCK_TIMEOUT: f64 = 10800.0;
const TRANSIENT_NETWORK: &str = "Could not resolve hostname|Temporary failure in name resolution|\
     Connection (timed out|reset|refused|closed)|Network is unreachable|\
     Could not resolve host|Operation timed out|early EOF|unexpected disconnect";
const NETWORK_COMMANDS: [&str; 4] = ["fetch", "push", "ls-remote", "pull"];
const NETWORK_RETRY_DELAYS: [u64; 4] = [5, 15, 30, 60];
const WAIT_ANNOUNCE: &str = "[hostlock] waiting for host CPU lease";
const ACQUIRED_ANNOUNCE: &str = "[hostlock] lease acquired";
const LAND_WHAT: &str = "the fleet LAND LOCK -- another landing is merging, gating and pushing";

/// Why a landing stopped. `Busy` is the land lock timing out, everything else is `Land`:
/// Python's `LandLockBusy` and `LandAbort`.
#[derive(Debug)]
enum Abort {
    Land(String),
    Busy(String),
}
type R<T> = std::result::Result<T, Abort>;
impl From<Error> for Abort {
    fn from(e: Error) -> Self {
        Abort::Land(e.message)
    }
}
impl From<std::io::Error> for Abort {
    fn from(e: std::io::Error) -> Self {
        Abort::Land(e.to_string())
    }
}
fn abort<T>(why: impl Into<String>) -> R<T> {
    Err(Abort::Land(why.into()))
}

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// `run_git`: a network command that fails on a TRANSIENT network error is retried after
/// each of NETWORK_RETRY_DELAYS; anything the remote actually said is returned at once.
fn run_git(repo: &Path, args: &[&str], timeout: u64) -> Result<Out> {
    let transient = regex::Regex::new(TRANSIENT_NETWORK).map_err(|e| Error::new(e.to_string()))?;
    let mut delays = NETWORK_RETRY_DELAYS.iter();
    loop {
        let out = vibeos_build::artifact_executor::supervised_output(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo),
            Some(Duration::from_secs(timeout)),
        )?;
        let network = args.first().is_some_and(|a| NETWORK_COMMANDS.contains(a));
        let retry = out.code != 0 && network && transient.is_match(&out.stderr);
        match delays.next() {
            Some(d) if retry => thread::sleep(Duration::from_secs(*d)),
            _ => {
                return Ok(Out {
                    code: out.code,
                    stdout: out.stdout,
                    stderr: out.stderr,
                })
            }
        }
    }
}

/// `_git`: stdout, stripped; a nonzero exit is a LandAbort naming the command.
fn git(repo: &Path, args: &[&str]) -> R<String> {
    let out = run_git(repo, args, 600)?;
    if out.code != 0 {
        return abort(format!(
            "git {} failed ({}): {}",
            args.join(" "),
            out.code,
            out.stderr.trim()
        ));
    }
    Ok(out.stdout.trim().to_owned())
}

/// `_git(..., check=False)`.
fn git_lenient(repo: &Path, args: &[&str]) -> String {
    run_git(repo, args, 600)
        .map(|o| o.stdout.trim().to_owned())
        .unwrap_or_default()
}

/// `_git_ok`: exit 0, no retry.
fn git_ok(repo: &Path, args: &[&str]) -> bool {
    vibeos_build::artifact_executor::supervised_output(
        std::process::Command::new("git")
            .args(args)
            .current_dir(repo),
        Some(Duration::from_secs(600)),
    )
    .is_ok_and(|o| o.code == 0)
}

fn short(s: &str) -> &str {
    &s[..s.len().min(12)]
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

fn flag(args: &Value, key: &str) -> bool {
    match &args[key] {
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty() && s != "false",
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        _ => false,
    }
}

/// Whether `stamp` was minted by a gate run in the worktree `repo` (paths compared
/// canonically; a stamp with no `worktree` field proves nothing about where it ran).
fn stamp_minted_in(stamp: &Value, repo: &Path) -> bool {
    let canon = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    stamp["worktree"]
        .as_str()
        .is_some_and(|w| canon(Path::new(w)) == canon(repo))
}

/// The shared git dir, where the gate stamps and premerge worktrees live.
fn common_dir(repo: &Path) -> R<PathBuf> {
    let common = PathBuf::from(git(repo, &["rev-parse", "--git-common-dir"])?);
    Ok(if common.is_absolute() {
        common
    } else {
        fs::canonicalize(repo.join(&common)).unwrap_or_else(|_| repo.join(common))
    })
}

/// `fresh_full_stamp`: the gate stamp validating exactly `tree`, if one is fresh (<24h)
/// and full-arch. The pre-push hook's acceptance rule. With `minted_in`, only a stamp a
/// gate minted in that worktree counts.
///
/// The integrator passes its own worktree. A lane that merges master into its branch
/// before sending it produces the same tree as the integrator's merge, so the lane's own
/// gate stamp "covers" the batch. But a lane gate can be warm or carry non-default config
/// (an inherited KMTESTS setting, say), and the integrator's job is the independent cold
/// verdict. Reusing the lane's stamp landed kernel-unicode-pilot (batch 389, 2026-12-15)
/// with no integrator gate at all.
fn fresh_full_stamp(
    repo: &Path,
    tree: &str,
    now: f64,
    minted_in: Option<&Path>,
) -> R<Option<Value>> {
    let common = common_dir(repo)?;
    let mut candidates = Vec::new();
    if let Ok(rd) = fs::read_dir(common.join("vibeos-gate-stamps")) {
        let mut v: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        v.sort();
        candidates.extend(v);
    }
    let legacy = common.join("vibeos-gate-stamp.json");
    if legacy.is_file() {
        candidates.push(legacy);
    }
    for p in candidates {
        let Ok(s) = fs::read_to_string(&p)
            .map_err(|_| ())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|_| ()))
        else {
            continue;
        };
        if s["tree"].as_str() != Some(tree) {
            continue;
        }
        if now - s["time"].as_f64().unwrap_or(0.0) > STAMP_MAX_AGE_S {
            continue;
        }
        let arches: BTreeSet<&str> = s["arches"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !vibeos_build::gate_arches()
            .iter()
            .all(|a| arches.contains(a))
        {
            continue;
        }
        if minted_in.is_some_and(|w| !stamp_minted_in(&s, w)) {
            continue;
        }
        return Ok(Some(s));
    }
    Ok(None)
}

/// `tools/docs_only.py`'s INERT_SUFFIXES. One predicate, two spellings, held equal by
/// `the_docs_predicate_matches_tools_docs_only_py`, which reads the Python set.
const INERT_SUFFIXES: [&str; 7] = [".md", ".txt", ".rst", ".png", ".jpg", ".jpeg", ".gif"];

fn is_inert(path: &str) -> bool {
    let lowered = path.to_lowercase();
    lowered.rsplit('/').next() != Some("cmakelists.txt")
        && INERT_SUFFIXES.iter().any(|s| lowered.ends_with(s))
}

fn docs_only<'a>(paths: impl IntoIterator<Item = &'a str>) -> bool {
    let paths: Vec<&str> = paths.into_iter().filter(|p| !p.trim().is_empty()).collect();
    !paths.is_empty() && paths.iter().all(|p| is_inert(p))
}

/// `_docs_only_vs_master`: does this lane change nothing but docs, measured against the
/// merge base with master? Fails CLOSED: any git error is "not docs-only".
fn docs_only_vs_master(repo: &Path) -> bool {
    match run_git(repo, &["diff", "--name-only", "origin/master...HEAD"], 600) {
        Ok(o) if o.code == 0 => docs_only(o.stdout.lines()),
        _ => false,
    }
}

/// `_preflight`: refuse unless the tree can produce a stampable push.
fn preflight(repo: &Path) -> R<(String, String)> {
    let branch = git(repo, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if branch == "HEAD" {
        return abort("detached HEAD — check out the lane branch you want to land");
    }
    let dirty = git(repo, &["status", "--porcelain", "--untracked-files=no"])?;
    if !dirty.is_empty() {
        return abort(format!(
            "{} uncommitted change(s) — commit (or `git stash push -m ...`) first; the gate \
             stamp must hash the exact content being pushed, so a dirty tree can never mint one",
            dirty.lines().count()
        ));
    }
    Ok((branch, git(repo, &["rev-parse", "HEAD"])?))
}

/// Refuse a batch whose first-parent line is a lane's. `freshness.rs` dates sources by that line:
/// after a fast-forwarded first merge, the lane's own merge of master passed for a source change,
/// and a 19-minute gate failed on current archives (20261222-213930-Q1myih).
fn refuse_lane_history(repo: &Path, remote: &str, head: &str) -> R<()> {
    let base = git(repo, &["merge-base", remote, head])?;
    let line = git(repo, &["rev-list", "--first-parent", head])?;
    if line.lines().any(|c| c == base) {
        return Ok(());
    }
    abort(format!(
        "origin/master ({}) is not on this branch's first-parent line: a merge into it was a \
         fast-forward, so the source-date lints would read a lane's history. Start again from \
         origin/master and merge each lane with `git merge --no-ff <sha>`",
        short(&base)
    ))
}

/// `_warm_preflight`: refuse a lane whose code no build has seen. Fails OPEN.
fn warm_preflight(repo: &Path, args: &Value) -> R<Stage> {
    if flag(args, "cold") {
        return Ok(Stage::new(
            "warm",
            "warn",
            "--cold: gate may compile this lane from scratch",
        ));
    }
    if docs_only_vs_master(repo) {
        return Ok(Stage::new("warm", "skip", "docs-only delta"));
    }
    let probe = || -> R<Vec<String>> {
        let tree = git(repo, &["rev-parse", "HEAD^{tree}"])?;
        let master = git(repo, &["rev-parse", "origin/master^{tree}"])?;
        // Every arch the landing gate BUILDS, not only those it boots: it builds i386 for
        // WoW64/FEX even though i386 no longer boots (gate_run::arches).
        let arches: Vec<String> = vibeos_build::ARCHES
            .iter()
            .map(|a| a.to_string())
            .collect();
        let paths = vibeos_build::warmth::diff_paths(repo, &tree, &arches, 20);
        let inert: BTreeSet<String> = paths.into_iter().filter(|p| is_inert(p)).collect();
        Ok(vibeos_build::warmth::missing(
            repo,
            &tree,
            &arches,
            &inert,
            Some(&master),
            20,
        ))
    };
    let cold = match probe() {
        Ok(c) => c,
        Err(Abort::Land(e) | Abort::Busy(e)) => {
            return Ok(Stage::new(
                "warm",
                "warn",
                format!("could not check receipts: {e}"),
            ))
        }
    };
    if cold.is_empty() {
        return Ok(Stage::new("warm", "ok", "built on all three arches"));
    }
    abort(format!(
        "this tree has not been BUILT on {} — the landing gate builds cold and leans on the \
         shared compiler caches, so code no build has seen compiles from scratch there and can \
         hold the whole batch for hours (upstream-sync, 2026-09-26). Build first, which warms \
         the cache for the gate:\n    {}\n  then `./vibeos-cli land` again. Commit exactly what \
         you built: the receipt is keyed on the tree's content (docs, and tools/ or tests/ \
         Python the build never runs, may differ).\n  override (report every use): \
         ./vibeos-cli land --cold",
        cold.join(", "),
        cold.iter()
            .map(|a| format!("./vibeos-cli build --arch {a}"))
            .collect::<Vec<_>>()
            .join("\n    ")
    ))
}

fn merged_labels(merged: &str) -> (String, String) {
    if merged.is_empty() {
        return (String::new(), String::new());
    }
    (
        "@merged".into(),
        format!(" on this lane MERGED with origin/master {}", short(merged)),
    )
}

fn merged_hint(merged: &str) -> &'static str {
    if merged.is_empty() {
        return "";
    }
    "\n  your tip alone may be clean: master moved under the lane (a regenerated table, a\
     \n  new baseline entry, a renamed helper). `git fetch && git merge origin/master`,\
     \n  reproduce there, fix, rebuild, and `land` again."
}

/// What one preflight thread reports back: stages to record, an abort, and a
/// classification to set on the run (DISK_ADMISSION_FAIL, CONFLICT).
#[derive(Default)]
struct Outcome {
    stages: Vec<Stage>,
    abort: Option<String>,
    classification: Option<String>,
}
impl Outcome {
    fn stage(mut self, s: Stage) -> Self {
        self.stages.push(s);
        self
    }
    fn aborted(mut self, why: String) -> Self {
        self.abort = Some(why);
        self
    }
}

/// `_lint_preflight`: `check-tooling` here, before a batched gate. Fails OPEN when the
/// check cannot run; only a check that ran and returned nonzero blocks.
fn lint_preflight(
    repo: &Path,
    launcher: &Path,
    run_dir: &Path,
    args: &Value,
    merged: &str,
) -> Outcome {
    let (tag, at) = merged_labels(merged);
    let name = format!("lint{tag}");
    if flag(args, "skip_lint") {
        return Outcome::default().stage(Stage::new(
            &name,
            "skip",
            "--skip-lint: check-tooling not run",
        ));
    }
    if docs_only_vs_master(repo) {
        return Outcome::default().stage(Stage::new(
            &name,
            "skip",
            "docs-only delta: nothing for it to lint",
        ));
    }
    let t0 = Instant::now();
    let mut cmd = std::process::Command::new(launcher.join("vibeos-cli"));
    cmd.arg("check-tooling").current_dir(repo);
    if !merged.is_empty() {
        cmd.arg("--skip-generated");
    }
    let out = match vibeos_build::artifact_executor::supervised_output(
        &mut cmd,
        Some(Duration::from_secs(1800)),
    ) {
        Ok(o) => o,
        Err(e) => {
            return Outcome::default().stage(Stage::new(
                &name,
                "warn",
                format!("check-tooling could not run: {}", e.message),
            ))
        }
    };
    let dt = t0.elapsed().as_secs_f64();
    if out.code != 0
        && out
            .stdout
            .lines()
            .any(|l| l.starts_with("DISK_ADMISSION_FAIL:"))
    {
        let mut o = Outcome::default().aborted(out.stdout.trim().to_owned());
        o.classification = Some("DISK_ADMISSION_FAIL".into());
        return o;
    }
    if out.code == 0 {
        return Outcome::default().stage(Stage::new(
            &name,
            "ok",
            format!("check-tooling clean ({dt:.0}s)"),
        ));
    }
    let log = run_dir.join(format!("preflight-check-tooling{tag}.log"));
    let _ = fs::write(&log, format!("{}{}", out.stdout, out.stderr));
    let salient: Vec<&str> = out
        .stdout
        .lines()
        .filter(|l| l.contains('✗'))
        .map(str::trim)
        .collect();
    let listed = if salient.is_empty() {
        format!("exit {}", out.code)
    } else {
        salient.join("\n    ")
    };
    Outcome::default().aborted(format!(
        "check-tooling FAILED{at} — fix it first, or the landing gate goes red for the whole \
         batch (3 builds + 4 boots of fleet load) for it:\n    {listed}\n  captured output: {}\
         \n  run `./vibeos-cli check-tooling` for the detail.{}\
         \n  override (report every use): ./vibeos-cli land --skip-lint",
        log.display(),
        merged_hint(merged)
    ))
}

/// `_real_findings`: scanners under `root` that FAILED WITH FINDINGS, not crashed.
fn real_findings(root: &Path) -> Vec<String> {
    let mut summaries = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.file_name().is_some_and(|n| n == "summary.json") {
                summaries.push(p);
            }
        }
    }
    summaries.sort();
    let mut out = Vec::new();
    for s in summaries {
        let Some(stages) = fs::read_to_string(&s)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v["stages"].as_array().cloned())
        else {
            continue;
        };
        for st in stages {
            let detail = st["detail"].as_str().unwrap_or("").to_owned();
            if st["status"] != "fail" || detail.starts_with("SCANNER_ERROR") {
                continue;
            }
            let first = st["salient"][0].as_str().unwrap_or("");
            let name = st["name"].as_str().unwrap_or("");
            out.push(if first.is_empty() {
                format!("{name}: {detail}")
            } else {
                format!("{name}: {detail} — {first}")
            });
        }
    }
    out
}

/// The gate's own `check` child (`gate._lint_once` / `_difftest_once`).
fn check_once(
    repo: &Path,
    env: &Environment,
    kind: &str,
    arch: &str,
    root: &Path,
) -> Result<Value> {
    crate::cli_gate::check_once(repo, env, kind, arch, root)
}

/// `_source_lint_preflight`: the gate's source-lint partitions, never stricter than it.
fn source_lint_preflight(
    repo: &Path,
    env: &Environment,
    run_dir: &Path,
    args: &Value,
    merged: &str,
) -> Outcome {
    let (tag, at) = merged_labels(merged);
    let mut o = Outcome::default();
    if flag(args, "skip_lint") {
        return o;
    }
    if docs_only_vs_master(repo) {
        for part in ["source-early", "source-deferred"] {
            o.stages.push(Stage::new(
                &format!("lint:{part}{tag}"),
                "skip",
                "docs-only delta",
            ));
        }
        return o;
    }
    for part in ["source-early", "source-deferred"] {
        let name = format!("lint:{part}{tag}");
        let root = run_dir.join(format!("preflight-lint-{part}{tag}"));
        let result = match check_once(repo, env, "lint", part, &root) {
            Ok(r) => r,
            Err(e) => {
                o.stages.push(Stage::new(
                    &name,
                    "warn",
                    format!("could not run: {}", e.message),
                ));
                continue;
            }
        };
        if result["ok"] == true {
            o.stages.push(Stage::new(
                &name,
                "ok",
                format!("clean ({:.0}s)", result["seconds"].as_f64().unwrap_or(0.0)),
            ));
            continue;
        }
        let salient = result["salient"].as_str().unwrap_or("");
        if result["classification"] == "SCANNER_ERROR" {
            let real = real_findings(&root);
            if !real.is_empty() {
                return o.aborted(format!(
                    "check --strict --scope {part}{at} found NEW findings (another scanner in \
                     the partition also crashed, which does not excuse these):\n    {}\
                     \n  artifact: {}\n  reproduce: ./vibeos-cli check --strict --scope {part}{}\
                     \n  override (report every use): ./vibeos-cli land --skip-lint",
                    real.iter()
                        .take(8)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n    "),
                    root.display(),
                    merged_hint(merged)
                ));
            }
            let why = if salient.is_empty() {
                "scanner error"
            } else {
                salient
            };
            o.stages.push(Stage::new(
                &name,
                "warn",
                format!("could not complete here ({why})"),
            ));
            continue;
        }
        let listed = if salient.is_empty() {
            format!("exit {}", result["exit"])
        } else {
            salient.to_owned()
        };
        return o.aborted(format!(
            "check --strict --scope {part} FAILED{at} — fix it first, or the landing gate goes \
             red for the whole batch (3 builds + 4 boots of fleet load) for a source lint:\n    \
             {listed}\n  artifact: {}\n  reproduce: ./vibeos-cli check --strict --scope {part}{}\
             \n  override (report every use): ./vibeos-cli land --skip-lint",
            root.display(),
            merged_hint(merged)
        ));
    }
    o
}

/// `_arch_lint_preflight`: the gate's per-arch binary lints, for every arch whose
/// build-<arch> is FRESH for this tree. Stale or missing builds and scanner crashes warn.
fn arch_lint_preflight(repo: &Path, env: &Environment, run_dir: &Path, args: &Value) -> Outcome {
    let mut o = Outcome::default();
    if flag(args, "skip_lint") {
        return o;
    }
    if docs_only_vs_master(repo) {
        return o.stage(Stage::new("lint:arch", "skip", "docs-only delta"));
    }
    enum Got {
        Stale(Vec<String>),
        Done(Value),
        Failed(String),
    }
    let results: Vec<(String, Got)> = thread::scope(|s| {
        // Every BUILD arch: i386 stays built (amd64's WoW64 closure consumes it) when it
        // stops being a gate arch.
        let handles: Vec<_> = vibeos_build::ARCHES
            .iter()
            .map(|arch| {
                s.spawn(move || {
                    let st = crate::cli_controller::arch_build(arch).and_then(|cfg| {
                        vibeos_build::provenance::dispatch(
                            repo,
                            &json!({"op": "provenance_check_staleness",
                                    "kwargs": {"repo": repo, "arch": arch, "cfg": cfg}}),
                        )
                    });
                    let got = match st {
                        Ok(v) if v["fresh"] == true => {
                            let root = run_dir.join(format!("preflight-lint-{arch}"));
                            match check_once(repo, env, "lint", arch, &root) {
                                Ok(r) => Got::Done(r),
                                Err(e) => Got::Failed(e.message),
                            }
                        }
                        Ok(v) => Got::Stale(
                            v["reasons"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(Value::as_str)
                                .map(str::to_owned)
                                .collect(),
                        ),
                        Err(e) => Got::Failed(e.message),
                    };
                    (arch.to_string(), got)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("arch lint thread"))
            .collect()
    });
    for (arch, got) in results {
        let name = format!("lint:{arch}");
        let result =
            match got {
                Got::Stale(reasons) => {
                    o.stages.push(Stage::new(
                        &name,
                        "warn",
                        format!(
                        "skipped: build-{arch} not fresh for HEAD ({}) — the landing gate runs it",
                        reasons.iter().take(2).cloned().collect::<Vec<_>>().join("; ")
                    ),
                    ));
                    continue;
                }
                Got::Failed(e) => {
                    o.stages
                        .push(Stage::new(&name, "warn", format!("could not run: {e}")));
                    continue;
                }
                Got::Done(r) => r,
            };
        if result["ok"] == true {
            o.stages.push(Stage::new(
                &name,
                "ok",
                format!("clean ({:.0}s)", result["seconds"].as_f64().unwrap_or(0.0)),
            ));
            continue;
        }
        let root = run_dir.join(format!("preflight-lint-{arch}"));
        let real = real_findings(&root);
        let salient = result["salient"].as_str().unwrap_or("");
        let listed = if result["classification"] == "SCANNER_ERROR" {
            if real.is_empty() {
                let why = if salient.is_empty() {
                    "scanner error"
                } else {
                    salient
                };
                o.stages.push(Stage::new(
                    &name,
                    "warn",
                    format!("could not complete here ({why})"),
                ));
                continue;
            }
            real.iter()
                .take(8)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n    ")
        } else if !real.is_empty() {
            real.iter()
                .take(8)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n    ")
        } else if !salient.is_empty() {
            salient.to_owned()
        } else {
            format!("exit {}", result["exit"])
        };
        return o.aborted(format!(
            "check --strict --scope arch --arch {arch} FAILED on this lane's own build — fix it \
             first, or the landing gate goes red for the whole batch (3 cold builds + the \
             smokes) for a binary lint:\n    {listed}\n  artifact: {}\n  reproduce: ./vibeos-cli \
             check --strict --scope arch --arch {arch}\n  override (report every use): \
             ./vibeos-cli land --skip-lint",
            root.display()
        ));
    }
    o
}

/// `_difftest_preflight`: the gate's host differential harnesses, fail OPEN.
fn difftest_preflight(repo: &Path, env: &Environment, run_dir: &Path, args: &Value) -> Outcome {
    if flag(args, "skip_lint") {
        return Outcome::default().stage(Stage::new(
            "difftest",
            "skip",
            "--skip-lint: difftest not run",
        ));
    }
    if docs_only_vs_master(repo) {
        return Outcome::default().stage(Stage::new("difftest", "skip", "docs-only delta"));
    }
    let root = run_dir.join("preflight-difftest");
    let result = match check_once(repo, env, "difftest", "", &root) {
        Ok(r) => r,
        Err(e) => {
            return Outcome::default().stage(Stage::new(
                "difftest",
                "warn",
                format!("could not run: {}", e.message),
            ))
        }
    };
    if result["ok"] == true {
        return Outcome::default().stage(Stage::new(
            "difftest",
            "ok",
            format!("clean ({:.0}s)", result["seconds"].as_f64().unwrap_or(0.0)),
        ));
    }
    let salient = result["salient"].as_str().unwrap_or("");
    let listed = if salient.is_empty() {
        format!("exit {}", result["exit"])
    } else {
        salient.to_owned()
    };
    Outcome::default().aborted(format!(
        "difftest FAILED — fix it first, or the landing gate goes red for the whole batch \
         (3 builds + 4 boots of fleet load) for it:\n    {listed}\n  console: {}\
         \n  reproduce: ./vibeos-cli difftest\n  override (report every use): ./vibeos-cli land \
         --skip-lint",
        root.join("difftest-console.log").display()
    ))
}

/// A premerge worktree (`_premerge_worktree`): this lane merged with origin/master,
/// checked out detached under the shared git dir and removed on drop.
struct Premerge {
    repo: PathBuf,
    wt: PathBuf,
    master: String,
}
impl Drop for Premerge {
    fn drop(&mut self) {
        let wt = self.wt.to_string_lossy().into_owned();
        let _ = run_git(&self.repo, &["worktree", "remove", "--force", &wt], 600);
        let _ = fs::remove_dir_all(&self.wt);
    }
}

/// `_sweep_premerge`: remove premerge worktrees whose owning `land` died.
fn sweep_premerge(repo: &Path, root: &Path) {
    for e in fs::read_dir(root).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let pid = name.rsplit('-').next().unwrap_or("");
        if pid.is_empty()
            || !pid.chars().all(|c| c.is_ascii_digit())
            || Path::new(&format!("/proc/{pid}")).exists()
        {
            continue;
        }
        let d = e.path().to_string_lossy().into_owned();
        let _ = run_git(repo, &["worktree", "remove", "--force", &d], 600);
        let _ = fs::remove_dir_all(e.path());
    }
    let _ = run_git(repo, &["worktree", "prune"], 600);
}

/// `_provision_premerge`: the pinned toolchain (content-addressed, shareable) and the
/// host-jobs binary; no builds.
fn provision_premerge(repo: &Path, wt: &Path) -> Result<()> {
    let lane_tc = repo.join(".build-tools").join("llvm-mingw");
    if lane_tc.exists() {
        let link = wt.join(".build-tools").join("llvm-mingw");
        if let Some(p) = link.parent() {
            fs::create_dir_all(p)?;
        }
        std::os::unix::fs::symlink(fs::canonicalize(&lane_tc)?, &link)?;
    }
    vibeos_build::cargo_orchestrate::ensure_host_jobs(wt)?;
    Ok(())
}

fn premerge_worktree(
    repo: &Path,
    stages: &mut Vec<Stage>,
    classification: &mut Option<String>,
) -> R<Option<Premerge>> {
    let master = match git(repo, &["rev-parse", "origin/master"]) {
        Ok(m) => m,
        Err(Abort::Land(e) | Abort::Busy(e)) => {
            stages.push(Stage::new(
                "premerge",
                "warn",
                truncate(&format!("no origin/master: {e}"), 300),
            ));
            return Ok(None);
        }
    };
    if git_ok(repo, &["merge-base", "--is-ancestor", &master, "HEAD"]) {
        stages.push(Stage::new(
            "premerge",
            "skip",
            "lane already contains origin/master",
        ));
        return Ok(None);
    }
    let cp = run_git(
        repo,
        &[
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            "HEAD",
            &master,
        ],
        600,
    )?;
    let lines: Vec<&str> = cp.stdout.split('\n').collect();
    if cp.code == 1 {
        let paths: Vec<&str> = lines
            .iter()
            .skip(1)
            .copied()
            .filter(|l| !l.trim().is_empty())
            .collect();
        *classification = Some("CONFLICT".into());
        return abort(format!(
            "this lane CONFLICTS with origin/master {} — the integrator would have to resolve it \
             for you:\n    {}\n  `git fetch && git merge origin/master`, resolve, rebuild, \
             `land` again.",
            short(&master),
            paths
                .iter()
                .take(20)
                .copied()
                .collect::<Vec<_>>()
                .join("\n    ")
        ));
    }
    let tree = lines.first().map(|l| l.trim()).unwrap_or("");
    if cp.code != 0 || tree.is_empty() {
        let tail: String = cp
            .stderr
            .chars()
            .rev()
            .take(200)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        stages.push(Stage::new(
            "premerge",
            "warn",
            format!("merge-tree failed: {tail}"),
        ));
        return Ok(None);
    }
    let commit = git(
        repo,
        &[
            "commit-tree",
            tree,
            "-p",
            "HEAD",
            "-p",
            &master,
            "-m",
            "land preflight: lane merged with origin/master",
        ],
    )?;
    let root = common_dir(repo)?.join("vibeos-premerge");
    let _ = fs::create_dir(&root);
    sweep_premerge(repo, &root);
    let lane = fs::canonicalize(repo)
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let wt = root.join(format!("{lane}-{}", std::process::id()));
    let wts = wt.to_string_lossy().into_owned();
    if let Err(Abort::Land(e) | Abort::Busy(e)) =
        git(repo, &["worktree", "add", "--detach", &wts, &commit])
    {
        stages.push(Stage::new(
            "premerge",
            "warn",
            truncate(&format!("could not check out: {e}"), 300),
        ));
        return Ok(None);
    }
    let held = Premerge {
        repo: repo.to_owned(),
        wt: wt.clone(),
        master: master.clone(),
    };
    if let Err(e) = provision_premerge(repo, &wt) {
        drop(held);
        stages.push(Stage::new(
            "premerge",
            "warn",
            truncate(&format!("could not provision: {}", e.message), 300),
        ));
        return Ok(None);
    }
    stages.push(Stage::new(
        "premerge",
        "ok",
        format!(
            "lane + origin/master {} at {}",
            short(&master),
            wt.display()
        ),
    ));
    Ok(Some(held))
}

fn truncate(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// `_concurrent_preflights`: the build-independent preflights at once, collecting EVERY
/// abort so a lane fixes all of them in one pass. Stages are recorded in step order.
fn concurrent_preflights(repo: &Path, env: &Environment, run: &mut Run, args: &Value) -> R<()> {
    let mut pre_stages = Vec::new();
    let mut classification = None;
    let premerge = if !flag(args, "skip_lint") && !docs_only_vs_master(repo) {
        match premerge_worktree(repo, &mut pre_stages, &mut classification) {
            Ok(p) => p,
            Err(e) => {
                for s in pre_stages {
                    run.add(s);
                }
                if let Some(c) = classification {
                    run.classification = c;
                }
                return Err(e);
            }
        }
    } else {
        None
    };
    for s in pre_stages {
        run.add(s);
    }
    let run_dir = run.dir.clone();
    let outcomes: Vec<Outcome> = thread::scope(|s| {
        let rd = &run_dir;
        let mut handles = vec![
            s.spawn(move || lint_preflight(repo, repo, rd, args, "")),
            s.spawn(move || source_lint_preflight(repo, env, rd, args, "")),
            s.spawn(move || arch_lint_preflight(repo, env, rd, args)),
            s.spawn(move || difftest_preflight(repo, env, rd, args)),
        ];
        if let Some(p) = &premerge {
            // The build-independent pair again, on what the landing gate will gate.
            let (wt, master) = (&p.wt, p.master.as_str());
            handles.push(s.spawn(move || lint_preflight(wt, repo, rd, args, master)));
            handles.push(s.spawn(move || source_lint_preflight(wt, env, rd, args, master)));
        }
        handles
            .into_iter()
            .map(|h| h.join().expect("preflight thread"))
            .collect()
    });
    drop(premerge);
    let mut aborts = Vec::new();
    for o in outcomes {
        for st in o.stages {
            run.add(st);
        }
        if let Some(c) = o.classification {
            run.classification = c;
        }
        if let Some(a) = o.abort {
            aborts.push(a);
        }
    }
    if !aborts.is_empty() {
        return abort(aborts.join("\n\n"));
    }
    Ok(())
}

/// The fleet land lock, held for the whole critical section. Released on drop (the
/// flock dies with the fd, so a crashed lander never leaves a stale lock).
struct LandLock {
    _file: Option<fs::File>,
}

fn self_meta(env: &Environment, kind: &str, extra: Value) -> Value {
    let argv: String = std::env::args()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(200)
        .collect();
    let mut meta = json!({
        "v": 1, "kind": kind, "pid": std::process::id(), "argv": argv,
        "cwd": std::env::current_dir().unwrap_or_default(),
        "job_class": crate::hostlock::job_class(env.get("VIBEOS_JOB_CLASS").map(String::as_str)),
    });
    for (k, v) in extra.as_object().into_iter().flatten() {
        meta[k] = v.clone();
    }
    meta
}

fn env_on(env: &Environment, key: &str) -> bool {
    !matches!(
        env.get(key).map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("0" | "false" | "no" | "")
    )
}

/// `hostlock.land_lock`: FIFO via a `queue-land/` ticket (only the queue head may try),
/// then an exclusive flock on `$VIBEOS_HOSTLOCK_DIR/land` carrying the holder's metadata.
/// VIBEOS_LAND_LOCK=0 opts out (single-agent / rescue). A timeout is a HARD stop.
fn land_lock(env: &Environment, kind: &str, repo: &Path, timeout: f64) -> R<LandLock> {
    if !env_on(env, "VIBEOS_LAND_LOCK") {
        return Ok(LandLock { _file: None });
    }
    let dir = crate::cli_front::hostlock_dir(env);
    fs::create_dir_all(&dir)?;
    let path = dir.join("land");
    let t0 = Instant::now();
    let deadline = t0 + Duration::from_secs_f64(timeout.max(0.0));
    let waiter = self_meta(
        env,
        "waiter",
        json!({"queued_monotonic": crate::hostlock::Now::read().mono}),
    );
    let ticket =
        crate::admission::Ticket::take(&dir, "land", env_on(env, "VIBEOS_HOSTLOCK_FAIR"), &waiter)
            .ok()
            .flatten();
    let mut announced = false;
    loop {
        let head = ticket
            .as_ref()
            .map_or(Ok(true), |t| t.first())
            .unwrap_or(true);
        if head {
            if let Some(mut f) = crate::admission::lock_file(&path, true, true)? {
                let meta = self_meta(
                    env,
                    kind,
                    json!({"land": true, "repo": repo, "wait_seconds": t0.elapsed().as_secs_f64()}),
                );
                crate::admission::write_meta(&mut f, &meta)?;
                if announced {
                    println!(
                        "{ACQUIRED_ANNOUNCE} ({kind}) after {:.0}s queued",
                        t0.elapsed().as_secs_f64()
                    );
                }
                return Ok(LandLock { _file: Some(f) });
            }
        }
        if Instant::now() >= deadline {
            let h = crate::cli_front::land_holder(&dir);
            let who = if h.as_object().is_some_and(|m| !m.is_empty()) {
                format!(
                    "pid={} {} in {}",
                    h["pid"],
                    h["kind"].as_str().unwrap_or("?"),
                    h["cwd"].as_str().unwrap_or("?")
                )
            } else {
                "unknown (it just released — retry)".into()
            };
            return Err(Abort::Busy(format!(
                "land lock busy for {timeout:.0}s — holder: {who}. `vibeos-cli host-status` shows \
                 the queue; landing unlocked would re-open the gate→push race, so this is a hard \
                 stop."
            )));
        }
        if !announced {
            println!("{WAIT_ANNOUNCE} ({kind}; waiting on {LAND_WHAT})...");
            announced = true;
        }
        thread::sleep(Duration::from_millis(500));
    }
}

/// `_report_queue`: name whoever is landing right now.
fn report_queue(env: &Environment, run: &Run) -> Result<()> {
    let dir = crate::cli_front::hostlock_dir(env);
    let holder = crate::cli_front::land_holder(&dir);
    if holder.as_object().is_some_and(|m| !m.is_empty()) {
        let waiters = crate::hostlock::queue_status(&dir, "land", crate::hostlock::Now::read());
        let tail = if waiters.is_empty() {
            String::new()
        } else {
            format!("; {} already queued ahead-or-with us", waiters.len())
        };
        run.log(
            &format!(
                "another lane is landing right now: pid={} {} in {}{tail}",
                holder["pid"],
                holder["kind"].as_str().unwrap_or("?"),
                holder["cwd"].as_str().unwrap_or("?")
            ),
            Some("land-queue"),
        )?;
    }
    Ok(())
}

fn rerere_lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| {
            (l.contains("Resolved '") || l.contains("Staged '"))
                && l.contains("using previous resolution")
        })
        .map(|l| l.trim().to_owned())
        .collect()
}

/// `_merge_master`: merge origin/master into HEAD; a conflict is aborted and reported.
fn merge_master(repo: &Path, run: &mut Run) -> R<String> {
    let remote = git(repo, &["rev-parse", "origin/master"])?;
    if git_ok(repo, &["merge-base", "--is-ancestor", &remote, "HEAD"]) {
        run.add(Stage::new(
            "merge",
            "ok",
            format!("already contains origin/master {}", short(&remote)),
        ));
        return git(repo, &["rev-parse", "HEAD"]);
    }
    let cp = run_git(repo, &["merge", "--no-edit", &remote], 900)?;
    let rerere = rerere_lines(&format!("{}{}", cp.stdout, cp.stderr));
    if !rerere.is_empty() {
        run.add(
            Stage::new(
                "merge-rerere",
                "warn",
                format!(
                    "{} conflict(s) resolved from the shared rerere cache; check each against \
                     this merge (git rerere diff)",
                    rerere.len()
                ),
            )
            .salient(rerere),
        );
    }
    if cp.code != 0 {
        let conflicts = git_lenient(repo, &["diff", "--name-only", "--diff-filter=U"]);
        let _ = run_git(repo, &["merge", "--abort"], 600);
        let named = if conflicts.is_empty() {
            cp.stderr.trim().to_owned()
        } else {
            conflicts
        };
        return abort(format!(
            "merge of origin/master CONFLICTS (aborted, tree restored) — resolve it, commit, \
             then re-run land. Conflicts:\n    {named}"
        ));
    }
    let head = git(repo, &["rev-parse", "HEAD"])?;
    run.add(Stage::new(
        "merge",
        "ok",
        format!("merged origin/master {} → {}", short(&remote), short(&head)),
    ));
    Ok(head)
}

/// `_direct_gate_skip`: a fresh full-gate stamp minted in THIS worktree, or a docs-only
/// delta vs origin/master (the pre-push hook's own exemption). A lane's stamp on the same
/// tree does not count: see `fresh_full_stamp`.
fn direct_gate_skip(repo: &Path, tree: &str) -> R<Option<String>> {
    if fresh_full_stamp(repo, tree, now(), Some(repo))?.is_some() {
        return Ok(Some(format!(
            "fresh green full-gate stamp from this worktree already covers tree {}",
            short(tree)
        )));
    }
    if docs_only_vs_master(repo) {
        return Ok(Some(
            "docs-only delta vs origin/master (the pre-push hook's exemption)".into(),
        ));
    }
    Ok(None)
}

fn full_env(extra: &[(&str, &str)]) -> Value {
    let mut env: serde_json::Map<String, Value> =
        std::env::vars().map(|(k, v)| (k, json!(v))).collect();
    for (k, v) in extra {
        env.insert((*k).into(), json!(v));
    }
    Value::Object(env)
}

/// `_run_gate`: the FULL gate as a subprocess; exit 0 or nothing is pushed.
fn run_gate(repo: &Path, run: &mut Run, args: &Value) -> R<()> {
    let retries = args["retries"].as_i64().unwrap_or(2).to_string();
    let mut argv = vec![
        repo.join("vibeos-cli").to_string_lossy().into_owned(),
        "gate".into(),
        "--retries".into(),
        retries,
    ];
    if flag(args, "clean") {
        argv.push("--clean".into());
    }
    let t0 = Instant::now();
    let cp = run.command(
        repo,
        &json!({"argv": argv, "stage": "gate",
                "env": full_env(&[("VIBEOS_JOB_CLASS", "integration")])}),
    )?;
    let dt = t0.elapsed().as_secs_f64();
    if cp["returncode"] != 0 {
        let mut st =
            Stage::new("gate", "fail", "gate RED — nothing pushed").salient(vec![format!(
                "vibeos-cli gate exited {}; see its own artifact dir",
                cp["returncode"]
            )]);
        st.exit = cp["returncode"].as_i64().unwrap_or(1);
        st.seconds = dt;
        run.add(st);
        return abort("gate failed — fix the regression, then re-run land (nothing pushed)");
    }
    let mut st = Stage::new("gate", "ok", "all arches green");
    st.seconds = dt;
    run.add(st);
    Ok(())
}

/// `_push`: fast-forward origin/master to HEAD. Under the land lock this cannot lose a
/// race; a non-fast-forward means somebody bypassed the lock, and failing loud is right.
fn push(repo: &Path, run: &mut Run, head: &str) -> R<()> {
    let remote = git(repo, &["rev-parse", "origin/master"])?;
    if !git_ok(repo, &["merge-base", "--is-ancestor", &remote, head]) {
        return abort(format!(
            "origin/master ({}) is NOT an ancestor of HEAD ({}) — somebody landed while we held \
             the land lock (bypassed it?). Re-run land.",
            short(&remote),
            short(head)
        ));
    }
    let cp = run.command(
        repo,
        &json!({"argv": ["git", "push", "origin", format!("{head}:refs/heads/master")],
                "stage": "push"}),
    )?;
    if cp["returncode"] != 0 {
        let text = [
            cp["stderr"].as_str().unwrap_or(""),
            cp["stdout"].as_str().unwrap_or(""),
        ]
        .into_iter()
        .find(|t| !t.is_empty())
        .unwrap_or("");
        let last: Vec<String> = text
            .trim()
            .lines()
            .last()
            .map(str::to_owned)
            .into_iter()
            .collect();
        let mut st = Stage::new("push", "fail", "push rejected").salient(last);
        st.exit = cp["returncode"].as_i64().unwrap_or(1);
        run.add(st);
        return abort("push to origin/master rejected — see the push stage output");
    }
    run.add(Stage::new(
        "push",
        "ok",
        format!("origin/master → {}", short(head)),
    ));
    Ok(())
}

fn direct_body(repo: &Path, env: &Environment, args: &Value, run: &mut Run) -> R<()> {
    let (branch, head) = preflight(repo)?;
    git(repo, &["fetch", "origin"])?;
    let remote = git(repo, &["rev-parse", "origin/master"])?;
    if remote == head {
        run.add(Stage::new(
            "preflight",
            "ok",
            "HEAD == origin/master: nothing to land",
        ));
        return Ok(());
    }
    refuse_lane_history(repo, &remote, &head)?;
    let runs = env.get("VIBEOS_ARTIFACT_ROOT").map_or("/tmp/vibeos-cli", String::as_str);
    if let Some(why) = crate::land_lints::direct(repo, Path::new(runs), &head) {
        return abort(why);
    }
    let behind = git_ok(repo, &["merge-base", "--is-ancestor", &remote, &head]);
    let tree = git(repo, &["rev-parse", "HEAD^{tree}"])?;
    let stamp = fresh_full_stamp(repo, &tree, now(), None)?.is_some();
    run.add(Stage::new(
        "preflight",
        "ok",
        format!(
            "branch {branch} @ {}; origin/master {}; stamp {}",
            short(&head),
            if behind {
                "contained"
            } else {
                "AHEAD — will merge"
            },
            if stamp { "present" } else { "needed" }
        ),
    ));
    if flag(args, "dry_run") {
        run.log(
            &format!(
                "dry run: would {}{}then push HEAD:master under the land lock",
                if behind { "" } else { "merge origin/master, " },
                if stamp && behind {
                    "skip the gate (fresh stamp), "
                } else {
                    "run the full gate, "
                }
            ),
            Some("dry-run"),
        )?;
        report_queue(env, run)?;
        return Ok(());
    }
    // BEFORE the land lock: a lint failure still burns a whole gate, and there is no
    // reason to hold a fleet-wide lock for the time the preflights take.
    let warm = warm_preflight(repo, args)?;
    run.add(warm);
    concurrent_preflights(repo, env, run, args)?;

    report_queue(env, run)?;
    let timeout = args["queue_timeout"]
        .as_f64()
        .filter(|t| *t > 0.0)
        .or_else(|| {
            env.get("VIBEOS_LAND_LOCK_TIMEOUT")
                .and_then(|v| v.parse().ok())
        })
        .unwrap_or(LAND_LOCK_TIMEOUT);
    let t_queue = Instant::now();
    let lock = land_lock(env, &format!("land:{branch}"), repo, timeout)?;
    let queued = t_queue.elapsed().as_secs_f64();
    let mut st = Stage::new("land-lock", "ok", "held (fleet-wide, FIFO)");
    st.seconds = queued;
    run.add(st);
    // Re-fetch INSIDE the lock: whoever we queued behind just landed.
    git(repo, &["fetch", "origin"])?;
    let head = merge_master(repo, run)?;
    let tree = git(repo, &["rev-parse", "HEAD^{tree}"])?;
    let skip = direct_gate_skip(repo, &tree)?;
    let gated = skip.is_none();
    match skip {
        Some(skip) => run.add(Stage::new("gate", "skip", skip)),
        None => run_gate(repo, run, args)?,
    }
    if flag(args, "no_push") {
        run.add(Stage::new(
            "push",
            "skip",
            "--no-push: gated but not landed",
        ));
    } else {
        push(repo, run, &head)?;
        // The integrator's accepted queue: what this push landed is no longer queued.
        run.add(match crate::land_queue::prune_landed(repo, &head) {
            Ok(gone) if gone.is_empty() => {
                Stage::new("land-queue", "ok", "no queued slot landed")
            }
            Ok(gone) => Stage::new(
                "land-queue",
                "ok",
                format!("dropped landed slot(s): {}", gone.join(", ")),
            ),
            Err(e) => Stage::new(
                "land-queue",
                "warn",
                format!("could not prune the queue: {e}"),
            ),
        });
    }
    drop(lock);
    // Only a commit on master is one every lane can have behind it, so this follows the
    // push; and it takes minutes, so it follows the lock.
    if !flag(args, "no_push") {
        for arch in crate::cli_seed::LANDED {
            let store = vibeos_build::cli_build_entry::default_store(
                &json!({"env": full_env(&[]), "home": env.get("HOME")}),
            );
            run.add(match crate::cli_seed::root() {
                Ok(seeds) => crate::cli_seed::publish_landed(repo, arch, gated, &seeds, &store),
                Err(e) => Stage::new(&format!("seed:{arch}"), "warn", e),
            });
        }
    }
    run.extra["branch"] = json!(branch);
    run.extra["head"] = json!(head);
    run.extra["queued_s"] = json!((queued * 10.0).round() / 10.0);
    Ok(())
}

/// `vibeos-cli land --direct`.
pub fn land_direct(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let mut run = Run::new("land", "master")?;
    let log = run.dir.join("full.log");
    if let Err(e) = direct_body(repo, env, args, &mut run) {
        let (cls, msg) = match e {
            Abort::Busy(m) => ("LAND_LOCK_BUSY", m),
            Abort::Land(m) => ("LAND_ABORT", m),
        };
        run.classification = cls.into();
        let first = msg.lines().next().unwrap_or("").to_owned();
        run.add(Stage::new("land", "fail", first).salient(vec![msg]));
    }
    let store = vibeos_build::cli_build_entry::default_store(
        &json!({"env": full_env(&[]), "home": env.get("HOME")}),
    );
    run.add(crate::store_gc::stage(&store));
    let code = run.finalize(repo);
    // After the seeds: publishing them needs the store's lock too.
    crate::store_gc::after_gate(repo, &store, &log);
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two batches with the same content: one fast-forwarded onto a lane that had merged master,
    /// one built with --no-ff.
    #[test]
    fn a_batch_on_a_lanes_history_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let sh = |args: &[&str]| {
            let ok = std::process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
                .args(["-c", "core.hooksPath=/dev/null", "-c", "merge.ff=true"])
                .args(args)
                .current_dir(repo)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        let commit = |name: &str| {
            fs::write(repo.join(name), name).unwrap();
            sh(&["add", name]);
            sh(&["commit", "-q", "-m", name]);
        };
        sh(&["init", "-q", "-b", "master"]);
        commit("base");
        sh(&["switch", "-q", "-c", "lane"]);
        commit("lane-work");
        sh(&["switch", "-q", "master"]);
        commit("landed");
        sh(&["switch", "-q", "lane"]);
        sh(&["merge", "-q", "--no-edit", "master"]);
        let check = |head: &str| {
            let sha = |r: &str| git(repo, &["rev-parse", r]).unwrap();
            refuse_lane_history(repo, &sha("master"), &sha(head)).is_ok()
        };

        sh(&["switch", "-q", "-c", "fast-forwarded", "master"]);
        sh(&["merge", "-q", "lane"]);
        assert!(!check("fast-forwarded"));
        sh(&["switch", "-q", "-c", "batch", "master"]);
        sh(&["merge", "-q", "--no-ff", "--no-edit", "lane"]);
        assert!(check("batch"));
        // A commit straight on master, and a batch that master has since moved past.
        sh(&["switch", "-q", "-c", "own", "master"]);
        commit("own-work");
        assert!(check("own"));
        sh(&["switch", "-q", "master"]);
        commit("landed-later");
        assert!(check("batch"));
    }

    #[test]
    fn the_docs_predicate_matches_tools_docs_only_py() {
        let src = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/docs_only.py"),
        )
        .unwrap();
        let start = src.find("INERT_SUFFIXES = frozenset(").unwrap();
        let block = &src[start..start + src[start..].find(')').unwrap()];
        let mut py: Vec<String> = regex::Regex::new(r#""(\.[a-z0-9]+)""#)
            .unwrap()
            .captures_iter(block)
            .map(|c| c[1].to_owned())
            .collect();
        py.sort();
        let mut rs: Vec<String> = INERT_SUFFIXES.iter().map(|s| s.to_string()).collect();
        rs.sort();
        assert_eq!(py, rs);
        assert!(is_inert("docs/x.MD"));
        assert!(!is_inert("dll/CMakeLists.txt"));
        assert!(!docs_only([""]), "an empty delta is not docs-only");
        assert!(!docs_only(["a.md", "b.rs"]));
    }

    /// Batch 389: a lane merged master into its branch, so its tree equalled the
    /// integrator's merge, and the lane's own gate stamp skipped the integrator's gate.
    #[test]
    fn a_lane_stamp_on_an_identical_tree_does_not_skip_the_direct_gate() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let sh = |args: &[&str]| {
            let ok = std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(args)
                .current_dir(repo)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        sh(&["init", "-q"]);
        fs::write(repo.join("ke.rs"), "fn main() {}\n").unwrap();
        sh(&["add", "ke.rs"]);
        sh(&["commit", "-q", "-m", "c"]);
        let tree = git(repo, &["rev-parse", "HEAD^{tree}"]).unwrap();
        let stamps = common_dir(repo).unwrap().join("vibeos-gate-stamps");
        fs::create_dir_all(&stamps).unwrap();
        let mint = |worktree: &Path| {
            let s = json!({"tree": tree, "head": "lane", "time": now(),
                           "arches": vibeos_build::gate_arches(), "worktree": worktree});
            fs::write(stamps.join(format!("{tree}.json")), s.to_string()).unwrap();
        };

        let lane = tempfile::tempdir().unwrap();
        mint(lane.path());
        // The pre-push hook's rule still accepts it: it proves a full gate ran on the tree.
        assert!(fresh_full_stamp(repo, &tree, now(), None)
            .unwrap()
            .is_some());
        // The integrator's landing does not.
        assert!(fresh_full_stamp(repo, &tree, now(), Some(repo))
            .unwrap()
            .is_none());
        assert_eq!(direct_gate_skip(repo, &tree).unwrap(), None);

        // A stamp the integrator's own gate minted still skips a re-gate of the same tree.
        mint(repo);
        assert!(direct_gate_skip(repo, &tree).unwrap().is_some());
    }

    #[test]
    fn rerere_replays_are_named() {
        let text = "Resolved 'a.rs' using previous resolution.\nAuto-merging b\nStaged 'c' using previous resolution.";
        assert_eq!(rerere_lines(text).len(), 2);
    }
}
